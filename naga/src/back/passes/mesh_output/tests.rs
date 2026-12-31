use alloc::{borrow::Cow, format, string::String, vec, vec::Vec};

use super::{MeshOutputError, MeshOutputOptions};
use crate::{
    back::{
        passes::{run, PassError, Passes},
        pipeline_constants::process_overrides,
    },
    inline::{InlineStrategy, InlineTarget},
    valid::{Capabilities, ModuleInfo, ValidationFlags, Validator},
    BinaryOperator, Block, Expression, Handle, Literal, Module, ShaderStage, Statement,
};

const ON: MeshOutputOptions = MeshOutputOptions {
    checks: true,
    zero_init: true,
};
const CHECKS: MeshOutputOptions = MeshOutputOptions {
    checks: true,
    zero_init: false,
};
const ZERO_INIT: MeshOutputOptions = MeshOutputOptions {
    checks: false,
    zero_init: true,
};
const OFF: MeshOutputOptions = MeshOutputOptions {
    checks: false,
    zero_init: false,
};
const ALL_OPTIONS: [MeshOutputOptions; 4] = [ON, CHECKS, ZERO_INIT, OFF];

const STRATEGIES: [InlineStrategy; 4] = [
    InlineStrategy::Never,
    InlineStrategy::OnlyNeeded(InlineTarget::Spirv),
    InlineStrategy::OnlyNeeded(InlineTarget::Hlsl),
    InlineStrategy::OnlyNeeded(InlineTarget::Msl),
];

const HEADER: &str = "
    enable wgpu_mesh_shader;

    struct V {
        @builtin(position) position: vec4<f32>,
        @location(0) color: vec3<f32>,
        @location(1) @interpolate(flat) id: u32,
    }
    struct P {
        @builtin(cull_primitive) cull: bool,
        @location(2) @interpolate(per_primitive) weight: f32,
    }

    @group(0) @binding(0) var<uniform> counts: vec4<u32>;
";

fn parse(source: &str) -> (Module, ModuleInfo) {
    let module = crate::front::wgsl::parse_str(source)
        .unwrap_or_else(|error| panic!("{}", error.emit_to_string(source)));
    let info = Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .unwrap_or_else(|error| panic!("{}", error.emit_to_string(source)));
    (module, info)
}

/// Run the pass. The runner validates what it returns.
fn try_prepare(
    &(ref module, ref info): &(Module, ModuleInfo),
    mesh_output: MeshOutputOptions,
    workaround_unwritten_mesh_outputs: bool,
) -> Result<Module, PassError> {
    let passes = Passes {
        compact: false,
        inline: InlineStrategy::Never,
        mesh_output: Some(mesh_output),
        workaround_unwritten_mesh_outputs,
    };
    run(Cow::Borrowed(module), info, &passes).map(|(module, _)| module.into_owned())
}

fn prepare(source: &str, mesh_output: MeshOutputOptions) -> Module {
    try_prepare(&parse(source), mesh_output, false).unwrap()
}

fn mesh_output_error(source: &(Module, ModuleInfo), options: MeshOutputOptions) -> MeshOutputError {
    match try_prepare(source, options, false) {
        Err(PassError::MeshOutput(error)) => error,
        result => panic!("{result:?}"),
    }
}

/// Call `visit` for every statement in `block`, also in nested blocks.
fn visit<'a>(block: &'a Block, f: &mut impl FnMut(&'a Statement)) {
    for statement in block {
        f(statement);
        match *statement {
            Statement::Block(ref block) => visit(block, f),
            Statement::If {
                ref accept,
                ref reject,
                ..
            } => {
                visit(accept, f);
                visit(reject, f);
            }
            Statement::Switch { ref cases, .. } => {
                for case in cases {
                    visit(&case.body, f);
                }
            }
            Statement::Loop {
                ref body,
                ref continuing,
                ..
            } => {
                visit(body, f);
                visit(continuing, f);
            }
            _ => {}
        }
    }
}

const fn setter_index(statement: &Statement) -> Option<Handle<Expression>> {
    match *statement {
        Statement::SetMeshVertex { index, .. }
        | Statement::SetMeshPrimitive { index, .. }
        | Statement::SetMeshPrimitiveIndices { index, .. } => Some(index),
        _ => None,
    }
}

/// Count the statements and emitted expressions that `f` accepts.
#[derive(Debug, Default, PartialEq)]
struct Contents {
    setters: usize,
    /// `If` statements that only contain a setter, and compare its index.
    guards: usize,
    loops: usize,
    barriers: usize,
    min: usize,
    select: usize,
}

