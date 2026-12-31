/*!
Writing of task and mesh shaders.

The outputs of a mesh shader are arrays that are parameters of its entry point,
and `SetMeshOutputCounts` and `DispatchMesh` can only be called there. So only
entry points contain mesh shader statements, which the inliner ensures.

# Task payloads

A payload is a `groupshared` variable in task shaders, and an `in payload`
parameter in mesh shaders. It is wrapped in a structure if it needs a hidden
member, or if its type isn't a structure, which DXC doesn't accept:

```hlsl
struct TaskPayload { Payload inner; uint3 _grid; };
```

DXC crashes when a payload that contains certain types is copied as a whole or
passed to a function. So arrays and structures are loaded and stored one scalar,
vector or matrix at a time, and columns of a `matCx2` are accessed directly,
instead of with the functions of the module-level block comment in mod.rs.
It also can't compile `[]` on a matrix in a payload, so columns of other matrices
are written as swizzles, such as `_m10_m11_m12`.
*/

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt::Write;

use super::{
    writer::{
        find_matrix_in_access_chain, get_inner_matrix_of_struct_array_member, EntryPointBinding,
        EpStructMember, Index, Io, MatrixType,
    },
    BackendResult, Error,
};
use crate::{
    back,
    proc::{self, NameKey},
    AddressSpace, Binding, EntryPoint, Expression, Handle, MeshOutputTopology, Module, ShaderStage,
    Type, TypeInner, VectorSize,
};

const PAYLOAD_VALUE: &str = "inner";
const PAYLOAD_GRID: &str = "_grid";
const PAYLOAD_PADDING: &str = "_pad";

/// The smallest payload that DXC accepts, in bytes.
const MIN_PAYLOAD_SIZE: u32 = 4;

/// How a task payload is declared.
#[derive(Clone)]
pub(super) struct Payload {
    /// The name of the `groupshared` variable.
    variable: String,
    /// The name of the variable's type.
    ty: String,
    /// Whether the user's payload is a member of the variable.
    is_wrapped: bool,
}

/// The output parameters of a mesh shader.
pub(super) struct MeshOutputs {
    indices: String,
    vertices: EntryPointBinding,
    primitives: Option<EntryPointBinding>,
}

/// A matrix in a payload, or a part of it.
#[derive(Clone, Copy)]
struct PayloadMatrix {
    location: MatrixLocation,
    columns: VectorSize,
    rows: VectorSize,
    scalar: crate::Scalar,
    column: Option<Index>,
    row: Option<Index>,
}

#[derive(Clone, Copy)]
enum MatrixLocation {
    /// An HLSL matrix.
    Native(Handle<Expression>),
    /// A `matCx2` in a structure, whose columns are members of the structure.
    Member {
        base: Handle<Expression>,
        ty: Handle<Type>,
        index: u32,
    },
    /// A `matCx2` in an array in a structure, whose columns are members of the
    /// array element.
    Element(Handle<Expression>),
}

/// One side of a copy from or to a payload.
#[derive(Clone, Copy)]
enum CopySide<'a> {
    Local(&'a str),
    Payload(Handle<Expression>),
}

fn is_payload_pointer(
    module: &Module,
    pointer: Handle<Expression>,
    func_ctx: &back::FunctionCtx<'_>,
) -> bool {
    let space = func_ctx
        .resolve_type(pointer, &module.types)
        .pointer_space();
    space == Some(AddressSpace::TaskPayload)
}

/// Return the type behind `pointer` if it points to an array or a structure in
/// a payload.
pub(super) fn payload_composite(
    module: &Module,
    pointer: Handle<Expression>,
    func_ctx: &back::FunctionCtx<'_>,
) -> Option<Handle<Type>> {
    match *func_ctx.resolve_type(pointer, &module.types) {
        TypeInner::Pointer {
            base,
            space: AddressSpace::TaskPayload,
        } if matches!(
            module.types[base].inner,
            TypeInner::Array { .. } | TypeInner::Struct { .. }
        ) =>
        {
            Some(base)
        }
        _ => None,
    }
}

