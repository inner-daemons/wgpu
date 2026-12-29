//! Tests for the rules for `view_index` in mesh shaders.
//!
//! The IDs belong to the tables in `docs/mesh-shader-rework-tests.md`.

#![cfg(feature = "wgsl-in")]

use naga::valid::{Capabilities, ValidationFlags, Validator};

use super::mesh_shader_validation::{check_valid, innermost, module, parse, validator, MESH, SET};

const ITEMS: &str = "
    enable wgpu_ray_query;
    enable wgpu_binding_array;
";
const GLOBALS: &str = "
    const OFFSETS = array(vec2(0u, 1u), vec2(2u, 3u));
    const CORNERS = array(vec4(0f), vec4(1f), vec4(2f), vec4(3f), vec4(4f), vec4(5f), vec4(6f), vec4(7f));
    struct Immediates { x: mat4x4<f32> }
    var<immediate> immediates: Immediates;
    @group(1) @binding(0) var<uniform> cameras: array<mat4x4<f32>, 2>;
    @group(1) @binding(1) var<storage, read> ro: array<u32, 4>;
    @group(1) @binding(2) var<uniform> corners: array<vec4<f32>, 8>;
    @group(1) @binding(3) var textures: binding_array<texture_2d<f32>, 2>;
    @group(1) @binding(4) var acc: acceleration_structure;
    var<workgroup> wgs: array<u32, 4>;
    var<workgroup> a: atomic<u32>;
    var<private> pr: array<u32, 4>;
";

const COUNT: &str = "can't depend on `view_index`, because it must be the same for all views";
const PRIMITIVES: &str =
    "can't depend on `view_index`, because all views must have the same primitives";

fn vertices() -> String {
    format!("The number of vertices in `setMeshOutputs` {COUNT}")
}

fn output_index(setter: &str) -> String {
    format!("The index in `{setter}` {COUNT}")
}

fn indices() -> String {
    format!("The value in `setPrimitiveIndices` {PRIMITIVES}")
}

fn runs() -> String {
    format!("Whether `setPrimitiveIndices` runs {PRIMITIVES}")
}

fn index(indexed: &str) -> String {
    format!(
        "In a mesh shader, an index into {indexed} can't depend on `view_index`. \
            Only `const` values, buffers, immediates and binding arrays can be indexed with it."
    )
}

fn variable(space: &str) -> String {
    index(&format!("a variable in the `{space}` address space"))
}

fn source_with(helpers: &str, inputs: &str, body: &str) -> String {
    format!(
        "{ITEMS} {}",
        module(&format!(
            "{GLOBALS} {helpers} {MESH} @payload(pl) fn main({inputs}) {{ {body} }}"
        ))
    )
}

/// A mesh shader with `body` after `setMeshOutputs`.
fn source(helpers: &str, body: &str) -> String {
    let inputs = "@builtin(view_index) view: u32, @builtin(local_invocation_index) i: u32";
    source_with(helpers, inputs, &format!("{SET} {body}"))
}

#[track_caller]
fn check_invalid(source: &str, message: &str) {
    let error = match validator(Capabilities::all()).validate(&parse(source)) {
        Ok(_) => panic!("this should be an error:\n{source}"),
        Err(error) => error,
    };
    let text = error.emit_to_string(source);
    assert_eq!(innermost(error.as_inner()), message, "{text}");
}

/// V02
#[test]
fn counts() {
    let inputs = "@builtin(view_index) view: u32, @builtin(local_invocation_index) i: u32";
    let source = |before: &str| {
        source_with(
            "",
            inputs,
            &format!("{before} setMeshOutputs(workgroupUniformLoad(&wg), 1);"),
        )
    };
    check_valid(&source(""));
    check_valid(&source("wg = i; wgs[0] = view;"));
    check_valid(&source(
        "let x = view; if view == 0 { wgs[0] = 1; } wg = 1;",
    ));
    for before in [
        "wg = view;",
        "if view == 0 { wg = 1; }",
        "wg = cameras_index(view);",
    ] {
        let helper = "fn cameras_index(x: u32) -> u32 { return ro[x]; }";
        check_invalid(
            &source(before).replace("struct Payload", &format!("{helper} struct Payload")),
            &vertices(),
        );
    }
    check_invalid(
        &source_with(
            "",
            inputs,
            "wg = view; setMeshOutputs(1, workgroupUniformLoad(&wg));",
        ),
        &format!("The number of primitives in `setMeshOutputs` {COUNT}"),
    );
    // The uniformity analysis runs first.
    check_invalid(
        &source_with("", inputs, "setMeshOutputs(view, 1);"),
        "Argument 0 of `setMeshOutputs` must be a uniform value, \
            but it may be non-uniform because of the built-in value `view_index`",
    );
}

