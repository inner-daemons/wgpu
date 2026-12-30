//! Tests for task and mesh shaders in WGSL, both ways.

#![cfg(feature = "wgsl-in")]

use naga::{
    front::wgsl::parse_str,
    valid::{Capabilities, ValidationFlags, Validator},
    Module,
};

const PRELUDE: &str = "
    enable wgpu_mesh_shader;

    struct V {
        @builtin(position) position: vec4<f32>,
        @location(0) color: vec4<f32>,
    }
    struct P {
        @builtin(cull_primitive) cull: bool,
        @location(1) @interpolate(per_primitive) tint: vec4<f32>,
    }

    var<task_payload> payload: vec4<u32>;
    var<workgroup> shared_count: u32;
    @group(0) @binding(0) var<uniform> un: vec4<u32>;
    override N: u32 = 3;
    override F: f32 = 3;
    const C = 4;
    const BIG = 5000000000;
";

const TASK: &str = "@task @payload(payload) @workgroup_size(4)";
const MESH: &str = "@mesh(triangles) @vertices(4, V) @primitives(2, P) @workgroup_size(4)";
const EMIT: &str = "emitMeshTasks(1, 1, 1);";
const SET: &str = "setMeshOutputs(3, 1);";

/// An entry point, which can use the declarations of `PRELUDE`.
fn entry_point(attributes: &str, body: &str) -> String {
    format!(
        "{PRELUDE}
        {attributes}
        fn main(@builtin(local_invocation_index) lid: u32) {{ {body} }}"
    )
}

fn task(body: &str) -> String {
    entry_point(TASK, body)
}

/// A mesh shader, which calls `setMeshOutputs` before `body`.
fn mesh(body: &str) -> String {
    entry_point(MESH, &format!("{SET} {body}"))
}

#[track_caller]
fn check_valid(source: &str) -> Module {
    let module =
        parse_str(source).unwrap_or_else(|error| panic!("{}", error.emit_to_string(source)));
    if let Err(error) =
        Validator::new(ValidationFlags::all(), Capabilities::all()).validate(&module)
    {
        panic!("{}", error.emit_to_string(source));
    }
    module
}

/// Check the message of an error, and which part of `source` it points at.
///
/// `code` must be the last thing in `source` with that text.
#[track_caller]
fn check_error(source: &str, message: &str, code: &str) {
    let error = match parse_str(source) {
        Ok(_) => panic!("this should be an error:\n{source}"),
        Err(error) => error,
    };
    let text = error.emit_to_string(source);
    assert_eq!(error.message(), message, "{text}");
    let (span, _) = error.labels().next().unwrap();
    let start = source.rfind(code).unwrap();
    assert_eq!(span.to_range(), Some(start..start + code.len()), "{text}");
}

#[track_caller]
fn check_note(source: &str, note: &str) {
    let error = parse_str(source).unwrap_err();
    assert_eq!(error.notes().collect::<Vec<_>>(), [note]);
}

/// Every order of `items`, each joined with spaces.
fn permutations(items: &[&str]) -> Vec<String> {
    if items.is_empty() {
        return vec![String::new()];
    }
    let mut results = vec![];
    for (i, item) in items.iter().enumerate() {
        let mut rest = items.to_vec();
        rest.remove(i);
        for tail in permutations(&rest) {
            results.push(format!("{item} {tail}"));
        }
    }
    results
}

#[test]
fn extension_required() {
    let message = "the `wgpu_mesh_shader` enable extension is not enabled";
    for (source, code) in [
        ("@task @workgroup_size(1) fn f() {}", "task"),
        ("@mesh(triangles) fn f() {}", "mesh"),
        ("@vertices(3, V) fn f() {}", "vertices"),
        ("@primitives(1) fn f() {}", "primitives"),
        ("@payload(x) fn f() {}", "payload"),
        ("var<task_payload> x: u32;", "task_payload"),
        ("fn f(x: ptr<task_payload, u32>) {}", "task_payload"),
        (
            "struct S { @location(0) @interpolate(per_primitive) x: f32 }",
            "per_primitive",
        ),
        (
            "struct S { @builtin(cull_primitive) x: bool }",
            "cull_primitive",
        ),
    ] {
        check_error(source, message, code);
    }

    // These built-ins have their own extensions.
    for name in ["primitive_index", "draw_index"] {
        for attribute in ["@fragment", TASK, MESH] {
            check_error(
                &format!("{PRELUDE} {attribute} fn f(@builtin({name}) x: u32) {{}}"),
                &format!("the `{name}` enable extension is not enabled"),
                name,
            );
        }
        check_error(
            &format!("{PRELUDE} struct Q {{ @builtin({name}) x: u32 }}"),
            &format!("the `{name}` enable extension is not enabled"),
            name,
        );
    }
}

