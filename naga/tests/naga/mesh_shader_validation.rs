//! Tests for the validator's rules for task and mesh shaders.
//!
//! The IDs belong to the tables in `docs/mesh-shader-rework-tests.md`.

#![cfg(feature = "wgsl-in")]

use hashbrown::HashMap;
use naga::{
    back::pipeline_constants::{process_overrides, PipelineConstantError},
    front::wgsl::parse_str,
    valid::{
        Capabilities, EntryPointError, FunctionError, MeshSetterUse, MeshStatementError, TypeError,
        ValidationError, ValidationFlags, Validator, VaryingError,
    },
    Block, BuiltIn, Expression, Handle, Literal, MeshOutputTopology, Module, Span, Statement, Type,
    TypeInner,
};

const EXTENSIONS: &str = "
    enable f16;
    enable draw_index;
    enable primitive_index;
    enable wgpu_mesh_shader;
    enable wgpu_cooperative_matrix;
";
const PRELUDE: &str = "
    struct Payload { n: u32, m: array<u32, 4> }
    struct V { @builtin(position) pos: vec4<f32>, @location(0) color: vec4<f32> }
    struct P {
        @builtin(cull_primitive) cull: bool,
        @location(1) @interpolate(per_primitive) tint: vec4<f32>,
    }
    var<task_payload> pl: Payload;
    var<task_payload> other: Payload;
    var<workgroup> wg: u32;
    @group(0) @binding(0) var<storage, read_write> rw: array<u32>;
    @group(0) @binding(1) var<uniform> un: vec4<u32>;
    @group(0) @binding(2) var tex: texture_2d<f32>;
    @group(0) @binding(3) var sam: sampler;
";
const INPUTS: &str =
    "@builtin(local_invocation_index) lid: u32, @builtin(workgroup_id) wid: vec3<u32>";
pub(super) const TASK: &str = "@task @payload(pl) @workgroup_size(4)";
pub(super) const MESH: &str =
    "@mesh(triangles) @vertices(4, V) @primitives(2, P) @workgroup_size(4)";
pub(super) const EMIT: &str = "emitMeshTasks(1, 1, 1);";
pub(super) const SET: &str = "setMeshOutputs(3, 1);";

pub(super) fn module(items: &str) -> String {
    format!("{EXTENSIONS} {PRELUDE} {items}")
}

fn entry_point(attributes: &str, body: &str) -> String {
    format!("{attributes} fn main({INPUTS}) {{ {body} }}")
}

fn task(body: &str) -> String {
    module(&entry_point(TASK, body))
}

fn mesh(body: &str) -> String {
    module(&entry_point(MESH, body))
}

pub(super) fn validator(capabilities: Capabilities) -> Validator {
    let mut validator = Validator::new(ValidationFlags::all(), capabilities);
    validator
        .subgroup_stages(naga::valid::ShaderStages::all())
        .subgroup_operations(naga::valid::SubgroupOperationSet::all());
    validator
}

#[track_caller]
pub(super) fn parse(source: &str) -> Module {
    parse_str(source).unwrap_or_else(|error| panic!("{}", error.emit_to_string(source)))
}

#[track_caller]
pub(super) fn check_valid(source: &str) -> (Module, naga::valid::ModuleInfo) {
    let module = parse(source);
    match validator(Capabilities::all()).validate(&module) {
        Ok(info) => (module, info),
        Err(error) => panic!("{}", error.emit_to_string(source)),
    }
}

/// Return the innermost message of an error.
pub(super) fn innermost(error: &ValidationError) -> String {
    let mut error: &dyn core::error::Error = error;
    while let Some(source) = error.source() {
        error = source;
    }
    error.to_string()
}

/// Check the message of a validation error, and which part of `source` one of
/// its labels points at.
///
/// `code` must be the last thing in `source` with that text.
#[track_caller]
fn check_invalid_with(
    capabilities: Capabilities,
    source: &str,
    message: &str,
    code: &str,
) -> ValidationError {
    let error = match validator(capabilities).validate(&parse(source)) {
        Ok(_) => panic!("this should be an error:\n{source}"),
        Err(error) => error,
    };
    let text = error.emit_to_string(source);
    assert_eq!(innermost(error.as_inner()), message, "{text}");
    let start = source.rfind(code).unwrap();
    // The span of a call to a built-in function is only its name.
    let code = match code.split_once('(') {
        Some((name, _)) if BUILT_IN_FUNCTIONS.contains(&name) => name,
        _ => code,
    };
    let labels: Vec<_> = error
        .spans()
        .filter_map(|(span, _)| span.to_range())
        .collect();
    assert!(
        labels.contains(&(start..start + code.len())),
        "no label for {code:?}: {:?}\n{text}",
        labels
            .iter()
            .map(|range| &source[range.clone()])
            .collect::<Vec<_>>(),
    );
    error.into_inner()
}

#[track_caller]
fn check_invalid(source: &str, message: &str, code: &str) -> ValidationError {
    check_invalid_with(Capabilities::all(), source, message, code)
}

#[track_caller]
fn check_parse_error(source: &str, message: &str, code: &str) {
    let error = match parse_str(source) {
        Ok(_) => panic!("this should be an error:\n{source}"),
        Err(error) => error,
    };
    let text = error.emit_to_string(source);
    assert_eq!(error.message(), message, "{text}");
    let start = source.rfind(code).unwrap();
    let (span, _) = error.labels().next().unwrap();
    assert_eq!(span.to_range(), Some(start..start + code.len()), "{text}");
}

const BUILT_IN_FUNCTIONS: [&str; 12] = [
    "emitMeshTasks",
    "setMeshOutputs",
    "setVertex",
    "setPrimitive",
    "setPrimitiveIndices",
    "dpdx",
    "fwidth",
    "textureSample",
    "quadBroadcast",
    "quadSwapX",
    "quadSwapY",
    "quadSwapDiagonal",
];

const MISSING_EMIT: &str =
    "A task shader must call `emitMeshTasks` exactly once, as the last statement of its body";
const EMIT_NOT_LAST: &str =
    "`emitMeshTasks` must be the last statement of the entry point's body, \
    outside of any nested block, and can't be called twice";
const TASK_RETURN: &str =
    "A task shader can't use `return`, because every invocation must reach `emitMeshTasks`";
const MISSING_SET: &str =
    "A mesh shader must call `setMeshOutputs` exactly once, at the top level of its body";
const EMPTY_STRUCT: &str = "Structure types must have at least one member";
const SET_TWICE: &str = "A mesh shader can't call `setMeshOutputs` twice";
const SET_NESTED: &str =
    "`setMeshOutputs` must be at the top level of the entry point's body, not in a nested block";
const RETURN_BEFORE_SET: &str = "A mesh shader can't `return` before `setMeshOutputs`. \
    To output nothing, call `setMeshOutputs(0, 0)` first.";

/// W03, W04
#[test]
fn emit_is_last() {
    for body in [
        "",
        "wg = 1;",
        "if lid == 0 { pl.n = 1; } workgroupBarrier();",
        "loop { continuing { break if lid == 0; } }",
        "{ let x = 1; }",
    ] {
        check_valid(&task(&format!("{body} {EMIT}")));
    }

    check_invalid(&task("wg = 1; wg = 2;"), MISSING_EMIT, "wg = 2");
    validator(Capabilities::all())
        .validate(&parse(&task("")))
        .unwrap_err();

    let call = "emitMeshTasks(1, 1, 1)";
    for body in [
        "emitMeshTasks(1, 1, 1); wg = 1;",
        "if true { emitMeshTasks(1, 1, 1); }",
        "if lid == 0 { } else { emitMeshTasks(1, 1, 1); }",
        "{ emitMeshTasks(1, 1, 1); }",
        "{ { emitMeshTasks(1, 1, 1); } }",
        "loop { emitMeshTasks(1, 1, 1); break; }",
        "loop { continuing { emitMeshTasks(1, 1, 1); break if true; } }",
        "for (var i = 0; i < 1; i++) { emitMeshTasks(1, 1, 1); }",
        "while lid == 0 { emitMeshTasks(1, 1, 1); }",
        "switch 1 { case 1 { emitMeshTasks(1, 1, 1); } default { } }",
        "switch 1 { default { emitMeshTasks(1, 1, 1); } }",
        // The first of two calls isn't last.
        "emitMeshTasks(1, 1, 1); emitMeshTasks(2, 1, 1);",
        "if true { emitMeshTasks(1, 1, 1); } emitMeshTasks(2, 1, 1);",
    ] {
        check_invalid(&task(body), EMIT_NOT_LAST, call);
    }
}

