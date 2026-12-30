//! The outputs of task and mesh shaders, and the statements that write them.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt::Write;

use super::{
    writer::{ExpressionContext, StatementContext, TypeContext},
    BackendResult, EntryPointArgument, Error, LocationMode, Options, Writer, NAMESPACE,
    WRAPPED_ARRAY_FIELD,
};
use crate::{
    back,
    proc::{index::GuardedIndex, NameKey, Namer},
    AddressSpace, ArraySize, EntryPoint, Expression, Handle, MeshOutputTopology, Module, Scalar,
    ShaderStage, Type, TypeInner,
};

/// What a task or mesh shader writes its output with.
pub(super) struct MeshStageOutput {
    /// The name of the parameter for the mesh grid or the mesh.
    parameter: String,
    /// The name of the local invocation index. Only the first invocation sets the
    /// mesh grid or the number of primitives.
    pub(super) invocation: String,
    kind: OutputKind,
}

enum OutputKind {
    Grid {
        limits: Option<back::TaskDispatchLimits>,
    },
    Mesh {
        topology: MeshOutputTopology,
        vertex: OutputStruct,
        primitive: Option<OutputStruct>,
    },
}

/// The structure that a mesh takes for each vertex or primitive.
struct OutputStruct {
    name: String,
    /// Whether the last member is the size of a point.
    has_point_size: bool,
}

/// Return the indices of a primitive.
const fn indices(topology: MeshOutputTopology) -> &'static [&'static str] {
    match topology {
        MeshOutputTopology::Points => &[""],
        MeshOutputTopology::Lines => &[".x", ".y"],
        MeshOutputTopology::Triangles => &[".x", ".y", ".z"],
    }
}

/// If `pointer` refers to a component of a vector in a task payload, return a
/// pointer to the vector, the component's index, and the type of the component.
fn payload_component(
    pointer: Handle<Expression>,
    context: &ExpressionContext,
) -> Option<(Handle<Expression>, GuardedIndex, Scalar)> {
    let (vector, index) = match context.function.expressions[pointer] {
        Expression::Access { base, index } => (base, GuardedIndex::Expression(index)),
        Expression::AccessIndex { base, index } => (base, GuardedIndex::Known(index)),
        _ => return None,
    };
    let scalar = match *context.resolve_type(vector) {
        TypeInner::Pointer {
            base,
            space: AddressSpace::TaskPayload,
        } => match context.module.types[base].inner {
            TypeInner::Vector { scalar, .. } => scalar,
            _ => return None,
        },
        TypeInner::ValuePointer {
            size: Some(_),
            scalar,
            space: AddressSpace::TaskPayload,
        } => scalar,
        _ => return None,
    };
    Some((vector, index, scalar))
}

impl<W: Write> Writer<W> {
    /// Write the structures for the outputs of a task or mesh shader, and add the
    /// parameter that it sets them with to `args`.
    ///
    /// `members` gives the members of the structures their names. Metal requires
    /// that those of vertices and primitives differ.
    pub(super) fn write_mesh_stage_output(
        &mut self,
        module: &Module,
        ep: &EntryPoint,
        ep_name: &str,
        options: &Options,
        members: &mut Namer,
        args: &mut Vec<EntryPointArgument>,
    ) -> Result<Option<MeshStageOutput>, Error> {
        let (ty_name, parameter, kind) = match (ep.stage, &ep.mesh_info) {
            (ShaderStage::Task, _) => (
                format!("{NAMESPACE}::mesh_grid_properties"),
                self.namer.call("nagaMeshGrid"),
                OutputKind::Grid {
                    limits: options.task_dispatch_limits,
                },
            ),
            (ShaderStage::Mesh, &Some(ref info)) => {
                let topology = info.topology;
                let vertex = self.write_mesh_output_struct(
                    module,
                    &format!("{ep_name}VertexOutput"),
                    info.vertex_output_type,
                    topology == MeshOutputTopology::Points,
                    options,
                    members,
                )?;
                let primitive = info
                    .primitive_output_type
                    .map(|ty| {
                        let name = format!("{ep_name}PrimitiveOutput");
                        self.write_mesh_output_struct(module, &name, ty, false, options, members)
                    })
                    .transpose()?;
                let ty_name = format!(
                    "{NAMESPACE}::mesh<{}, {}, {}, {}, {NAMESPACE}::topology::{}>",
                    vertex.name,
                    primitive.as_ref().map_or("void", |output| &output.name),
                    info.max_vertices,
                    info.max_primitives,
                    match topology {
                        MeshOutputTopology::Points => "point",
                        MeshOutputTopology::Lines => "line",
                        MeshOutputTopology::Triangles => "triangle",
                    },
                );
                let kind = OutputKind::Mesh {
                    topology,
                    vertex,
                    primitive,
                };
                (ty_name, self.namer.call("meshOutput"), kind)
            }
            (ShaderStage::Mesh, &None) => {
                return Err(Error::GenericValidation(
                    "a mesh shader has no information about its outputs".to_string(),
                ))
            }
            _ => return Ok(None),
        };
        args.push(EntryPointArgument {
            ty_name,
            name: parameter.clone(),
            binding: String::new(),
            init: None,
        });
        Ok(Some(MeshStageOutput {
            parameter,
            invocation: "__local_invocation_index".to_string(),
            kind,
        }))
    }