const FUNCTIONS: [(&str, &str); 5] = [
    ("emitMeshTasks", "1, 1, 1"),
    ("setMeshOutputs", "3, 1"),
    ("setVertex", "0, V()"),
    ("setPrimitive", "0, P()"),
    ("setPrimitiveIndices", "0, vec3(0, 1, 2)"),
];

#[test]
fn names_stay_usable() {
    for (name, _) in FUNCTIONS {
        for prelude in ["", PRELUDE] {
            let source = format!(
                "{prelude}
                fn {name}(x: i32) -> i32 {{ return x; }}
                fn f() -> i32 {{ return {name}(1i); }}"
            );
            let module = check_valid(&source);
            assert_eq!(module.functions.iter().count(), 2);
        }

        check_error(
            &format!("fn f() {{ {name}(1); }}"),
            "the `wgpu_mesh_shader` enable extension is not enabled",
            name,
        );
        check_error(
            &format!("{PRELUDE} fn f() {{ let {name} = 1; {name}(1); }}"),
            "local declaration cannot be called",
            name,
        );
    }
}

#[test]
fn task_attributes() {
    for attributes in permutations(&["@task", "@payload(payload)", "@workgroup_size(4)"]) {
        let module = check_valid(&entry_point(&attributes, EMIT));
        let entry_point = &module.entry_points[0];
        assert_eq!(entry_point.stage, naga::ShaderStage::Task);
        assert_eq!(entry_point.workgroup_size, [4, 1, 1]);
        let payload = &module.global_variables[entry_point.task_payload.unwrap()];
        assert_eq!(payload.name.as_deref(), Some("payload"));
    }

    check_error(
        &entry_point("@task @payload(payload)", EMIT),
        "task shader entry points need a `@workgroup_size` attribute",
        "main",
    );
    check_error(
        &entry_point("@task @workgroup_size(4)", EMIT),
        "task shader entry points need a `@payload` attribute",
        "main",
    );
    check_error(
        &format!("{PRELUDE} {TASK} fn main() -> vec3<u32> {{ return vec3(1u); }}"),
        "task shader entry points can't return a value; use `emitMeshTasks`",
        "vec3<u32>",
    );
    for attribute in ["@payload(payload)", "@workgroup_size(4)"] {
        check_repeated(TASK, attribute);
    }
}

#[track_caller]
fn check_repeated(attributes: &str, attribute: &str) {
    let source = entry_point(&format!("{attributes} {attribute}"), "");
    let name = attribute[1..].split('(').next().unwrap();
    let error = parse_str(&source).unwrap_err();
    assert_eq!(error.message(), format!("repeated attribute: `{name}`"));
    let (span, _) = error.labels().next().unwrap();
    let start = source.rfind(attribute).unwrap() + 1;
    assert_eq!(span.to_range(), Some(start..start + name.len()));
}

#[test]
fn payload_attribute() {
    // The variable can come after the function.
    check_valid(&format!(
        "{PRELUDE}
        @task @payload(late) @workgroup_size(4) fn main() {{ {EMIT} }}
        var<task_payload> late: u32;"
    ));
    check_valid(&entry_point(&format!("{MESH} @payload(payload)"), SET));

    for name in ["shared_count", "un", "V", "N", "C"] {
        for attributes in ["@task", "@mesh(triangles) @vertices(4, V) @primitives(2)"] {
            check_error(
                &entry_point(
                    &format!("{attributes} @workgroup_size(4) @payload({name})"),
                    EMIT,
                ),
                &format!("`{name}` is not a variable in the `task_payload` address space"),
                name,
            );
        }
    }
    check_error(
        &entry_point("@task @workgroup_size(4) @payload(nope)", EMIT),
        "no definition in scope for identifier: `nope`",
        "nope",
    );
}