/// W05
#[test]
fn emit_in_entry_point() {
    check_valid(&module(&format!(
        "fn count() -> u32 {{ return un.x; }} {TASK} fn main() {{ emitMeshTasks(count(), 1, 1); }}"
    )));

    let message =
        "`emitMeshTasks` can only be called in the body of an entry point, not in another function";
    for body in [EMIT, "", "helper();"] {
        check_invalid(
            &module(&format!(
                "{TASK} fn main() {{ {body} emitMeshTasks(2, 2, 2); }}
                fn helper() {{ emitMeshTasks(1, 1, 1); }}"
            )),
            message,
            "emitMeshTasks(1, 1, 1)",
        );
    }

    for (attributes, stage) in [
        (MESH, "Mesh"),
        ("@compute @workgroup_size(1)", "Compute"),
        ("@fragment", "Fragment"),
    ] {
        check_invalid(
            &module(&format!("{attributes} fn main() {{ {EMIT} }}")),
            &format!("`emitMeshTasks` needs a Task shader, but this is a {stage} shader"),
            "emitMeshTasks(1, 1, 1)",
        );
    }
}

/// W06
#[test]
fn no_return_in_task() {
    check_valid(&module(&format!(
        "fn helper() {{ if un.x == 0 {{ return; }} wg = 1; }}
        {TASK} fn main() {{ helper(); {EMIT} }}"
    )));

    for body in [
        "if un.x == 0 { return; }",
        "loop { if un.x == 0 { return; } }",
        "loop { switch un.x { default { return; } } }",
        "{ return; }",
    ] {
        check_invalid(&task(&format!("{body} {EMIT}")), TASK_RETURN, "return;");
    }
    check_invalid(
        &task(&format!("{EMIT} return;")),
        EMIT_NOT_LAST,
        "emitMeshTasks(1, 1, 1)",
    );
}

/// W09
#[test]
fn payload_type() {
    let source = |ty: &str| {
        module(&format!(
            "struct Empty {{ @size(4) a: u32 }}
            struct Atomic {{ a: u32, b: array<atomic<i32>, 2> }}
            struct Runtime {{ a: u32, b: array<u32> }}
            struct Matrix {{ a: u32, b: array<coop_mat8x8<f32, A>, 2> }}
            override N: u32 = 4;
            var<task_payload> late: {ty};
            @task @payload(late) @workgroup_size(1) fn main() {{ {EMIT} }}"
        ))
    };
    for ty in [
        "f16",
        "u32",
        "bool",
        "vec3<bool>",
        "Payload",
        "array<mat4x3<f32>, 3>",
        "array<Payload, 2>",
    ] {
        check_valid(&source(ty));
    }
    for ty in [
        "atomic<u32>",
        "array<atomic<u32>, 4>",
        "Atomic",
        "array<u32>",
        "Runtime",
        "array<u32, N>",
        "texture_2d<f32>",
        "sampler",
        "coop_mat8x8<f32, A>",
        "array<coop_mat8x8<f32, A>, 2>",
        "Matrix",
        "array<Matrix, 2>",
    ] {
        check_invalid(
            &source(ty),
            "The type of a `task_payload` variable must be constructible, so it can't contain \
                atomics, resources, cooperative matrices, or arrays without a constant size",
            &format!("var<task_payload> late: {ty};"),
        );
    }

    let source = |item: &str| module(&format!("var<task_payload> late: S; {item}"));
    check_invalid(&source("struct S {}"), EMPTY_STRUCT, "struct S {}");
    assert!(matches!(
        invalid(&parse(&source("struct S { a: texture_2d<f32> }"))),
        ValidationError::Type {
            source: TypeError::InvalidData(_),
            ..
        }
    ));
}

/// W10
#[test]
fn payload_access() {
    let helpers = "
        fn read() -> u32 { return pl.m[1]; }
        fn read_pointer(p: ptr<task_payload, u32>) -> u32 { return *p; }
        fn write() { if un.x == 1 { pl.n = 1; } }
        fn write_outer() { write(); }
        fn write_pointer(x: u32, p: ptr<task_payload, u32>) { *p = x; }
        fn write_pointer_outer(p: ptr<task_payload, u32>) { write_pointer(1, p); }
    ";
    let task = |body: &str| module(&format!("{helpers} {TASK} fn main() {{ {body} {EMIT} }}"));
    let mesh = |body: &str| {
        module(&format!(
            "{helpers} {MESH} @payload(pl) fn main() {{ {SET} {body} }}"
        ))
    };

    for body in [
        "wg = pl.n;",
        "wg = read();",
        "wg = read_pointer(&pl.n);",
        "let p = &pl; wg = p.m[wg];",
    ] {
        check_valid(&task(body));
        check_valid(&mesh(body));
    }
    for (body, code) in [
        ("pl.n = 5;", "pl.n = 5;"),
        ("pl = Payload();", "pl = Payload();"),
        ("pl.m[wg]++;", "pl.m[wg]++;"),
        ("let p = &pl.m[3]; *p = 5;", "*p = 5;"),
        (
            "loop { continuing { pl.n = 5; break if true; } }",
            "pl.n = 5;",
        ),
        ("write();", "write()"),
        ("write_outer();", "write_outer()"),
        ("write_pointer(1, &pl.n);", "write_pointer(1, &pl.n)"),
        (
            "write_pointer_outer(&pl.m[1]);",
            "write_pointer_outer(&pl.m[1])",
        ),
        ("if un.x == 1 { write_outer(); }", "write_outer()"),
    ] {
        check_valid(&task(body));
        check_invalid(
            &mesh(&format!("wg = pl.n; {body}")),
            "Mesh shaders can't write to the task payload `pl`",
            code.trim_end_matches(';'),
        );
    }
}

/// W11
#[test]
fn one_payload() {
    let helpers = "
        fn read() -> u32 { return other.n; }
        fn read_outer() -> u32 { return read(); }
        fn unused() -> u32 { return other.n; }
    ";
    check_valid(&module(&format!(
        "{helpers} {TASK} fn main() {{ pl.n = 1; {EMIT} }}"
    )));
    let source = |attributes: &str, body: &str| {
        module(&format!("{helpers} {attributes} fn main() {{ {body} }}"))
    };
    for (expression, code) in [
        ("other.m[2]", "other"),
        ("read()", "read()"),
        ("read_outer()", "read_outer()"),
    ] {
        for (attributes, body) in [
            (TASK, format!("wg = pl.n + {expression}; {EMIT}")),
            (MESH, format!("{SET} wg = {expression};")),
            (
                &*format!("{MESH} @payload(pl)"),
                format!("{SET} wg = {expression};"),
            ),
        ] {
            let error = check_invalid(
                &source(attributes, &body),
                &EntryPointError::WrongTaskPayloadUsed.to_string(),
                code,
            );
            assert!(matches!(
                error,
                ValidationError::EntryPoint {
                    source: EntryPointError::WrongTaskPayloadUsed,
                    ..
                }
            ));
        }
    }
    check_invalid(
        &mesh(&format!("{SET} wg = pl.n;")),
        &EntryPointError::WrongTaskPayloadUsed.to_string(),
        "pl",
    );
    for attributes in ["@compute @workgroup_size(1)", "@fragment"] {
        check_parse_error(
            &source(&format!("{attributes} @payload(pl)"), ""),
            "the `@payload` attribute is only allowed on task and mesh shader entry points",
            "payload",
        );
        let source = source(attributes, "let x = pl.n;");
        validator(Capabilities::all())
            .validate(&parse(&source))
            .unwrap_err();
    }
}