/// V03 and V09
#[test]
fn output_indices() {
    for body in [
        "setVertex(i, V(cameras[view] * CORNERS[i % 8], vec4(f32(view))));",
        "setPrimitive(i, P(view == 1, vec4(f32(view))));",
        "if view == 1 { setVertex(i, V()); setPrimitive(i, P()); }",
        "if view == 1 { return; } setVertex(i, V());",
    ] {
        check_valid(&source("", body));
    }
    for (setter, value) in [
        ("setVertex", "V()"),
        ("setPrimitive", "P()"),
        ("setPrimitiveIndices", "vec3(0, 1, 2)"),
    ] {
        for index in ["view", "i + view", "ro[view]", "select(0u, 1u, view == 1)"] {
            check_invalid(
                &source("", &format!("{setter}({index}, {value});")),
                &output_index(setter),
            );
        }
    }
}

/// V04
#[test]
fn primitive_indices() {
    for body in [
        "setPrimitiveIndices(i, vec3(i, i + 1, i + 2));",
        "if i == 0 { setPrimitiveIndices(i, vec3(pl.n)); }",
        "if view == 0 { wg = 1; } setPrimitiveIndices(0, vec3(0));",
        "if i == 0 { return; } setPrimitiveIndices(0, vec3(0));",
        // Only the first branch ends early.
        "if i == 0 { if view == 0 { return; } } else { setPrimitiveIndices(0, vec3(0)); }",
        "loop { if view == 0 { break; } } setPrimitiveIndices(0, vec3(0));",
    ] {
        check_valid(&source("", body));
    }
    for value in ["vec3(0, 1, view)", "vec3(view)", "vec3(OFFSETS[view], 0)"] {
        check_invalid(
            &source("", &format!("setPrimitiveIndices(0, {value});")),
            &indices(),
        );
    }
    let call = "setPrimitiveIndices(0, vec3(0, 1, 2));";
    for body in [
        "if view == 0 { CALL }",
        "if view == 0 { } else { CALL }",
        "if view == 0 { if i == 0 { CALL } }",
        "switch view { case 0 { CALL } default { } }",
        "if view == 0 { return; } CALL",
        "if i == 0 { if view == 0 { return; } CALL }",
        "if i == 0 { if view == 0 { return; } } CALL",
        "switch un.x { case 0: { if view == 1 { break; } CALL } default: {} }",
        "loop { CALL if view == 1 { break; } }",
        "loop { CALL continuing { break if view == 1; } }",
        "loop { continuing { CALL break if view == 1; } }",
        "loop { if i == 1 { break; } switch un.x { case 0 { if view == 1 { continue; } } default {} } CALL }",
        "loop { if i == 1 { break; } CALL switch un.x { case 0 { if view == 1 { continue; } } default {} } }",
        "loop { if i == 1 { break; } CALL switch un.x { case 0 { if view == 1 { return; } } default {} } }",
        "loop { loop { CALL if i == 1 { break; } } if view == 1 { return; } }",
        "loop { loop { if view == 1 { return; } if i == 1 { break; } } CALL }",
    ] {
        check_invalid(&source("", &body.replace("CALL", call)), &runs());
    }
}