/// Return the matrix in a payload that `pointer` refers to, or a part of, if
/// it can't be accessed with an ordinary expression.
fn find_payload_matrix(
    module: &Module,
    pointer: Handle<Expression>,
    func_ctx: &back::FunctionCtx<'_>,
) -> Option<PayloadMatrix> {
    if !is_payload_pointer(module, pointer, func_ctx) {
        return None;
    }
    let (matrix, column, row) = find_matrix_in_access_chain(module, pointer, func_ctx)?;
    let TypeInner::Pointer { base: ty, .. } = *func_ctx.resolve_type(matrix, &module.types) else {
        return None;
    };
    let TypeInner::Matrix {
        columns,
        rows,
        scalar,
    } = module.types[ty].inner
    else {
        return None;
    };

    let member = match func_ctx.expressions[matrix] {
        Expression::AccessIndex { base, index } => {
            match *func_ctx.resolve_type(base, &module.types) {
                TypeInner::Pointer { base: ty, .. } => match module.types[ty].inner {
                    TypeInner::Struct { .. } => Some(MatrixLocation::Member { base, ty, index }),
                    _ => None,
                },
                _ => None,
            }
        }
        _ => None,
    };
    let is_in_struct_array =
        get_inner_matrix_of_struct_array_member(module, matrix, func_ctx, true).is_some();
    let location = match member {
        Some(member) if rows == VectorSize::Bi => member,
        None if rows == VectorSize::Bi && is_in_struct_array => MatrixLocation::Element(matrix),
        _ if column.is_none() => return None,
        _ => MatrixLocation::Native(matrix),
    };
    Some(PayloadMatrix {
        location,
        columns,
        rows,
        scalar,
        column,
        row,
    })
}