/// W13
#[test]
fn topology() {
    let source = |topology: &str| {
        module(&entry_point(
            &format!("@mesh({topology}) @vertices(4, V) @primitives(2) @workgroup_size(1)"),
            SET,
        ))
    };
    let without_points = !Capabilities::MESH_SHADER_POINT_TOPOLOGY;
    for (topology, needs_capability) in [("triangles", false), ("lines", false), ("points", true)] {
        let module = check_valid(&source(topology)).0;
        let result = validator(without_points).validate(&module);
        if needs_capability {
            assert!(matches!(
                result.unwrap_err().into_inner(),
                ValidationError::EntryPoint {
                    source: EntryPointError::UnsupportedCapability(
                        Capabilities::MESH_SHADER_POINT_TOPOLOGY
                    ),
                    ..
                }
            ));
        } else {
            result.unwrap();
        }
    }
}

/// W14
#[test]
fn maximum_counts() {
    let source = |vertices: &str, primitives: &str| {
        module(&format!(
            "const C = 4; const CI = 4i; override O: u32 = 4; override OI: i32 = 4;
            override F: f32 = 4; override B = true;
            @mesh(triangles) @vertices({vertices}, V) @primitives({primitives}) @workgroup_size(1)
            fn main() {{ let x = 4; {SET} }}"
        ))
    };
    for max in ["C", "CI", "O", "OI", "1", "1u", "O * 2 - 1"] {
        check_valid(&source(max, max));
    }
    const POSITIVE: &str = "the maximum number of {} must be greater than 0";
    const INTEGER: &str = "the maximum number of {} must be a `u32` or `i32`";
    for (max, message) in [
        ("0", POSITIVE),
        ("-1", POSITIVE),
        ("C - 4", POSITIVE),
        ("1.5", INTEGER),
        ("F", INTEGER),
        ("B", INTEGER),
        ("un.x", "Unexpected runtime-expression"),
        ("x", "no definition in scope for identifier: `x`"),
    ] {
        for (what, source) in [
            ("vertices", source(max, "1")),
            ("primitives", source("1", max)),
        ] {
            let error = parse_str(&source).unwrap_err();
            assert_eq!(error.message(), message.replace("{}", what));
            let (span, _) = error.labels().next().unwrap();
            let start = source.find(&format!("@{what}(")).unwrap();
            let start = start + source[start..].find(max).unwrap();
            assert_eq!(span.to_range().unwrap().start, start, "{max}");
        }
    }

    // The frontend rejects these, so change the module.
    for is_primitives in [false, true] {
        let what = if is_primitives {
            "primitives"
        } else {
            "vertices"
        };
        let validate = |max, r#override: Option<Expression>| {
            let mut module = check_valid(&source("O", "O")).0;
            let handle =
                r#override.map(|expr| module.global_expressions.append(expr, Span::UNDEFINED));
            let info = module.entry_points[0].mesh_info.as_mut().unwrap();
            if is_primitives {
                (info.max_primitives, info.max_primitives_override) = (max, handle);
            } else {
                (info.max_vertices, info.max_vertices_override) = (max, handle);
            }
            validator(Capabilities::all())
                .validate(&module)
                .map_err(|error| innermost(error.as_inner()))
        };
        let positive = format!("The maximum number of {what} must be greater than 0");
        let integer = format!("The maximum number of {what} must be a `u32` or `i32`");
        validate(1, None).unwrap();
        validate(u32::MAX, None).unwrap();
        assert_eq!(validate(0, None).unwrap_err(), positive);
        for literal in [Literal::U32(1), Literal::I32(1)] {
            validate(0, Some(Expression::Literal(literal))).unwrap();
        }
        for literal in [Literal::U32(0), Literal::I32(0), Literal::I32(-1)] {
            let error = validate(4, Some(Expression::Literal(literal))).unwrap_err();
            assert_eq!(error, positive);
        }
        for literal in [
            Literal::F32(1.0),
            Literal::Bool(true),
            Literal::U64(1),
            Literal::I64(1),
        ] {
            let error = validate(4, Some(Expression::Literal(literal))).unwrap_err();
            assert_eq!(error, integer);
        }
    }
}

/// A maximum that is an expression without any override is resolved as well.
#[test]
fn constant_maximum_expressions() {
    let source = module(&entry_point(MESH, SET));
    for value in [7, 0] {
        for other_entry_point in ["", "@compute @workgroup_size(1) fn second() {}"] {
            let mut module = parse(&format!("{source} {other_entry_point}"));
            assert!(module.overrides.is_empty());
            let info = validator(Capabilities::all()).validate(&module).unwrap();
            let max = module
                .global_expressions
                .append(Expression::Literal(Literal::U32(value)), Span::UNDEFINED);
            let mesh_info = module.entry_points[0].mesh_info.as_mut().unwrap();
            mesh_info.max_vertices_override = Some(max);
            mesh_info.max_primitives_override = Some(max);
            let result = validator(Capabilities::all()).validate(&module);
            assert_eq!(result.is_ok(), value != 0);
            let info = result.unwrap_or(info);

            // Only a value that `process_overrides` has resolved may remain.
            validator(Capabilities::all())
                .validate_resolved_overrides(&module)
                .unwrap_err();
            for entry_point in [None, Some((naga::ShaderStage::Mesh, "main"))] {
                let result = process_overrides(&module, &info, entry_point, &HashMap::new());
                // `process_overrides` doesn't trust the validator here.
                if value == 0 {
                    assert!(matches!(
                        result.unwrap_err(),
                        PipelineConstantError::NegativeMeshOutputMax
                    ));
                    continue;
                }
                let (resolved, _) = result.unwrap();
                let mesh_info = resolved.entry_points[0].mesh_info.as_ref().unwrap();
                assert_eq!((mesh_info.max_vertices, mesh_info.max_primitives), (7, 7));
                assert_eq!(mesh_info.max_vertices_override, None);
                assert_eq!(mesh_info.max_primitives_override, None);
            }
        }
    }
}

/// W15
#[test]
fn vertex_type() {
    let source = |members: &str| {
        module(&format!(
            "struct T {{ {members} }}
            @mesh(triangles) @vertices(4, T) @primitives(2) @workgroup_size(1)
            fn main() {{ {SET} setVertex(0, T()); }}"
        ))
    };
    let position = "@builtin(position) pos: vec4<f32>";
    check_valid(&source(position));
    check_valid(&source(&format!(
        "{position}, @location(3) a: f32, @location(1) @interpolate(flat) b: vec2<i32>"
    )));
    check_valid(&source("@invariant @builtin(position) pos: vec4<f32>"));
    check_valid(&format!(
        "{} @vertex fn vs() -> V {{ return V(); }}",
        mesh(&format!("{SET} setVertex(0, V());"))
    ));

    let cases = [
        (
            "@location(0) a: f32".to_string(),
            "The vertex type of a mesh shader needs a `@builtin(position)` member",
        ),
        (
            format!("{position}, a: f32"),
            "Struct member 1 is missing a binding",
        ),
        (
            format!("{position}, @builtin(cull_primitive) a: bool"),
            "Built-in CullPrimitive can't be a member of the vertex type of a mesh shader",
        ),
        (
            format!("{position}, @builtin(primitive_index) a: u32"),
            "Built-in PrimitiveIndex can't be a member of the vertex type of a mesh shader",
        ),
        (
            format!("{position}, @builtin(frag_depth) a: f32"),
            "Built-in FragDepth can't be a member of the vertex type of a mesh shader",
        ),
        (
            format!("{position}, @builtin(position) a: vec4<f32>"),
            "Built-in Position { invariant: false } is present more than once",
        ),
        (
            format!("{position}, @location(1) a: f32, @location(1) b: f32"),
            "Multiple bindings at location 1 are present",
        ),
        (
            format!("{position}, @location(1) @interpolate(per_primitive) a: f32"),
            "`@interpolate(per_primitive)` can only be used in fragment shader inputs \
                or mesh shader primitive outputs",
        ),
    ];
    for (members, message) in cases {
        check_invalid(
            &source(&members),
            message,
            &format!("struct T {{ {members} }}"),
        );
    }

    for ty in ["u32", "vec4<f32>", "array<V, 2>"] {
        check_parse_error(
            &module(&format!("@mesh(triangles) @primitives(2) @workgroup_size(1) @vertices(4, {ty}) fn main() {{}}")),
            "the vertex type of a mesh shader must be a structure",
            ty,
        );
    }
}