#[test]
fn mesh_attributes() {
    let attributes = [
        ("@mesh(triangles)", ""),
        ("@vertices(4, V)", "V"),
        ("@primitives(2, P)", "P"),
        ("@workgroup_size(4)", ""),
        ("@payload(payload)", ""),
    ];
    let all: Vec<_> = attributes.iter().map(|&(attribute, _)| attribute).collect();
    for attributes in permutations(&all) {
        let module = check_valid(&entry_point(&attributes, SET));
        let entry_point = &module.entry_points[0];
        assert_eq!(entry_point.stage, naga::ShaderStage::Mesh);
        assert_eq!(entry_point.workgroup_size, [4, 1, 1]);
        assert!(entry_point.task_payload.is_some());
        let info = entry_point.mesh_info.as_ref().unwrap();
        let name = |ty| module.types[ty].name.as_deref();
        assert_eq!(info.topology, naga::MeshOutputTopology::Triangles);
        assert_eq!((info.max_vertices, info.max_primitives), (4, 2));
        assert_eq!(name(info.vertex_output_type), Some("V"));
        assert_eq!(name(info.primitive_output_type.unwrap()), Some("P"));
    }

    for name in ["vertices", "primitives", "workgroup_size"] {
        let mut some = all.clone();
        some.retain(|attribute| !attribute.starts_with(&format!("@{name}")));
        check_error(
            &entry_point(&some.join(" "), SET),
            &format!("mesh shader entry points need a `@{name}` attribute"),
            "main",
        );
    }
    for attribute in [
        "@mesh(triangles)",
        "@mesh(lines)",
        "@vertices(4, V)",
        "@primitives(2, P)",
        "@workgroup_size(4)",
    ] {
        check_repeated(MESH, attribute);
    }

    check_error(
        &format!("{PRELUDE} {MESH} fn main() -> V {{ {SET} }}"),
        "mesh shader entry points can't return a value; use `setVertex` and `setPrimitive`",
        "V",
    );
}

#[test]
fn mesh_topology() {
    for (name, topology) in [
        ("triangles", naga::MeshOutputTopology::Triangles),
        ("lines", naga::MeshOutputTopology::Lines),
        ("points", naga::MeshOutputTopology::Points),
    ] {
        let module = check_valid(&entry_point(
            &format!("@mesh({name}) @vertices(4, V) @primitives(2, P) @workgroup_size(4)"),
            SET,
        ));
        let info = module.entry_points[0].mesh_info.as_ref().unwrap();
        assert_eq!(info.topology, topology);
    }

    check_error(
        &entry_point("@mesh(quads)", SET),
        "unknown mesh topology `quads`; expected `triangles`, `lines` or `points`",
        "quads",
    );
    for (attribute, found) in [("@mesh", "fn"), ("@mesh()", ")"), ("@mesh(3)", "3")] {
        let source = entry_point(attribute, SET);
        let error = parse_str(&source).unwrap_err();
        let expected = if found == "fn" { "`(`" } else { "identifier" };
        assert_eq!(
            error.message(),
            format!("expected {expected}, found {found:?}")
        );
    }
}

#[test]
fn misplaced_attributes() {
    for (attribute, stages) in [
        ("vertices(4, V)", "mesh"),
        ("primitives(2)", "mesh"),
        ("payload(payload)", "task and mesh"),
    ] {
        let name = attribute.split('(').next().unwrap();
        for target in [
            "@fragment fn f() {}",
            "@compute @workgroup_size(1) fn f() {}",
            "fn f() {}",
            "struct S { x: f32 }",
            "var<private> x: f32;",
            "const x = 1;",
        ] {
            check_misplaced(&format!("{PRELUDE} @{attribute} {target}"), name, stages);
        }
        if stages == "mesh" {
            check_misplaced(
                &format!("{PRELUDE} {TASK} @{attribute} fn f() {{ {EMIT} }}"),
                name,
                stages,
            );
        }
    }
}

#[track_caller]
fn check_misplaced(source: &str, name: &str, stages: &str) {
    let error = parse_str(source).unwrap_err();
    let text = error.emit_to_string(source);
    let message =
        format!("the `@{name}` attribute is only allowed on {stages} shader entry points");
    assert_eq!(error.message(), message, "{text}");
    let (span, _) = error.labels().next().unwrap();
    assert_eq!(&source[span.to_range().unwrap()], name, "{text}");
}

