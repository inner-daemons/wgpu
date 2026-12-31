//! Checks and zero-initialization for the outputs of mesh shaders.
//!
//! The target APIs leave it undefined what happens if a mesh shader has too
//! many outputs, writes one that is out of range, or leaves one unwritten.

use alloc::{borrow::Cow, string::String, vec, vec::Vec};
use core::mem;

use super::emit::Emitting;
use crate::{
    arena::Arena,
    valid::{validate_mesh_body, ModuleInfo},
    Barrier, BinaryOperator, Binding, Block, BuiltIn, EntryPoint, Expression, FunctionArgument,
    Handle, Literal, LocalVariable, MathFunction, MeshOutputTopology, MeshStageInfo, Module,
    Scalar, Span, Statement, Type, TypeInner, UniqueArena, VectorSize,
};

/// Options for how a backend prepares the outputs of mesh shaders.
///
/// With both off, the shader must keep to the rules of the target API itself.
/// Breaking them is undefined behavior.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
#[cfg_attr(feature = "deserialize", serde(default))]
pub struct MeshOutputOptions {
    /// Clamp the vertex and primitive counts and the vertex indices of
    /// primitives, and drop writes to outputs that are out of range.
    pub checks: bool,
    /// Zero all vertices, primitives and vertex indices before the shader
    /// writes them.
    pub zero_init: bool,
}

impl Default for MeshOutputOptions {
    fn default() -> Self {
        Self {
            checks: true,
            zero_init: true,
        }
    }
}

/// An error from preparing the outputs of the named mesh shader.
#[derive(Clone, Debug, thiserror::Error)]
#[cfg_attr(test, derive(PartialEq))]
pub enum MeshOutputError {
    #[error("a maximum count of mesh shader `{0}` comes from an override without a value")]
    UnresolvedMaximum(String),
    #[error("the workgroup size of mesh shader `{0}` comes from an override without a value")]
    UnresolvedWorkgroupSize(String),
    #[error(
        "a maximum count and the workgroup size of mesh shader `{0}` don't fit in a `u32` together"
    )]
    TooLarge(String),
    #[error("mesh shader `{0}` must call `setMeshOutputs` once in its body, before it returns or sets an output")]
    MissingSetMeshOutputs(String),
}

/// Prepare the outputs of every mesh shader in `module`, and return whether
/// this changed `module`.
///
/// Every setter must already be in the body of an entry point.
pub(super) fn run(
    module: &mut Cow<'_, Module>,
    info: &ModuleInfo,
    options: MeshOutputOptions,
    workaround_unwritten_outputs: bool,
) -> Result<bool, MeshOutputError> {
    let mut changed = false;
    for index in 0..module.entry_points.len() {
        let ep = &module.entry_points[index];
        let Some(ref mesh_info) = ep.mesh_info else {
            continue;
        };
        if mesh_info.max_vertices_override.is_some() || mesh_info.max_primitives_override.is_some()
        {
            return Err(MeshOutputError::UnresolvedMaximum(ep.name.clone()));
        }
        if validate_mesh_body(&ep.function.body, &module.functions, &info.functions).is_err() {
            return Err(MeshOutputError::MissingSetMeshOutputs(ep.name.clone()));
        }
        if options.checks || options.zero_init || workaround_unwritten_outputs {
            let module = module.to_mut();
            prepare(
                &mut module.entry_points[index],
                &mut module.types,
                options,
                workaround_unwritten_outputs,
            )?;
            changed = true;
        }
    }
    Ok(changed)
}

/// The number of vertices and primitives of a workgroup.
#[derive(Clone, Copy)]
struct Counts {
    vertices: Handle<Expression>,
    primitives: Handle<Expression>,
}