/// W16
#[test]
fn primitive_type() {
    let source = |members: &str| {
        module(&format!(
            "struct T {{ {members} }}
            @mesh(triangles) @vertices(4, V) @primitives(2, T) @workgroup_size(1)
            fn main() {{ {SET} setPrimitive(0, T()); }}"
        ))
    };
    let location = "@location(1) @interpolate(per_primitive) a: f32";
    for members in [
        "@builtin(cull_primitive) cull: bool",
        "@builtin(primitive_index) index: u32",
        location,
        "@builtin(cull_primitive) c: bool, @builtin(primitive_index) i: u32, \
            @location(1) @interpolate(per_primitive) a: vec3<u32>",
    ] {
        check_valid(&source(members));
    }
    check_valid(&module(&entry_point(
        "@mesh(triangles) @vertices(4, V) @primitives(2) @workgroup_size(1)",
        SET,
    )));

    for (members, name) in [
        (
            "@builtin(position) p: vec4<f32>",
            "Position { invariant: false }",
        ),
        ("@builtin(clip_distances) c: array<f32, 2>", "ClipDistances"),
        ("@builtin(frag_depth) f: f32", "FragDepth"),
    ] {
        check_invalid(
            &format!("enable clip_distances; {}", source(members)),
            &format!("Built-in {name} can't be a member of the primitive type of a mesh shader"),
            &format!("struct T {{ {members} }}"),
        );
    }
    let per_primitive = "Non-builtin members of a mesh primitive output struct must be decorated \
        with `@interpolate(per_primitive)`";
    for (members, message) in [
        ("@location(1) a: f32", per_primitive),
        ("@location(1) @interpolate(flat) a: f32", per_primitive),
        (
            "@builtin(cull_primitive) c: u32",
            "Built-in type for CullPrimitive is invalid. \
                Found Scalar(Scalar { kind: Uint, width: 4 })",
        ),
        (
            "@builtin(primitive_index) c: i32",
            "Built-in type for PrimitiveIndex is invalid. \
                Found Scalar(Scalar { kind: Sint, width: 4 })",
        ),
        (
            &*format!("{location}, b: f32"),
            "Struct member 1 is missing a binding",
        ),
        (
            "@builtin(cull_primitive) c: bool, @builtin(cull_primitive) d: bool",
            "Built-in CullPrimitive is present more than once",
        ),
    ] {
        check_invalid(
            &source(members),
            message,
            &format!("struct T {{ {members} }}"),
        );
    }
    check_invalid(&source(""), EMPTY_STRUCT, "struct T {  }");

    check_parse_error(
        &module(&entry_point(
            "@mesh(triangles) @vertices(4, V) @workgroup_size(1) @primitives(2, vec4<f32>)",
            SET,
        )),
        "the primitive type of a mesh shader must be a structure",
        "vec4<f32>",
    );
}

/// W17
#[test]
fn shared_locations() {
    let source = |v: [u32; 2], p: [u32; 2]| {
        module(&format!(
            "struct A {{
                @builtin(position) pos: vec4<f32>,
                @location({}) x: f32,
                @location({}) y: f32,
            }}
            struct B {{
                @location({}) @interpolate(per_primitive) x: f32,
                @location({}) @interpolate(per_primitive) y: f32,
            }}
            @mesh(lines) @vertices(4, A) @primitives(2, B) @workgroup_size(1)
            fn main() {{ {SET} }}",
            v[0], v[1], p[0], p[1]
        ))
    };
    check_valid(&source([0, 2], [1, 3]));
    let source = source([0, 1], [2, 1]);
    let error = validator(Capabilities::all())
        .validate(&parse(&source))
        .unwrap_err();
    assert_eq!(
        innermost(error.as_inner()),
        "The vertex type and the primitive type of a mesh shader both use location 1"
    );
    let labels: Vec<_> = error
        .spans()
        .filter_map(|(span, _)| span.to_range())
        .map(|range| source[range].split(' ').nth(1).unwrap())
        .collect();
    assert!(labels.contains(&"A") && labels.contains(&"B"), "{labels:?}");

    // The locations of one entry point don't affect the next one.
    check_valid(&format!(
        "{}
        @mesh(lines) @vertices(4, V) @primitives(2) @workgroup_size(1) fn second() {{ {SET} }}",
        mesh(SET)
    ));
}

/// W17: vectors of three or four 64-bit components take two locations.
#[test]
fn shared_locations_with_64_bits() {
    let source = |ty: &str, v: [u32; 2], p: u32| {
        format!(
            "enable wgpu_f64;
            enable wgpu_int64;
            enable wgpu_mesh_shader;
            struct A {{
                @builtin(position) pos: vec4<f32>,
                @location({}) @interpolate(flat) x: {ty},
                @location({}) y: f32,
            }}
            struct B {{ @location({p}) @interpolate(per_primitive) x: {ty} }}
            @mesh(lines) @vertices(4, A) @primitives(2, B) @workgroup_size(1)
            fn main() {{ {SET} }}",
            v[0], v[1]
        )
    };
    let both = "The vertex type and the primitive type of a mesh shader both use location";
    for (ty, is_wide) in [
        ("f64", false),
        ("vec2<f64>", false),
        ("vec3<f64>", true),
        ("vec4<f64>", true),
        ("vec3<i64>", true),
        ("vec4<u64>", true),
        ("vec4<u32>", false),
    ] {
        check_valid(&source(ty, [0, 2], 3));
        check_valid(&source(ty, [3, 0], 1));
        // Vulkan rejects the wide types here too, but naga only checks mesh shaders for that.
        check_valid(&format!(
            "enable wgpu_f64;
            enable wgpu_int64;
            struct A {{
                @builtin(position) pos: vec4<f32>,
                @location(0) @interpolate(flat) x: {ty},
                @location(1) y: f32,
            }}
            @vertex fn main() -> A {{ return A(); }}"
        ));
        for (v, p, message) in [
            ([0, 1], 4, "Multiple bindings at location 1 are present"),
            ([1, 2], 4, "Multiple bindings at location 2 are present"),
            ([1, 5], 2, &format!("{both} 2")),
            ([5, 3], 2, &format!("{both} 3")),
        ] {
            let source = source(ty, v, p);
            if is_wide {
                let error = validator(Capabilities::all())
                    .validate(&parse(&source))
                    .unwrap_err();
                assert_eq!(innermost(error.as_inner()), message, "{ty}");
            } else {
                check_valid(&source);
            }
        }
    }
}

/// W18
#[test]
fn set_placement() {
    for body in [
        "wg = 1; setMeshOutputs(3, 1); setVertex(0, V());",
        "if lid == 0 { wg = 1; } setMeshOutputs(3, 1);",
        "loop { if lid == 0 { break; } } setMeshOutputs(3, 1); if lid == 0 { wg = 1; }",
    ] {
        check_valid(&mesh(body));
    }
    check_invalid(&mesh("wg = 1; wg = 2;"), MISSING_SET, "wg = 2");
    check_invalid(
        &mesh("wg = 1; setVertex(0, V());"),
        MISSING_SET,
        "setVertex(0, V())",
    );

    let call = "setMeshOutputs(4, 1)";
    check_invalid(&mesh(&format!("{SET} {call};")), SET_TWICE, call);
    for body in [
        "if true { setMeshOutputs(4, 1); }",
        "if lid == 0 { } else { setMeshOutputs(4, 1); }",
        "{ setMeshOutputs(4, 1); }",
        "loop { setMeshOutputs(4, 1); break; }",
        "loop { continuing { setMeshOutputs(4, 1); break if true; } }",
        "switch 1 { default { setMeshOutputs(4, 1); } }",
    ] {
        check_invalid(&mesh(body), SET_NESTED, call);
        check_invalid(&mesh(&format!("{SET} {body}")), SET_NESTED, call);
    }

    for body in [SET, "", "helper();"] {
        check_invalid(
            &module(&format!(
                "{MESH} fn main() {{ {body} }} fn helper() {{ setMeshOutputs(4, 1); }}"
            )),
            "`setMeshOutputs` can only be called in the body of an entry point, \
                not in another function",
            call,
        );
    }
    for (attributes, stage) in [
        (TASK, "Task"),
        ("@compute @workgroup_size(1)", "Compute"),
        ("@fragment", "Fragment"),
    ] {
        check_invalid(
            &module(&format!("{attributes} fn main() {{ {call}; }}")),
            &format!("`setMeshOutputs` needs a Mesh shader, but this is a {stage} shader"),
            call,
        );
    }
}