/// V05
#[test]
fn indices_into_variables() {
    let culling = |corners: &str, last: &str| {
        format!(
            "var visible = false;
            for (var c = 0u; c < 8; c++) {{
                let position = cameras[view] * {corners}[c];
                if position.x < 1 {{ visible = true; {last} }}
            }}
            setPrimitive(i, P(visible, vec4()));"
        )
    };
    let local = "var local = CORNERS;";
    for body in [
        "setVertex(i, V(cameras[view][0], vec4()));".to_string(),
        "let x = ro[view];".to_string(),
        "rw[view] = 1;".to_string(),
        "let x = immediates.x[view];".to_string(),
        "let x = textureLoad(textures[view], vec2(0), 0);".to_string(),
        "let x = CORNERS[view];".to_string(),
        "let c = CORNERS; let x = c[view];".to_string(),
        "let c = array(1, 2); let x = c[view];".to_string(),
        "let x = OFFSETS[i][view];".to_string(),
        "let x = OFFSETS[view][i];".to_string(),
        "let row = OFFSETS[i]; let x = row[view];".to_string(),
        "var local = array(1, 2, 3, 4); let x = local[i];".to_string(),
        "let p = &cameras[view]; let x = (*p)[i];".to_string(),
        culling("CORNERS", "break;"),
        culling("corners", "break;"),
        culling("CORNERS", ""),
        format!("{local} {}", culling("local", "")),
    ] {
        check_valid(&source("", &body));
    }
    let value = index("a value that isn't constant");
    for (body, message) in [
        ("let x = wgs[view];", variable("workgroup")),
        ("wgs[view] = 1;", variable("workgroup")),
        ("let x = pr[view];", variable("private")),
        ("pr[view] = 1;", variable("private")),
        (
            "var local = array(1, 2); let x = local[view];",
            variable("function"),
        ),
        (
            "var local = vec4(0f); local[view] = 1.0;",
            variable("function"),
        ),
        ("let x = pl.m[view];", variable("task_payload")),
        ("let p = &pl.m; let x = p[view];", variable("task_payload")),
        (
            "let values = array(i, 2u); let x = values[view];",
            value.clone(),
        ),
        (
            "let camera = cameras[0]; let x = camera[view];",
            value.clone(),
        ),
        ("let x = vec4(i)[view];", value),
        (
            "setVertex(OFFSETS[i][view], V());",
            output_index("setVertex"),
        ),
        (
            "setVertex(OFFSETS[view][i], V());",
            output_index("setVertex"),
        ),
        (
            &format!("{local} {}", culling("local", "break;")),
            variable("function"),
        ),
    ] {
        check_invalid(&source("", body), &message);
    }
}

const RAY: &str = "RayDesc(0, 0xff, 0.0, 1.0, vec3(0.0), vec3(1.0))";
const VIEW_RAY: &str = "RayDesc(0, 0xff, 0.0, 1.0 + f32(view), vec3(0.0), vec3(1.0))";

