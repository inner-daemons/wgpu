/*!
Indexing in modules with a mesh shader that has a `view_index` input.

D3D12 doesn't allow a mesh shader to index a temporary array with a value that
depends on `SV_ViewID`. DXC doesn't report it, and makes such arrays of its own
for constants, and for most vectors and matrices. So in these modules:

- Constants that are indexed are `static const` variables whose initializers
  only have braces and literals. They, and parts of them, are never copied to a
  local variable first.
- Components of vectors, and columns of matrices that aren't in memory, are
  selected by a function:

```hlsl
float naga_select_float2(float2 v, uint i) { return i == 0u ? v.x : v.y; }
```

Validation makes sure that nothing else is indexed with such a value.
*/

use alloc::{string::String, vec::Vec};
use core::{fmt::Write, ops::Range};

use super::{BackendResult, Error};
use crate::{
    arena::HandleSet,
    back,
    proc::{flatten_compose, NameKey},
    AddressSpace, Arena, Binding, BuiltIn, Expression, Handle, Literal, Module, ShaderStage, Type,
    TypeInner, VectorSize,
};

/// Return whether a mesh shader in `entry_points` has a `view_index` input.
pub(super) fn uses_view_index(module: &Module, entry_points: Range<usize>) -> bool {
    module.entry_points[entry_points].iter().any(|ep| {
        ep.stage == ShaderStage::Mesh
            && super::mesh_shader::any_input(module, &ep.function, |binding| {
                *binding == Some(Binding::BuiltIn(BuiltIn::ViewIndex))
            })
    })
}

/// Return the expressions that are constants, or parts of one.
fn find_constants(expressions: &Arena<Expression>) -> HandleSet<Expression> {
    let mut constants = HandleSet::for_arena(expressions);
    for (handle, expression) in expressions.iter() {
        let is_constant = match *expression {
            Expression::Literal(_) | Expression::Constant(_) | Expression::ZeroValue(_) => true,
            Expression::Compose { ref components, .. } => components
                .iter()
                .all(|&component| constants.contains(component)),
            Expression::Splat { value, .. } => constants.contains(value),
            Expression::Access { base, .. } | Expression::AccessIndex { base, .. } => {
                constants.contains(base)
            }
            _ => false,
        };
        if is_constant {
            constants.insert(handle);
        }
    }
    constants
}

const fn is_composite(inner: &TypeInner) -> bool {
    matches!(
        *inner,
        TypeInner::Array { .. } | TypeInner::Struct { .. } | TypeInner::Matrix { .. }
    )
}

/// The types whose components or columns are selected.
const fn is_selectable(inner: &TypeInner) -> bool {
    matches!(*inner, TypeInner::Vector { .. } | TypeInner::Matrix { .. })
}