#[test]
fn output_maximums() {
    let maximums = |vertices: &str, primitives: &str| {
        let module = check_valid(&entry_point(
            &format!(
                "@mesh(triangles) @vertices({vertices}, V) @primitives({primitives}) @workgroup_size(4)"
            ),
            SET,
        ));
        module.entry_points[0].mesh_info.clone().unwrap()
    };
    for (max, value) in [
        ("5", 5),
        ("5u", 5),
        ("5i", 5),
        ("C", 4),
        ("C * 2 - 1", 7),
        ("select(1, 2, true)", 2),
        ("4294967295", u32::MAX),
        ("BIG - 4999999999", 1),
    ] {
        let info = maximums(max, max);
        assert_eq!((info.max_vertices, info.max_primitives), (value, value));
        assert_eq!(info.max_vertices_override, None);
        assert_eq!(info.max_primitives_override, None);
        assert_eq!(info.primitive_output_type, None);
    }

    let info = maximums("N", "N + 1");
    assert!(info.max_vertices_override.is_some());
    assert!(info.max_primitives_override.is_some());
    let info = maximums("5", "N");
    assert_eq!(info.max_vertices, 5);
    assert_eq!(info.max_vertices_override, None);
    assert!(info.max_primitives_override.is_some());

    for (name, end) in [("vertices", ", V"), ("primitives", "")] {
        let source = |max: &str| {
            let other = match name {
                "vertices" => "@primitives(1)",
                _ => "@vertices(3, V)",
            };
            entry_point(
                &format!("@mesh(triangles) {other} @workgroup_size(4) @{name}({max}{end})"),
                "",
            )
        };
        let positive = format!("the maximum number of {name} must be greater than 0");
        for max in ["0", "0u", "-1", "-1i", "C - C", "C - 5", "-5000000000"] {
            check_error(&source(max), &positive, max);
        }
        let integer = format!("the maximum number of {name} must be a `u32` or `i32`");
        for max in ["1.5", "2f", "F", "true", "vec2(N)"] {
            check_error(&source(max), &integer, max);
        }
        let too_large = format!("the maximum number of {name} doesn't fit in a `u32`");
        for max in ["5000000000", "4294967296", "BIG", "BIG - 1"] {
            check_error(&source(max), &too_large, max);
        }
        // Not known when the pipeline is created.
        for max in ["un.x", "shared_count"] {
            parse_str(&source(max)).unwrap_err();
        }
    }
}

#[test]
fn per_primitive_interpolation() {
    let source =
        |attribute: &str| format!("{PRELUDE} @fragment fn f(@location(0) {attribute} x: f32) {{}}");
    check_valid(&source("@interpolate(per_primitive)"));
    check_valid(&source("@interpolate(per_primitive,)"));
    for sampling in ["center", "centroid", "sample", "first", "either"] {
        check_error(
            &source(&format!("@interpolate(per_primitive, {sampling})")),
            "`per_primitive` can't be combined with a sampling parameter",
            sampling,
        );
    }

    let old = source("@per_primitive");
    check_error(&old, "unknown attribute: `per_primitive`", "per_primitive");
    check_note(&old, "use `@interpolate(per_primitive)`");
}

#[test]
fn emit_mesh_tasks_arguments() {
    for arguments in ["1, un.x, 2u", "un.y, C, N", "0, 0, 0"] {
        check_valid(&task(&format!("emitMeshTasks({arguments});")));
    }

    let mismatch = |found: &str| format!("expected `u32`, found `{found}`");
    for (arguments, message, code) in [
        ("7i, 1, 1", mismatch("i32"), "7i"),
        ("1, i32(lid), 1", mismatch("i32"), "i32(lid)"),
        ("1, 1, 7f", mismatch("f32"), "7f"),
        ("true, 1, 1", mismatch("bool"), "true"),
        (
            "-7, 1, 1",
            "the concrete type `u32` cannot represent the abstract value `-7` accurately".into(),
            "-7",
        ),
        (
            "vec3(1u)",
            "wrong number of arguments: expected 3, found 1".into(),
            "emitMeshTasks",
        ),
        (
            "1, 1",
            "wrong number of arguments: expected 3, found 2".into(),
            "emitMeshTasks",
        ),
        (
            "1, 1, 1, 1",
            "wrong number of arguments: expected 3, found 4".into(),
            "emitMeshTasks",
        ),
        ("un.xyz, 1, 1", mismatch("vec3<u32>"), "un.xyz"),
    ] {
        check_error(
            &task(&format!("emitMeshTasks({arguments});")),
            &message,
            code,
        );
    }
}