/// V06
#[test]
fn control_flow() {
    let fixed_query = format!(
        "var rq: ray_query; rayQueryInitialize(&rq, acc, {RAY}); let more = rayQueryProceed(&rq);"
    );
    let switch = "switch un.x { case 0 { if view == 1 { break; } wg = 3; } default {} }";
    for body in [
        "var j = 0u; if view == 1 { wg = 1; } j = 1; setVertex(j, V());".to_string(),
        format!("{switch} var j = 1u; j += i; setVertex(j, V()); setPrimitiveIndices(j, vec3(j));"),
        format!(
            "{fixed_query}
            setVertex(rayQueryGetCommittedIntersection(&rq).kind, V());
            setVertex(u32(more), V());"
        ),
        "atomicCompareExchangeWeak(&a, 1u, 2u); setVertex(atomicLoad(&a), V());".to_string(),
        "let x = view; let y = subgroupAdd(i); setVertex(y, V());".to_string(),
    ] {
        check_valid(&source("", &body));
    }

    let vertex = |body: &str| format!("{body} setVertex(j, V());");
    let query = |ray: &str, before: &str, after: &str, result: &str| {
        format!(
            "var rq: ray_query; {before} rayQueryInitialize(&rq, acc, {ray}); {after}
            let more = rayQueryProceed(&rq);
            setVertex({result}, V());"
        )
    };
    let mut bodies = vec![];
    for body in [
        "var j = 0u; if view == 1 { j = 1; }",
        "var j = 0u; loop { if view == 1 { break; } j++; }",
        "var j = 0u; loop { j++; if view == 1 { break; } }",
        "var j = 0u; loop { j++; continuing { break if view == 1; } }",
        "var j = 0u; while j < view { j++; }",
        "var j = 0u; for (var k = 0u; k < 4; k++) { if view == 1 { continue; } j++; }",
        "var j = 0u; switch un.x { case 0: { if view == 1 { break; } j = 1; } default: {} }",
        "var j = 0u; loop { j++; if j > 4 { break; }
            switch un.x { case 0 { if view == 1 { continue; } } default {} } }",
        "var j = 0u; if view == 1 { return; } j = 1;",
        "var k = view; let j = k;",
        "let j = subgroupAdd(view);",
        "let j = subgroupBroadcastFirst(view);",
        "let j = subgroupBallot(view == 1).x;",
        "let j = atomicAdd(&a, view);",
        "atomicAdd(&a, view); let j = atomicLoad(&a);",
        "atomicStore(&a, view); let j = atomicAdd(&a, 1u);",
        "atomicCompareExchangeWeak(&a, view, 1u); let j = atomicLoad(&a);",
        "atomicCompareExchangeWeak(&a, 1u, view); let j = atomicLoad(&a);",
        "let j = atomicCompareExchangeWeak(&a, view, 1u).old_value;",
        "pr[1] = view; let j = pr[2];",
    ] {
        bodies.push(vertex(body));
    }
    for result in [
        "rayQueryGetCommittedIntersection(&rq).kind",
        "rayQueryGetCandidateIntersection(&rq).kind",
        "u32(rayQueryGetCurrentTMax(&rq))",
        "u32(more)",
    ] {
        bodies.push(query(VIEW_RAY, "", "", result));
        bodies.push(query(RAY, "if view == 1 {", "}", result));
        bodies.push(query(
            RAY,
            "",
            "if view == 1 { rayQueryConfirmIntersection(&rq); }",
            result,
        ));
        bodies.push(query(
            RAY,
            "",
            "rayQueryGenerateIntersection(&rq, f32(view));",
            result,
        ));
    }
    for body in bodies {
        check_invalid(&source("", &body), &output_index("setVertex"));
    }

    // A count through `workgroupUniformLoad`.
    let inputs = "@builtin(view_index) view: u32, @builtin(local_invocation_index) i: u32";
    for before in [
        "switch un.x { case 0: { if view == 1 { break; } wg = 1; } default: {} }",
        "loop { if i == 1 { break; } wg = 1;
            switch un.x { case 0 { if view == 1 { continue; } } default {} } }",
        "atomicAdd(&a, view); wg = atomicLoad(&a);",
    ] {
        let body = format!("{before} setMeshOutputs(workgroupUniformLoad(&wg), 1);");
        check_invalid(&source_with("", inputs, &body), &vertices());
    }
}