fn contents(function: &crate::Function) -> Contents {
    let mut contents = Contents::default();
    visit(&function.body, &mut |statement| {
        if setter_index(statement).is_some() {
            contents.setters += 1;
        }
        match *statement {
            Statement::Loop { .. } => contents.loops += 1,
            Statement::ControlBarrier(_) => contents.barriers += 1,
            Statement::If {
                condition,
                ref accept,
                ..
            } => {
                let compared = match function.expressions[condition] {
                    Expression::Binary {
                        op: BinaryOperator::Less,
                        left,
                        ..
                    } => Some(left),
                    _ => None,
                };
                let setter = accept.last().and_then(setter_index);
                if setter.is_some() && setter == compared {
                    contents.guards += 1;
                }
            }
            Statement::Emit(ref range) => {
                for handle in range.clone() {
                    match function.expressions[handle] {
                        Expression::Math {
                            fun: crate::MathFunction::Min,
                            ..
                        } => contents.min += 1,
                        Expression::Select { .. } => contents.select += 1,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    });
    contents
}

/// A value while a shader runs.
#[derive(Clone, Debug, PartialEq)]
enum Value {
    U32(u32),
    I32(i32),
    F32(f32),
    Bool(bool),
    Composite(Vec<Value>),
    /// An index into [`Invocation::memory`], and the path to a part of that
    /// variable.
    Pointer(usize, Vec<usize>),
}

impl Value {
    fn zero(module: &Module, ty: Handle<crate::Type>) -> Self {
        Self::zero_inner(module, &module.types[ty].inner)
    }

    fn zero_inner(module: &Module, inner: &crate::TypeInner) -> Self {
        use crate::{ScalarKind, TypeInner as Ti};
        match *inner {
            Ti::Scalar(scalar) => match scalar.kind {
                ScalarKind::Uint => Self::U32(0),
                ScalarKind::Sint => Self::I32(0),
                ScalarKind::Float => Self::F32(0.0),
                ScalarKind::Bool => Self::Bool(false),
                ref other => unimplemented!("{other:?}"),
            },
            Ti::Vector { size, scalar } => {
                Self::Composite(vec![
                    Self::zero_inner(module, &Ti::Scalar(scalar));
                    size as usize
                ])
            }
            Ti::Array {
                base,
                size: crate::ArraySize::Constant(size),
                ..
            } => Self::Composite(vec![Self::zero(module, base); size.get() as usize]),
            Ti::Struct { ref members, .. } => Self::Composite(
                members
                    .iter()
                    .map(|member| Self::zero(module, member.ty))
                    .collect(),
            ),
            ref other => unimplemented!("{other:?}"),
        }
    }

    fn u32(&self) -> u32 {
        match *self {
            Self::U32(value) => value,
            ref other => panic!("{other:?}"),
        }
    }

    fn bool(&self) -> bool {
        match *self {
            Self::Bool(value) => value,
            ref other => panic!("{other:?}"),
        }
    }

    fn member(&mut self, index: usize) -> &mut Self {
        match *self {
            Self::Composite(ref mut members) => &mut members[index],
            ref other => panic!("{other:?}"),
        }
    }

    /// Apply `f` to each pair of scalars.
    fn zip(&self, other: &Self, f: &impl Fn(&Self, &Self) -> Self) -> Self {
        match (self, other) {
            (&Self::Composite(ref a), &Self::Composite(ref b)) => {
                Self::Composite(a.iter().zip(b).map(|(a, b)| a.zip(b, f)).collect())
            }
            (&Self::Composite(ref a), b) => {
                Self::Composite(a.iter().map(|a| a.zip(b, f)).collect())
            }
            (a, &Self::Composite(ref b)) => {
                Self::Composite(b.iter().map(|b| a.zip(b, f)).collect())
            }
            (a, b) => f(a, b),
        }
    }

    fn convert(&self, kind: crate::ScalarKind) -> Self {
        use crate::ScalarKind as Sk;
        match (self, kind) {
            (&Self::Composite(ref members), _) => {
                Self::Composite(members.iter().map(|m| m.convert(kind)).collect())
            }
            (&Self::U32(value), Sk::Uint) => Self::U32(value),
            (&Self::U32(value), Sk::Sint) => Self::I32(value as i32),
            (&Self::U32(value), Sk::Float) => Self::F32(value as f32),
            other => unimplemented!("{other:?}"),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum Output {
    Vertex,
    Primitive,
    Indices,
}

/// A write to an output by one invocation.
#[derive(Clone, Debug, PartialEq)]
struct Write {
    output: Output,
    index: u32,
    value: Value,
    /// How many barriers the invocation had passed.
    phase: u32,
}

/// What an entry point does with its outputs.
struct Run {
    counts: [u32; 2],
    /// The writes of each invocation.
    writes: Vec<Vec<Write>>,
}

enum Flow {
    Next,
    Break,
    Continue,
    Return(Option<Value>),
}

/// A call that is running.
struct Frame<'a> {
    function: &'a crate::Function,
    arguments: Vec<Value>,
    /// Where the local variables start in [`Invocation::memory`].
    first_local: usize,
    values: crate::FastHashMap<Handle<Expression>, Value>,
}

/// Runs one invocation of an entry point. This is enough because no test reads
/// what another invocation writes.
struct Invocation<'a> {
    module: &'a Module,
    /// The global variables, then the local variables of each running call.
    memory: Vec<Value>,
    counts: Option<[u32; 2]>,
    writes: Vec<Write>,
    phase: u32,
    steps: u32,
}

impl<'a> Invocation<'a> {
    fn constant(&self, handle: Handle<Expression>) -> Value {
        match self.module.global_expressions[handle] {
            Expression::Literal(literal) => Self::literal(literal),
            Expression::ZeroValue(ty) => Value::zero(self.module, ty),
            Expression::Constant(constant) => self.constant(self.module.constants[constant].init),
            Expression::Compose { ref components, .. } => {
                Value::Composite(components.iter().map(|&c| self.constant(c)).collect())
            }
            Expression::Splat { size, value } => {
                Value::Composite(vec![self.constant(value); size as usize])
            }
            ref other => unimplemented!("{other:?}"),
        }
    }

    fn literal(literal: Literal) -> Value {
        match literal {
            Literal::U32(value) => Value::U32(value),
            Literal::I32(value) => Value::I32(value),
            Literal::F32(value) => Value::F32(value),
            Literal::Bool(value) => Value::Bool(value),
            other => unimplemented!("{other:?}"),
        }
    }

    fn value(&self, frame: &Frame, handle: Handle<Expression>) -> Value {
        match frame.function.expressions[handle] {
            Expression::Literal(literal) => Self::literal(literal),
            Expression::Constant(constant) => self.constant(self.module.constants[constant].init),
            Expression::ZeroValue(ty) => Value::zero(self.module, ty),
            Expression::FunctionArgument(index) => frame.arguments[index as usize].clone(),
            Expression::GlobalVariable(global) => Value::Pointer(global.index(), vec![]),
            Expression::LocalVariable(local) => {
                Value::Pointer(frame.first_local + local.index(), vec![])
            }
            _ => match frame.values.get(&handle) {
                Some(value) => value.clone(),
                None => panic!("{handle:?} is used before it is emitted"),
            },
        }
    }

    fn deref(&mut self, pointer: &Value) -> &mut Value {
        let Value::Pointer(variable, ref path) = *pointer else {
            panic!("{pointer:?}");
        };
        path.iter()
            .fold(&mut self.memory[variable], |value, &i| value.member(i))
    }

    fn access(mut base: Value, index: usize) -> Value {
        if let Value::Pointer(_, ref mut path) = base {
            path.push(index);
            return base;
        }
        base.member(index).clone()
    }

    fn evaluate(&mut self, frame: &Frame, handle: Handle<Expression>) -> Value {
        match frame.function.expressions[handle] {
            Expression::Load { pointer } => {
                let pointer = self.value(frame, pointer);
                self.deref(&pointer).clone()
            }
            Expression::Access { base, index } => Self::access(
                self.value(frame, base),
                self.value(frame, index).u32() as usize,
            ),
            Expression::AccessIndex { base, index } => {
                Self::access(self.value(frame, base), index as usize)
            }
            Expression::Compose { ty, ref components } => {
                let is_vector =
                    matches!(self.module.types[ty].inner, crate::TypeInner::Vector { .. });
                let mut values = Vec::new();
                for &component in components {
                    match self.value(frame, component) {
                        // Vectors can be composed from vectors.
                        Value::Composite(inner) if is_vector => values.extend(inner),
                        value => values.push(value),
                    }
                }
                Value::Composite(values)
            }
            Expression::Splat { size, value } => {
                Value::Composite(vec![self.value(frame, value); size as usize])
            }
            Expression::Select {
                condition,
                accept,
                reject,
            } => {
                let condition = self.value(frame, condition).bool();
                self.value(frame, if condition { accept } else { reject })
            }
            Expression::Unary {
                op: crate::UnaryOperator::LogicalNot,
                expr,
            } => Value::Bool(!self.value(frame, expr).bool()),
            Expression::Binary { op, left, right } => self
                .value(frame, left)
                .zip(&self.value(frame, right), &|a, b| Self::binary(op, a, b)),
            Expression::Math {
                fun: crate::MathFunction::Min,
                arg,
                arg1: Some(arg1),
                ..
            } => self
                .value(frame, arg)
                .zip(&self.value(frame, arg1), &|a, b| {
                    Value::U32(a.u32().min(b.u32()))
                }),
            Expression::As {
                expr,
                target: crate::Scalar { kind, width: 4 },
            } => self.value(frame, expr).convert(kind),
            ref other => unimplemented!("{other:?}"),
        }
    }

    fn binary(op: BinaryOperator, left: &Value, right: &Value) -> Value {
        use BinaryOperator as Bo;
        match (left, right) {
            (&Value::Bool(left), &Value::Bool(right)) => {
                return Value::Bool(match op {
                    Bo::LogicalOr | Bo::InclusiveOr => left | right,
                    Bo::LogicalAnd | Bo::And => left & right,
                    _ => unimplemented!("{op:?}"),
                })
            }
            (&Value::F32(left), &Value::F32(right)) => {
                return Value::F32(match op {
                    Bo::Add => left + right,
                    Bo::Subtract => left - right,
                    Bo::Multiply => left * right,
                    Bo::Divide => left / right,
                    _ => unimplemented!("{op:?}"),
                })
            }
            _ => {}
        }
        let (left, right) = (left.u32(), right.u32());
        match op {
            Bo::Add => Value::U32(left.wrapping_add(right)),
            Bo::Subtract => Value::U32(left.wrapping_sub(right)),
            Bo::Multiply => Value::U32(left.wrapping_mul(right)),
            Bo::Modulo => Value::U32(left % right),
            Bo::And => Value::U32(left & right),
            Bo::Equal => Value::Bool(left == right),
            Bo::NotEqual => Value::Bool(left != right),
            Bo::Less => Value::Bool(left < right),
            Bo::LessEqual => Value::Bool(left <= right),
            Bo::Greater => Value::Bool(left > right),
            Bo::GreaterEqual => Value::Bool(left >= right),
            _ => unimplemented!("{op:?}"),
        }
    }

    fn write(
        &mut self,
        frame: &Frame,
        output: Output,
        index: Handle<Expression>,
        value: Handle<Expression>,
    ) -> Flow {
        self.writes.push(Write {
            output,
            index: self.value(frame, index).u32(),
            value: self.value(frame, value),
            phase: self.phase,
        });
        Flow::Next
    }

    fn call(&mut self, function: &'a crate::Function, arguments: Vec<Value>) -> Option<Value> {
        let mut frame = Frame {
            function,
            arguments,
            first_local: self.memory.len(),
            values: Default::default(),
        };
        for (_, local) in function.local_variables.iter() {
            let value = match local.init {
                Some(init) => self.value(&frame, init),
                None => Value::zero(self.module, local.ty),
            };
            self.memory.push(value);
        }
        let flow = self.block(&mut frame, &function.body);
        self.memory.truncate(frame.first_local);
        match flow {
            Flow::Next => None,
            Flow::Return(value) => value,
            Flow::Break | Flow::Continue => panic!("jump out of a function"),
        }
    }

    fn block(&mut self, frame: &mut Frame<'a>, block: &'a Block) -> Flow {
        for statement in block {
            self.steps += 1;
            assert!(self.steps < 100_000, "endless loop");
            let flow = match *statement {
                Statement::Emit(ref range) => {
                    for handle in range.clone() {
                        let value = self.evaluate(frame, handle);
                        frame.values.insert(handle, value);
                    }
                    Flow::Next
                }
                Statement::Block(ref block) => self.block(frame, block),
                Statement::If {
                    condition,
                    ref accept,
                    ref reject,
                } => {
                    let condition = self.value(frame, condition).bool();
                    self.block(frame, if condition { accept } else { reject })
                }
                Statement::Switch {
                    selector,
                    ref cases,
                } => {
                    let selector = self.value(frame, selector);
                    self.switch(frame, &selector, cases)
                }
                Statement::Loop {
                    ref body,
                    ref continuing,
                    break_if,
                } => loop {
                    match self.block(frame, body) {
                        Flow::Break => break Flow::Next,
                        Flow::Return(value) => break Flow::Return(value),
                        Flow::Next | Flow::Continue => {}
                    }
                    assert!(matches!(self.block(frame, continuing), Flow::Next));
                    if break_if.is_some_and(|condition| self.value(frame, condition).bool()) {
                        break Flow::Next;
                    }
                },
                Statement::Break => Flow::Break,
                Statement::Continue => Flow::Continue,
                Statement::Return { value } => {
                    Flow::Return(value.map(|value| self.value(frame, value)))
                }
                Statement::Store { pointer, value } => {
                    let pointer = self.value(frame, pointer);
                    let value = self.value(frame, value);
                    *self.deref(&pointer) = value;
                    Flow::Next
                }
                Statement::Call {
                    function,
                    ref arguments,
                    result,
                } => {
                    let arguments = arguments.iter().map(|&a| self.value(frame, a)).collect();
                    let value = self.call(&self.module.functions[function], arguments);
                    if let Some(result) = result {
                        frame.values.insert(result, value.unwrap());
                    }
                    Flow::Next
                }
                Statement::ControlBarrier(_) => {
                    self.phase += 1;
                    Flow::Next
                }
                Statement::SetMeshOutputs {
                    vertex_count,
                    primitive_count,
                } => {
                    let counts =
                        [vertex_count, primitive_count].map(|c| self.value(frame, c).u32());
                    assert_eq!(self.counts.replace(counts), None);
                    Flow::Next
                }
                Statement::SetMeshVertex { index, value } => {
                    self.write(frame, Output::Vertex, index, value)
                }
                Statement::SetMeshPrimitive { index, value } => {
                    self.write(frame, Output::Primitive, index, value)
                }
                Statement::SetMeshPrimitiveIndices { index, value } => {
                    self.write(frame, Output::Indices, index, value)
                }
                ref other => unimplemented!("{other:?}"),
            };
            if !matches!(flow, Flow::Next) {
                return flow;
            }
        }
        Flow::Next
    }

    fn switch(
        &mut self,
        frame: &mut Frame<'a>,
        selector: &Value,
        cases: &'a [crate::SwitchCase],
    ) -> Flow {
        use crate::SwitchValue;
        let start = cases
            .iter()
            .position(|case| match case.value {
                SwitchValue::U32(value) => *selector == Value::U32(value),
                SwitchValue::I32(value) => *selector == Value::I32(value),
                SwitchValue::Default => false,
            })
            .or_else(|| cases.iter().position(|c| c.value == SwitchValue::Default))
            .unwrap();
        for case in &cases[start..] {
            match self.block(frame, &case.body) {
                Flow::Break => return Flow::Next,
                Flow::Next if case.fall_through => {}
                flow => return flow,
            }
        }
        Flow::Next
    }
}

/// Run the workgroup of the entry point at `index` of `module`. Uniform buffers
/// contain `uniform`, and all other memory starts zeroed.
fn execute(module: &Module, index: usize, uniform: [u32; 4]) -> Run {
    let ep = &module.entry_points[index];
    let mut counts = None;
    let writes = (0..ep.workgroup_size.iter().product::<u32>())
        .map(|id| {
            let is_id = |binding: &Option<crate::Binding>| {
                *binding
                    == Some(crate::Binding::BuiltIn(
                        crate::BuiltIn::LocalInvocationIndex,
                    ))
            };
            let arguments = ep.function.arguments.iter().map(|argument| {
                if is_id(&argument.binding) {
                    return Value::U32(id);
                }
                if argument.binding == Some(crate::Binding::BuiltIn(crate::BuiltIn::NumWorkGroups))
                {
                    return Value::Composite(vec![Value::U32(1); 3]);
                }
                let mut value = Value::zero(module, argument.ty);
                if let crate::TypeInner::Struct { ref members, .. } =
                    module.types[argument.ty].inner
                {
                    if let Some(member) = members.iter().position(|m| is_id(&m.binding)) {
                        *value.member(member) = Value::U32(id);
                    }
                }
                value
            });
            let globals = module.global_variables.iter().map(|(_, global)| {
                if global.space == crate::AddressSpace::Uniform {
                    Value::Composite(uniform.map(Value::U32).to_vec())
                } else {
                    Value::zero(module, global.ty)
                }
            });
            let mut invocation = Invocation {
                module,
                memory: globals.collect(),
                counts: None,
                writes: Vec::new(),
                phase: 0,
                steps: 0,
            };
            assert_eq!(invocation.call(&ep.function, arguments.collect()), None);
            let own_counts = invocation.counts.unwrap();
            assert_eq!(*counts.get_or_insert(own_counts), own_counts);
            invocation.writes
        })
        .collect();
    Run {
        counts: counts.unwrap(),
        writes,
    }
}

/// Run the entry point at `index` of `source` with every combination of options, and compare the
/// outputs with those of the shader before inlining and the pass.
fn check_behavior(source: &str, index: usize, uniform: [u32; 4]) {
    let context = format!("entry point {index}, {uniform:?}");
    let original = execute(&parse(source).0, index, uniform);

    let all_options = ALL_OPTIONS.map(|options| [(options, false), (options, true)]);
    for (options, workaround) in all_options.into_iter().flatten() {
        let context = format!("{context}, workaround: {workaround}");
        let module = try_prepare(&parse(source), options, workaround).unwrap();
        let ep = &module.entry_points[index];
        let info = ep.mesh_info.as_ref().unwrap();
        let result = execute(&module, index, uniform);

        let max = [info.max_vertices, info.max_primitives];
        let clamped = [0, 1].map(|i| original.counts[i].min(max[i]));
        let expected_counts = if !options.checks {
            original.counts
        } else if clamped.contains(&0) {
            [0, 0]
        } else {
            clamped
        };
        assert_eq!(result.counts, expected_counts, "{context}, {options:?}");

        let own_phase = u32::from(options.zero_init);

        // Other writes are undefined behavior in Vulkan. Without checks, the shader itself may do
        // them, but the zeroing may not.
        for write in result.writes.iter().flatten() {
            let count = result.counts[usize::from(write.output != Output::Vertex)];
            assert!(
                write.index < count || !options.checks && write.phase >= own_phase,
                "{context}, {options:?}: {write:?}"
            );
        }

        let [vertices, primitives] = expected_counts;
        for (invocation, original) in result.writes.iter().zip(&original.writes) {
            let own: Vec<_> = invocation
                .iter()
                .filter(|write| write.phase >= own_phase)
                .cloned()
                .collect();
            let expected: Vec<_> = original
                .iter()
                .filter(|write| {
                    !options.checks
                        || match write.output {
                            Output::Vertex => write.index < vertices,
                            Output::Primitive | Output::Indices => write.index < primitives,
                        }
                })
                .cloned()
                .map(|mut write| {
                    write.phase += own_phase;
                    if options.checks && write.output == Output::Indices {
                        let clamp = |value: &mut Value| {
                            *value = Value::U32(value.u32().min(vertices - 1));
                        };
                        match write.value {
                            Value::Composite(ref mut values) => values.iter_mut().for_each(clamp),
                            ref mut value => clamp(value),
                        }
                    }
                    write
                })
                .collect();
            assert_eq!(own, expected, "{context}, {options:?}");
        }

        let mut zeroed: Vec<_> = result
            .writes
            .iter()
            .flatten()
            .filter(|write| write.phase < own_phase)
            .map(|write| {
                let ty = match write.output {
                    Output::Vertex => info.vertex_output_type,
                    Output::Primitive => info.primitive_output_type.unwrap(),
                    Output::Indices => {
                        let value = match info.topology {
                            crate::MeshOutputTopology::Points => Value::U32(0),
                            crate::MeshOutputTopology::Lines => {
                                Value::Composite(vec![Value::U32(0); 2])
                            }
                            crate::MeshOutputTopology::Triangles => {
                                Value::Composite(vec![Value::U32(0); 3])
                            }
                        };
                        assert_eq!(write.value, value);
                        return (write.output, write.index);
                    }
                };
                assert_eq!(write.value, Value::zero(&module, ty));
                (write.output, write.index)
            })
            .collect();
        zeroed.sort();
        let mut expected = Vec::new();
        if options.zero_init {
            let [vertices, primitives] = [0, 1].map(|i| expected_counts[i].min(max[i]));
            expected.extend((0..vertices).map(|i| (Output::Vertex, i)));
            if info.primitive_output_type.is_some() {
                expected.extend((0..primitives).map(|i| (Output::Primitive, i)));
            }
            expected.extend((0..primitives).map(|i| (Output::Indices, i)));
        }
        assert_eq!(zeroed, expected, "{context}, {options:?}");
    }
}

const COUNTS: [[u32; 2]; 14] = [
    [0, 0],
    [0, 1],
    [1, 0],
    [0, u32::MAX],
    [u32::MAX, 0],
    [1, 1],
    [3, 7],
    [8, 9],
    [9, 8],
    [63, 65],
    [64, 64],
    [65, 1000],
    [300, 3],
    [u32::MAX, u32::MAX],
];

/// I04
#[test]
fn helpers() {
    let source = format!(
        "{HEADER}
        fn leaf(i: u32) {{
            if i == counts.z {{ return; }}
            let x = f32(i);
            setVertex(i, V(vec4(x, 0.5, x * 2.0, 1.0), vec3(x + 0.25), i + 7));
        }}
        fn middle(i: u32) {{
            for (var j = 0u; j < 5; j++) {{
                if j == counts.w {{ return; }}
                leaf(i * j);
                if i == 2 {{ continue; }}
                leaf(i + j);
            }}
        }}
        fn outer(i: u32) -> u32 {{
            middle(i);
            switch i {{
                case 1, 2: {{ return i + 3; }}
                case 7: {{ middle(100); }}
                default: {{}}
            }}
            setPrimitive(i, P(i < 5, f32(i) - 0.5));
            return i + 1;
        }}

        @mesh(triangles) @vertices(64, V) @primitives(9, P) @workgroup_size(4)
        fn first(@builtin(local_invocation_index) id: u32) {{
            setMeshOutputs(counts.x, counts.y);
            var i = outer(id);
            loop {{
                if i == 5 {{ continue; }}
                leaf(i);
                continuing {{
                    i = outer(i);
                    setPrimitiveIndices(i, vec3(i, i + 100, i - 20));
                    break if i > 70;
                }}
            }}
        }}
        @mesh(lines) @vertices(8, V) @primitives(100, P) @workgroup_size(9)
        fn second() {{
            setMeshOutputs(counts.x, counts.y);
            _ = outer(outer(7));
            if counts.z == 1 {{ return; }}
            setPrimitiveIndices(99, vec2(1000, 1));
        }}
        "
    );
    for [x, y] in COUNTS {
        for [z, w] in [[1, 3], [4, 9]] {
            for index in 0..2 {
                check_behavior(&source, index, [x, y, z, w]);
            }
        }
    }
    for options in ALL_OPTIONS {
        assert!(prepare(&source, options).functions.is_empty());
    }
}

/// The local variables of a helper start with their initial values in each call,
/// and its pointer parameters refer to the caller's variables.
#[test]
fn variables_of_helpers() {
    let source = format!(
        "{HEADER}
        fn count_up(total: ptr<function, u32>, color: ptr<function, vec3<f32>>) -> bool {{
            var calls: u32;
            calls += 1;
            *total += calls;
            (*color).y += 0.5;
            return *total > counts.z;
        }}
        fn write(i: u32, total: ptr<function, u32>) -> u32 {{
            var vertex: V;
            var weight = 1.0;
            if i % 2 == 0 {{
                vertex.color.x = f32(i);
                weight += 1.0;
            }}
            if count_up(total, &vertex.color) {{
                vertex.id += i;
            }}
            vertex.position.w += 1.0;
            setVertex(i, vertex);
            setPrimitive(i, P(false, weight));
            return *total;
        }}

        @mesh(points) @vertices(64, V) @primitives(64, P) @workgroup_size(2)
        fn main(@builtin(local_invocation_index) id: u32) {{
            setMeshOutputs(counts.x, counts.y);
            var total = id;
            for (var i = 0u; i < 6; i++) {{
                let sum = write(i, &total);
                setPrimitiveIndices(sum, write(sum, &total));
            }}
            setPrimitiveIndices(0, total);
        }}
        "
    );
    for [x, y] in COUNTS {
        for z in [0, 5, 100] {
            check_behavior(&source, 0, [x, y, z, 0]);
        }
    }
}

/// I05
#[test]
fn checks() {
    let source = format!(
        "{HEADER}
        @mesh(triangles) @vertices(256, V) @primitives(100, P) @workgroup_size(64)
        fn main(@builtin(local_invocation_index) id: u32) {{
            setMeshOutputs(counts.x, counts.y);
            for (var i = id; i < counts.x; i += 64) {{
                setVertex(i, V(vec4(1.0), vec3(f32(i)), i));
            }}
            for (var i = id; i < counts.y; i += 64) {{
                setPrimitiveIndices(i, vec3(i, i + 1, 999));
                setPrimitive(i, P());
            }}
        }}
        "
    );
    let module = prepare(&source, CHECKS);
    assert_eq!(
        contents(&module.entry_points[0].function),
        Contents {
            setters: 3,
            guards: 3,
            loops: 2,
            barriers: 0,
            min: 3,
            select: 2,
        }
    );
    for [x, y] in COUNTS {
        check_behavior(&source, 0, [x.min(2000), y.min(2000), 0, 0]);
    }
}

/// I06 and the table in section 7.5 of the plan
#[test]
fn flags() {
    let source = format!(
        "{HEADER}
        @mesh(points) @vertices(64, V) @primitives(100, P) @workgroup_size(64)
        fn main(@builtin(local_invocation_index) id: u32) {{
            setMeshOutputs(counts.x, counts.y);
            setVertex(id, V());
            setPrimitiveIndices(id, id);
            setPrimitive(id, P());
        }}
        "
    );
    let own = Contents {
        setters: 3,
        ..Default::default()
    };
    for (options, expected) in [
        (
            ON,
            // The zeroing of vertices needs no loop, and looks like a guard.
            Contents {
                setters: 6,
                guards: 4,
                loops: 1,
                barriers: 1,
                min: 3,
                select: 2,
            },
        ),
        (
            CHECKS,
            Contents {
                setters: 3,
                guards: 3,
                loops: 0,
                barriers: 0,
                min: 3,
                select: 2,
            },
        ),
        (
            ZERO_INIT,
            Contents {
                setters: 6,
                guards: 1,
                loops: 1,
                barriers: 1,
                min: 2,
                select: 0,
            },
        ),
        (OFF, own),
    ] {
        let module = prepare(&source, options);
        let contents = contents(&module.entry_points[0].function);
        assert_eq!(contents, expected, "{options:?}");
    }

    let parsed = parse(&source);
    let passes = Passes {
        compact: false,
        inline: InlineStrategy::Never,
        mesh_output: Some(OFF),
        workaround_unwritten_mesh_outputs: false,
    };
    let (module, _) = run(Cow::Borrowed(&parsed.0), &parsed.1, &passes).unwrap();
    assert!(matches!(module, Cow::Borrowed(_)));

    for [x, y] in COUNTS {
        check_behavior(&source, 0, [x, y, 0, 0]);
    }
}

/// I07
#[test]
fn zero_init() {
    for topology in ["points", "lines", "triangles"] {
        for primitive_type in ["", ", P"] {
            for workgroup_size in [1, 64, 128] {
                for max in [1, 64, 65, 100, 129, 256] {
                    let source = format!(
                        "{HEADER}
                        @mesh({topology}) @vertices({max}, V) @primitives({max}{primitive_type})
                        @workgroup_size({workgroup_size})
                        fn main() {{
                            setMeshOutputs(counts.x, counts.y);
                            setVertex(counts.z, V());
                        }}
                        "
                    );
                    let last = max - 1;
                    for [x, y] in [[max, max], [last, 1], [1, max + 1], [99, 65], [257, 0]] {
                        check_behavior(&source, 0, [x, y, 0, 0]);
                    }
                }
            }
        }
    }
}

/// Every output must have a write that doesn't depend on the counts.
#[test]
fn workaround_unwritten_outputs() {
    const ARGUMENTS: [&str; 3] = [
        "",
        "@builtin(num_workgroups) grid: vec3<u32>",
        "@builtin(local_invocation_index) i: u32, @builtin(workgroup_id) id: vec3<u32>",
    ];
    for counts in ["0, 0", "3, 0", "0, 2", "3, 2", "counts.x, counts.y"] {
        for arguments in ARGUMENTS {
            for (primitive, primitive_write) in [("", ""), (", P", "setPrimitive(counts.w, P());")]
            {
                let source = format!(
                    "{HEADER}
                    @mesh(triangles) @vertices(3, V) @primitives(2{primitive}) @workgroup_size(2)
                    fn main({arguments}) {{
                        setMeshOutputs({counts});
                        if counts.z == 1 {{ {primitive_write} }}
                    }}
                    "
                );
                for uniform in [[0; 4], [3, 2, 1, 1], [9, 9, 1, 2]] {
                    check_behavior(&source, 0, uniform);
                }

                for options in ALL_OPTIONS {
                    let module = try_prepare(&parse(&source), options, true).unwrap();
                    let function = &module.entry_points[0].function;
                    let mut body = function.body.iter();
                    body.find(|s| matches!(s, Statement::SetMeshOutputs { .. }));
                    let next = body.find(|s| !matches!(s, Statement::Emit(_)));
                    let Some(&Statement::If {
                        condition,
                        ref accept,
                        ..
                    }) = next
                    else {
                        panic!("{next:?}");
                    };
                    assert!(matches!(
                        function.expressions[condition],
                        Expression::Binary {
                            op: BinaryOperator::GreaterEqual,
                            ..
                        }
                    ));
                    let writes: Vec<_> = accept
                        .iter()
                        .filter_map(|statement| match *statement {
                            Statement::SetMeshVertex { .. } => Some(Output::Vertex),
                            Statement::SetMeshPrimitiveIndices { .. } => Some(Output::Indices),
                            Statement::SetMeshPrimitive { .. } => Some(Output::Primitive),
                            _ => None,
                        })
                        .collect();
                    let expected = [Output::Vertex, Output::Indices, Output::Primitive];
                    let expected = &expected[..if primitive.is_empty() { 2 } else { 3 }];
                    assert_eq!(writes, expected);
                }
            }
        }
    }
}

/// The highest number of invocations and outputs that work together.
#[test]
fn sizes_near_overflow() {
    let source = |size: &str, max: u32| {
        parse(&format!(
            "{HEADER}
            @mesh(points) @vertices(1, V) @primitives({max}u) @workgroup_size({size})
            fn main() {{ setMeshOutputs(1, 1); }}
            "
        ))
    };
    let too_large = MeshOutputError::TooLarge("main".into());
    for (size, max, fits) in [
        ("1", u32::MAX - 1, true),
        ("1", u32::MAX, false),
        ("16384, 16384, 8", (1 << 31) - 1, true),
        ("16384, 16384, 8", 1 << 31, false),
        ("16384, 16384, 16", 1, false),
        ("16384, 16384, 16384", 1, false),
    ] {
        let source = source(size, max);
        for options in [ON, ZERO_INIT] {
            if fits {
                try_prepare(&source, options, false).unwrap();
            } else {
                assert_eq!(mesh_output_error(&source, options), too_large);
            }
        }
        // Without zeroing, nothing adds the two.
        try_prepare(&source, CHECKS, false).unwrap();
        try_prepare(&source, OFF, false).unwrap();
    }
}

#[test]
fn unresolved_overrides() {
    let maximum = MeshOutputError::UnresolvedMaximum("main".into());
    for counts in [
        "@vertices(n, V) @primitives(1)",
        "@vertices(1, V) @primitives(n)",
    ] {
        let source = parse(&format!(
            "{HEADER}
            override n = 3u;
            @mesh(points) {counts} @workgroup_size(1)
            fn main() {{ setMeshOutputs(1, 1); }}
            "
        ));
        for options in ALL_OPTIONS {
            assert_eq!(mesh_output_error(&source, options), maximum);
        }
    }

    let source = parse(&format!(
        "{HEADER}
        override n = 3u;
        @mesh(points) @vertices(1, V) @primitives(1) @workgroup_size(1, n)
        fn main() {{ setMeshOutputs(1, 1); }}
        "
    ));
    let workgroup_size = MeshOutputError::UnresolvedWorkgroupSize("main".into());
    for options in [ON, ZERO_INIT] {
        assert_eq!(mesh_output_error(&source, options), workgroup_size);
    }
}

/// Modules that were validated without `ValidationFlags::BLOCKS` give errors, also
/// if no pass changes them.
#[test]
fn unvalidated_modules() {
    let source = |body: &str| {
        let source = format!(
            "{HEADER}
            fn helper() {{ setVertex(0, V()); }}
            @mesh(points) @vertices(1, V) @primitives(1) @workgroup_size(1)
            fn main() {{ {body} }}
            "
        );
        let module = crate::front::wgsl::parse_str(&source).unwrap();
        let info = Validator::new(!ValidationFlags::BLOCKS, Capabilities::all())
            .validate(&module)
            .unwrap();
        (module, info)
    };
    for body in [
        "",
        "if true { setMeshOutputs(1, 1); }",
        "setVertex(0, V());",
        "setVertex(0, V()); setMeshOutputs(1, 1);",
        "setMeshOutputs(1, 1); setMeshOutputs(1, 1);",
        "return; setMeshOutputs(1, 1);",
        "if counts.x == 1 { return; } setMeshOutputs(1, 1);",
    ] {
        for options in ALL_OPTIONS {
            assert_eq!(
                mesh_output_error(&source(body), options),
                MeshOutputError::MissingSetMeshOutputs("main".into())
            );
        }
    }
    for options in ALL_OPTIONS {
        let result = try_prepare(&source("setMeshOutputs(1, 1); helper();"), options, false);
        assert!(
            matches!(result, Err(PassError::SetterOutsideMeshShader(name)) if name == "helper")
        );
    }
}

/// The same for task shaders, for all backends.
#[test]
fn unvalidated_task_shaders() {
    for (body, is_valid) in [
        ("emitMeshTasks(1, 1, 1);", true),
        (
            "if counts.x == 1 { payload = 1; } emitMeshTasks(1, 1, 1);",
            true,
        ),
        ("", false),
        ("payload = 1;", false),
        ("if counts.x == 1 { emitMeshTasks(1, 1, 1); }", false),
        (
            "if counts.x == 1 { return; } emitMeshTasks(1, 1, 1);",
            false,
        ),
        ("return; emitMeshTasks(1, 1, 1);", false),
        ("emitMeshTasks(1, 1, 1); emitMeshTasks(1, 1, 1);", false),
        ("emitMeshTasks(1, 1, 1); payload = 1;", false),
    ] {
        let source = format!(
            "{HEADER}
            var<task_payload> payload: u32;
            @task @payload(payload) @workgroup_size(1)
            fn main() {{ {body} }}
            "
        );
        let module = crate::front::wgsl::parse_str(&source).unwrap();
        let info = Validator::new(!ValidationFlags::BLOCKS, Capabilities::all())
            .validate(&module)
            .unwrap();
        for mesh_output in ALL_OPTIONS.map(Some).into_iter().chain([None]) {
            for compact in [false, true] {
                let passes = Passes {
                    compact,
                    inline: InlineStrategy::Never,
                    mesh_output,
                    workaround_unwritten_mesh_outputs: false,
                };
                match run(Cow::Borrowed(&module), &info, &passes) {
                    Ok(_) => assert!(is_valid, "{body}"),
                    Err(PassError::MissingEmitMeshTasks(name)) => {
                        assert!(!is_valid, "{body}");
                        assert_eq!(name, "main");
                    }
                    Err(error) => panic!("{body}: {error:?}"),
                }
            }
        }
    }
}

/// The same for setters that are only used in compute shaders.
#[test]
fn setters_in_other_stages() {
    for (body, name) in [("helper();", "helper"), ("setVertex(0, V());", "main")] {
        let source = format!(
            "{HEADER}
            fn helper() {{ if counts.x == 1 {{ setVertex(0, V()); }} }}
            @compute @workgroup_size(1)
            fn main() {{ {body} }}
            "
        );
        let mut module = crate::front::wgsl::parse_str(&source).unwrap();
        if name == "main" {
            module.functions.clear();
        }
        let info = Validator::new(!ValidationFlags::BLOCKS, Capabilities::all())
            .validate(&module)
            .unwrap();
        for mesh_output in ALL_OPTIONS.map(Some).into_iter().chain([None]) {
            let passes = Passes {
                compact: false,
                inline: InlineStrategy::Never,
                mesh_output,
                workaround_unwritten_mesh_outputs: false,
            };
            let result = run(Cow::Borrowed(&module), &info, &passes);
            assert!(
                matches!(result, Err(PassError::SetterOutsideMeshShader(ref found)) if found == name)
            );
        }
    }
}

#[test]
fn local_invocation_index() {
    let with_inputs = |inputs: &str| {
        format!(
            "{HEADER}
            struct Inputs {{
                @builtin(workgroup_id) group: vec3<u32>,
                @builtin(local_invocation_index) id: u32,
            }}
            @mesh(points) @vertices(70, V) @primitives(5) @workgroup_size(8)
            fn main({inputs}) {{ setMeshOutputs(counts.x, counts.y); }}
            "
        )
    };
    for (inputs, count) in [
        ("", 1),
        ("@builtin(workgroup_id) group: vec3<u32>", 2),
        ("@builtin(local_invocation_index) id: u32", 1),
        ("inputs: Inputs", 1),
        (
            "@builtin(local_invocation_id) id: vec3<u32>, inputs: Inputs",
            2,
        ),
    ] {
        let source = with_inputs(inputs);
        let module = prepare(&source, ON);
        assert_eq!(module.entry_points[0].function.arguments.len(), count);
        for uniform in [[70, 5, 0, 0], [71, 6, 0, 0], [3, 2, 0, 0]] {
            check_behavior(&source, 0, uniform);
        }
    }
}

/// I09. The backends zero workgroup memory with their own option, so the pass leaves it alone.
#[test]
fn workgroup_memory() {
    let source = format!(
        "{HEADER}
        var<workgroup> memory: array<u32, 100>;
        @mesh(points) @vertices(70, V) @primitives(5) @workgroup_size(8)
        fn main() {{
            setMeshOutputs(3, 1);
            setPrimitiveIndices(0, memory[3]);
        }}
        "
    );
    let module = prepare(&source, ON);
    let function = &module.entry_points[0].function;
    let mut zeroed = 0;
    visit(&function.body, &mut |statement| match *statement {
        Statement::Store { pointer, .. } => assert!(matches!(
            function.expressions[pointer],
            Expression::LocalVariable(_)
        )),
        Statement::SetMeshVertex { .. } => zeroed += 1,
        _ => {}
    });
    assert_eq!(zeroed, 1);
}

/// Shaders without mesh entry points aren't copied or validated again.
#[test]
fn other_stages() {
    let (module, info) = parse(&format!(
        "{HEADER}
        var<task_payload> payload: u32;
        @task @payload(payload) @workgroup_size(1)
        fn task() {{ emitMeshTasks(counts.x, 1, 1); }}
        @compute @workgroup_size(1)
        fn compute() {{}}
        "
    ));
    let passes = Passes {
        compact: false,
        inline: InlineStrategy::Never,
        mesh_output: Some(ON),
        workaround_unwritten_mesh_outputs: false,
    };
    let (module, _) = run(Cow::Borrowed(&module), &info, &passes).unwrap();
    assert!(matches!(module, Cow::Borrowed(_)));
}

/// The inputs of the snapshot tests S01 to S24 and V20
fn snapshots() -> Vec<(String, String)> {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/in/wgsl");
    let mut snapshots: Vec<_> = std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            let name = path.file_name().unwrap().to_str().unwrap();
            name.starts_with("mesh-") && name.ends_with(".wgsl")
        })
        .map(|path| {
            let name = path.file_stem().unwrap().to_str().unwrap().into();
            (name, std::fs::read_to_string(path).unwrap())
        })
        .collect();
    snapshots.sort();
    snapshots
}

#[test]
fn snapshots_stay_valid() {
    let snapshots = snapshots();
    assert_eq!(snapshots.len(), 29);
    for (name, source) in snapshots {
        let (module, info) = parse(&source);
        let (module, info) = process_overrides(&module, &info, None, &Default::default()).unwrap();
        for options in ALL_OPTIONS {
            for inline in STRATEGIES {
                for compact in [false, true] {
                    let passes = Passes {
                        compact,
                        inline,
                        mesh_output: Some(options),
                        workaround_unwritten_mesh_outputs: false,
                    };
                    let context = format!("{name}, {passes:?}");
                    let (result, info) = run(Cow::Borrowed(&*module), &info, &passes)
                        .unwrap_or_else(|error| panic!("{context}: {error:?}"));
                    for (handle, _) in result.functions.iter() {
                        assert!(info[handle].mesh_setters.is_empty(), "{context}");
                    }
                    for ep in &result.entry_points {
                        if ep.stage != ShaderStage::Mesh {
                            continue;
                        }
                        let contents = contents(&ep.function);
                        if options.checks && !options.zero_init {
                            assert_eq!(contents.guards, contents.setters, "{context}");
                        }
                    }
                    // The shaders are uniform, and the pass keeps it that way.
                    Validator::new(ValidationFlags::all(), Capabilities::all())
                        .validate(&result)
                        .unwrap_or_else(|error| panic!("{context}: {error:?}"));
                }
            }
        }
    }
}

/// Run those snapshots that the interpreter supports.
#[test]
fn snapshot_behavior() {
    let snapshots = snapshots();
    let source = |wanted: &str| {
        let snapshot = snapshots.iter().find(|snapshot| snapshot.0 == wanted);
        &snapshot.unwrap().1
    };
    for index in 0..2 {
        check_behavior(source("mesh-shader-helpers"), index, [0; 4]);
    }
    check_behavior(source("mesh-constant-indices"), 0, [0; 4]);
    check_behavior(source("mesh-shader-empty"), 0, [0; 4]);
    check_behavior(source("mesh-shader"), 1, [0; 4]);
    check_behavior(source("mesh-shader-locations"), 0, [0; 4]);
    check_behavior(source("mesh-shader-points"), 0, [0; 4]);
    for index in 0..3 {
        check_behavior(source("mesh-shader-builtins"), index, [0; 4]);
    }
    for index in 0..2 {
        check_behavior(source("mesh-shader-clip"), index, [0; 4]);
    }
    for [x, y] in COUNTS {
        for z in 0..4 {
            // The loops of the shader run up to the counts.
            let uniform = [x.min(200), y.min(200), z, 0];
            check_behavior(source("mesh-control-flow"), 0, uniform);
        }
    }
}