/// `const_assert` and `;` leave no statement behind, so they may come last.
#[test]
fn emit_mesh_tasks_before_const_assert() {
    let module = check_valid(&task(&format!("{EMIT} const_assert C == 4; ;")));
    let body = &module.entry_points[0].function.body;
    assert!(
        matches!(body.last(), Some(naga::Statement::EmitMeshTasks { .. })),
        "{body:?}"
    );
}

#[test]
fn setter_index_type() {
    for (name, value) in [
        ("setVertex", "V()"),
        ("setPrimitive", "P()"),
        ("setPrimitiveIndices", "vec3(0, 1, 2)"),
    ] {
        for index in ["0", "0u", "lid", "un.x + 1"] {
            check_valid(&mesh(&format!("{name}({index}, {value});")));
        }
        let mismatch = |found: &str| format!("expected `u32`, found `{found}`");
        for (index, message) in [
            ("i32(lid)", mismatch("i32")),
            ("7i", mismatch("i32")),
            ("-7i", mismatch("i32")),
            ("7f", mismatch("f32")),
            ("un", mismatch("vec4<u32>")),
            (
                "-7",
                "the concrete type `u32` cannot represent the abstract value `-7` accurately"
                    .into(),
            ),
        ] {
            check_error(
                &mesh(&format!("{name}({index}, {value});")),
                &message,
                index,
            );
        }
        for (arguments, count) in [("0".into(), 1), (format!("0, {value}, 1"), 3)] {
            check_error(
                &mesh(&format!("{name}({arguments});")),
                &format!("wrong number of arguments: expected 2, found {count}"),
                name,
            );
        }
    }
}

#[test]
fn primitive_indices_type() {
    for (topology, value, bad) in [
        ("triangles", "vec3(0, 1, 2)", "vec3<i32>(0, 1, 2)"),
        ("triangles", "un.xyz", "un"),
        ("lines", "vec2(0, lid)", "vec2(0, 1i)"),
        ("lines", "vec2<u32>(0, 1)", "vec2(0.0, 1.0)"),
        ("points", "0", "0i"),
        ("points", "lid", "1.5"),
    ] {
        let source = |value: &str| {
            entry_point(
                &format!("@mesh({topology}) @vertices(4, V) @primitives(2) @workgroup_size(4)"),
                &format!("{SET} setPrimitiveIndices(0, {value});"),
            )
        };
        check_valid(&source(value));
        let source = source(bad);
        let error = parse_str(&source).unwrap_err();
        let text = error.emit_to_string(&source);
        assert_eq!(
            error.message(),
            "wrong type passed as argument #2 to `setPrimitiveIndices`"
        );
        let spans: Vec<_> = error
            .labels()
            .map(|(span, _)| &source[span.to_range().unwrap()])
            .collect();
        assert_eq!(spans, ["setPrimitiveIndices", bad], "{text}");
        for allowed in ["vec3<u32>", "vec2<u32>", "u32"] {
            assert!(
                text.contains(&format!("allowed type: {allowed}\n")),
                "{text}"
            );
        }
    }
}

#[test]
fn functions_return_nothing() {
    for (name, arguments) in FUNCTIONS {
        let attributes = if name == "emitMeshTasks" { TASK } else { MESH };
        let call = format!("{name}({arguments})");
        for body in [
            format!("let x = {call};"),
            format!("var x = {call};"),
            format!("_ = {call};"),
            format!("setMeshOutputs({call}, 1);"),
        ] {
            check_error(
                &entry_point(attributes, &body),
                "function does not return any value",
                &call,
            );
        }
        for source in [
            entry_point(attributes, &format!("const x = {call};")),
            format!("{PRELUDE} const x = {call};"),
            format!("{PRELUDE} override x: u32 = {call};"),
        ] {
            check_error(
                &source,
                "this operation is not supported in a const context",
                name,
            );
        }
    }
}