/// V07
///
/// naga doesn't allow `rayQueryInitialize` and `rayQueryProceed` through a parameter, so a
/// helper can only read a query.
#[test]
fn functions() {
    let helpers = "
        fn position(view: u32) -> vec4<f32> { return cameras[view][0]; }
        fn offset(x: u32) -> u32 { return x + 1; }
        fn early(x: u32) -> u32 { if x == 1 { return 1; } return 2; }
        fn set_at(x: u32) { setVertex(x, V()); }
        fn set_outer(x: u32) { if un.x == 1 { set_at(x + 1); } }
        fn set_indices() { setPrimitiveIndices(0, vec3(0)); }
        fn set_from(p: ptr<function, u32>) { setVertex(*p, V()); }
        fn set_from_global() { setVertex(wg, V()); }
        fn write(p: ptr<function, u32>, x: u32) { *p = x; }
        fn write_outer(p: ptr<function, u32>, x: u32) { write(p, x); }
        fn write_early(p: ptr<function, u32>, x: u32) { if x == 1 { return; } *p = 1; }
        fn write_one(p: ptr<function, u32>) { *p = 1; }
        fn exchange(p: ptr<workgroup, atomic<u32>>, x: u32) { atomicCompareExchangeWeak(p, x, 1u); }
        fn element(p: ptr<function, array<u32, 4>>, x: u32) -> u32 { return (*p)[x]; }
        fn copy(p: ptr<function, u32>, q: ptr<function, u32>) { *p = *q; }
        fn kind(q: ptr<function, ray_query>) -> u32 {
            return rayQueryGetCommittedIntersection(q).kind;
        }
        ";
    let source = |body: &str| source(helpers, body);
    let query = |ray: &str| {
        format!(
            "var rq: ray_query; rayQueryInitialize(&rq, acc, {ray});
            let more = rayQueryProceed(&rq); setVertex(kind(&rq), V());"
        )
    };
    check_valid(&source(&query(RAY)));
    check_invalid(&source(&query(VIEW_RAY)), &output_index("setVertex"));
    for body in [
        "setVertex(i, V(position(view), vec4()));",
        "setVertex(offset(i), V());",
        "var j: u32; write(&j, i); setVertex(j, V());",
        "var j: u32; if early(view) == 1 { set_at(i); } set_indices();",
        "var j: u32; var k = view; copy(&k, &j); setVertex(j, V());",
        "exchange(&a, i); setVertex(atomicLoad(&a), V());",
    ] {
        check_valid(&source(body));
    }
    let vertex = output_index("setVertex");
    for (body, message) in [
        ("set_at(view);", &vertex),
        ("set_outer(view);", &vertex),
        ("setVertex(offset(view), V());", &vertex),
        ("setVertex(early(view), V());", &vertex),
        ("var j = view; set_from(&j);", &vertex),
        ("wg = view; set_from_global();", &vertex),
        ("var j: u32; write(&j, view); setVertex(j, V());", &vertex),
        (
            "var j: u32; write_outer(&j, view); setVertex(j, V());",
            &vertex,
        ),
        (
            "var j: u32; write_early(&j, view); setVertex(j, V());",
            &vertex,
        ),
        (
            "var j: u32; if view == 1 { write_one(&j); } setVertex(j, V());",
            &vertex,
        ),
        (
            "var j: u32; var k = view; copy(&j, &k); setVertex(j, V());",
            &vertex,
        ),
        (
            "var j: u32; write(&j, view); copy(&j, &j); setVertex(j, V());",
            &vertex,
        ),
        (
            "exchange(&a, view); setVertex(atomicLoad(&a), V());",
            &vertex,
        ),
        ("if view == 1 { set_indices(); }", &runs()),
        ("if early(view) == 1 { set_indices(); }", &runs()),
        (
            "var values: array<u32, 4>; let x = element(&values, view);",
            &variable("function"),
        ),
    ] {
        check_invalid(&source(body), message);
    }
    // The helper is judged by its worst call.
    check_invalid(
        &source("setVertex(offset(i), V()); let x = offset(view);"),
        &vertex,
    );
}

/// V08
#[test]
fn structure_input() {
    let helpers = "
        struct Input {
            @builtin(view_index) view: u32,
            @builtin(local_invocation_index) index: u32,
            @builtin(workgroup_id) wid: vec3<u32>,
        }
        fn index_of(in: Input) -> u32 { return in.index; }
    ";
    let source = |body: &str| source_with(helpers, "in: Input", &format!("{SET} {body}"));
    for body in [
        "setVertex(in.index, V());",
        "setVertex(in.wid.x, V(cameras[in.view][0], vec4()));",
        "setPrimitiveIndices(in.index, in.wid);",
    ] {
        check_valid(&source(body));
    }
    for body in [
        "setVertex(in.view, V());",
        // The members only count separately in the entry point.
        "let copy = in; var j = copy; setVertex(j.index, V());",
        "setVertex(index_of(in), V());",
    ] {
        check_invalid(&source(body), &output_index("setVertex"));
    }
}

/// V10
#[test]
fn no_false_alarm() {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/in/wgsl");
    let mut count = 0;
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if !name.starts_with("mesh-") || !name.ends_with(".wgsl") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let mut module = parse(&source);
        let ty = module.types.insert(
            naga::Type {
                name: None,
                inner: naga::TypeInner::Scalar(naga::Scalar::U32),
            },
            naga::Span::UNDEFINED,
        );
        for ep in module.entry_points.iter_mut() {
            if ep.stage != naga::ShaderStage::Mesh {
                continue;
            }
            // Leave out the entry points that already have one.
            let has_view_index = source.contains("view_index");
            if !has_view_index {
                count += 1;
                ep.function.arguments.push(naga::FunctionArgument {
                    name: None,
                    ty,
                    binding: Some(naga::Binding::BuiltIn(naga::BuiltIn::ViewIndex)),
                });
            }
        }
        if let Err(error) = validator(Capabilities::all()).validate(&module) {
            panic!("{name}: {}", error.emit_to_string(&source));
        }
    }
    assert!(count > 20, "{count}");
}