    fn write_mesh_output_struct(
        &mut self,
        module: &Module,
        name: &str,
        ty: Handle<Type>,
        has_point_size: bool,
        options: &Options,
        namer: &mut Namer,
    ) -> Result<OutputStruct, Error> {
        let TypeInner::Struct { ref members, .. } = module.types[ty].inner else {
            return Err(Error::GenericValidation(
                "mesh shader outputs must be structures".to_string(),
            ));
        };
        let name = self.namer.call(name);
        writeln!(self.out, "struct {name} {{")?;
        for member in members {
            let ty_name = TypeContext {
                handle: member.ty,
                gctx: module.to_ctx(),
                names: &self.names,
                access: crate::StorageAccess::empty(),
                first_time: true,
            };
            let member_name = namer.call_or(&member.name, "member");
            write!(self.out, "{}{ty_name} {member_name}", back::INDENT)?;
            let binding = member.binding.as_ref().ok_or_else(|| {
                Error::GenericValidation("a mesh shader output has no binding".to_string())
            })?;
            options
                .resolve_local_binding(binding, LocationMode::VertexOutput)?
                .try_fmt(&mut self.out)?;
            if let TypeInner::Array {
                size: ArraySize::Constant(size),
                ..
            } = module.types[member.ty].inner
            {
                write!(self.out, " [{size}]")?;
            }
            writeln!(self.out, ";")?;
        }
        if has_point_size {
            let member_name = namer.call("_point_size");
            writeln!(
                self.out,
                "{}float {member_name} [[point_size]];",
                back::INDENT
            )?;
        }
        writeln!(self.out, "}};")?;
        Ok(OutputStruct {
            name,
            has_point_size,
        })
    }

    pub(super) fn write_emit_mesh_tasks(
        &mut self,
        level: back::Level,
        group_count: [Handle<Expression>; 3],
        context: &StatementContext,
    ) -> BackendResult {
        let Some(&MeshStageOutput {
            ref parameter,
            ref invocation,
            kind: OutputKind::Grid { limits },
        }) = context.mesh_output
        else {
            return Err(Error::GenericValidation(
                "`emitMeshTasks` outside of a task shader entry point".to_string(),
            ));
        };

        writeln!(self.out, "{level}if ({invocation} == 0u) {{")?;
        let inner = level.next();
        let grid = self.namer.call("grid");
        write!(self.out, "{inner}{NAMESPACE}::uint3 {grid} = ")?;
        write!(self.out, "{NAMESPACE}::uint3(")?;
        for (i, count) in group_count.into_iter().enumerate() {
            if i != 0 {
                write!(self.out, ", ")?;
            }
            self.put_expression(count, &context.expression, true)?;
        }
        writeln!(self.out, ");")?;
        if let Some(limits) = limits {
            let per_dim = limits.max_mesh_workgroups_per_dim;
            let total = limits.max_mesh_workgroups_total;
            // Dividing the total can't overflow, unlike multiplying the counts.
            writeln!(
                self.out,
                "{inner}if ({NAMESPACE}::any({grid} > {per_dim}u) || {grid}.x > {total}u / \
                {NAMESPACE}::max({grid}.y, 1u) / {NAMESPACE}::max({grid}.z, 1u)) {{"
            )?;
            writeln!(self.out, "{}{grid} = {NAMESPACE}::uint3(0u);", inner.next())?;
            writeln!(self.out, "{inner}}}")?;
        }
        writeln!(
            self.out,
            "{inner}{parameter}.set_threadgroups_per_grid({grid});"
        )?;
        writeln!(self.out, "{level}}}")?;
        Ok(())
    }

    pub(super) fn write_set_mesh_outputs(
        &mut self,
        level: back::Level,
        primitive_count: Handle<Expression>,
        context: &StatementContext,
    ) -> BackendResult {
        let output = context.mesh_output.ok_or_else(outside_mesh_shader)?;
        writeln!(self.out, "{level}if ({} == 0u) {{", output.invocation)?;
        write!(
            self.out,
            "{}{}.set_primitive_count(",
            level.next(),
            output.parameter
        )?;
        self.put_expression(primitive_count, &context.expression, true)?;
        writeln!(self.out, ");")?;
        writeln!(self.out, "{level}}}")?;
        Ok(())
    }