/// Constants that are out of range are not an error.
#[test]
fn large_constants() {
    check_valid(&entry_point(
        MESH,
        "setMeshOutputs(300, 300);
        setVertex(300, V());
        setPrimitive(300, P());
        setPrimitiveIndices(300, vec3(0));
        setPrimitiveIndices(0, vec3(999));",
    ));
}

/// The backend adds underscores to names that end in a digit.
#[cfg(feature = "wgsl-out")]
fn clean(name: &Option<String>) -> String {
    let name = name.as_deref().unwrap_or("unnamed");
    name.trim_end_matches('_').into()
}

/// Replace every handle in `debug` with what `describe` returns for it and the
/// text before it.
#[cfg(feature = "wgsl-out")]
fn replace_handles(debug: &str, mut describe: impl FnMut(&str, usize) -> String) -> String {
    let mut output = String::new();
    let mut rest = debug;
    while let Some(start) = rest.find('[') {
        let (before, tail) = rest.split_at(start);
        let digits = tail[1..].split(']').next().unwrap();
        output.push_str(before);
        if let Ok(index) = digits.parse() {
            output.push_str(&describe(before, index));
            rest = &tail[digits.len() + 2..];
        } else {
            output.push('[');
            rest = &tail[1..];
        }
    }
    output + rest
}

#[cfg(feature = "wgsl-out")]
fn describe_type(module: &Module, index: usize) -> String {
    let (_, ty) = module.types.iter().nth(index).unwrap();
    match ty.inner {
        naga::TypeInner::Struct { .. } => clean(&ty.name),
        ref inner => replace_handles(&format!("{inner:?}"), |_, base| describe_type(module, base)),
    }
}

/// Describes statements and expressions without handles.
#[cfg(feature = "wgsl-out")]
struct Describer<'a> {
    module: &'a Module,
    expressions: &'a naga::Arena<naga::Expression>,
    /// The results of statements, in order.
    results: Vec<usize>,
}

#[cfg(feature = "wgsl-out")]
impl<'a> Describer<'a> {
    fn new(module: &'a Module, expressions: &'a naga::Arena<naga::Expression>) -> Self {
        Self {
            module,
            expressions,
            results: Vec::new(),
        }
    }

    fn expression(&self, index: usize) -> String {
        let (_, expression) = self.expressions.iter().nth(index).unwrap();
        let output = self.operands(&format!("{expression:?}"));
        match self.results.iter().position(|&result| result == index) {
            Some(result) => format!("{output}#{result}"),
            None => output,
        }
    }

    fn operands(&self, debug: &str) -> String {
        let module = self.module;
        replace_handles(debug, |before, index| {
            let is_after = |texts: &[&str]| texts.iter().any(|text| before.ends_with(text));
            if is_after(&["ty: ", "ZeroValue("]) {
                describe_type(module, index)
            } else if is_after(&["function: ", "CallResult("]) {
                clean(&module.functions.iter().nth(index).unwrap().1.name)
            } else if is_after(&["GlobalVariable("]) {
                clean(&module.global_variables.iter().nth(index).unwrap().1.name)
            } else if is_after(&["Constant("]) {
                clean(&module.constants.iter().nth(index).unwrap().1.name)
            } else if is_after(&["Override("]) {
                clean(&module.overrides.iter().nth(index).unwrap().1.name)
            } else if is_after(&["LocalVariable("]) {
                index.to_string()
            } else {
                self.expression(index)
            }
        })
    }