fn prepare(
    ep: &mut EntryPoint,
    types: &mut UniqueArena<Type>,
    options: MeshOutputOptions,
    workaround_unwritten_outputs: bool,
) -> Result<(), MeshOutputError> {
    let MeshOutputOptions { checks, zero_init } = options;
    let info = ep.mesh_info.clone().unwrap();
    let workgroup_size = if zero_init { zeroing_stride(ep)? } else { 0 };

    let function = &mut ep.function;
    let mut statements = mem::take(&mut function.body).span_into_iter();
    let mut body = Block::new();
    let (counts, span) = loop {
        match statements.next() {
            Some((
                Statement::SetMeshOutputs {
                    vertex_count,
                    primitive_count,
                },
                span,
            )) => {
                let counts = Counts {
                    vertices: vertex_count,
                    primitives: primitive_count,
                };
                break (counts, span);
            }
            Some((statement, span)) => body.push(statement, span),
            None => unreachable!("`run` checks this"),
        }
    };
    let mut after = Block::new();
    for (statement, span) in statements {
        after.push(statement, span);
    }

    let mut out = Emitting::new(&mut function.expressions, &mut body, span);
    // Zeroing stays below the maximums even if `checks` is off.
    let clamped = clamp_counts(&mut out, counts, info.max_vertices, info.max_primitives);
    let counts = if checks {
        drop_partly_empty(&mut out, clamped)
    } else {
        counts
    };
    out.push(Statement::SetMeshOutputs {
        vertex_count: counts.vertices,
        primitive_count: counts.primitives,
    });

    let index_scalar = TypeInner::Scalar(Scalar::U32);
    let index_vector = |size| TypeInner::Vector {
        size,
        scalar: Scalar::U32,
    };
    let (indices_size, indices_type) = match info.topology {
        MeshOutputTopology::Points => (None, index_scalar),
        MeshOutputTopology::Lines => (Some(VectorSize::Bi), index_vector(VectorSize::Bi)),
        MeshOutputTopology::Triangles => (Some(VectorSize::Tri), index_vector(VectorSize::Tri)),
    };

    if workaround_unwritten_outputs {
        let indices_type = unnamed_type(types, indices_type.clone());
        // This is never true, but drivers can't tell.
        let [left, right] = [BuiltIn::WorkGroupId, BuiltIn::NumWorkGroups].map(|built_in| {
            let base = built_in_argument(&mut out, &mut function.arguments, types, built_in);
            out.expr(Expression::AccessIndex { base, index: 0 })
        });
        let condition = out.expr(Expression::Binary {
            op: BinaryOperator::GreaterEqual,
            left,
            right,
        });
        let index = out.pre_emit(Expression::Literal(Literal::U32(0)));
        let accept = out.nested(|out| {
            zero_vertex(out, &info, index);
            zero_primitive(out, &info, indices_type, index);
        });
        out.push(Statement::If {
            condition,
            accept,
            reject: Block::new(),
        });
    }

    if zero_init {
        let indices_type = unnamed_type(types, indices_type);
        let mut zeroing = Zeroing {
            invocation: built_in_argument(
                &mut out,
                &mut function.arguments,
                types,
                BuiltIn::LocalInvocationIndex,
            ),
            workgroup_size,
            counter: function.local_variables.append(
                LocalVariable {
                    name: Some("zero_init_index".into()),
                    ty: unnamed_type(types, TypeInner::Scalar(Scalar::U32)),
                    init: None,
                },
                span,
            ),
            out,
        };
        let Counts {
            vertices,
            primitives,
        } = if checks { counts } else { clamped };
        zeroing.distribute(vertices, info.max_vertices, |out, index| {
            zero_vertex(out, &info, index);
        });
        zeroing.distribute(primitives, info.max_primitives, |out, index| {
            zero_primitive(out, &info, indices_type, index);
        });
        out = zeroing.out;
        out.push(Statement::ControlBarrier(Barrier::WORK_GROUP));
    }

    if checks {
        // This wraps if there are no vertices, but then there are no primitives.
        let one = out.pre_emit(Expression::Literal(Literal::U32(1)));
        let mut max_indices = out.expr(Expression::Binary {
            op: BinaryOperator::Subtract,
            left: counts.vertices,
            right: one,
        });
        if let Some(size) = indices_size {
            max_indices = out.expr(Expression::Splat {
                size,
                value: max_indices,
            });
        }
        out.flush();
        let checks = Checks {
            counts,
            max_indices,
        };
        checks.guard_setters(&mut function.expressions, &mut after);
    }
    body.append(&mut after);
    function.body = body;
    Ok(())
}

/// Return the number of invocations in a workgroup of `ep`, if it can be added
/// to an index of an output without wrapping.
fn zeroing_stride(ep: &EntryPoint) -> Result<u32, MeshOutputError> {
    let info = ep.mesh_info.as_ref().unwrap();
    if ep.workgroup_size_overrides.is_some() {
        return Err(MeshOutputError::UnresolvedWorkgroupSize(ep.name.clone()));
    }
    let max = info.max_vertices.max(info.max_primitives);
    ep.workgroup_size
        .iter()
        .try_fold(1u32, |size, &dimension| size.checked_mul(dimension))
        .filter(|size| size.checked_add(max).is_some())
        .ok_or_else(|| MeshOutputError::TooLarge(ep.name.clone()))
}

