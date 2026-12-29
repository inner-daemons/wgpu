//! The rules for the statements of task and mesh shaders.

use alloc::{
    boxed::Box,
    format,
    string::{String, ToString as _},
};
use core::fmt;

use super::{
    function::{BlockContext, FunctionError},
    EntryPointError, FunctionInfo, ShaderStages,
};
use crate::{
    arena::Handle,
    common::DiagnosticDisplay,
    proc::{any_statement, find_statement, GlobalCtx, TypeResolution},
    span::{AddSpan as _, WithSpan},
    MeshOutputTopology, Statement,
};

/// What an entry point must look like to use the mesh shader outputs that a
/// function sets, directly or through the functions it calls.
///
/// A field is `None` if the function doesn't set that kind of output.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct MeshSetterUse {
    /// The [`vertex_output_type`](crate::MeshStageInfo::vertex_output_type).
    pub vertex_type: Option<Handle<crate::Type>>,
    /// The [`primitive_output_type`](crate::MeshStageInfo::primitive_output_type).
    pub primitive_type: Option<Handle<crate::Type>>,
    /// The [`topology`](crate::MeshStageInfo::topology).
    pub topology: Option<MeshOutputTopology>,
}

impl MeshSetterUse {
    /// Return `true` if the function doesn't set any mesh shader output.
    pub const fn is_empty(&self) -> bool {
        self.vertex_type.is_none() && self.primitive_type.is_none() && self.topology.is_none()
    }

    fn outputs(&self) -> impl Iterator<Item = MeshOutput> {
        [
            self.vertex_type.map(MeshOutput::Vertex),
            self.primitive_type.map(MeshOutput::Primitive),
            self.topology.map(MeshOutput::PrimitiveIndices),
        ]
        .into_iter()
        .flatten()
    }

    /// Set the field for `output`, and return its previous value.
    fn replace(&mut self, output: MeshOutput) -> Option<MeshOutput> {
        match output {
            MeshOutput::Vertex(ty) => self.vertex_type.replace(ty).map(MeshOutput::Vertex),
            MeshOutput::Primitive(ty) => self.primitive_type.replace(ty).map(MeshOutput::Primitive),
            MeshOutput::PrimitiveIndices(topology) => self
                .topology
                .replace(topology)
                .map(MeshOutput::PrimitiveIndices),
        }
    }
}

impl From<MeshOutput> for MeshSetterUse {
    fn from(output: MeshOutput) -> Self {
        let mut setters = Self::default();
        setters.replace(output);
        setters
    }
}

impl From<&crate::MeshStageInfo> for MeshSetterUse {
    fn from(info: &crate::MeshStageInfo) -> Self {
        Self {
            vertex_type: Some(info.vertex_output_type),
            primitive_type: info.primitive_output_type,
            topology: Some(info.topology),
        }
    }
}

/// A statement that sets an output of a mesh shader.
#[derive(Clone, Copy)]
enum MeshSetter {
    Vertex,
    Primitive,
    PrimitiveIndices,
}

impl MeshSetter {
    const fn name(self) -> &'static str {
        match self {
            Self::Vertex => "setVertex",
            Self::Primitive => "setPrimitive",
            Self::PrimitiveIndices => "setPrimitiveIndices",
        }
    }
}

/// An output of a mesh shader, with what an entry point needs to have it.
#[derive(Clone, Copy, PartialEq)]
enum MeshOutput {
    Vertex(Handle<crate::Type>),
    Primitive(Handle<crate::Type>),
    PrimitiveIndices(MeshOutputTopology),
}

impl MeshOutput {
    const fn setter(self) -> &'static str {
        match self {
            Self::Vertex(_) => MeshSetter::Vertex.name(),
            Self::Primitive(_) => MeshSetter::Primitive.name(),
            Self::PrimitiveIndices(_) => MeshSetter::PrimitiveIndices.name(),
        }
    }

    fn describe(self, gctx: GlobalCtx) -> String {
        match self {
            Self::Vertex(ty) => format!("a vertex of type `{}`", DiagnosticDisplay((ty, gctx))),
            Self::Primitive(ty) => {
                format!("a primitive of type `{}`", DiagnosticDisplay((ty, gctx)))
            }
            Self::PrimitiveIndices(MeshOutputTopology::Triangles) => {
                "a `vec3<u32>` with the indices of `triangles`".into()
            }
            Self::PrimitiveIndices(MeshOutputTopology::Lines) => {
                "a `vec2<u32>` with the indices of `lines`".into()
            }
            Self::PrimitiveIndices(MeshOutputTopology::Points) => {
                "a `u32` with the index of `points`".into()
            }
        }
    }
}