impl<W: Write> super::Writer<'_, W> {
    /// Return the type of `base` if an index into it must be a selection.
    fn selected_type(
        &self,
        module: &Module,
        base: Handle<Expression>,
        func_ctx: &back::FunctionCtx<'_>,
    ) -> Option<TypeInner> {
        let inner = func_ctx.resolve_type(base, &module.types);
        let space = inner.pointer_space();
        let selected = match *inner {
            TypeInner::Pointer { base, .. } => module.types[base].inner.clone(),
            TypeInner::ValuePointer {
                size: Some(size),
                scalar,
                ..
            } => TypeInner::Vector { size, scalar },
            ref other => other.clone(),
        };
        let is_affected = match space {
            Some(AddressSpace::Uniform | AddressSpace::Immediate) => true,
            Some(_) => false,
            None => is_selectable(&selected) && self.constant_expressions.contains(base),
        };
        if !is_affected {
            return None;
        }
        match selected {
            TypeInner::Vector { .. } => Some(selected),
            // The matrices in memory are fine, but a `matCx2` in a structure is
            // assembled from its columns.
            TypeInner::Matrix { rows, .. } => {
                let is_struct_member = match func_ctx.expressions[base] {
                    Expression::AccessIndex { base, .. } => {
                        let mut inner = func_ctx.resolve_type(base, &module.types);
                        if let TypeInner::Pointer { base, .. } = *inner {
                            inner = &module.types[base].inner;
                        }
                        matches!(*inner, TypeInner::Struct { .. })
                    }
                    _ => false,
                };
                let is_assembled = is_struct_member && rows == VectorSize::Bi;
                (is_assembled || space == Some(AddressSpace::Immediate)).then_some(selected)
            }
            _ => None,
        }
    }

    /// Return whether `expr` is a constant, or a part of one, that can't be
    /// copied to a local variable.
    pub(super) fn is_uncopied_constant(
        &self,
        module: &Module,
        expr: Handle<Expression>,
        func_ctx: &back::FunctionCtx<'_>,
    ) -> bool {
        self.uses_view_index
            && is_composite(func_ctx.resolve_type(expr, &module.types))
            && self.constant_expressions.contains(expr)
    }

    /// Write the constants and functions that the function of `func_ctx` needs
    /// for indexing.
    pub(super) fn write_view_index_helpers(
        &mut self,
        module: &Module,
        func_ctx: &back::FunctionCtx<'_>,
    ) -> BackendResult {
        if !self.uses_view_index {
            return Ok(());
        }
        self.constant_expressions = find_constants(func_ctx.expressions);
        for (_, expression) in func_ctx.expressions.iter() {
            let Expression::Access { base, .. } = *expression else {
                continue;
            };
            if let Some(selected) = self.selected_type(module, base, func_ctx) {
                self.write_selection_function(module, &selected)?;
            }
            if self.constant_expressions.contains(base) {
                self.write_function_constant(module, base, func_ctx)?;
            }
        }
        Ok(())
    }

    /// Write a variable for the constant that `expr` is a part of, if it has none.
    fn write_function_constant(
        &mut self,
        module: &Module,
        mut expr: Handle<Expression>,
        func_ctx: &back::FunctionCtx<'_>,
    ) -> BackendResult {
        while let Expression::Access { base, .. } | Expression::AccessIndex { base, .. } =
            func_ctx.expressions[expr]
        {
            expr = base;
        }
        let has_variable = match func_ctx.expressions[expr] {
            Expression::Constant(handle) => module.constants[handle].name.is_some(),
            _ => self.named_expressions.contains_key(&expr),
        };
        if has_variable || !is_composite(func_ctx.resolve_type(expr, &module.types)) {
            return Ok(());
        }
        let ty = match func_ctx.expressions[expr] {
            Expression::Constant(handle) => module.constants[handle].ty,
            Expression::Compose { ty, .. } | Expression::ZeroValue(ty) => ty,
            _ => unreachable!("composite constants have a type"),
        };
        let name = self.namer.call("constant");
        self.write_static_constant(module, &name, ty, expr, func_ctx.expressions)?;
        self.named_expressions.insert(expr, name);
        Ok(())
    }

    /// Write a `static const` variable that DXC keeps constant.
    pub(super) fn write_static_constant(
        &mut self,
        module: &Module,
        name: &str,
        ty: Handle<Type>,
        value: Handle<Expression>,
        expressions: &Arena<Expression>,
    ) -> BackendResult {
        write!(self.out, "static const ")?;
        self.write_type(module, ty)?;
        write!(self.out, " {name}")?;
        if let TypeInner::Array { base, size, .. } = module.types[ty].inner {
            self.write_array_size(module, base, size)?;
        }
        write!(self.out, " = ")?;
        self.write_static_initializer(module, ty, Some((value, expressions)))?;
        writeln!(self.out, ";")?;
        Ok(())
    }

    /// Write the initializer for a `value` of type `ty`, or for zero.
    fn write_static_initializer<'m>(
        &mut self,
        module: &'m Module,
        ty: Handle<Type>,
        mut value: Option<(Handle<Expression>, &'m Arena<Expression>)>,
    ) -> BackendResult {
        while let Some((expr, expressions)) = value {
            value = match expressions[expr] {
                Expression::Constant(handle) => {
                    Some((module.constants[handle].init, &module.global_expressions))
                }
                Expression::ZeroValue(_) => None,
                _ => break,
            };
        }
        let component = |index: usize| match value {
            Some((expr, expressions)) => match expressions[expr] {
                Expression::Compose { ref components, .. } => {
                    Ok(Some((components[index], expressions)))
                }
                _ => Err(Error::Override),
            },
            None => Ok(None),
        };

        match module.types[ty].inner {
            TypeInner::Array { base, size, .. } => {
                let crate::proc::IndexableLength::Known(count) = size.resolve(module.to_ctx())?
                else {
                    unreachable!("constants have a fixed size");
                };
                write!(self.out, "{{ ")?;
                for index in 0..count as usize {
                    if index != 0 {
                        write!(self.out, ", ")?;
                    }
                    self.write_static_initializer(module, base, component(index)?)?;
                }
                write!(self.out, " }}")?;
            }
            TypeInner::Struct { ref members, span } => {
                write!(self.out, "{{ ")?;
                // The padding is the same as in `write_struct`.
                let mut last_offset = 0;
                for (index, member) in members.iter().enumerate() {
                    if index != 0 {
                        write!(self.out, ", ")?;
                    }
                    if member.binding.is_none() {
                        for _ in 0..member.offset.saturating_sub(last_offset) / 4 {
                            write!(self.out, "0, ")?;
                        }
                    }
                    let inner = &module.types[member.ty].inner;
                    last_offset = member.offset + inner.size_hlsl(module.to_ctx())?;
                    let value = component(index)?;
                    match *inner {
                        // The columns are members of their own.
                        TypeInner::Matrix {
                            rows: VectorSize::Bi,
                            ..
                        } if member.binding.is_none() => {
                            self.write_scalars(module, member.ty, value)?;
                        }
                        _ => self.write_static_initializer(module, member.ty, value)?,
                    }
                }
                if members.last().unwrap().binding.is_none() {
                    for _ in 0..span.saturating_sub(last_offset) / 4 {
                        write!(self.out, ", 0")?;
                    }
                }
                write!(self.out, " }}")?;
            }
            // DXC makes a variable of an array of matrices with constructors.
            TypeInner::Matrix { .. } => {
                write!(self.out, "{{ ")?;
                self.write_scalars(module, ty, value)?;
                write!(self.out, " }}")?;
            }
            TypeInner::Vector { .. } => {
                self.write_type(module, ty)?;
                write!(self.out, "(")?;
                self.write_scalars(module, ty, value)?;
                write!(self.out, ")")?;
            }
            _ => self.write_scalars(module, ty, value)?,
        }
        Ok(())
    }

    /// Write the scalars in a constant scalar, vector or matrix of type `ty`.
    fn write_scalars(
        &mut self,
        module: &Module,
        ty: Handle<Type>,
        value: Option<(Handle<Expression>, &Arena<Expression>)>,
    ) -> BackendResult {
        let (count, scalar) = match module.types[ty].inner {
            TypeInner::Scalar(scalar) => (1, scalar),
            TypeInner::Vector { size, scalar } => (size as usize, scalar),
            TypeInner::Matrix {
                columns,
                rows,
                scalar,
            } => (columns as usize * rows as usize, scalar),
            _ => return Err(Error::Override),
        };
        let mut literals = Vec::with_capacity(count);
        if let Some((expr, expressions)) = value {
            collect_literals(module, expr, expressions, scalar, &mut literals)?;
        } else {
            let zero = Literal::zero(scalar).ok_or(Error::UnsupportedScalar(scalar))?;
            literals.resize(count, zero);
        }
        debug_assert_eq!(literals.len(), count);
        for (index, literal) in literals.into_iter().enumerate() {
            if index != 0 {
                write!(self.out, ", ")?;
            }
            self.write_literal(literal)?;
        }
        Ok(())
    }

    fn selection_function_name(&self, inner: &TypeInner) -> Result<String, Error> {
        let mut name = String::from("naga_select_");
        match *inner {
            TypeInner::Vector { size, scalar } => {
                write!(name, "{}{}", scalar.to_hlsl_str()?, size as u8)?;
            }
            TypeInner::Matrix {
                columns,
                rows,
                scalar,
            } => {
                let scalar = scalar.to_hlsl_str()?;
                write!(name, "{scalar}{}x{}", columns as u8, rows as u8)?;
            }
            _ => unreachable!(),
        }
        Ok(name)
    }

    /// Write the function that selects a component of a vector or a column of
    /// a matrix, if it isn't written yet.
    fn write_selection_function(&mut self, module: &Module, inner: &TypeInner) -> BackendResult {
        let name = self.selection_function_name(inner)?;
        if self.selection_functions.contains(&name) {
            return Ok(());
        }
        let (count, result) = match *inner {
            TypeInner::Vector { size, scalar } => (size, TypeInner::Scalar(scalar)),
            TypeInner::Matrix {
                columns,
                rows,
                scalar,
            } => (columns, TypeInner::Vector { size: rows, scalar }),
            _ => unreachable!(),
        };
        self.write_value_type(module, &result)?;
        write!(self.out, " {name}(")?;
        self.write_value_type(module, inner)?;
        write!(self.out, " v, uint i) {{ return ")?;
        let last = count as usize - 1;
        for index in 0..=last {
            if index != last {
                write!(self.out, "i == {index}u ? ")?;
            }
            match *inner {
                TypeInner::Vector { .. } => write!(self.out, "v.{}", back::COMPONENTS[index])?,
                _ => write!(self.out, "v[{index}]")?,
            }
            if index != last {
                write!(self.out, " : ")?;
            }
        }
        writeln!(self.out, "; }}")?;
        self.selection_functions.insert(name);
        Ok(())
    }

    /// Write the `matCx2` that is member `index` of `base`, a structure of type `ty`.
    ///
    /// Unlike the usual function for it, this doesn't copy the structure, which
    /// can contain arrays.
    pub(super) fn write_struct_matrix(
        &mut self,
        module: &Module,
        base: Handle<Expression>,
        ty: Handle<Type>,
        index: u32,
        func_ctx: &back::FunctionCtx<'_>,
    ) -> BackendResult {
        let TypeInner::Struct { ref members, .. } = module.types[ty].inner else {
            unreachable!()
        };
        let member = &module.types[members[index as usize].ty].inner;
        let TypeInner::Matrix { columns, .. } = *member else {
            unreachable!()
        };
        self.write_value_type(module, member)?;
        write!(self.out, "(")?;
        for column in 0..columns as u8 {
            if column != 0 {
                write!(self.out, ", ")?;
            }
            self.write_expr(module, base, func_ctx)?;
            let name = &self.names[&NameKey::StructMember(ty, index)];
            write!(self.out, ".{name}_{column}")?;
        }
        write!(self.out, ")")?;
        Ok(())
    }

    /// Write `base[index]` if it must be a selection, and return whether it did.
    pub(super) fn try_write_selection(
        &mut self,
        module: &Module,
        base: Handle<Expression>,
        index: Handle<Expression>,
        func_ctx: &back::FunctionCtx<'_>,
    ) -> Result<bool, Error> {
        if !self.uses_view_index {
            return Ok(false);
        }
        let Some(selected) = self.selected_type(module, base, func_ctx) else {
            return Ok(false);
        };
        let name = self.selection_function_name(&selected)?;
        write!(self.out, "{name}(")?;
        self.write_expr(module, base, func_ctx)?;
        write!(self.out, ", uint(")?;
        self.write_expr(module, index, func_ctx)?;
        write!(self.out, "))")?;
        Ok(true)
    }
}