    fn block(&mut self, block: &naga::Block) -> String {
        use naga::Statement as S;
        let mut output = String::new();
        for statement in block {
            output += &match *statement {
                S::Emit(_) => continue,
                S::Block(ref block) => format!("Block {{ {} }}", self.block(block)),
                S::If {
                    condition,
                    ref accept,
                    ref reject,
                } => format!(
                    "If {} {{ {} }} else {{ {} }}",
                    self.expression(condition.index()),
                    self.block(accept),
                    self.block(reject)
                ),
                S::Switch {
                    selector,
                    ref cases,
                } => {
                    let mut output = format!("Switch {}", self.expression(selector.index()));
                    for case in cases {
                        output += &format!(" {:?} {} {{ ", case.value, case.fall_through);
                        output += &self.block(&case.body);
                        output += "}";
                    }
                    output
                }
                S::Loop {
                    ref body,
                    ref continuing,
                    break_if,
                } => format!(
                    "Loop {{ {} }} {{ {} }} {:?}",
                    self.block(body),
                    self.block(continuing),
                    break_if.map(|condition| self.expression(condition.index()))
                ),
                _ => {
                    let debug = format!("{statement:?}");
                    let mut results = Vec::new();
                    replace_handles(&debug, |before, index| {
                        if before.ends_with("result: ") || before.ends_with("result: Some(") {
                            results.push(index);
                        }
                        String::new()
                    });
                    self.results.extend(results);
                    self.operands(&debug)
                }
            };
            output += "\n";
        }
        output
    }
}

#[cfg(feature = "wgsl-out")]
fn describe_function(module: &Module, function: &naga::Function) -> String {
    let mut describer = Describer::new(module, &function.expressions);
    let mut output = String::new();
    for argument in &function.arguments {
        let ty = describe_type(module, argument.ty.index());
        output += &format!("argument {ty} {:?}\n", argument.binding);
    }
    if let Some(ref result) = function.result {
        let ty = describe_type(module, result.ty.index());
        output += &format!("result {ty} {:?}\n", result.binding);
    }
    for (_, variable) in function.local_variables.iter() {
        let ty = describe_type(module, variable.ty.index());
        let init = variable.init.map(|init| describer.expression(init.index()));
        output += &format!("variable {ty} {init:?}\n");
    }
    output + &describer.block(&function.body)
}