impl<W: Write> super::Writer<'_, W> {
    /// Write the `groupshared` variable for a payload, and the structure around
    /// it if it needs one.
    pub(super) fn write_global_task_payload(
        &mut self,
        module: &Module,
        handle: Handle<crate::GlobalVariable>,
    ) -> BackendResult {
        let ty = module.global_variables[handle].ty;
        let inner = &module.types[ty].inner;
        let has_grid = self.options.mesh_grid_in_payload;
        let is_small = inner.size(module.to_ctx()) < MIN_PAYLOAD_SIZE;
        let is_wrapped = has_grid || is_small || !matches!(*inner, TypeInner::Struct { .. });

        let ty_name = if is_wrapped {
            let ty_name = self.namer.call("TaskPayload");
            writeln!(self.out, "struct {ty_name} {{")?;
            write!(self.out, "{}", back::INDENT)?;
            self.write_type(module, ty)?;
            write!(self.out, " {PAYLOAD_VALUE}")?;
            if let TypeInner::Array { base, size, .. } = *inner {
                self.write_array_size(module, base, size)?;
            }
            writeln!(self.out, ";")?;
            if has_grid {
                writeln!(self.out, "{}uint3 {PAYLOAD_GRID};", back::INDENT)?;
            } else if is_small {
                writeln!(self.out, "{}uint {PAYLOAD_PADDING};", back::INDENT)?;
            }
            writeln!(self.out, "}};")?;
            ty_name
        } else {
            self.names[&NameKey::Type(ty)].clone()
        };

        let variable = self.names[&NameKey::GlobalVariable(handle)].clone();
        writeln!(self.out, "groupshared {ty_name} {variable};")?;

        let payload = Payload {
            variable,
            ty: ty_name,
            is_wrapped,
        };
        self.use_payload_name(handle, &payload, &payload.variable);
        self.payloads.insert(handle, payload);
        Ok(())
    }

    /// Make expressions that refer to a payload use the variable or parameter `name`.
    fn use_payload_name(
        &mut self,
        handle: Handle<crate::GlobalVariable>,
        payload: &Payload,
        name: &str,
    ) {
        let name = if payload.is_wrapped {
            format!("{name}.{PAYLOAD_VALUE}")
        } else {
            name.to_string()
        };
        self.names.insert(NameKey::GlobalVariable(handle), name);
    }

    /// Write the structures for the outputs of a mesh shader.
    pub(super) fn write_mesh_output_structs(
        &mut self,
        module: &Module,
        ep: &EntryPoint,
        ep_name: &str,
    ) -> Result<MeshOutputs, Error> {
        let Some(ref info) = ep.mesh_info else {
            return Err(Error::Custom(format!(
                "mesh shader `{}` has no information about its outputs",
                ep.name
            )));
        };
        if info.max_vertices_override.is_some() || info.max_primitives_override.is_some() {
            return Err(Error::Override);
        }
        let indices = match info.topology {
            MeshOutputTopology::Triangles => "triangleIndices",
            MeshOutputTopology::Lines => "lineIndices",
            MeshOutputTopology::Points => {
                return Err(Error::Custom(
                    "mesh shaders can't output points in HLSL".to_string(),
                ));
            }
        };
        let vertices = self.write_mesh_output_struct(
            module,
            format!("MeshVertexOutput_{ep_name}"),
            "vertices",
            info.vertex_output_type,
        )?;
        let primitives = match info.primitive_output_type {
            Some(ty) => Some(self.write_mesh_output_struct(
                module,
                format!("MeshPrimitiveOutput_{ep_name}"),
                "primitives",
                ty,
            )?),
            None => None,
        };
        Ok(MeshOutputs {
            indices: self.namer.call(indices),
            vertices,
            primitives,
        })
    }

    fn write_mesh_output_struct(
        &mut self,
        module: &Module,
        struct_name: String,
        parameter_name: &str,
        ty: Handle<Type>,
    ) -> Result<EntryPointBinding, Error> {
        let TypeInner::Struct { ref members, .. } = module.types[ty].inner else {
            return Err(Error::Custom(
                "mesh shader outputs must be structures".to_string(),
            ));
        };
        let members: Vec<EpStructMember> = (0..)
            .zip(members)
            .map(|(index, member)| EpStructMember {
                name: self.namer.call_or(&member.name, "member"),
                ty: member.ty,
                binding: member.binding.clone(),
                index,
            })
            .collect();
        self.write_interface_struct(
            module,
            (ShaderStage::Mesh, Io::Output),
            struct_name,
            Some(parameter_name),
            members,
        )
    }

    /// Write the attribute with the topology of a mesh shader.
    pub(super) fn write_output_topology(&mut self, ep: &EntryPoint) -> BackendResult {
        if let Some(ref info) = ep.mesh_info {
            let topology = match info.topology {
                MeshOutputTopology::Lines => "line",
                _ => "triangle",
            };
            writeln!(self.out, "[outputtopology(\"{topology}\")]")?;
        }
        Ok(())
    }

    /// Write the parameters of a mesh shader for its outputs and the payload,
    /// after the `local_invocation_index` parameter. Until
    /// [`Self::leave_mesh_shader`], the payload is the parameter.
    pub(super) fn write_mesh_parameters(
        &mut self,
        ep_index: u16,
        ep: &EntryPoint,
    ) -> BackendResult {
        let info = ep.mesh_info.as_ref().unwrap();
        let outputs = self.entry_point_io[&usize::from(ep_index)]
            .mesh
            .as_ref()
            .unwrap();
        let components = match info.topology {
            MeshOutputTopology::Lines => 2,
            _ => 3,
        };
        write!(
            self.out,
            ", out indices uint{components} {}[{}], out vertices {} {}[{}]",
            outputs.indices,
            info.max_primitives,
            outputs.vertices.ty_name,
            outputs.vertices.arg_name,
            info.max_vertices,
        )?;
        if let Some(ref primitives) = outputs.primitives {
            write!(
                self.out,
                ", out primitives {} {}[{}]",
                primitives.ty_name, primitives.arg_name, info.max_primitives,
            )?;
        }

        if let Some(handle) = ep.task_payload {
            let payload = self.payloads[&handle].clone();
            let parameter = self.namer.call(&payload.variable);
            write!(self.out, ", in payload {} {parameter}", payload.ty)?;
            self.use_payload_name(handle, &payload, &parameter);
            self.payload_parameter = Some(parameter);
        }
        Ok(())
    }

    /// Undo what [`Self::write_mesh_parameters`] does to the payload's name.
    pub(super) fn leave_mesh_shader(&mut self, ep: &EntryPoint) {
        self.payload_parameter = None;
        if let Some(handle) = ep.task_payload {
            let payload = self.payloads[&handle].clone();
            self.use_payload_name(handle, &payload, &payload.variable);
        }
    }

    /// Write the `num_workgroups` of a task or mesh shader.
    pub(super) fn write_mesh_num_workgroups(&mut self, ep: &EntryPoint) -> BackendResult {
        if ep.stage == ShaderStage::Mesh && ep.task_payload.is_some() {
            if !self.options.mesh_grid_in_payload {
                return Err(Error::Custom(
                    "`num_workgroups` in a mesh shader with a task payload requires \
                    `mesh_grid_in_payload`"
                        .to_string(),
                ));
            }
            let parameter = self.payload_parameter.as_ref().unwrap();
            write!(self.out, "{parameter}.{PAYLOAD_GRID}")?;
            return Ok(());
        }
        self.write_mesh_draw_grid()
    }

    /// Return the index of the mesh shader that `func_ctx` is for.
    fn check_in_mesh_shader(
        &self,
        module: &Module,
        func_ctx: &back::FunctionCtx<'_>,
    ) -> Result<usize, Error> {
        match func_ctx.ty {
            back::FunctionType::EntryPoint(index)
                if module.entry_points[usize::from(index)].stage == ShaderStage::Mesh =>
            {
                Ok(usize::from(index))
            }
            _ => Err(Error::Custom(
                "mesh shader outputs can only be set in a mesh shader entry point".to_string(),
            )),
        }
    }

    pub(super) fn write_set_mesh_outputs(
        &mut self,
        module: &Module,
        vertex_count: Handle<Expression>,
        primitive_count: Handle<Expression>,
        func_ctx: &back::FunctionCtx<'_>,
        level: back::Level,
    ) -> BackendResult {
        let ep_index = self.check_in_mesh_shader(module, func_ctx)?;
        write!(self.out, "{level}SetMeshOutputCounts(")?;
        self.write_expr(module, vertex_count, func_ctx)?;
        write!(self.out, ", ")?;
        self.write_expr(module, primitive_count, func_ctx)?;
        writeln!(self.out, ");")?;

        // DXC and D3D12 require outputs to be written, even if the counts are 0. These never run.
        let outputs = self.entry_point_io[&ep_index].mesh.as_ref().unwrap();
        write!(
            self.out,
            "{level}if ({} == 0xffffffffu) {{",
            self.local_invocation_index
        )?;
        for output in core::iter::once(&outputs.vertices).chain(&outputs.primitives) {
            write!(self.out, " {}[0] = ({})0;", output.arg_name, output.ty_name)?;
        }
        writeln!(self.out, " }}")?;
        Ok(())
    }

    /// Write `index` to a local variable, and return its name.
    ///
    /// DXC rejects constant indices that are out of bounds, even in code that
    /// never runs, so the variable isn't `const`.
    fn write_mesh_output_index(
        &mut self,
        module: &Module,
        index: Handle<Expression>,
        func_ctx: &back::FunctionCtx<'_>,
        level: back::Level,
    ) -> Result<String, Error> {
        let name = self.namer.call("index");
        write!(self.out, "{level}uint {name} = ")?;
        self.write_expr(module, index, func_ctx)?;
        writeln!(self.out, ";")?;
        Ok(name)
    }

    /// Return the name of a local variable with `value`, which is written if
    /// there is none yet.
    fn write_value_to_local(
        &mut self,
        module: &Module,
        value: Handle<Expression>,
        func_ctx: &back::FunctionCtx<'_>,
        level: back::Level,
    ) -> Result<String, Error> {
        if let Some(name) = self.named_expressions.get(&value) {
            return Ok(name.clone());
        }
        let name = self.namer.call("value");
        write!(self.out, "{level}const ")?;
        // DXC transposes the matrices of an array if only one side is `row_major`, as
        // members of structures are. `write_expr` converts a `matCx2` to the native type.
        if matches!(
            *func_ctx.resolve_type(value, &module.types),
            TypeInner::Array { .. }
        ) && self
            .get_struct_array_matrix(module, value, func_ctx, false)
            .is_some_and(|matrix| matrix.rows != VectorSize::Bi)
        {
            write!(self.out, "row_major ")?;
        }
        match func_ctx.info[value].ty {
            proc::TypeResolution::Handle(ty) => self.write_type(module, ty)?,
            proc::TypeResolution::Value(ref inner) => self.write_value_type(module, inner)?,
        }
        write!(self.out, " {name}")?;
        if let TypeInner::Array { base, size, .. } = *func_ctx.resolve_type(value, &module.types) {
            self.write_array_size(module, base, size)?;
        }
        write!(self.out, " = ")?;
        self.write_expr(module, value, func_ctx)?;
        writeln!(self.out, ";")?;
        Ok(name)
    }

    /// Write a vertex, or the attributes of a primitive.
    pub(super) fn write_set_mesh_attributes(
        &mut self,
        module: &Module,
        is_vertex: bool,
        index: Handle<Expression>,
        value: Handle<Expression>,
        func_ctx: &back::FunctionCtx<'_>,
        level: back::Level,
    ) -> BackendResult {
        let ep_index = self.check_in_mesh_shader(module, func_ctx)?;
        let ty = func_ctx.info[value].ty.handle().unwrap();
        let index = self.write_mesh_output_index(module, index, func_ctx, level)?;
        let value = self.write_value_to_local(module, value, func_ctx, level)?;
        let outputs = self.entry_point_io[&ep_index].mesh.as_ref().unwrap();
        let output = if is_vertex {
            &outputs.vertices
        } else {
            outputs.primitives.as_ref().ok_or_else(|| {
                Error::Custom("the mesh shader has no primitive attributes".to_string())
            })?
        };
        for member in &output.members {
            writeln!(
                self.out,
                "{level}{}[{index}].{} = {value}.{};",
                output.arg_name,
                member.name,
                self.names[&NameKey::StructMember(ty, member.index)],
            )?;
        }
        Ok(())
    }

    pub(super) fn write_set_mesh_indices(
        &mut self,
        module: &Module,
        index: Handle<Expression>,
        value: Handle<Expression>,
        func_ctx: &back::FunctionCtx<'_>,
        level: back::Level,
    ) -> BackendResult {
        let ep_index = self.check_in_mesh_shader(module, func_ctx)?;
        let index = self.write_mesh_output_index(module, index, func_ctx, level)?;
        let outputs = self.entry_point_io[&ep_index].mesh.as_ref().unwrap();
        // DXC doesn't accept a store to a single component.
        write!(self.out, "{level}{}[{index}] = ", outputs.indices)?;
        self.write_expr(module, value, func_ctx)?;
        writeln!(self.out, ";")?;
        Ok(())
    }

    /// Write the end of a task shader.
    pub(super) fn write_emit_mesh_tasks(
        &mut self,
        module: &Module,
        group_count: [Handle<Expression>; 3],
        func_ctx: &back::FunctionCtx<'_>,
        level: back::Level,
    ) -> BackendResult {
        let handle = match func_ctx.ty {
            back::FunctionType::EntryPoint(index) => {
                let ep = &module.entry_points[usize::from(index)];
                ep.task_payload.filter(|_| ep.stage == ShaderStage::Task)
            }
            back::FunctionType::Function(_) => None,
        };
        let Some(handle) = handle else {
            return Err(Error::Custom(
                "`emitMeshTasks` outside of a task shader entry point".to_string(),
            ));
        };

        let grid = self.namer.call("grid");
        write!(self.out, "{level}uint3 {grid} = uint3(")?;
        for (i, count) in group_count.into_iter().enumerate() {
            if i != 0 {
                write!(self.out, ", ")?;
            }
            self.write_expr(module, count, func_ctx)?;
        }
        writeln!(self.out, ");")?;

        // `DispatchMesh` can't be in a branch, so an invalid grid is made empty.
        if let Some(limits) = self.options.task_dispatch_limits {
            let per_dim = limits.max_mesh_workgroups_per_dim;
            let total = limits.max_mesh_workgroups_total;
            // Dividing the total can't overflow, unlike multiplying the counts.
            writeln!(
                self.out,
                "{level}if (any({grid} > {per_dim}u) || \
                {grid}.x > {total}u / max({grid}.y, 1u) / max({grid}.z, 1u)) {{"
            )?;
            writeln!(self.out, "{}{grid} = uint3(0u, 0u, 0u);", level.next())?;
            writeln!(self.out, "{level}}}")?;
        }

        let payload = &self.payloads[&handle].variable;
        if self.options.mesh_grid_in_payload {
            // `DispatchMesh` is also a barrier.
            writeln!(
                self.out,
                "{level}if ({} == 0u) {{ {payload}.{PAYLOAD_GRID} = {grid}; }}",
                self.local_invocation_index
            )?;
        }
        writeln!(
            self.out,
            "{level}DispatchMesh({grid}.x, {grid}.y, {grid}.z, {payload});"
        )?;
        Ok(())
    }

    /// Write a column of `matrix`, or the component of it that `matrix` refers to.
    fn write_payload_matrix_column(
        &mut self,
        module: &Module,
        matrix: &PayloadMatrix,
        column: u8,
        func_ctx: &back::FunctionCtx<'_>,
    ) -> BackendResult {
        match matrix.location {
            MatrixLocation::Native(native) => {
                self.write_expr(module, native, func_ctx)?;
                write!(self.out, ".")?;
                // The whole column, because DXC rejects `._m00` on its own.
                for row in 0..matrix.rows as u8 {
                    write!(self.out, "_m{column}{row}")?;
                }
            }
            MatrixLocation::Member { base, ty, index } => {
                self.write_expr(module, base, func_ctx)?;
                let name = &self.names[&NameKey::StructMember(ty, index)];
                write!(self.out, ".{name}_{column}")?;
            }
            MatrixLocation::Element(element) => {
                self.write_expr(module, element, func_ctx)?;
                write!(self.out, "._{column}")?;
            }
        }
        match matrix.row {
            Some(Index::Static(row)) => {
                write!(self.out, ".{}", back::COMPONENTS[row as usize])?;
            }
            Some(Index::Expression(row)) => {
                write!(self.out, "[min(uint(")?;
                self.write_expr(module, row, func_ctx)?;
                write!(self.out, "), {}u)]", matrix.rows as u8 - 1)?;
            }
            None => {}
        }
        Ok(())
    }

    /// Store `value` in a column of `matrix`, or in the component of it that `matrix`
    /// refers to. `row` is the variable with that component's index, if there is one.
    fn write_payload_matrix_store(
        &mut self,
        module: &Module,
        matrix: &PayloadMatrix,
        column: u8,
        row: Option<&str>,
        value: &str,
        func_ctx: &back::FunctionCtx<'_>,
    ) -> BackendResult {
        let Some(row) = row else {
            self.write_payload_matrix_column(module, matrix, column, func_ctx)?;
            write!(self.out, " = {value};")?;
            return Ok(());
        };
        let last = matrix.rows as u8 - 1;
        for component in 0..=last {
            if component != last {
                write!(self.out, "if ({row} == {component}u) ")?;
            }
            let part = PayloadMatrix {
                row: Some(Index::Static(component.into())),
                ..*matrix
            };
            write!(self.out, "{{ ")?;
            self.write_payload_matrix_column(module, &part, column, func_ctx)?;
            write!(self.out, " = {value}; }}")?;
            if component != last {
                write!(self.out, " else ")?;
            }
        }
        Ok(())
    }

    /// Declare a variable with the index `index`, limited to `max`.
    fn write_payload_index_to_local(
        &mut self,
        module: &Module,
        name: &str,
        index: Handle<Expression>,
        max: u8,
        func_ctx: &back::FunctionCtx<'_>,
        level: back::Level,
    ) -> Result<String, Error> {
        let name = self.namer.call(name);
        write!(self.out, "{level}const uint {name} = min(uint(")?;
        self.write_expr(module, index, func_ctx)?;
        writeln!(self.out, "), {max}u);")?;
        Ok(name)
    }

    /// Write a load of a scalar, vector or matrix behind `pointer` if it needs
    /// special treatment, and return whether it did.
    pub(super) fn try_write_payload_load(
        &mut self,
        module: &Module,
        pointer: Handle<Expression>,
        func_ctx: &back::FunctionCtx<'_>,
    ) -> Result<bool, Error> {
        let Some(matrix) = find_payload_matrix(module, pointer, func_ctx) else {
            return Ok(false);
        };
        let last = matrix.columns as u8 - 1;
        match matrix.column {
            None => {
                self.write_value_type(
                    module,
                    &TypeInner::Matrix {
                        columns: matrix.columns,
                        rows: matrix.rows,
                        scalar: matrix.scalar,
                    },
                )?;
                write!(self.out, "(")?;
                for column in 0..=last {
                    if column != 0 {
                        write!(self.out, ", ")?;
                    }
                    self.write_payload_matrix_column(module, &matrix, column, func_ctx)?;
                }
                write!(self.out, ")")?;
            }
            Some(Index::Static(column)) => {
                self.write_payload_matrix_column(module, &matrix, column as u8, func_ctx)?;
            }
            Some(Index::Expression(index)) => {
                write!(self.out, "(")?;
                for column in 0..last {
                    write!(self.out, "uint(")?;
                    self.write_expr(module, index, func_ctx)?;
                    write!(self.out, ") == {column}u ? ")?;
                    self.write_payload_matrix_column(module, &matrix, column, func_ctx)?;
                    write!(self.out, " : ")?;
                }
                self.write_payload_matrix_column(module, &matrix, last, func_ctx)?;
                write!(self.out, ")")?;
            }
        }
        Ok(true)
    }

    /// Declare `name`, and load the array or structure of type `ty` behind
    /// `pointer` into it.
    pub(super) fn write_payload_composite_load(
        &mut self,
        module: &Module,
        name: &str,
        ty: Handle<Type>,
        pointer: Handle<Expression>,
        func_ctx: &back::FunctionCtx<'_>,
        level: back::Level,
    ) -> BackendResult {
        self.write_type(module, ty)?;
        write!(self.out, " {name}")?;
        if let TypeInner::Array { base, size, .. } = module.types[ty].inner {
            self.write_array_size(module, base, size)?;
        }
        writeln!(self.out, ";")?;
        self.write_payload_copy(
            module,
            ty,
            CopySide::Local(name),
            CopySide::Payload(pointer),
            func_ctx,
            level,
        )
    }

    /// Write a store to a payload if it needs special treatment, and return
    /// whether it did.
    pub(super) fn try_write_payload_store(
        &mut self,
        module: &Module,
        pointer: Handle<Expression>,
        value: Handle<Expression>,
        func_ctx: &back::FunctionCtx<'_>,
        level: back::Level,
    ) -> Result<bool, Error> {
        if let Some(ty) = payload_composite(module, pointer, func_ctx) {
            let value = self.write_value_to_local(module, value, func_ctx, level)?;
            self.write_payload_copy(
                module,
                ty,
                CopySide::Payload(pointer),
                CopySide::Local(&value),
                func_ctx,
                level,
            )?;
            return Ok(true);
        }
        let Some(matrix) = find_payload_matrix(module, pointer, func_ctx) else {
            return Ok(false);
        };
        let last = matrix.columns as u8 - 1;
        let column = match matrix.column {
            Some(Index::Expression(index)) => Some(
                self.write_payload_index_to_local(module, "column", index, last, func_ctx, level)?,
            ),
            _ => None,
        };
        // DXC drops stores through `[]` on a swizzle if the matrix is in an array.
        let row = match (matrix.location, matrix.row) {
            (MatrixLocation::Native(_), Some(Index::Expression(index))) => {
                let max = matrix.rows as u8 - 1;
                Some(self.write_payload_index_to_local(module, "row", index, max, func_ctx, level)?)
            }
            _ => None,
        };
        let row = row.as_deref();
        if let (Some(Index::Static(column)), None) = (matrix.column, row) {
            write!(self.out, "{level}")?;
            self.write_payload_matrix_column(module, &matrix, column as u8, func_ctx)?;
            write!(self.out, " = ")?;
            self.write_expr(module, value, func_ctx)?;
            writeln!(self.out, ";")?;
            return Ok(true);
        }
        let value = self.write_value_to_local(module, value, func_ctx, level)?;
        match matrix.column {
            None => {
                for column in 0..=last {
                    write!(self.out, "{level}")?;
                    self.write_payload_matrix_column(module, &matrix, column, func_ctx)?;
                    writeln!(self.out, " = {value}[{column}];")?;
                }
            }
            Some(Index::Static(column)) => {
                write!(self.out, "{level}")?;
                self.write_payload_matrix_store(
                    module,
                    &matrix,
                    column as u8,
                    row,
                    &value,
                    func_ctx,
                )?;
                writeln!(self.out)?;
            }
            Some(Index::Expression(_)) => {
                let index = column.unwrap();
                write!(self.out, "{level}")?;
                for column in 0..=last {
                    if column != last {
                        write!(self.out, "if ({index} == {column}u) ")?;
                    }
                    write!(self.out, "{{ ")?;
                    self.write_payload_matrix_store(
                        module, &matrix, column, row, &value, func_ctx,
                    )?;
                    write!(self.out, " }}")?;
                    if column != last {
                        write!(self.out, " else ")?;
                    }
                }
                writeln!(self.out)?;
            }
        }
        Ok(true)
    }

    /// Copy an array or structure, one scalar, vector or matrix at a time.
    fn write_payload_copy(
        &mut self,
        module: &Module,
        ty: Handle<Type>,
        target: CopySide<'_>,
        source: CopySide<'_>,
        func_ctx: &back::FunctionCtx<'_>,
        level: back::Level,
    ) -> BackendResult {
        let is_split = |side| match side {
            CopySide::Local(_) => false,
            CopySide::Payload(pointer) => matches!(
                get_inner_matrix_of_struct_array_member(module, pointer, func_ctx, false),
                Some(MatrixType {
                    rows: VectorSize::Bi,
                    ..
                })
            ),
        };
        let split = [target, source].map(is_split);
        self.write_payload_copy_part(module, ty, [target, source], split, "", func_ctx, level)
    }

    /// Copy the part of `sides`, target and source, at `path`. `split` is whether
    /// a side has a structure for each `matCx2` in an array.
    #[allow(clippy::too_many_arguments)]
    fn write_payload_copy_part(
        &mut self,
        module: &Module,
        ty: Handle<Type>,
        sides: [CopySide<'_>; 2],
        split: [bool; 2],
        path: &str,
        func_ctx: &back::FunctionCtx<'_>,
        level: back::Level,
    ) -> BackendResult {
        match module.types[ty].inner {
            TypeInner::Array { base, size, .. } => {
                let proc::IndexableLength::Known(count) = size.resolve(module.to_ctx())? else {
                    unreachable!("payloads have a fixed size");
                };
                let i = self.namer.call("i");
                writeln!(
                    self.out,
                    "{level}for (uint {i} = 0u; {i} < {count}u; {i}++) {{"
                )?;
                let path = format!("{path}[{i}]");
                let inner_level = level.next();
                self.write_payload_copy_part(
                    module,
                    base,
                    sides,
                    split,
                    &path,
                    func_ctx,
                    inner_level,
                )?;
                writeln!(self.out, "{level}}}")?;
            }
            TypeInner::Struct { ref members, .. } => {
                for (index, member) in (0..).zip(members) {
                    let name = &self.names[&NameKey::StructMember(ty, index)];
                    let path = format!("{path}.{name}");
                    if let TypeInner::Matrix {
                        columns,
                        rows: VectorSize::Bi,
                        ..
                    } = module.types[member.ty].inner
                    {
                        for column in 0..columns as u8 {
                            let path = format!("{path}_{column}");
                            self.write_payload_copy_leaf(
                                module,
                                sides,
                                [&path, &path],
                                func_ctx,
                                level,
                            )?;
                        }
                    } else {
                        self.write_payload_copy_part(
                            module, member.ty, sides, [true; 2], &path, func_ctx, level,
                        )?;
                    }
                }
            }
            TypeInner::Matrix {
                columns,
                rows: VectorSize::Bi,
                ..
            } if split != [false; 2] => {
                for column in 0..columns as u8 {
                    let [target, source] = split.map(|split| {
                        if split {
                            format!("{path}._{column}")
                        } else {
                            format!("{path}[{column}]")
                        }
                    });
                    self.write_payload_copy_leaf(
                        module,
                        sides,
                        [&target, &source],
                        func_ctx,
                        level,
                    )?;
                }
            }
            _ => self.write_payload_copy_leaf(module, sides, [path, path], func_ctx, level)?,
        }
        Ok(())
    }

    fn write_payload_copy_leaf(
        &mut self,
        module: &Module,
        sides: [CopySide<'_>; 2],
        paths: [&str; 2],
        func_ctx: &back::FunctionCtx<'_>,
        level: back::Level,
    ) -> BackendResult {
        write!(self.out, "{level}")?;
        for (i, (side, path)) in sides.into_iter().zip(paths).enumerate() {
            if i != 0 {
                write!(self.out, " = ")?;
            }
            match side {
                CopySide::Local(name) => write!(self.out, "{name}")?,
                CopySide::Payload(pointer) => self.write_expr(module, pointer, func_ctx)?,
            }
            write!(self.out, "{path}")?;
        }
        writeln!(self.out, ";")?;
        Ok(())
    }
}

/// Return whether an argument, or a member of it, is an input for which `f` is true.
pub(super) fn any_input(
    module: &Module,
    func: &crate::Function,
    f: impl Fn(&Option<Binding>) -> bool,
) -> bool {
    func.arguments
        .iter()
        .any(|arg| match module.types[arg.ty].inner {
            TypeInner::Struct { ref members, .. } => {
                members.iter().any(|member| f(&member.binding))
            }
            _ => f(&arg.binding),
        })
}