/// W19
#[test]
fn return_before_set() {
    for body in [
        "setMeshOutputs(0, 0); return;",
        "setMeshOutputs(3, 1); if lid == 1 { return; } setVertex(0, V());",
        "setMeshOutputs(3, 1); loop { return; }",
    ] {
        check_valid(&mesh(body));
    }
    for body in [
        "if un.x == 0 { return; }",
        "loop { if un.x == 0 { return; } }",
        "loop { loop { return; } }",
        "switch un.x { case 1 { return; } default { } }",
    ] {
        check_invalid(
            &mesh(&format!("{body} {SET}")),
            RETURN_BEFORE_SET,
            "return;",
        );
    }
    // The frontend leaves out code after a top-level `return`.
    let source = mesh(&format!("return; {SET}"));
    let error = validator(Capabilities::all())
        .validate(&parse(&source))
        .unwrap_err();
    let message = innermost(error.as_inner());
    assert!(
        [RETURN_BEFORE_SET, MISSING_SET].contains(&&*message),
        "{message}"
    );
}

/// W20
#[test]
fn setter_before_set() {
    let helpers = "
        fn helper() -> u32 { setVertex(0, V()); return 1; }
        fn outer() -> u32 { if un.x == 0 { return helper(); } return 1; }
        fn primitive() { setPrimitive(0, P()); }
    ";
    let source = |body: &str| module(&format!("{helpers} {MESH} fn main() {{ {body} }}"));
    check_valid(&source(&format!(
        "{SET} let a = helper(); let b = outer(); primitive();"
    )));
    for (body, call, code) in [
        ("setVertex(1, V());", "`setVertex`", "setVertex(1, V())"),
        (
            "setPrimitive(1, P());",
            "`setPrimitive`",
            "setPrimitive(1, P())",
        ),
        (
            "setPrimitiveIndices(1, vec3(0));",
            "`setPrimitiveIndices`",
            "setPrimitiveIndices(1, vec3(0))",
        ),
        (
            "loop { if un.x == 1 { setVertex(1, V()); } }",
            "`setVertex`",
            "setVertex(1, V())",
        ),
        (
            "let a = helper();",
            "`setVertex`, called through `helper`,",
            "helper()",
        ),
        (
            "let a = outer();",
            "`setVertex`, called through `outer`,",
            "outer()",
        ),
        (
            "primitive();",
            "`setPrimitive`, called through `primitive`,",
            "primitive()",
        ),
    ] {
        check_invalid(
            &source(&format!("{body} {SET}")),
            &format!("{call} must come after `setMeshOutputs`"),
            code,
        );
    }
    check_invalid(
        &source("setMeshOutputs(outer(), 1);"),
        "`setVertex`, called through `outer`, must come after `setMeshOutputs`",
        "outer()",
    );
}

/// W21
#[test]
fn set_argument_types() {
    check_valid(&mesh("setMeshOutputs(3, un.x);"));
    for arguments in [
        "3i, 1", "3, 1i", "3f, 1", "3", "3, 1, 1", "-1, 1", "un.xy, 1",
    ] {
        parse_str(&mesh(&format!("setMeshOutputs({arguments});"))).unwrap_err();
    }
}

/// W23
#[test]
fn setter_value_types() {
    let source = |body: &str| {
        module(&format!(
            "struct W {{ @builtin(position) pos: vec4<f32>, @location(0) color: vec4<f32> }}
            alias Same = V;
            fn vertex() -> V {{ return V(); }}
            {MESH} fn main() {{ {SET} {body} }}"
        ))
    };
    for body in [
        "setVertex(0, V()); setPrimitive(0, P()); setPrimitiveIndices(0, vec3(0, 1, 2));",
        "setVertex(0, Same());",
        "setVertex(0, vertex());",
        "var v: V; v.pos = vec4(1); setVertex(0, v);",
        "var v: array<V, 2>; setVertex(0, v[un.x]);",
    ] {
        check_valid(&source(body));
    }
    check_invalid(
        &source("setVertex(0, W());"),
        "`setVertex` sets a vertex of type `W`, but the entry point needs a vertex of type `V`",
        "setVertex(0, W())",
    );
    check_invalid(
        &source("setPrimitive(0, V());"),
        "`setPrimitive` sets a primitive of type `V`, \
            but the entry point needs a primitive of type `P`",
        "setPrimitive(0, V())",
    );
    for (setter, value, ty) in [
        ("setVertex", "1u", "u32"),
        ("setVertex", "vec4(1f)", "vec4<f32>"),
        ("setPrimitive", "true", "bool"),
        ("setPrimitive", "array<V, 2>()", "array<V, 2>"),
    ] {
        check_invalid(
            &source(&format!("{setter}(0, {value});")),
            &format!("`{setter}` needs a structure, but this value has the type `{ty}`"),
            value,
        );
    }
    check_invalid(
        &module(&entry_point(
            "@mesh(triangles) @vertices(4, V) @primitives(2) @workgroup_size(1)",
            &format!("{SET} setPrimitive(0, P());"),
        )),
        "`setPrimitive` sets a primitive of type `P`, but the entry point has no primitive type",
        "setPrimitive(0, P())",
    );
}

const TOPOLOGIES: [(&str, &str, &str); 3] = [
    (
        "triangles",
        "vec3(0, 1, 2)",
        "a `vec3<u32>` with the indices of `triangles`",
    ),
    (
        "lines",
        "vec2(0, 1)",
        "a `vec2<u32>` with the indices of `lines`",
    ),
    ("points", "0", "a `u32` with the index of `points`"),
];

/// W24
#[test]
fn indices_per_topology() {
    for (topology, _, expected) in TOPOLOGIES {
        for (other, value, found) in TOPOLOGIES {
            let call = format!("setPrimitiveIndices(0, {value})");
            let source = module(&entry_point(
                &format!("@mesh({topology}) @vertices(4, V) @primitives(2) @workgroup_size(1)"),
                &format!("{SET} {call};"),
            ));
            if topology == other {
                check_valid(&source);
            } else {
                check_invalid(
                    &source,
                    &format!(
                        "`setPrimitiveIndices` sets {found}, but the entry point needs {expected}"
                    ),
                    &call,
                );
            }
        }
    }
}

/// W25
#[test]
fn shared_helpers() {
    let helpers = "
        struct W { @builtin(position) pos: vec4<f32> }
        struct Q { @builtin(cull_primitive) cull: bool }
        fn vertex() { setVertex(0, V()); }
        fn primitive() { setPrimitive(0, P()); }
        fn indices() { setPrimitiveIndices(0, vec3(0, 1, 2)); }
        fn vertex_outer() { vertex(); }
        fn primitive_outer() { primitive(); }
        fn indices_outer() { indices(); }
    ";
    check_valid(&module(&format!(
        "{helpers}
        @mesh(triangles) @vertices(4, V) @primitives(2, P) @workgroup_size(1)
        fn a() {{ {SET} vertex_outer(); primitive_outer(); indices(); }}
        @mesh(lines) @vertices(64, V) @primitives(7, Q) @workgroup_size(1)
        fn b() {{ {SET} vertex(); vertex_outer(); setPrimitiveIndices(0, vec2(0)); }}
        @mesh(points) @vertices(1, V) @primitives(1) @workgroup_size(1)
        fn c() {{ {SET} vertex(); }}"
    )));

    for suffix in ["", "_outer"] {
        for (helper, setter, attributes, message) in [
            (
                "vertex",
                "setVertex",
                "@mesh(triangles) @vertices(4, W) @primitives(2, P)",
                "a vertex of type `V`, but the entry point needs a vertex of type `W`",
            ),
            (
                "primitive",
                "setPrimitive",
                "@mesh(triangles) @vertices(4, V) @primitives(2, Q)",
                "a primitive of type `P`, but the entry point needs a primitive of type `Q`",
            ),
            (
                "primitive",
                "setPrimitive",
                "@mesh(triangles) @vertices(4, V) @primitives(2)",
                "a primitive of type `P`, but the entry point has no primitive type",
            ),
            (
                "indices",
                "setPrimitiveIndices",
                "@mesh(lines) @vertices(4, V) @primitives(2, P)",
                "a `vec3<u32>` with the indices of `triangles`, \
                    but the entry point needs a `vec2<u32>` with the indices of `lines`",
            ),
        ] {
            let call = format!("{helper}{suffix}()");
            check_invalid(
                &module(&format!(
                    "{helpers} {MESH} fn good() {{ {SET} {call}; }}
                    {attributes} @workgroup_size(1) fn main() {{ {SET} {call}; }}"
                )),
                &format!("`{setter}`, called through `{helper}{suffix}`, sets {message}"),
                &call,
            );
        }
    }
}