/// Append the scalars in a constant scalar, vector or matrix.
fn collect_literals(
    module: &Module,
    expr: Handle<Expression>,
    expressions: &Arena<Expression>,
    scalar: crate::Scalar,
    literals: &mut Vec<Literal>,
) -> BackendResult {
    match expressions[expr] {
        Expression::Literal(literal) => literals.push(literal),
        Expression::Constant(handle) => {
            let init = module.constants[handle].init;
            collect_literals(module, init, &module.global_expressions, scalar, literals)?;
        }
        Expression::ZeroValue(ty) => {
            let zero = Literal::zero(scalar).ok_or(Error::UnsupportedScalar(scalar))?;
            let count = match module.types[ty].inner {
                TypeInner::Vector { size, .. } => size as usize,
                TypeInner::Matrix { columns, rows, .. } => columns as usize * rows as usize,
                _ => 1,
            };
            literals.resize(literals.len() + count, zero);
        }
        Expression::Compose { ty, ref components } => {
            for component in flatten_compose(ty, components, expressions, &module.types) {
                collect_literals(module, component, expressions, scalar, literals)?;
            }
        }
        Expression::Splat { size, value } => {
            for _ in 0..size as u8 {
                collect_literals(module, value, expressions, scalar, literals)?;
            }
        }
        _ => return Err(Error::Override),
    }
    Ok(())
}