/// Everything about `module` that must survive a round trip, without handles.
#[cfg(feature = "wgsl-out")]
fn describe(module: &Module) -> String {
    use core::fmt::Write as _;

    let mut output = String::new();
    let global = Describer::new(module, &module.global_expressions);
    let global = |handle: naga::Handle<naga::Expression>| global.expression(handle.index());
    let type_name = |ty: naga::Handle<naga::Type>| describe_type(module, ty.index());

    for entry_point in &module.entry_points {
        let naga::EntryPoint {
            ref name,
            stage,
            early_depth_test,
            workgroup_size,
            workgroup_size_overrides,
            ref function,
            ref mesh_info,
            task_payload,
            incoming_ray_payload: _,
        } = *entry_point;
        let payload = task_payload.map(|handle| clean(&module.global_variables[handle].name));
        writeln!(
            output,
            "{} {stage:?} {early_depth_test:?} {workgroup_size:?} {:?} {payload:?}",
            name.trim_end_matches('_'),
            workgroup_size_overrides.map(|sizes| sizes.map(|size| size.map(global))),
        )
        .unwrap();
        if let Some(ref info) = *mesh_info {
            writeln!(
                output,
                "{:?} {} {:?} {} {:?} {} {:?}",
                info.topology,
                info.max_vertices,
                info.max_vertices_override.map(global),
                info.max_primitives,
                info.max_primitives_override.map(global),
                type_name(info.vertex_output_type),
                info.primitive_output_type.map(type_name),
            )
            .unwrap();
        }
        output += &describe_function(module, function);
    }
    for (_, function) in module.functions.iter() {
        writeln!(output, "{}", clean(&function.name)).unwrap();
        output += &describe_function(module, function);
    }
    for (_, variable) in module.global_variables.iter() {
        writeln!(
            output,
            "{} {:?} {:?} {} {:?}",
            clean(&variable.name),
            variable.space,
            variable.binding,
            type_name(variable.ty),
            variable.init.map(global),
        )
        .unwrap();
    }
    for (_, constant) in module.constants.iter() {
        let init = global(constant.init);
        writeln!(output, "{} {init}", clean(&constant.name)).unwrap();
    }
    for (_, r#override) in module.overrides.iter() {
        let init = r#override.init.map(global);
        writeln!(output, "{} {init:?}", clean(&r#override.name)).unwrap();
    }
    for (_, ty) in module.types.iter() {
        if let naga::TypeInner::Struct { ref members, span } = ty.inner {
            writeln!(output, "{} {span}", clean(&ty.name)).unwrap();
            for member in members {
                writeln!(
                    output,
                    "{} {} {:?} {}",
                    clean(&member.name),
                    type_name(member.ty),
                    member.binding,
                    member.offset
                )
                .unwrap();
            }
        }
    }
    output
}

/// Replace the numbers in names that end in one, like `_e5` and `i_1_`. Each
/// function has its own, in the order of their first use, because writing a
/// module again makes other names.
#[cfg(feature = "wgsl-out")]
fn normalize(source: &str) -> String {
    let is_other = |c: char| !(c.is_ascii_alphanumeric() || c == '_');
    let mut output = String::new();
    for declaration in source.split_inclusive("\n}\n") {
        let mut names = Vec::new();
        for part in declaration.split_inclusive(is_other) {
            let word = part.trim_end_matches(is_other);
            let base = word.trim_end_matches(|c: char| c.is_ascii_digit() || c == '_');
            if !word[base.len()..].contains('_') && base != "_e" {
                output.push_str(part);
                continue;
            }
            let index = names.iter().position(|&name| name == word);
            let index = index.unwrap_or_else(|| {
                names.push(word);
                names.len() - 1
            });
            output.push_str(&format!("{base}#{index}{}", &part[word.len()..]));
        }
    }
    output
}

#[cfg(feature = "wgsl-out")]
#[track_caller]
fn check_round_trip(source: &str) {
    let write = |module: &Module| {
        let info = Validator::new(ValidationFlags::all(), Capabilities::all())
            .validate(module)
            .unwrap();
        naga::back::wgsl::write_string(module, &info, naga::back::wgsl::WriterFlags::empty())
            .unwrap()
    };
    let module = check_valid(source);
    let source = write(&module);
    let reparsed = check_valid(&source);
    assert_eq!(describe(&module), describe(&reparsed), "{source}");
    assert_eq!(normalize(&source), normalize(&write(&reparsed)));
}

#[cfg(feature = "wgsl-out")]
#[test]
fn round_trip() {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/in/wgsl");
    let mut count = 0;
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        let is_mesh = name.starts_with("mesh-")
            || name == "unrestricted-pointer-parameters-task-payload.wgsl";
        if !is_mesh || !name.ends_with(".wgsl") {
            continue;
        }
        println!("{name}");
        count += 1;

        check_round_trip(&std::fs::read_to_string(&path).unwrap());
    }
    assert_eq!(count, 27);

    // Every operand is different.
    check_round_trip(&task("emitMeshTasks(5, un.x + 6, un.y);"));
    check_round_trip(&entry_point(
        MESH,
        "setMeshOutputs(un.z, 2);
        setVertex(lid + 1, V(vec4(1, 2, 3, 4), vec4(f32(lid))));
        setPrimitive(un.x, P(lid == 3, vec4(5)));
        setPrimitiveIndices(6, vec3(7, lid, 8));",
    ));
}

#[cfg(feature = "wgsl-out")]
#[test]
fn override_expressions_in_attributes() {
    let write = |max: &str, size: &str| {
        let module = check_valid(&entry_point(
            &format!("@mesh(triangles) @vertices({max}, V) @primitives(N) @workgroup_size({size})"),
            SET,
        ));
        let info = Validator::new(ValidationFlags::all(), Capabilities::all())
            .validate(&module)
            .unwrap();
        naga::back::wgsl::write_string(&module, &info, naga::back::wgsl::WriterFlags::empty())
    };

    let source = write("N * 2", "select(N, ~N, N > 3), 2, N").unwrap();
    let attributes = "@vertices((N * 2u), V) @primitives(N) \
        @workgroup_size(select(N, ~(N), (N > 3u)), 2, N)";
    assert!(source.contains(attributes), "{source}");
    check_valid(&source);

    let module = check_valid(&entry_point(
        "@compute @workgroup_size(2, N + 1, N)",
        "shared_count = lid;",
    ));
    let info = Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .unwrap();
    let source =
        naga::back::wgsl::write_string(&module, &info, naga::back::wgsl::WriterFlags::empty())
            .unwrap();
    assert!(
        source.contains("@workgroup_size(2, (N + 1u), N)"),
        "{source}"
    );
    assert_eq!(describe(&module), describe(&check_valid(&source)));

    // The backend can't write a conversion here, but it doesn't panic.
    write("u32(F)", "1").unwrap_err();
}