/// W26
#[test]
fn unusual_helpers() {
    let items = "struct W { @builtin(position) pos: vec4<f32> } fn helper() { setVertex(0, V()); }";
    check_valid(&module(&format!("{items} fn unused() {{ helper(); }}")));

    // The errors don't depend on whether something calls the helper.
    for (body, message, code) in [
        (
            "setVertex(0, V()); setVertex(0, W());",
            "`setVertex` sets a vertex of type `W`, \
                but an earlier statement in this function sets a vertex of type `V`",
            "setVertex(0, W())",
        ),
        (
            "setVertex(0, W()); if un.x == 1 { helper(); }",
            "`setVertex`, called through `helper`, sets a vertex of type `V`, \
                but an earlier statement in this function sets a vertex of type `W`",
            "helper()",
        ),
        (
            "setPrimitiveIndices(0, 1u); setPrimitiveIndices(0, vec2(1u));",
            "`setPrimitiveIndices` sets a `vec2<u32>` with the indices of `lines`, but an \
                earlier statement in this function sets a `u32` with the index of `points`",
            "setPrimitiveIndices(0, vec2(1u))",
        ),
        (
            "setVertex(0, 1u);",
            "`setVertex` needs a structure, but this value has the type `u32`",
            "1u",
        ),
    ] {
        check_invalid(
            &module(&format!("{items} fn unused() {{ {body} }}")),
            message,
            code,
        );
    }

    for (attributes, stage) in [
        ("@compute @workgroup_size(1)", "Compute"),
        ("@fragment", "Fragment"),
        (TASK, "Task"),
    ] {
        check_invalid(
            &module(&format!(
                "{items} fn outer() {{ helper(); }} {attributes} fn main() {{ outer(); }}"
            )),
            &format!(
                "`setVertex`, called through `outer`, needs a Mesh shader, \
                    but this is a {stage} shader"
            ),
            "outer()",
        );
    }
}

/// W28
#[test]
fn old_syntax() {
    check_valid(&module(&format!(
        "var<workgroup> vertices: array<V, 4>;
        {MESH} fn main(@builtin(local_invocation_index) lid: u32) {{
            vertices[lid] = V();
            workgroupBarrier();
            {SET}
            setVertex(lid, vertices[lid]);
        }}"
    )));

    for item in [
        "struct O { @builtin(vertices) x: array<V, 3> }",
        "struct O { @builtin(primitives) x: array<P, 3> }",
        "struct O { @builtin(vertex_count) x: u32 }",
        "struct O { @builtin(primitive_count) x: u32 }",
        "struct O { @builtin(triangle_indices) x: vec3<u32> }",
        "struct O { @builtin(line_indices) x: vec2<u32> }",
        "struct O { @builtin(point_index) x: u32 }",
        "struct O { @location(0) @per_primitive x: f32 }",
        "@task @payload(pl) @workgroup_size(1) fn f() -> @builtin(mesh_task_size) vec3<u32> {}",
        "@mesh(wg) @workgroup_size(1) fn f() {}",
    ] {
        let source = module(item);
        let error = parse_str(&source).unwrap_err();
        let text = error.emit_to_string(&source);
        println!("{text}");
        let (span, _) = error.labels().next().unwrap();
        assert!(
            span.to_range().unwrap().start > source.len() - item.len(),
            "{text}"
        );
    }
}

/// W29, V01
#[test]
fn built_in_inputs() {
    let source = |attributes: &str, name: &str, ty: &str, body: &str| {
        module(&format!(
            "{attributes} fn main(@builtin({name}) x: {ty}) {{ {body} }}"
        ))
    };
    let mesh_with_payload = format!("{MESH} @payload(pl)");
    let stages = [(TASK, EMIT), (MESH, SET), (&*mesh_with_payload, SET)];
    for (name, ty) in [
        ("local_invocation_id", "vec3<u32>"),
        ("local_invocation_index", "u32"),
        ("global_invocation_id", "vec3<u32>"),
        ("workgroup_id", "vec3<u32>"),
        ("num_workgroups", "vec3<u32>"),
        ("subgroup_size", "u32"),
        ("subgroup_invocation_id", "u32"),
        ("num_subgroups", "u32"),
        ("subgroup_id", "u32"),
    ] {
        for (attributes, body) in stages {
            check_valid(&source(attributes, name, ty, body));
        }
    }
    let invalid = |attributes: &str, name: &str, body: &str, capabilities| {
        let source = source(attributes, name, "u32", body);
        let error = validator(capabilities)
            .validate(&parse(&source))
            .unwrap_err();
        match error.into_inner() {
            ValidationError::EntryPoint {
                source: EntryPointError::Argument(0, error),
                ..
            } => error,
            error => panic!("{error:?}"),
        }
    };
    let all = Capabilities::all();

    check_valid(&source(TASK, "draw_index", "u32", EMIT));
    check_valid(&source(MESH, "draw_index", "u32", SET));
    assert_eq!(
        invalid(&mesh_with_payload, "draw_index", SET, all).to_string(),
        "`draw_index` is not available in a mesh shader with a payload. \
            The task shader can pass it in the payload."
    );

    check_valid(&source(MESH, "view_index", "u32", SET));
    check_valid(&source(&mesh_with_payload, "view_index", "u32", SET));
    check_valid(&source("@fragment", "view_index", "u32", ""));
    assert!(matches!(
        invalid(TASK, "view_index", EMIT, all),
        VaryingError::InvalidBuiltInStage(BuiltIn::ViewIndex)
    ));
    for (attributes, body) in stages {
        assert!(matches!(
            invalid(attributes, "vertex_index", body, all),
            VaryingError::InvalidBuiltInStage(BuiltIn::VertexIndex)
        ));
    }

    for (attributes, name, body, capability) in [
        (TASK, "draw_index", EMIT, Capabilities::DRAW_INDEX),
        (MESH, "draw_index", SET, Capabilities::DRAW_INDEX),
        (MESH, "view_index", SET, Capabilities::MULTIVIEW),
    ] {
        assert!(matches!(
            invalid(attributes, name, body, !capability),
            VaryingError::UnsupportedCapability(found) if found == capability
        ));
    }
    let module = check_valid(&module(&format!(
        "struct T {{ @builtin(primitive_index) i: u32 }}
        @mesh(lines) @vertices(4, V) @primitives(2, T) @workgroup_size(1) fn main() {{ {SET} }}"
    )))
    .0;
    let error = validator(!Capabilities::PRIMITIVE_INDEX)
        .validate(&module)
        .unwrap_err()
        .into_inner();
    assert!(
        matches!(
            error,
            ValidationError::EntryPoint {
                source: EntryPointError::Result(VaryingError::UnsupportedCapability(
                    Capabilities::PRIMITIVE_INDEX
                )),
                ..
            }
        ),
        "{error:?}"
    );
}