/// A use of one of the built-in functions for task and mesh shaders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeshCall {
    /// The name of the built-in function in WGSL.
    pub built_in: &'static str,
    /// The function whose call leads to the use, if it isn't direct.
    pub callee: Option<Box<str>>,
}

impl MeshCall {
    fn new(
        built_in: &'static str,
        callee: Option<Handle<crate::Function>>,
        functions: &crate::Arena<crate::Function>,
    ) -> Self {
        Self {
            built_in,
            callee: callee.map(|handle| match functions[handle].name {
                Some(ref name) => name.as_str().into(),
                None => format!("{handle:?}").into(),
            }),
        }
    }
}

impl fmt::Display for MeshCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}`", self.built_in)?;
        if let Some(ref callee) = self.callee {
            write!(f, ", called through `{callee}`,")?;
        }
        Ok(())
    }
}

/// An error in one of the statements for task and mesh shaders.
// This uses `Box<str>` to keep `FunctionError` small.
#[derive(Clone, Debug, thiserror::Error)]
#[cfg_attr(test, derive(PartialEq))]
pub enum MeshStatementError {
    #[error("`{0}` can only be called in the body of an entry point, not in another function")]
    NotInEntryPoint(&'static str),
    #[error("{call} needs a {required:?} shader, but this is a {stage:?} shader")]
    WrongStage {
        call: MeshCall,
        required: crate::ShaderStage,
        stage: crate::ShaderStage,
    },
    #[error("`{setter}` needs a structure, but this value has the type `{ty}`")]
    ValueNotStruct { setter: &'static str, ty: String },
    #[error("{call} sets {found}, but the entry point needs {expected}")]
    WrongOutput {
        call: MeshCall,
        found: Box<str>,
        expected: Box<str>,
    },
    #[error("{call} sets {found}, but the entry point has no primitive type")]
    NoPrimitiveType { call: MeshCall, found: Box<str> },
    #[error("{call} sets {found}, but an earlier statement in this function sets {earlier}")]
    ConflictingOutputs {
        call: MeshCall,
        found: Box<str>,
        earlier: Box<str>,
    },
}

impl From<crate::ShaderStage> for ShaderStages {
    fn from(stage: crate::ShaderStage) -> Self {
        match stage {
            crate::ShaderStage::Vertex => Self::VERTEX,
            crate::ShaderStage::Fragment => Self::FRAGMENT,
            crate::ShaderStage::Compute => Self::COMPUTE,
            crate::ShaderStage::Mesh => Self::MESH,
            crate::ShaderStage::Task => Self::TASK,
            crate::ShaderStage::RayGeneration => Self::RAY_GENERATION,
            crate::ShaderStage::AnyHit => Self::ANY_HIT,
            crate::ShaderStage::ClosestHit => Self::CLOSEST_HIT,
            crate::ShaderStage::Miss => Self::MISS,
        }
    }
}

impl super::Validator {
    /// Validate one of the statements for task and mesh shaders, and return the
    /// stages that can use it.
    pub(super) fn validate_mesh_statement(
        &mut self,
        statement: &Statement,
        span: crate::Span,
        context: &BlockContext,
    ) -> Result<ShaderStages, WithSpan<FunctionError>> {
        let (setter, index, value) = match *statement {
            Statement::EmitMeshTasks { group_count } => {
                let stage = crate::ShaderStage::Task;
                self.validate_mesh_entry_point_statement("emitMeshTasks", stage, span, context)?;
                for count in group_count {
                    self.validate_mesh_count_or_index(count, context)?;
                }
                return Ok(ShaderStages::TASK);
            }
            Statement::SetMeshOutputs {
                vertex_count,
                primitive_count,
            } => {
                let stage = crate::ShaderStage::Mesh;
                self.validate_mesh_entry_point_statement("setMeshOutputs", stage, span, context)?;
                self.validate_mesh_count_or_index(vertex_count, context)?;
                self.validate_mesh_count_or_index(primitive_count, context)?;
                return Ok(ShaderStages::MESH);
            }
            Statement::SetMeshVertex { index, value } => (MeshSetter::Vertex, index, value),
            Statement::SetMeshPrimitive { index, value } => (MeshSetter::Primitive, index, value),
            Statement::SetMeshPrimitiveIndices { index, value } => {
                (MeshSetter::PrimitiveIndices, index, value)
            }
            _ => unreachable!(),
        };
        self.validate_mesh_setter(setter, index, value, span, context)?;
        Ok(ShaderStages::MESH)
    }

    /// Check the requirements that `EmitMeshTasks` and `SetMeshOutputs` share.
    fn validate_mesh_entry_point_statement(
        &self,
        built_in: &'static str,
        required: crate::ShaderStage,
        span: crate::Span,
        context: &BlockContext,
    ) -> Result<(), WithSpan<FunctionError>> {
        self.validate_mesh_capability(span)?;
        let error = match context.entry_point {
            None => MeshStatementError::NotInEntryPoint(built_in),
            Some(ep) if ep.stage != required => MeshStatementError::WrongStage {
                call: MeshCall::new(built_in, None, context.functions),
                required,
                stage: ep.stage,
            },
            Some(_) => return Ok(()),
        };
        Err(FunctionError::MeshStatement(error).with_span_static(span, "not allowed here"))
    }

    fn validate_mesh_capability(&self, span: crate::Span) -> Result<(), WithSpan<FunctionError>> {
        let required = super::Capabilities::MESH_SHADER;
        if self.capabilities.contains(required) {
            Ok(())
        } else {
            Err(FunctionError::MissingCapability(required)
                .with_span_static(span, "missing capability for this operation"))
        }
    }

    fn validate_mesh_count_or_index(
        &self,
        expr: Handle<crate::Expression>,
        context: &BlockContext,
    ) -> Result<(), WithSpan<FunctionError>> {
        match *context.resolve_type_inner(expr, &self.valid_expression_set)? {
            crate::TypeInner::Scalar(crate::Scalar::U32) => Ok(()),
            _ => Err(FunctionError::InvalidMeshCountOrIndex(expr)
                .with_span_handle(expr, context.expressions)),
        }
    }

    /// Validate a statement that sets an output, and record it.
    fn validate_mesh_setter(
        &mut self,
        setter: MeshSetter,
        index: Handle<crate::Expression>,
        value: Handle<crate::Expression>,
        span: crate::Span,
        context: &BlockContext,
    ) -> Result<(), WithSpan<FunctionError>> {
        use crate::{Scalar, TypeInner as Ti, VectorSize};

        self.validate_mesh_capability(span)?;
        self.validate_mesh_count_or_index(index, context)?;

        let resolution = context.resolve_type(value, &self.valid_expression_set)?;
        let inner = resolution.inner_with(context.types);
        let output = match (setter, resolution, inner) {
            (MeshSetter::Vertex, &TypeResolution::Handle(ty), &Ti::Struct { .. }) => {
                MeshOutput::Vertex(ty)
            }
            (MeshSetter::Primitive, &TypeResolution::Handle(ty), &Ti::Struct { .. }) => {
                MeshOutput::Primitive(ty)
            }
            (MeshSetter::Vertex | MeshSetter::Primitive, _, _) => {
                return Err(
                    FunctionError::MeshStatement(MeshStatementError::ValueNotStruct {
                        setter: setter.name(),
                        ty: DiagnosticDisplay((resolution, context.gctx)).to_string(),
                    })
                    .with_span_static(context.expressions.get_span(value), "not a structure"),
                );
            }
            (MeshSetter::PrimitiveIndices, _, &Ti::Scalar(Scalar::U32)) => {
                MeshOutput::PrimitiveIndices(MeshOutputTopology::Points)
            }
            (
                MeshSetter::PrimitiveIndices,
                _,
                &Ti::Vector {
                    size: VectorSize::Bi,
                    scalar: Scalar::U32,
                },
            ) => MeshOutput::PrimitiveIndices(MeshOutputTopology::Lines),
            (
                MeshSetter::PrimitiveIndices,
                _,
                &Ti::Vector {
                    size: VectorSize::Tri,
                    scalar: Scalar::U32,
                },
            ) => MeshOutput::PrimitiveIndices(MeshOutputTopology::Triangles),
            (MeshSetter::PrimitiveIndices, _, _) => {
                return Err(FunctionError::InvalidMeshPrimitiveIndices(value)
                    .with_span_handle(value, context.expressions));
            }
        };
        self.add_mesh_setters(output.into(), None, span, context)
    }

    /// Add the outputs that a statement sets to those of the current function.
    ///
    /// `callee` is the function that sets them, if the statement is a call.
    pub(super) fn add_mesh_setters(
        &mut self,
        setters: MeshSetterUse,
        callee: Option<Handle<crate::Function>>,
        span: crate::Span,
        context: &BlockContext,
    ) -> Result<(), WithSpan<FunctionError>> {
        for output in setters.outputs() {
            let call = || MeshCall::new(output.setter(), callee, context.functions);
            let describe = |output: MeshOutput| output.describe(context.gctx).into_boxed_str();
            let error = |error| {
                Err(FunctionError::MeshStatement(error).with_span_static(span, "not allowed here"))
            };

            if let Some(ep) = context.entry_point {
                let Some(ref mesh_info) = ep.mesh_info else {
                    return error(MeshStatementError::WrongStage {
                        call: call(),
                        required: crate::ShaderStage::Mesh,
                        stage: ep.stage,
                    });
                };
                match MeshSetterUse::from(mesh_info).replace(output) {
                    Some(expected) if expected == output => {}
                    Some(expected) => {
                        return error(MeshStatementError::WrongOutput {
                            call: call(),
                            found: describe(output),
                            expected: describe(expected),
                        });
                    }
                    None => {
                        return error(MeshStatementError::NoPrimitiveType {
                            call: call(),
                            found: describe(output),
                        });
                    }
                }
            }

            match self.mesh_setters.replace(output) {
                Some(earlier) if earlier != output => {
                    return error(MeshStatementError::ConflictingOutputs {
                        call: call(),
                        found: describe(output),
                        earlier: describe(earlier),
                    });
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// The label for an entry point that lacks the statement it needs.
fn end_of_body(body: &crate::Block) -> crate::Span {
    body.span_iter()
        .map(|(_, &span)| span)
        .filter(crate::Span::is_defined)
        .last()
        .unwrap_or_default()
}

/// Check where the body of a task shader calls `emitMeshTasks`.
///
/// Every invocation must reach the call, in uniform control flow.
pub(super) fn validate_task_body(body: &crate::Block) -> Result<(), WithSpan<EntryPointError>> {
    let mut is_emit = |statement: &Statement| matches!(*statement, Statement::EmitMeshTasks { .. });
    let mut is_return = |statement: &Statement| matches!(*statement, Statement::Return { .. });

    if !any_statement(body, &mut is_emit) {
        return Err(EntryPointError::MissingEmitMeshTasks.with_span_static(
            end_of_body(body),
            "nothing calls `emitMeshTasks` before the end",
        ));
    }

    for (index, (statement, &span)) in body.span_iter().enumerate() {
        if is_emit(statement) && index + 1 == body.len() {
            break;
        }
        if let Some((_, span)) = find_statement(statement, span, &mut is_emit) {
            return Err(EntryPointError::EmitMeshTasksNotLast
                .with_span_static(span, "not the last statement of the body"));
        }
        if let Some((_, span)) = find_statement(statement, span, &mut is_return) {
            return Err(EntryPointError::ReturnInTaskEntryPoint
                .with_span_static(span, "this skips `emitMeshTasks`"));
        }
    }
    Ok(())
}

/// Check where the body of a mesh shader calls `setMeshOutputs`.
///
/// Every invocation must reach the call, in uniform control flow, and before
/// it sets an output.
pub(super) fn validate_mesh_body(
    body: &crate::Block,
    functions: &crate::Arena<crate::Function>,
    infos: &[FunctionInfo],
) -> Result<(), WithSpan<EntryPointError>> {
    let mut is_set = |statement: &Statement| matches!(*statement, Statement::SetMeshOutputs { .. });
    let mut is_return = |statement: &Statement| matches!(*statement, Statement::Return { .. });
    let setter_call = |statement: &Statement| {
        let (built_in, callee) = match *statement {
            Statement::SetMeshVertex { .. } => (MeshSetter::Vertex.name(), None),
            Statement::SetMeshPrimitive { .. } => (MeshSetter::Primitive.name(), None),
            Statement::SetMeshPrimitiveIndices { .. } => {
                (MeshSetter::PrimitiveIndices.name(), None)
            }
            Statement::Call { function, .. } => {
                let output = infos[function.index()].mesh_setters.outputs().next()?;
                (output.setter(), Some(function))
            }
            _ => return None,
        };
        Some(MeshCall::new(built_in, callee, functions))
    };

    if !any_statement(body, &mut is_set) {
        return Err(EntryPointError::MissingSetMeshOutputs.with_span_static(
            end_of_body(body),
            "nothing calls `setMeshOutputs` before the end",
        ));
    }

    let mut is_after_set = false;
    for (statement, &span) in body.span_iter() {
        if is_set(statement) {
            if is_after_set {
                return Err(EntryPointError::DuplicateSetMeshOutputs
                    .with_span_static(span, "this is the second call"));
            }
            is_after_set = true;
            continue;
        }
        if let Some((_, span)) = find_statement(statement, span, &mut is_set) {
            return Err(EntryPointError::SetMeshOutputsNotTopLevel
                .with_span_static(span, "inside a nested block"));
        }
        if is_after_set {
            continue;
        }
        if let Some((_, span)) = find_statement(statement, span, &mut is_return) {
            return Err(EntryPointError::ReturnBeforeSetMeshOutputs
                .with_span_static(span, "this skips `setMeshOutputs`"));
        }
        if let Some((setter, span)) = find_statement(statement, span, &mut |statement| {
            setter_call(statement).is_some()
        }) {
            let call = setter_call(setter).unwrap();
            return Err(EntryPointError::SetterBeforeSetMeshOutputs(call)
                .with_span_static(span, "this comes before `setMeshOutputs`"));
        }
    }
    Ok(())
}