fn unnamed_type(types: &mut UniqueArena<Type>, inner: TypeInner) -> Handle<Type> {
    types.insert(Type { name: None, inner }, Span::UNDEFINED)
}

fn clamp_counts(
    out: &mut Emitting,
    counts: Counts,
    max_vertices: u32,
    max_primitives: u32,
) -> Counts {
    let max_vertices = out.pre_emit(Expression::Literal(Literal::U32(max_vertices)));
    let max_primitives = out.pre_emit(Expression::Literal(Literal::U32(max_primitives)));
    Counts {
        vertices: min(out, counts.vertices, max_vertices),
        primitives: min(out, counts.primitives, max_primitives),
    }
}

fn min(
    out: &mut Emitting,
    value: Handle<Expression>,
    max: Handle<Expression>,
) -> Handle<Expression> {
    out.expr(Expression::Math {
        fun: MathFunction::Min,
        arg: value,
        arg1: Some(max),
        arg2: None,
        arg3: None,
    })
}

fn is_below(
    out: &mut Emitting,
    index: Handle<Expression>,
    count: Handle<Expression>,
) -> Handle<Expression> {
    out.expr(Expression::Binary {
        op: BinaryOperator::Less,
        left: index,
        right: count,
    })
}

/// Set both counts to 0 if one of them is.
fn drop_partly_empty(out: &mut Emitting, counts: Counts) -> Counts {
    let zero = out.pre_emit(Expression::Literal(Literal::U32(0)));
    let [no_vertices, no_primitives] = [counts.vertices, counts.primitives].map(|count| {
        out.expr(Expression::Binary {
            op: BinaryOperator::Equal,
            left: count,
            right: zero,
        })
    });
    let is_empty = out.expr(Expression::Binary {
        op: BinaryOperator::LogicalOr,
        left: no_vertices,
        right: no_primitives,
    });
    let mut select = |count| {
        out.expr(Expression::Select {
            condition: is_empty,
            accept: zero,
            reject: count,
        })
    };
    Counts {
        vertices: select(counts.vertices),
        primitives: select(counts.primitives),
    }
}

fn zero_vertex(out: &mut Emitting, info: &MeshStageInfo, index: Handle<Expression>) {
    let value = out.pre_emit(Expression::ZeroValue(info.vertex_output_type));
    out.push(Statement::SetMeshVertex { index, value });
}

fn zero_primitive(
    out: &mut Emitting,
    info: &MeshStageInfo,
    indices_type: Handle<Type>,
    index: Handle<Expression>,
) {
    let value = out.pre_emit(Expression::ZeroValue(indices_type));
    out.push(Statement::SetMeshPrimitiveIndices { index, value });
    if let Some(ty) = info.primitive_output_type {
        let value = out.pre_emit(Expression::ZeroValue(ty));
        out.push(Statement::SetMeshPrimitive { index, value });
    }
}

/// Return the entry point's input `built_in`, a `u32` or `vec3<u32>`. Add an
/// argument for it if there is none, because two with the same built-in are
/// invalid.
// Based on the pass for workgroup memory in #11046, which should share this.
fn built_in_argument(
    out: &mut Emitting,
    arguments: &mut Vec<FunctionArgument>,
    types: &mut UniqueArena<Type>,
    built_in: BuiltIn,
) -> Handle<Expression> {
    let vec3 = TypeInner::Vector {
        size: VectorSize::Tri,
        scalar: Scalar::U32,
    };
    let (name, inner) = match built_in {
        BuiltIn::LocalInvocationIndex => ("local_invocation_index", TypeInner::Scalar(Scalar::U32)),
        BuiltIn::WorkGroupId => ("workgroup_id", vec3),
        BuiltIn::NumWorkGroups => ("num_workgroups", vec3),
        _ => unreachable!(),
    };
    let binding = Some(Binding::BuiltIn(built_in));
    let found = arguments.iter().enumerate().find_map(|(index, argument)| {
        if argument.binding == binding {
            return Some((index, None));
        }
        let TypeInner::Struct { ref members, .. } = types[argument.ty].inner else {
            return None;
        };
        let member = members.iter().position(|m| m.binding == binding)?;
        Some((index, Some(member)))
    });
    let (argument, member) = found.unwrap_or_else(|| {
        arguments.push(FunctionArgument {
            name: Some(name.into()),
            ty: unnamed_type(types, inner),
            binding,
        });
        (arguments.len() - 1, None)
    });
    let index = out.pre_emit(Expression::FunctionArgument(argument as u32));
    match member {
        Some(member) => out.expr(Expression::AccessIndex {
            base: index,
            index: member as u32,
        }),
        None => index,
    }
}

