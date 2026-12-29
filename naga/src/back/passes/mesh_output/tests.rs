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

    struct V { @builtin(position) position: vec4<f32> }
    struct P { @builtin(cull_primitive) cull: bool }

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
) -> Result<Module, PassError> {
    let passes = Passes {
        compact: false,
        inline: InlineStrategy::Never,
        mesh_output: Some(mesh_output),
    };
    run(Cow::Borrowed(module), info, &passes).map(|(module, _)| module.into_owned())
}

fn prepare(source: &str, mesh_output: MeshOutputOptions) -> Module {
    try_prepare(&parse(source), mesh_output).unwrap()
}

fn mesh_output_error(source: &(Module, ModuleInfo), options: MeshOutputOptions) -> MeshOutputError {
    match try_prepare(source, options) {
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

/// A value while a shader runs. Floats don't matter here, so they have no value.
#[derive(Clone, Debug, PartialEq)]
enum Value {
    U32(u32),
    I32(i32),
    Bool(bool),
    F32,
    Composite(Vec<Value>),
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
                ScalarKind::Bool => Self::Bool(false),
                _ => Self::F32,
            },
            Ti::Vector { size, scalar } => {
                Self::Composite(vec![
                    Self::zero_inner(module, &Ti::Scalar(scalar));
                    size as usize
                ])
            }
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
    Return,
}

/// Runs one invocation of an entry point without calls. This is enough because
/// no test reads what another invocation writes.
struct Invocation<'a> {
    module: &'a Module,
    function: &'a crate::Function,
    arguments: Vec<Value>,
    /// The value of the uniform buffer.
    uniform: Value,
    locals: Vec<Value>,
    values: crate::FastHashMap<Handle<Expression>, Value>,
    counts: Option<[u32; 2]>,
    writes: Vec<Write>,
    phase: u32,
    steps: u32,
}