    /// Write a vertex, or the attributes of a primitive.
    pub(super) fn write_set_mesh_attributes(
        &mut self,
        level: back::Level,
        is_vertex: bool,
        index: Handle<Expression>,
        value: Handle<Expression>,
        context: &StatementContext,
    ) -> BackendResult {
        let Some(&MeshStageOutput {
            ref parameter,
            kind:
                OutputKind::Mesh {
                    ref vertex,
                    ref primitive,
                    ..
                },
            ..
        }) = context.mesh_output
        else {
            return Err(outside_mesh_shader());
        };
        let (setter, output) = if is_vertex {
            ("set_vertex", vertex)
        } else {
            let output = primitive.as_ref().ok_or_else(|| {
                Error::GenericValidation("the mesh shader has no primitive type".to_string())
            })?;
            ("set_primitive", output)
        };

        let context = &context.expression;
        let value_name = self.namer.call("value");
        write!(self.out, "{level}const auto {value_name} = ")?;
        self.put_expression(value, context, true)?;
        writeln!(self.out, ";")?;

        write!(self.out, "{level}{parameter}.{setter}(")?;
        self.put_expression(index, context, true)?;
        write!(self.out, ", {} {{", output.name)?;
        let ty = context.info[value].ty.handle().unwrap();
        let TypeInner::Struct { ref members, .. } = context.module.types[ty].inner else {
            unreachable!("the validator checks this")
        };
        for (i, member) in members.iter().enumerate() {
            let separator = if i == 0 { " " } else { ", " };
            let name = &self.names[&NameKey::StructMember(ty, i as u32)];
            write!(self.out, "{separator}")?;
            // The output has a plain array instead of a structure with one.
            if let TypeInner::Array {
                size: ArraySize::Constant(size),
                ..
            } = context.module.types[member.ty].inner
            {
                write!(self.out, "{{")?;
                for j in 0..size.get() {
                    let separator = if j == 0 { "" } else { ", " };
                    write!(
                        self.out,
                        "{separator}{value_name}.{name}.{WRAPPED_ARRAY_FIELD}[{j}]"
                    )?;
                }
                write!(self.out, "}}")?;
            } else {
                write!(self.out, "{value_name}.{name}")?;
            }
        }
        if output.has_point_size {
            write!(self.out, ", 1.0")?;
        }
        writeln!(self.out, " }});")?;
        Ok(())
    }

    pub(super) fn write_set_mesh_indices(
        &mut self,
        level: back::Level,
        index: Handle<Expression>,
        value: Handle<Expression>,
        context: &StatementContext,
    ) -> BackendResult {
        let Some(&MeshStageOutput {
            ref parameter,
            kind: OutputKind::Mesh { topology, .. },
            ..
        }) = context.mesh_output
        else {
            return Err(outside_mesh_shader());
        };
        let components = indices(topology);

        let first = self.namer.call("first_index");
        write!(self.out, "{level}const uint {first} = ")?;
        self.put_expression(index, &context.expression, false)?;
        if components.len() > 1 {
            write!(self.out, " * {}u", components.len())?;
        }
        writeln!(self.out, ";")?;
        let value_name = self.namer.call("indices");
        write!(self.out, "{level}const auto {value_name} = ")?;
        self.put_expression(value, &context.expression, true)?;
        writeln!(self.out, ";")?;
        for (i, component) in components.iter().enumerate() {
            writeln!(
                self.out,
                "{level}{parameter}.set_index({first} + {i}u, \
                static_cast<{NAMESPACE}::uchar>({value_name}{component}));"
            )?;
        }
        Ok(())
    }

    /// If `pointer` refers to a component of a vector in a task payload, write it
    /// as the target of a store, and return `true`.
    ///
    /// For `vector.x = value`, Metal's compiler loads the vector and stores all of it,
    /// which overwrites what other invocations store to the other components.
    pub(super) fn try_put_payload_component(
        &mut self,
        pointer: Handle<Expression>,
        policy: crate::proc::BoundsCheckPolicy,
        context: &ExpressionContext,
    ) -> Result<bool, Error> {
        let Some((vector, index, scalar)) = payload_component(pointer, context) else {
            return Ok(false);
        };
        write!(
            self.out,
            "reinterpret_cast<object_data {}*>(&",
            scalar.to_msl_name()
        )?;
        self.put_access_chain(vector, policy, context)?;
        write!(self.out, ")")?;
        self.put_subscript(vector, index, policy, context)?;
        Ok(true)
    }
}

fn outside_mesh_shader() -> Error {
    Error::GenericValidation(
        "mesh shader outputs can only be set in a mesh shader entry point".to_string(),
    )
}