/// Writes the code that zeroes the outputs, spread over the workgroup.
struct Zeroing<'a> {
    out: Emitting<'a>,
    /// The local invocation index.
    invocation: Handle<Expression>,
    workgroup_size: u32,
    counter: Handle<LocalVariable>,
}

impl Zeroing<'_> {
    /// Call `write` for the code that zeroes the output with a given index, so
    /// that one invocation runs it for each index below `count`.
    ///
    /// `count` must be at most `max`.
    fn distribute(
        &mut self,
        count: Handle<Expression>,
        max: u32,
        write: impl FnOnce(&mut Emitting, Handle<Expression>),
    ) {
        if max <= self.workgroup_size {
            let accept = self.out.nested(|out| write(out, self.invocation));
            let condition = is_below(&mut self.out, self.invocation, count);
            self.out.push(Statement::If {
                condition,
                accept,
                reject: Block::new(),
            });
            return;
        }

        let pointer = self.out.pre_emit(Expression::LocalVariable(self.counter));
        let stride = self
            .out
            .pre_emit(Expression::Literal(Literal::U32(self.workgroup_size)));
        self.out.push(Statement::Store {
            pointer,
            value: self.invocation,
        });

        let body = self.out.nested(|out| {
            let index = out.expr(Expression::Load { pointer });
            let condition = is_below(out, index, count);
            out.push(Statement::If {
                condition,
                accept: Block::new(),
                reject: Block::from_vec(vec![Statement::Break]),
            });
            write(out, index);
        });
        let continuing = self.out.nested(|out| {
            let index = out.expr(Expression::Load { pointer });
            let next = out.expr(Expression::Binary {
                op: BinaryOperator::Add,
                left: index,
                right: stride,
            });
            out.push(Statement::Store {
                pointer,
                value: next,
            });
        });
        self.out.push(Statement::Loop {
            body,
            continuing,
            break_if: None,
        });
    }
}

/// What the setters of an entry point are checked with.
struct Checks {
    counts: Counts,
    /// The highest vertex index, as a vector if there is more than one for each
    /// primitive.
    max_indices: Handle<Expression>,
}

impl Checks {
    /// Make every setter in `block` and its nested blocks skip outputs that are
    /// out of range, and clamp vertex indices.
    fn guard_setters(&self, expressions: &mut Arena<Expression>, block: &mut Block) {
        for (mut statement, span) in mem::take(block).span_into_iter() {
            let guard = match statement {
                Statement::SetMeshVertex { index, .. } => Some((index, self.counts.vertices)),
                Statement::SetMeshPrimitive { index, .. }
                | Statement::SetMeshPrimitiveIndices { index, .. } => {
                    Some((index, self.counts.primitives))
                }
                Statement::Block(ref mut inner) => {
                    self.guard_setters(expressions, inner);
                    None
                }
                Statement::If {
                    ref mut accept,
                    ref mut reject,
                    ..
                } => {
                    self.guard_setters(expressions, accept);
                    self.guard_setters(expressions, reject);
                    None
                }
                Statement::Switch { ref mut cases, .. } => {
                    for case in cases {
                        self.guard_setters(expressions, &mut case.body);
                    }
                    None
                }
                Statement::Loop {
                    ref mut body,
                    ref mut continuing,
                    ..
                } => {
                    self.guard_setters(expressions, body);
                    self.guard_setters(expressions, continuing);
                    None
                }
                _ => None,
            };
            let Some((index, count)) = guard else {
                block.push(statement, span);
                continue;
            };

            let mut out = Emitting::new(expressions, block, span);
            let condition = is_below(&mut out, index, count);
            let accept = out.nested(|out| {
                if let Statement::SetMeshPrimitiveIndices { ref mut value, .. } = statement {
                    *value = min(out, *value, self.max_indices);
                }
                out.push(statement);
            });
            out.push(Statement::If {
                condition,
                accept,
                reject: Block::new(),
            });
        }
    }
}

#[cfg(all(test, feature = "wgsl-in"))]
mod tests;