impl Invocation<'_> {
    fn constant(&self, handle: Handle<Expression>) -> Value {
        match self.module.global_expressions[handle] {
            Expression::Literal(literal) => Self::literal(literal),
            Expression::ZeroValue(ty) => Value::zero(self.module, ty),
            Expression::Constant(constant) => self.constant(self.module.constants[constant].init),
            Expression::Compose { ref components, .. } => {
                Value::Composite(components.iter().map(|&c| self.constant(c)).collect())
            }
            ref other => unimplemented!("{other:?}"),
        }
    }

    const fn literal(literal: Literal) -> Value {
        match literal {
            Literal::U32(value) => Value::U32(value),
            Literal::I32(value) => Value::I32(value),
            Literal::Bool(value) => Value::Bool(value),
            _ => Value::F32,
        }
    }

    fn value(&self, handle: Handle<Expression>) -> Value {
        match self.function.expressions[handle] {
            Expression::Literal(literal) => Self::literal(literal),
            Expression::Constant(constant) => self.constant(self.module.constants[constant].init),
            Expression::ZeroValue(ty) => Value::zero(self.module, ty),
            Expression::FunctionArgument(index) => self.arguments[index as usize].clone(),
            _ => match self.values.get(&handle) {
                Some(value) => value.clone(),
                None => panic!("{handle:?} is used before it is emitted"),
            },
        }
    }

    fn load(&self, pointer: Handle<Expression>) -> Value {
        match self.function.expressions[pointer] {
            Expression::LocalVariable(local) => self.locals[local.index()].clone(),
            Expression::GlobalVariable(_) => self.uniform.clone(),
            Expression::AccessIndex { base, index } => match self.load(base) {
                Value::Composite(members) => members[index as usize].clone(),
                other => panic!("{other:?}"),
            },
            ref other => unimplemented!("{other:?}"),
        }
    }

    fn is_pointer(&self, handle: Handle<Expression>) -> bool {
        match self.function.expressions[handle] {
            Expression::LocalVariable(_) | Expression::GlobalVariable(_) => true,
            Expression::Access { base, .. } | Expression::AccessIndex { base, .. } => {
                self.is_pointer(base)
            }
            _ => false,
        }
    }

    fn evaluate(&self, handle: Handle<Expression>) -> Value {
        match self.function.expressions[handle] {
            Expression::Load { pointer } => self.load(pointer),
            Expression::AccessIndex { base, index } => match self.value(base) {
                Value::Composite(members) => members[index as usize].clone(),
                other => panic!("{other:?}"),
            },
            Expression::Compose { ref components, .. } => {
                Value::Composite(components.iter().map(|&c| self.value(c)).collect())
            }
            Expression::Splat { size, value } => {
                Value::Composite(vec![self.value(value); size as usize])
            }
            Expression::Select {
                condition,
                accept,
                reject,
            } => self.value(if self.value(condition).bool() {
                accept
            } else {
                reject
            }),
            Expression::Unary {
                op: crate::UnaryOperator::LogicalNot,
                expr,
            } => Value::Bool(!self.value(expr).bool()),
            Expression::Binary { op, left, right } => {
                Self::binary(op, &self.value(left), &self.value(right))
            }
            Expression::Math {
                fun: crate::MathFunction::Min,
                arg,
                arg1: Some(arg1),
                ..
            } => match (self.value(arg), self.value(arg1)) {
                (Value::Composite(a), Value::Composite(b)) => Value::Composite(
                    a.iter()
                        .zip(b)
                        .map(|(a, b)| Value::U32(a.u32().min(b.u32())))
                        .collect(),
                ),
                (a, b) => Value::U32(a.u32().min(b.u32())),
            },
            Expression::As {
                target:
                    crate::Scalar {
                        kind: crate::ScalarKind::Float,
                        ..
                    },
                ..
            } => Value::F32,
            ref other => unimplemented!("{other:?}"),
        }
    }

    fn binary(op: BinaryOperator, left: &Value, right: &Value) -> Value {
        use BinaryOperator as Bo;
        if let (&Value::Bool(left), &Value::Bool(right)) = (left, right) {
            return Value::Bool(match op {
                Bo::LogicalOr | Bo::InclusiveOr => left | right,
                Bo::LogicalAnd | Bo::And => left & right,
                _ => unimplemented!("{op:?}"),
            });
        }
        let (left, right) = (left.u32(), right.u32());
        match op {
            Bo::Add => Value::U32(left.wrapping_add(right)),
            Bo::Subtract => Value::U32(left.wrapping_sub(right)),
            Bo::Multiply => Value::U32(left.wrapping_mul(right)),
            Bo::Modulo => Value::U32(left % right),
            Bo::Equal => Value::Bool(left == right),
            Bo::NotEqual => Value::Bool(left != right),
            Bo::Less => Value::Bool(left < right),
            Bo::LessEqual => Value::Bool(left <= right),
            Bo::Greater => Value::Bool(left > right),
            Bo::GreaterEqual => Value::Bool(left >= right),
            _ => unimplemented!("{op:?}"),
        }
    }

    fn write(&mut self, output: Output, index: Handle<Expression>, value: Handle<Expression>) {
        self.writes.push(Write {
            output,
            index: self.value(index).u32(),
            value: self.value(value),
            phase: self.phase,
        });
    }

    fn block(&mut self, block: &Block) -> Flow {
        for statement in block {
            self.steps += 1;
            assert!(self.steps < 100_000, "endless loop");
            let flow = match *statement {
                Statement::Emit(ref range) => {
                    for handle in range.clone() {
                        if !self.is_pointer(handle) {
                            let value = self.evaluate(handle);
                            self.values.insert(handle, value);
                        }
                    }
                    Flow::Next
                }
                Statement::Block(ref block) => self.block(block),
                Statement::If {
                    condition,
                    ref accept,
                    ref reject,
                } => {
                    if self.value(condition).bool() {
                        self.block(accept)
                    } else {
                        self.block(reject)
                    }
                }
                Statement::Switch {
                    selector,
                    ref cases,
                } => self.switch(&self.value(selector), cases),
                Statement::Loop {
                    ref body,
                    ref continuing,
                    break_if,
                } => loop {
                    match self.block(body) {
                        Flow::Break => break Flow::Next,
                        Flow::Return => break Flow::Return,
                        Flow::Next | Flow::Continue => {}
                    }
                    assert!(matches!(self.block(continuing), Flow::Next));
                    if break_if.is_some_and(|condition| self.value(condition).bool()) {
                        break Flow::Next;
                    }
                },
                Statement::Break => Flow::Break,
                Statement::Continue => Flow::Continue,
                Statement::Return { .. } => Flow::Return,
                Statement::Store { pointer, value } => {
                    let Expression::LocalVariable(local) = self.function.expressions[pointer]
                    else {
                        unimplemented!();
                    };
                    self.locals[local.index()] = self.value(value);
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
                    let counts = [vertex_count, primitive_count].map(|c| self.value(c).u32());
                    assert_eq!(self.counts.replace(counts), None);
                    Flow::Next
                }
                Statement::SetMeshVertex { index, value } => {
                    self.write(Output::Vertex, index, value);
                    Flow::Next
                }
                Statement::SetMeshPrimitive { index, value } => {
                    self.write(Output::Primitive, index, value);
                    Flow::Next
                }
                Statement::SetMeshPrimitiveIndices { index, value } => {
                    self.write(Output::Indices, index, value);
                    Flow::Next
                }
                ref other => unimplemented!("{other:?}"),
            };
            if !matches!(flow, Flow::Next) {
                return flow;
            }
        }
        Flow::Next
    }

    fn switch(&mut self, selector: &Value, cases: &[crate::SwitchCase]) -> Flow {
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
            match self.block(&case.body) {
                Flow::Break => return Flow::Next,
                Flow::Next if case.fall_through => {}
                flow => return flow,
            }
        }
        Flow::Next
    }
}