/// W30
#[test]
fn fragment_inputs() {
    let fragment = |input: &str| module(&format!("@fragment fn main({input}) {{}}"));
    for ty in ["f32", "u32", "vec4<i32>"] {
        check_valid(&fragment(&format!(
            "@location(0) @interpolate(per_primitive) x: {ty}"
        )));
    }
    check_parse_error(
        &fragment("@location(0) @interpolate(per_primitive, center) x: f32"),
        "`per_primitive` can't be combined with a sampling parameter",
        "center",
    );
    check_parse_error(
        &fragment("@builtin(position) @interpolate(per_primitive) x: vec4<f32>"),
        "input/output binding is not consistent",
        "@builtin(position) @interpolate(per_primitive)",
    );
    for item in [
        "@vertex fn main(@location(0) @interpolate(per_primitive) x: f32)
            -> @builtin(position) vec4<f32> { return vec4(x); }",
        "struct O {
            @builtin(position) p: vec4<f32>,
            @location(0) @interpolate(per_primitive) x: f32,
        }
        @vertex fn main() -> O { return O(); }",
        "@fragment fn main() -> @location(0) @interpolate(per_primitive) vec4<f32> {
            return vec4();
        }",
    ] {
        let error = validator(Capabilities::all())
            .validate(&parse(&module(item)))
            .unwrap_err();
        assert_eq!(
            innermost(error.as_inner()),
            "`@interpolate(per_primitive)` can only be used in fragment shader inputs \
                or mesh shader primitive outputs",
            "{item}"
        );
    }
}

/// W32
#[test]
fn compute_features() {
    let items = "
        var<workgroup> counter: atomic<u32>;
        @group(0) @binding(4) var<storage, read_write> total: atomic<u32>;
        fn derivative() -> f32 { return dpdx(f32(un.x)); }
    ";
    for (attributes, before, after) in [(TASK, "", EMIT), (MESH, SET, "")] {
        let source = |body: &str| {
            module(&format!(
                "{items} {attributes} fn main({INPUTS}) {{ {before} {body} {after} }}"
            ))
        };
        for body in [
            "workgroupBarrier(); storageBarrier();",
            "let x = workgroupUniformLoad(&wg);",
            "atomicAdd(&counter, 1); atomicAdd(&total, 1);",
            "rw[lid] = 1;",
            "let x = subgroupAdd(lid); subgroupBarrier();",
            "let x = textureLoad(tex, vec2(0), 0); let y = textureSampleLevel(tex, sam, vec2(0), 0);",
        ] {
            check_valid(&source(body));
        }
        for (expression, code) in [
            ("dpdx(f32(lid))", "dpdx(f32(lid))"),
            ("fwidth(f32(lid))", "fwidth(f32(lid))"),
            (
                "textureSample(tex, sam, vec2(0))",
                "textureSample(tex, sam, vec2(0))",
            ),
            ("derivative()", "derivative()"),
        ] {
            let error = check_invalid(
                &source(&format!("if un.x == 1 {{ let x = {expression}; }}")),
                &EntryPointError::ForbiddenStageOperations.to_string(),
                code,
            );
            assert!(matches!(
                error,
                ValidationError::EntryPoint {
                    source: EntryPointError::ForbiddenStageOperations,
                    ..
                }
            ));
        }
        if let Ok(module) = parse_str(&source("let x = workgroupUniformLoad(&pl.n);")) {
            validator(Capabilities::all())
                .validate(&module)
                .unwrap_err();
        }
    }
}

/// W33
#[test]
fn code_that_never_ends() {
    for body in ["loop {}", "while true {}", "loop { loop {} }"] {
        check_valid(&task(&format!("{body} {EMIT}")));
        check_valid(&mesh(&format!("{body} {SET}")));
    }
}

/// W34
#[test]
fn quad_operations() {
    let operations = [
        "quadBroadcast(un.x, 1u)",
        "quadSwapX(un.x)",
        "quadSwapY(un.x)",
        "quadSwapDiagonal(un.x)",
    ];
    for operation in operations {
        let source = |attributes: &str, before: &str, expression: &str, after: &str| {
            module(&format!(
                "fn helper() -> u32 {{ return {operation}; }}
                fn outer() -> u32 {{ return helper(); }}
                {attributes} fn main() {{ {before} let x = {expression}; {after} }}"
            ))
        };
        for expression in [operation, "outer()"] {
            for attributes in ["@compute @workgroup_size(4)", "@fragment"] {
                check_valid(&source(attributes, "", expression, ""));
            }
            for (attributes, before, after) in [(TASK, "", EMIT), (MESH, SET, "")] {
                check_invalid(
                    &source(attributes, before, expression, after),
                    &EntryPointError::ForbiddenStageOperations.to_string(),
                    expression,
                );
            }
        }
    }
    for operation in [
        "subgroupBroadcast(un.x, 1u)",
        "subgroupBroadcastFirst(un.x)",
        "subgroupShuffle(un.x, un.y)",
        "subgroupMin(un.x)",
        "subgroupBallot(true)",
        "subgroupAny(true)",
    ] {
        check_valid(&task(&format!("let x = {operation}; {EMIT}")));
        check_valid(&mesh(&format!("{SET} let x = {operation};")));
    }
}

fn ty(module: &Module, name: &str) -> Handle<Type> {
    let (handle, _) = module
        .types
        .iter()
        .find(|&(_, ty)| ty.name.as_deref() == Some(name))
        .unwrap();
    handle
}

fn invalid(module: &Module) -> ValidationError {
    validator(Capabilities::all())
        .validate(module)
        .unwrap_err()
        .into_inner()
}

fn entry_point_error(module: &Module) -> EntryPointError {
    match invalid(module) {
        ValidationError::EntryPoint { source, .. } => source,
        error => panic!("{error:?}"),
    }
}

/// I02
#[test]
fn placement_in_ir() {
    let push = |module: &mut Module, statement| {
        module.entry_points[0]
            .function
            .body
            .push(statement, Span::UNDEFINED);
    };

    let mut module = parse(&task(EMIT));
    push(&mut module, Statement::Return { value: None });
    assert!(matches!(
        entry_point_error(&module),
        EntryPointError::EmitMeshTasksNotLast
    ));

    let mut module = parse(&task(EMIT));
    module.entry_points[0].task_payload = None;
    assert!(matches!(
        entry_point_error(&module),
        EntryPointError::ExpectedTaskPayload
    ));

    // Whatever comes after a terminator is dead code.
    let mut module = parse(&mesh(SET));
    let function = &module.entry_points[0].function;
    let set = function
        .body
        .iter()
        .find(|statement| matches!(statement, Statement::SetMeshOutputs { .. }))
        .unwrap()
        .clone();
    push(&mut module, Statement::Return { value: None });
    validator(Capabilities::all()).validate(&module).unwrap();
    push(&mut module, set.clone());
    assert!(matches!(
        entry_point_error(&module),
        EntryPointError::DuplicateSetMeshOutputs
    ));

    let mut module = parse(&mesh(SET));
    let mut dead = Block::new();
    dead.push(Statement::Break, Span::UNDEFINED);
    dead.push(set, Span::UNDEFINED);
    push(
        &mut module,
        Statement::Loop {
            body: dead,
            continuing: Block::new(),
            break_if: None,
        },
    );
    assert!(matches!(
        entry_point_error(&module),
        EntryPointError::SetMeshOutputsNotTopLevel
    ));

    // `Kill` belongs to fragment shaders.
    for source in [task(EMIT), mesh(SET)] {
        let mut module = parse(&source);
        let mut body = Block::new();
        let accept = Block::from_vec(vec![Statement::Kill]);
        let condition = module.entry_points[0]
            .function
            .expressions
            .append(Expression::Literal(Literal::Bool(true)), Span::UNDEFINED);
        body.push(
            Statement::If {
                condition,
                accept,
                reject: Block::new(),
            },
            Span::UNDEFINED,
        );
        body.extend_block(core::mem::take(&mut module.entry_points[0].function.body));
        module.entry_points[0].function.body = body;
        assert!(matches!(
            entry_point_error(&module),
            EntryPointError::ForbiddenStageOperations
        ));
    }

    let mut module = parse(&mesh(SET));
    module.entry_points[0].function.body = Block::new();
    assert!(matches!(
        entry_point_error(&module),
        EntryPointError::MissingSetMeshOutputs
    ));
}