/// The check has the same flag as the uniformity analysis, and other stages
/// have no rules.
#[test]
fn where_it_applies() {
    let flags = ValidationFlags::all() - ValidationFlags::CONTROL_FLOW_UNIFORMITY;
    Validator::new(flags, Capabilities::all())
        .validate(&parse(&source("", "setVertex(view, V());")))
        .unwrap();
    check_valid(&module(
        "@fragment fn main(@builtin(view_index) view: u32) {
            var values = array(1, 2);
            let x = values[view];
        }",
    ));
    check_valid(&source_with("", "", &format!("{SET} setVertex(wg, V());")));
}

#[test]
fn error_spans() {
    let labels = |helpers: &str, body: &str| {
        let source = source(helpers, body);
        let error = validator(Capabilities::all())
            .validate(&parse(&source))
            .unwrap_err();
        error
            .spans()
            .filter_map(|(span, label)| {
                Some((source[span.to_range()?].to_string(), label.to_string()))
            })
            .collect::<Vec<_>>()
    };
    for (helpers, body, expected) in [
        (
            "",
            "setVertex(i + view, V());",
            &[
                ("setVertex", "must be the same for all views"),
                ("i + view", "this depends on `view_index`"),
                ("view", "`view_index` comes from here"),
            ][..],
        ),
        (
            "",
            "if view == 1 { setPrimitiveIndices(0, vec3(0)); }",
            &[
                ("setPrimitiveIndices", "must be the same for all views"),
                ("view == 1", "control flow depends on this value"),
                ("view", "`view_index` comes from here"),
            ],
        ),
        (
            "fn load() -> u32 { return wg; }",
            "wg = view + 1; setVertex(load(), V());",
            &[
                ("setVertex", "must be the same for all views"),
                ("load()", "this depends on `view_index`"),
                ("wg = view + 1", "this write depends on `view_index`"),
                ("view", "`view_index` comes from here"),
            ],
        ),
        (
            "",
            "let x = wgs[view + 1];",
            &[
                ("wgs[view + 1]", "must be the same for all views"),
                ("view", "`view_index` comes from here"),
            ],
        ),
    ] {
        let labels = labels(helpers, body);
        let labels: Vec<_> = labels.iter().map(|(a, b)| (&**a, &**b)).collect();
        assert_eq!(labels, expected);
    }
}

/// If the check followed every call, or needed one more pass for each step of a
/// chain, this would take very long.
#[test]
fn deep_modules() {
    let mut functions = String::from("fn helper0(p: ptr<function, u32>, x: u32) { *p = x; }");
    for i in 1..200 {
        let call = format!("helper{}(p, x);", i - 1);
        functions +=
            &format!("fn helper{i}(p: ptr<function, u32>, x: u32) {{ {call} {call} {call} }}\n");
    }
    check_valid(&source(
        &functions,
        "var j: u32; helper199(&j, i); setVertex(j, V());",
    ));
    check_invalid(
        &source(
            &functions,
            "var j: u32; helper199(&j, view); setVertex(j, V());",
        ),
        &output_index("setVertex"),
    );

    let count = 1000;
    let variables: String = (0..=count)
        .map(|n| format!("var<private> v{n}: u32;\n"))
        .collect();
    let steps: String = (0..count)
        .map(|n| format!("v{n} = v{};\n", n + 1))
        .collect();
    for (value, is_valid) in [("i", true), ("view", false)] {
        let source = source(
            &variables,
            &format!("loop {{ {steps} v{count} = {value}; if v1 == 1 {{ break; }} }} setVertex(v0, V());"),
        );
        if is_valid {
            check_valid(&source);
        } else {
            check_invalid(&source, &output_index("setVertex"));
        }
    }

    let depth = 12;
    let body = format!(
        "var j = 0u; {} j++; {} setVertex(j, V());",
        "loop { if j > un.x { break; } switch un.y { default { ".repeat(depth),
        "if view == 1 { return; } } } }".repeat(depth)
    );
    check_invalid(&source("", &body), &output_index("setVertex"));
}