/// Run the workgroup of the entry point at `index` of a module from [`prepare`].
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
                let mut value = Value::zero(module, argument.ty);
                if let (
                    &crate::TypeInner::Struct { ref members, .. },
                    &mut Value::Composite(ref mut values),
                ) = (&module.types[argument.ty].inner, &mut value)
                {
                    for (member, value) in members.iter().zip(values) {
                        if is_id(&member.binding) {
                            *value = Value::U32(id);
                        }
                    }
                }
                value
            });
            let mut invocation = Invocation {
                module,
                function: &ep.function,
                arguments: arguments.collect(),
                uniform: Value::Composite(uniform.map(Value::U32).to_vec()),
                locals: Vec::new(),
                values: Default::default(),
                counts: None,
                writes: Vec::new(),
                phase: 0,
                steps: 0,
            };
            invocation.locals = ep
                .function
                .local_variables
                .iter()
                .map(|(_, local)| match local.init {
                    Some(init) => invocation.value(init),
                    None => Value::zero(module, local.ty),
                })
                .collect();
            invocation.block(&ep.function.body);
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
/// outputs with those of the shader without the pass.
fn check_behavior(source: &str, index: usize, uniform: [u32; 4]) {
    let context = format!("entry point {index}, {uniform:?}");
    let original = execute(&prepare(source, OFF), index, uniform);

    for options in [ON, CHECKS, ZERO_INIT] {
        let module = prepare(source, options);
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
            setVertex(i, V());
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
            setPrimitive(i, P(true));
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

/// I05
#[test]
fn checks() {
    let source = format!(
        "{HEADER}
        @mesh(triangles) @vertices(256, V) @primitives(100, P) @workgroup_size(64)
        fn main(@builtin(local_invocation_index) id: u32) {{
            setMeshOutputs(counts.x, counts.y);
            for (var i = id; i < counts.x; i += 64) {{ setVertex(i, V()); }}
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
                try_prepare(&source, options).unwrap();
            } else {
                assert_eq!(mesh_output_error(&source, options), too_large);
            }
        }
        // Without zeroing, nothing adds the two.
        try_prepare(&source, CHECKS).unwrap();
        try_prepare(&source, OFF).unwrap();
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

/// Modules that were validated without `ValidationFlags::BLOCKS` give errors.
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
    for body in ["", "if true { setMeshOutputs(1, 1); }"] {
        assert_eq!(
            mesh_output_error(&source(body), ON),
            MeshOutputError::MissingSetMeshOutputs("main".into())
        );
    }
    for body in [
        "setVertex(0, V()); setMeshOutputs(1, 1);",
        "setMeshOutputs(1, 1); setMeshOutputs(1, 1);",
        "return; setMeshOutputs(1, 1);",
    ] {
        for options in [ON, CHECKS, ZERO_INIT] {
            let result = try_prepare(&source(body), options);
            assert!(matches!(result, Err(PassError::Validation(_))), "{body}");
        }
    }
    for options in [ON, CHECKS, ZERO_INIT] {
        let result = try_prepare(&source("setMeshOutputs(1, 1); helper();"), options);
        assert!(matches!(result, Err(PassError::SetterOutsideEntryPoint(_))));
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
    };
    let (module, _) = run(Cow::Borrowed(&module), &info, &passes).unwrap();
    assert!(matches!(module, Cow::Borrowed(_)));
}

/// The inputs of the snapshot tests S01 to S24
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
    assert_eq!(snapshots.len(), 24);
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
    for [x, y] in COUNTS {
        for z in 0..4 {
            // The loops of the shader run up to the counts.
            let uniform = [x.min(200), y.min(200), z, 0];
            check_behavior(source("mesh-control-flow"), 0, uniform);
        }
    }
}