/// I03
#[test]
fn setter_requirements() {
    let (module, info) = check_valid(&module(
        "fn none() {}
        fn vertex() { setVertex(0, V()); }
        fn primitive() { setPrimitive(0, P()); }
        fn triangles() { setPrimitiveIndices(0, vec3(0, 1, 2)); }
        fn lines() { setPrimitiveIndices(0, vec2(0, 1)); }
        fn points() { loop { continuing { setPrimitiveIndices(0, 1); break if true; } } }
        fn all() { setVertex(0, V()); setPrimitive(0, P()); setPrimitiveIndices(0, vec3(0)); }
        fn calls() { vertex(); if un.x == 1 { triangles(); } none(); }
        fn calls_all() { calls(); primitive(); }",
    ));
    let vertex_type = Some(ty(&module, "V"));
    let primitive_type = Some(ty(&module, "P"));
    let triangles = Some(MeshOutputTopology::Triangles);
    let expected = [
        ("none", None, None, None),
        ("vertex", vertex_type, None, None),
        ("primitive", None, primitive_type, None),
        ("triangles", None, None, triangles),
        ("lines", None, None, Some(MeshOutputTopology::Lines)),
        ("points", None, None, Some(MeshOutputTopology::Points)),
        ("all", vertex_type, primitive_type, triangles),
        ("calls", vertex_type, None, triangles),
        ("calls_all", vertex_type, primitive_type, triangles),
    ];
    for (name, vertex_type, primitive_type, topology) in expected {
        let (handle, _) = module
            .functions
            .iter()
            .find(|(_, function)| function.name.as_deref() == Some(name))
            .unwrap();
        let setters = MeshSetterUse {
            vertex_type,
            primitive_type,
            topology,
        };
        assert_eq!(info[handle].mesh_setters, setters, "{name}");
        assert_eq!(setters.is_empty(), name == "none");
    }
}

/// I19
#[test]
fn built_ins_without_a_wgsl_name() {
    let with_built_in = |struct_name: &str, built_in, array_size: Option<u32>| {
        let mut module = parse(&mesh(SET));
        let f32_type = module.types.insert(
            Type {
                name: None,
                inner: TypeInner::Scalar(naga::Scalar::F32),
            },
            Span::UNDEFINED,
        );
        let member_type = match array_size {
            Some(size) => module.types.insert(
                Type {
                    name: None,
                    inner: TypeInner::Array {
                        base: f32_type,
                        size: naga::ArraySize::Constant(size.try_into().unwrap()),
                        stride: 4,
                    },
                },
                Span::UNDEFINED,
            ),
            None => f32_type,
        };
        let mut new_type = module.types[ty(&module, struct_name)].clone();
        new_type.name = Some("New".into());
        let TypeInner::Struct { members, span } = &mut new_type.inner else {
            unreachable!()
        };
        members.push(naga::StructMember {
            name: Some("extra".into()),
            ty: member_type,
            binding: Some(naga::Binding::BuiltIn(built_in)),
            offset: *span,
        });
        *span += 16;
        let new_type = module.types.insert(new_type, Span::UNDEFINED);
        let mesh_info = module.entry_points[0].mesh_info.as_mut().unwrap();
        if struct_name == "V" {
            mesh_info.vertex_output_type = new_type;
        } else {
            mesh_info.primitive_output_type = Some(new_type);
        }
        validator(Capabilities::all())
            .validate(&module)
            .map_err(|error| innermost(error.as_inner()))
    };
    with_built_in("V", BuiltIn::CullDistance, Some(2)).unwrap();
    with_built_in("V", BuiltIn::ClipDistances, Some(2)).unwrap();
    for (struct_name, built_in, size) in [
        ("V", BuiltIn::PointSize, None),
        ("P", BuiltIn::PointSize, None),
        ("P", BuiltIn::CullDistance, Some(2)),
        ("P", BuiltIn::ClipDistances, Some(2)),
    ] {
        let output = if struct_name == "V" {
            "vertex"
        } else {
            "primitive"
        };
        assert_eq!(
            with_built_in(struct_name, built_in, size).unwrap_err(),
            format!(
                "Built-in {built_in:?} can't be a member of the {output} type of a mesh shader"
            )
        );
    }
}

/// `mesh_info` can name any type, and so can a value.
#[test]
fn output_types_in_ir() {
    let mut module = parse(&mesh(SET));
    let u32_type = module
        .types
        .iter()
        .find(|&(_, ty)| ty.inner == TypeInner::Scalar(naga::Scalar::U32))
        .unwrap()
        .0;
    let mesh_info = module.entry_points[0].mesh_info.as_mut().unwrap();
    let vertex_type = core::mem::replace(&mut mesh_info.vertex_output_type, u32_type);
    assert_eq!(
        entry_point_error(&module).to_string(),
        "The vertex type of a mesh shader must be a structure, but it is `u32`"
    );
    let mesh_info = module.entry_points[0].mesh_info.as_mut().unwrap();
    mesh_info.vertex_output_type = vertex_type;
    mesh_info.primitive_output_type = Some(u32_type);
    assert_eq!(
        entry_point_error(&module).to_string(),
        "The primitive type of a mesh shader must be a structure, but it is `u32`"
    );
}

/// A call with too many arguments is an error, and not a panic.
#[test]
fn too_many_arguments() {
    let source = module(&format!(
        "fn helper() {{}} {MESH} @payload(pl) fn main() {{ {SET} helper(); }}"
    ));
    let mut module = parse(&source);
    let function = &mut module.entry_points[0].function;
    let payload = module
        .global_variables
        .iter()
        .find(|(_, var)| var.name.as_deref() == Some("pl"))
        .unwrap()
        .0;
    let pointer = function
        .expressions
        .append(Expression::GlobalVariable(payload), Span::UNDEFINED);
    for statement in function.body.iter_mut() {
        if let Statement::Call { arguments, .. } = statement {
            arguments.push(pointer);
        }
    }
    assert!(matches!(
        entry_point_error(&module),
        EntryPointError::Function(FunctionError::InvalidCall { .. })
    ));
    for flags in [ValidationFlags::empty(), !ValidationFlags::BLOCKS] {
        let _ = Validator::new(flags, Capabilities::all()).validate(&module);
    }
}

/// If nested blocks or repeated calls took exponential time, this would never end.
#[test]
fn deep_modules() {
    let mut functions = String::from("fn helper0() { setVertex(0, V()); }");
    for i in 1..200 {
        let call = format!("helper{}();", i - 1);
        functions += &format!("fn helper{i}() {{ {call} {call} {call} }}\n");
    }
    check_valid(&module(&format!(
        "{functions} {MESH} fn main() {{ {SET} helper199(); }}"
    )));
    check_invalid(
        &module(&format!(
            "{functions} {MESH} fn main() {{ helper199(); {SET} }}"
        )),
        "`setVertex`, called through `helper199`, must come after `setMeshOutputs`",
        "helper199()",
    );

    let depth = 20;
    let nested = |inner: &str| {
        format!(
            "{} {inner} {}",
            "if true { ".repeat(depth),
            "}".repeat(depth)
        )
    };
    check_valid(&mesh(&format!("{} {SET}", nested("wg = 1;"))));
    check_invalid(&mesh(&nested(SET)), SET_NESTED, "setMeshOutputs(3, 1)");
    check_invalid(
        &task(&nested(EMIT)),
        EMIT_NOT_LAST,
        "emitMeshTasks(1, 1, 1)",
    );
}

/// Without `ValidationFlags::BLOCKS`, nothing looks at the statements.
#[test]
fn without_block_validation() {
    for source in [task(""), mesh("")] {
        Validator::new(!ValidationFlags::BLOCKS, Capabilities::all())
            .validate(&parse(&source))
            .unwrap();
    }
}

/// I01
#[test]
fn setter_values_in_ir() {
    let mut module = parse(&mesh(&format!("{SET} setVertex(0, V());")));
    let function = &mut module.entry_points[0].function;
    let value = function
        .expressions
        .append(Expression::Literal(Literal::F32(0.0)), Span::UNDEFINED);
    for statement in function.body.iter_mut() {
        if let Statement::SetMeshVertex { value: old, .. } = statement {
            *old = value;
        }
    }
    let error = entry_point_error(&module);
    assert!(
        matches!(
            error,
            EntryPointError::Function(FunctionError::MeshStatement(
                MeshStatementError::ValueNotStruct { .. }
            ))
        ),
        "{error:?}"
    );
}
