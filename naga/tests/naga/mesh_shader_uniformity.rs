//! Tests for the uniform arguments of `emitMeshTasks` and `setMeshOutputs`.
//!
//! The IDs belong to the tables in `docs/mesh-shader-rework-tests.md`.

#![cfg(feature = "wgsl-in")]

use naga::{
    valid::{Capabilities, ValidationFlags, Validator},
    Block, Expression, Span, Statement,
};

use super::mesh_shader_validation::{check_valid, innermost, module, parse, validator, EMIT, SET};

const TASK: &str = "@task @payload(pl) @workgroup_size(4)";
const MESH: &str = "@mesh(triangles) @vertices(4, V) @primitives(2, P) @workgroup_size(4)";
const INPUTS: &str =
    "@builtin(local_invocation_index) lid: u32, @builtin(workgroup_id) wid: vec3<u32>";
const ITEMS: &str = "
    @group(0) @binding(4) var<storage, read> ro: array<u32, 4>;
    @group(0) @binding(5) var acc: acceleration_structure;
    override O: u32 = 1;
    var<workgroup> wgs: array<u32, 4>;
    var<workgroup> counter: atomic<u32>;
    var<private> private_u32: u32;
";
const LID: &str = "the built-in value `local_invocation_index`";
const GLOBAL: &str = "a load from a mutable module-scope variable";
const PAYLOAD: &str = "a load from the task payload in a task shader";

fn source(attributes: &str, items: &str, inputs: &str, body: &str) -> String {
    format!(
        "enable wgpu_ray_query; {}",
        module(&format!(
            "{ITEMS} {items} {attributes} fn main({inputs}) {{ {body} }}"
        ))
    )
}

/// Every call with `argument` as one of its arguments, with the index of the argument.
fn calls(name: &str, argument: &str) -> Vec<(usize, String)> {
    let count = if name == "emitMeshTasks" { 3 } else { 2 };
    (0..count)
        .map(|index| {
            let arguments: Vec<_> = (0..count)
                .map(|i| if i == index { argument } else { "1" })
                .collect();
            (index, format!("{name}({});", arguments.join(", ")))
        })
        .collect()
}

const STAGES: [(&str, &str); 2] = [(TASK, "emitMeshTasks"), (MESH, "setMeshOutputs")];

struct Case<'a> {
    items: &'a str,
    inputs: &'a str,
    before: &'a str,
    argument: &'a str,
}

const CASE: Case = Case {
    items: "",
    inputs: INPUTS,
    before: "",
    argument: "1",
};

impl Case<'_> {
    #[track_caller]
    fn accepted(&self, attributes: &str, name: &str) {
        for (_, call) in calls(name, self.argument) {
            let body = format!("{} {call}", self.before);
            check_valid(&source(attributes, self.items, self.inputs, &body));
        }
    }

    #[track_caller]
    fn rejected(&self, attributes: &str, name: &str, cause: &str) {
        for (index, call) in calls(name, self.argument) {
            let body = format!("{} {call}", self.before);
            let source = source(attributes, self.items, self.inputs, &body);
            check_invalid(
                &source,
                &format!(
                    "Argument {index} of `{name}` must be a uniform value, \
                        but it may be non-uniform because of {cause}"
                ),
            );
        }
    }

    #[track_caller]
    fn accepted_in_both(&self) {
        for (attributes, name) in STAGES {
            self.accepted(attributes, name);
        }
    }

    #[track_caller]
    fn rejected_in_both(&self, cause: &str) {
        for (attributes, name) in STAGES {
            self.rejected(attributes, name, cause);
        }
    }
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

fn contents_message(function: &str, cause: &str) -> String {
    format!(
        "The value that argument 0 of a call to `{function}` points to must be uniform, \
            but it may be non-uniform because of {cause}"
    )
}

/// U01
#[test]
fn simple_sources() {
    for argument in ["1", "un.x", "ro[0]", "ro[un.x]", "wid.x", "O", "O + wid.y"] {
        Case { argument, ..CASE }.accepted_in_both();
    }
    for (argument, cause) in [
        ("lid", LID),
        ("wid.x + lid", LID),
        ("rw[0]", GLOBAL),
        ("wg", GLOBAL),
        ("private_u32", GLOBAL),
        ("ro[lid]", LID),
        ("atomicLoad(&counter)", GLOBAL),
        (
            "atomicAdd(&counter, 1)",
            "the result of an atomic operation",
        ),
    ] {
        Case { argument, ..CASE }.rejected_in_both(cause);
    }
    let items = "
        @group(0) @binding(6) var<storage, read> ro_items: array<u32>;
        @group(0) @binding(7) var<storage, read_write> rw_items: array<u32>;
    ";
    Case {
        items,
        argument: "arrayLength(&ro_items)",
        ..CASE
    }
    .accepted_in_both();
    Case {
        items,
        argument: "arrayLength(&rw_items)",
        ..CASE
    }
    .rejected_in_both(GLOBAL);
}

/// U02
#[test]
fn workgroup_memory() {
    Case {
        argument: "workgroupUniformLoad(&wg)",
        ..CASE
    }
    .accepted_in_both();
    Case {
        before: "workgroupBarrier(); let n = wg;",
        argument: "n",
        ..CASE
    }
    .rejected_in_both(GLOBAL);
}

const PAYLOAD_HELPERS: &str = "
    fn load() -> u32 { return pl.n; }
    fn load_outer() -> u32 { if load() == 1 { return 2; } return 3; }
    fn load_pointer(p: ptr<task_payload, u32>) -> u32 { return *p; }
    fn load_element(p: ptr<task_payload, array<u32, 4>>, i: u32) -> u32 { return (*p)[i]; }
    fn store(p: ptr<function, u32>) { *p = pl.n; }
    fn store_outer(p: ptr<function, u32>) { store(p); }
    fn store_from(p: ptr<function, u32>, q: ptr<task_payload, u32>) { *p = *q; }
    fn barrier() { if pl.n == 0 { workgroupBarrier(); } }
    fn barrier_outer() { barrier(); }
    fn barrier_pointer(p: ptr<task_payload, u32>) { if *p == 0 { workgroupBarrier(); } }
";

/// U03, U04, U05 and U06
#[test]
fn payload_loads() {
    let mesh = format!("{MESH} @payload(pl)");
    // An entry point of the other stage doesn't change the result.
    let mesh_and_task = format!("{PAYLOAD_HELPERS} {TASK} fn second() {{ {EMIT} }}");
    let task_and_mesh =
        format!("{PAYLOAD_HELPERS} {mesh} fn second() {{ setMeshOutputs(load_outer(), pl.n); }}");
    for (before, argument) in [
        ("", "pl.n"),
        ("", "pl.m[1]"),
        ("", "pl.m[wid.x % 4]"),
        ("let p = &pl.m;", "p[un.x]"),
        ("let copy = pl;", "copy.m[un.x]"),
        ("var copy = pl;", "copy.m[un.x]"),
        ("var n = 1u; if pl.n == 1 { n = 2; }", "n"),
        ("var n = 1u; while n < pl.n { n *= 2; }", "n"),
        ("", "load()"),
        ("", "load_outer()"),
        ("", "load_pointer(&pl.n)"),
        ("", "load_pointer(&pl.m[un.x])"),
        ("", "load_element(&pl.m, 1)"),
        ("var n: u32; store(&n);", "n"),
        ("var n: u32; store_outer(&n);", "n"),
        ("var n: u32; store_from(&n, &pl.m[1]);", "n"),
    ] {
        for items in [PAYLOAD_HELPERS, &mesh_and_task] {
            Case {
                items,
                before,
                argument,
                ..CASE
            }
            .accepted(&mesh, "setMeshOutputs");
        }
        for items in [PAYLOAD_HELPERS, &task_and_mesh] {
            Case {
                items,
                before,
                argument,
                ..CASE
            }
            .rejected(TASK, "emitMeshTasks", PAYLOAD);
        }
    }
    for (before, argument) in [
        ("", "pl.m[lid]"),
        ("let p = &pl.m[lid];", "*p"),
        ("", "load_pointer(&pl.m[lid])"),
        ("", "load_element(&pl.m, lid)"),
        ("var n: u32; store_from(&n, &pl.m[lid]);", "n"),
        ("var n = 0u; if lid == 1 { store(&n); }", "n"),
    ] {
        Case {
            items: PAYLOAD_HELPERS,
            before,
            argument,
            ..CASE
        }
        .rejected(&mesh, "setMeshOutputs", LID);
    }
}

/// U07
#[test]
fn barriers() {
    let mesh = format!("{MESH} @payload(pl)");
    let control_flow = "Uniform control flow is required for `workgroupBarrier`, \
        but control flow may be non-uniform because of";
    let direct = "if pl.n == 0 { workgroupBarrier(); }";
    for body in [
        direct,
        "barrier();",
        "barrier_outer();",
        "barrier_pointer(&pl.n);",
    ] {
        for body in [format!("{body} {SET}"), format!("{SET} {body}")] {
            check_valid(&source(&mesh, PAYLOAD_HELPERS, INPUTS, &body));
        }
        let message = match body.strip_suffix("();") {
            _ if body == direct => format!("{control_flow} {PAYLOAD}"),
            Some(name) => format!(
                "The task payload must be uniform for a call to `{name}`, \
                    but it may be non-uniform because of {PAYLOAD}"
            ),
            None => format!(
                "The task payload must be uniform for a call to `barrier_pointer`, \
                    but it may be non-uniform because of {PAYLOAD}"
            ),
        };
        let body = format!("{body} {EMIT}");
        check_invalid(&source(TASK, PAYLOAD_HELPERS, INPUTS, &body), &message);
    }
    let body = format!("{SET} barrier_pointer(&pl.m[lid]);");
    check_invalid(
        &source(&mesh, PAYLOAD_HELPERS, INPUTS, &body),
        &format!(
            "Argument 0 of a call to `barrier_pointer` must be a uniform value, \
                but it may be non-uniform because of {LID}"
        ),
    );
}

/// U08
#[test]
fn divergence_before_the_call() {
    for (before, argument) in [
        ("if lid == 0 { wg = 1; }", "1"),
        ("if lid == 0 { wg = 1; }", "un.x"),
        ("loop { if lid == 0 { break; } }", "un.x"),
        ("var n = 1u; if lid == 0 { n = 2; } n = 3;", "n"),
        ("var n = 1u; if un.x == 0 { n = 2; }", "n"),
        ("var n = 1u; loop { n++; if n > un.x { break; } }", "n"),
        (
            "var n = 1u; for (var i = 0u; i < un.x; i++) { n += i; }",
            "n",
        ),
    ] {
        Case {
            before,
            argument,
            ..CASE
        }
        .accepted_in_both();
    }
    for before in [
        "var n = 1u; if lid == 0 { n = 2; }",
        "var n = 1u; loop { n++; if n > lid { break; } }",
        "var n = 1u; loop { n++; continuing { break if n > lid; } }",
        "var n = 1u; for (var i = 0u; i < lid; i++) { n += 1; }",
        "var n = 1u; switch lid { case 0 { n = 2; } default {} }",
        "var n = 1u; switch un.x { case 0 { if lid == 0 { break; } n = 2; } default {} }",
        "var n = 1u; loop { if lid == 0 { continue; } n = 2; break; }",
        "var n = array(1u, 2u)[lid];",
        "var a = array(1u, 2u); a[lid] = 3; let n = a[0];",
    ] {
        Case {
            before,
            argument: "n",
            ..CASE
        }
        .rejected_in_both(LID);
    }
}

/// U09
#[test]
fn not_filterable() {
    for (attributes, name) in STAGES {
        for rule in ["derivative_uniformity", "subgroup_uniformity"] {
            let body = format!(
                "{name}(lid, 1{});",
                if name == "emitMeshTasks" { ", 1" } else { "" }
            );
            let message = format!(
                "Argument 0 of `{name}` must be a uniform value, \
                    but it may be non-uniform because of {LID}"
            );
            let filter = format!("diagnostic(off, {rule})");
            let whole_module = source(attributes, "", INPUTS, &body);
            let position = whole_module.find("struct Payload").unwrap();
            let (enables, rest) = whole_module.split_at(position);
            check_invalid(&format!("{enables} {filter}; {rest}"), &message);
            let attributes = format!("@{filter} {attributes}");
            check_invalid(&source(&attributes, "", INPUTS, &body), &message);
        }
    }
}

/// U10
#[test]
fn subgroup_results() {
    for argument in [
        "subgroupBroadcastFirst(wid.x)",
        "subgroupAdd(1u)",
        "subgroupMax(un.x)",
        "subgroupBroadcast(un.x, 1u)",
        "subgroupBallot(true).x",
    ] {
        Case { argument, ..CASE }.rejected_in_both("the result of a subgroup operation");
    }
    Case {
        inputs: "@builtin(subgroup_invocation_id) id: u32",
        argument: "id",
        ..CASE
    }
    .rejected_in_both("the built-in value `subgroup_invocation_id`");
}

/// U11 and U12
#[test]
fn inputs() {
    let items = "
        struct Uniform { @builtin(workgroup_id) wid: vec3<u32>, @builtin(draw_index) draw: u32 }
        struct Mixed {
            @builtin(local_invocation_index) lid: u32,
            @builtin(workgroup_id) wid: vec3<u32>,
            @builtin(draw_index) draw: u32,
        }
    ";
    for (inputs, argument) in [
        ("in: Uniform", "in.wid.x"),
        ("in: Uniform", "ro[in.draw]"),
        ("@builtin(draw_index) draw: u32", "ro[draw]"),
        ("@builtin(num_workgroups) n: vec3<u32>", "n.x"),
    ] {
        Case {
            items,
            inputs,
            argument,
            ..CASE
        }
        .accepted_in_both();
    }
    for argument in ["in.wid.x", "ro[in.draw]", "in.lid"] {
        Case {
            items,
            inputs: "in: Mixed",
            argument,
            ..CASE
        }
        .rejected_in_both(
            "the built-in value `local_invocation_index`, which makes every member of its \
                structure non-uniform. Use a separate parameter for each uniform built-in value.",
        );
    }
}

/// U13
#[test]
fn analysis_turned_off() {
    let flags = ValidationFlags::all() - ValidationFlags::CONTROL_FLOW_UNIFORMITY;
    let validate = |source: &str| {
        Validator::new(flags, Capabilities::all())
            .validate(&parse(source))
            .map_err(|error| innermost(error.as_inner()))
    };
    for (attributes, body) in [
        (TASK, "emitMeshTasks(lid, lid, lid);"),
        (MESH, "setMeshOutputs(lid, lid);"),
    ] {
        validate(&source(attributes, "", INPUTS, body)).unwrap();
        let error = validate(&source(
            attributes,
            "",
            INPUTS,
            &format!("if true {{ {body} }}"),
        ));
        let message = error.unwrap_err();
        assert!(message.contains("body, "), "{message}");
    }
}

/// U14
#[test]
fn error_spans() {
    let labels = |attributes: &str, body: &str| {
        let source = source(attributes, "", INPUTS, body);
        let error = validator(Capabilities::all())
            .validate(&parse(&source))
            .unwrap_err();
        error
            .spans()
            .filter_map(|(span, label)| {
                Some((source[span.to_range()?].to_string(), label.to_string()))
            })
            .filter(|(_, label)| !label.starts_with("naga::"))
            .collect::<Vec<_>>()
    };
    let expected = |labels: &[(&str, &str)]| -> Vec<(String, String)> {
        labels
            .iter()
            .map(|&(code, label)| (code.to_string(), label.to_string()))
            .collect()
    };
    assert_eq!(
        labels(TASK, "emitMeshTasks(1, lid + 2, 1);"),
        expected(&[
            ("emitMeshTasks", "requires a uniform argument"),
            ("lid + 2", "this must be uniform"),
            ("lid", "this value may be non-uniform"),
        ])
    );
    assert_eq!(
        labels(MESH, "setMeshOutputs(lid, 1);"),
        expected(&[
            ("setMeshOutputs", "requires a uniform argument"),
            ("lid", "this value may be non-uniform"),
        ])
    );
    assert_eq!(
        labels(
            MESH,
            "var n = 1u; if lid == 1 { n = 2; } setMeshOutputs(n, 1);"
        ),
        expected(&[
            ("setMeshOutputs", "requires a uniform argument"),
            ("lid == 1", "control flow depends on this value"),
            ("lid", "this value may be non-uniform"),
        ])
    );
}

/// WGSL forbids pointers to the same variable here, but naga doesn't check that.
#[test]
fn aliased_pointers() {
    let items = "
        fn swap(a: ptr<function, u32>, b: ptr<function, u32>, x: u32) -> u32 {
            *b = x;
            let result = *a;
            *b = 0;
            return result;
        }
        fn swap_outer(a: ptr<function, u32>, b: ptr<function, u32>, x: u32) -> u32 {
            return swap(a, b, x);
        }
        fn copy(a: ptr<function, u32>, b: ptr<function, u32>, x: u32) {
            *b = x;
            *a = *a;
            *b = 0;
        }
        fn sum(a: ptr<function, u32>, b: ptr<function, u32>) -> u32 { return *a + *b; }
    ";
    for (before, argument) in [
        ("var a = 1u; var b = 1u;", "swap(&a, &b, lid)"),
        ("var a = 1u; var b = 1u;", "swap_outer(&a, &b, lid)"),
        ("var a = 1u; var b = 1u; copy(&a, &b, lid);", "a"),
        ("var a = 1u;", "sum(&a, &a)"),
    ] {
        Case {
            items,
            before,
            argument,
            ..CASE
        }
        .accepted_in_both();
    }
    for (before, argument, function) in [
        ("var a = 1u;", "swap(&a, &a, lid)", "swap"),
        ("var a = 1u;", "swap_outer(&a, &a, lid)", "swap_outer"),
        ("var a = 1u; copy(&a, &a, lid);", "a", "copy"),
    ] {
        Case {
            items,
            before,
            argument,
            ..CASE
        }
        .rejected_in_both(&format!(
            "a call to `{function}` with several pointers to a variable, or to parts of it, that it writes to"
        ));
    }
}

/// If two pointers alias, what the function writes to a third variable, and
/// what it requires, can depend on the aliased one.
#[test]
fn aliased_pointers_and_other_variables() {
    let items = "
        struct Pair { a: u32, b: u32 }
        alias Ptr = ptr<function, u32>;
        fn copy(a: Ptr, b: Ptr, c: Ptr, v: u32) { *a = v; *c = *b; }
        fn copy_const(a: Ptr, b: Ptr, c: Ptr, v: u32) { *b = 1; *a = v; *c = *b; }
        fn copy_pair(a: ptr<function, Pair>, b: Ptr, c: Ptr, v: u32) { (*a).b = v; *c = *b; }
        fn copy_outer(a: Ptr, b: Ptr, c: Ptr, v: u32) { copy(a, b, c, v); }
        fn copy_twice(a: Ptr, c: Ptr, v: u32) { copy(a, a, c, v); }
        fn copy_local(v: u32) -> u32 { var x = 1u; var y = 1u; copy(&x, &x, &y, v); return y; }
        fn add(a: Ptr, b: Ptr, c: Ptr) { *c = *a + *b; }
        fn read_third(a: Ptr, b: Ptr, c: Ptr, v: u32) { *a = v; *b = *c; }
        fn barrier(a: Ptr, b: Ptr, v: u32) { *a = v; if *b == 1 { workgroupBarrier(); } }
        fn barrier_const(a: Ptr, b: Ptr, v: u32) { *b = 1; *a = v; if *b == 1 { workgroupBarrier(); } }
        fn uniform_load(a: Ptr, b: Ptr, v: u32) -> u32 {
            *b = 1;
            *a = v;
            return workgroupUniformLoad(&wgs[*b]);
        }
        fn barrier_outer(a: Ptr, b: Ptr, v: u32) { barrier_const(a, b, v); }
    ";
    let vars = "var x = 1u; var y = 1u; var z = 1u; var s = Pair(1, 1); var arr = array(1u, 1u);";
    for (before, argument) in [
        ("copy(&x, &y, &z, lid);", "z"),
        ("copy_const(&x, &y, &z, lid);", "y + z"),
        ("copy_pair(&s, &y, &z, lid);", "z"),
        ("copy_outer(&x, &y, &z, lid);", "z"),
        ("add(&x, &x, &z);", "x + z"),
        // Variables that the call can't write to stay uniform.
        ("read_third(&x, &x, &z, lid);", "z"),
        ("copy(&x, &x, &z, lid);", "y"),
        ("copy(&x, &x, &z, lid); x = 1; z = 2;", "x + z"),
        ("barrier(&x, &y, lid);", "y"),
        ("barrier_const(&x, &y, lid);", "y"),
        ("barrier_outer(&x, &y, lid);", "y"),
        ("", "uniform_load(&x, &y, lid)"),
    ] {
        let before = &format!("{vars} {before}");
        Case {
            items,
            before,
            argument,
            ..CASE
        }
        .accepted_in_both();
    }
    for (before, argument, function) in [
        ("copy(&x, &x, &y, lid);", "y", "copy"),
        ("copy_const(&x, &x, &y, lid);", "y", "copy_const"),
        ("copy_pair(&s, &s.b, &y, lid);", "y", "copy_pair"),
        ("copy(&s.b, &s.b, &y, lid);", "y", "copy"),
        ("copy(&s.a, &s.b, &y, lid);", "y", "copy"),
        ("copy(&arr[0], &arr[1], &y, lid);", "y", "copy"),
        ("copy_outer(&x, &x, &y, lid);", "y", "copy_outer"),
        (
            "for (var i = 0; i < 2; i++) { copy(&x, &x, &y, lid); }",
            "y",
            "copy",
        ),
    ] {
        let before = &format!("{vars} {before}");
        Case {
            items,
            before,
            argument,
            ..CASE
        }
        .rejected_in_both(&format!(
            "a call to `{function}` with several pointers to a variable, or to parts of it, that it writes to"
        ));
    }
    // Here the helper passes its own parameter or variable twice.
    Case {
        items,
        before: &format!("{vars} copy_twice(&x, &y, lid);"),
        argument: "y",
        ..CASE
    }
    .rejected_in_both("the value that `copy_twice` stores through its argument 1");
    Case {
        items,
        argument: "copy_local(lid)",
        ..CASE
    }
    .rejected_in_both("the result of a call to `copy_local`");

    for (attributes, end) in [(TASK, EMIT), (MESH, SET)] {
        for (call, function) in [
            ("barrier(&x, &x, lid);", "barrier"),
            ("barrier_const(&x, &x, lid);", "barrier_const"),
            ("barrier_outer(&x, &x, lid);", "barrier_outer"),
            ("let n = uniform_load(&x, &x, lid);", "uniform_load"),
        ] {
            check_invalid(
                &source(attributes, items, INPUTS, &format!("{vars} {call} {end}")),
                &contents_message(
                    function,
                    &format!(
                        "a call to `{function}` with several pointers to a variable, or to parts of it, that it writes to"
                    ),
                ),
            );
        }
    }
}

/// A function reads what its pointer parameters point to before it overwrites it.
#[test]
fn overwritten_contents() {
    let items = "
        alias Ptr = ptr<function, u32>;
        fn load(p: Ptr) -> u32 { let n = workgroupUniformLoad(&wgs[*p]); *p = 0; return n; }
        fn load_outer(p: Ptr) -> u32 { return load(p); }
        fn barrier(p: Ptr) { if *p == 0 { workgroupBarrier(); } *p = 0; }
        fn barrier_after(p: Ptr) { *p = un.x; if *p == 0 { workgroupBarrier(); } }
        fn next(p: Ptr) -> u32 { let n = workgroupUniformLoad(&wgs[*p]); *p += 1; return n; }
    ";
    for (before, argument) in [
        ("var x = 1u;", "load(&x)"),
        ("var x = lid; x = un.x;", "load(&x)"),
        ("var x = 1u;", "load_outer(&x) + x"),
        ("var x = 1u; barrier(&x);", "x"),
        ("var x = lid; barrier_after(&x);", "x"),
        ("var x = 0u;", "next(&x) + next(&x)"),
        (
            "var x = 0u; var n = 0u; loop { n += next(&x); if n > un.x { break; } }",
            "n",
        ),
    ] {
        Case {
            items,
            before,
            argument,
            ..CASE
        }
        .accepted_in_both();
    }
    for (attributes, end) in [(TASK, EMIT), (MESH, SET)] {
        for (call, function) in [
            ("let n = load(&x);", "load"),
            ("let n = load_outer(&x);", "load_outer"),
            ("barrier(&x);", "barrier"),
            ("let n = next(&x);", "next"),
        ] {
            let body = format!("var x = lid; {call} {end}");
            check_invalid(
                &source(attributes, items, INPUTS, &body),
                &contents_message(function, LID),
            );
            // Other modules are analyzed as before. `next` doesn't overwrite the
            // whole value, so it was an error already.
            if function != "next" {
                let body = format!("var x = lid; {call}");
                check_valid(&source("@compute @workgroup_size(4)", items, INPUTS, &body));
            }
        }
    }
}

/// Pointers to workgroup and private memory, atomics, and ray queries as arguments.
#[test]
fn other_pointer_arguments() {
    let items = "
        alias Ptr = ptr<function, u32>;
        fn load(p: ptr<workgroup, u32>, x: u32) -> u32 {
            let n = workgroupUniformLoad(p);
            *p = x;
            return n;
        }
        fn plain_load(p: ptr<workgroup, u32>) -> u32 { return *p; }
        fn private_copy(p: ptr<private, u32>, q: Ptr, x: u32) { *p = x; *q = private_u32; }
        fn wg_copy(p: ptr<workgroup, u32>, q: Ptr, x: u32) { *p = x; *q = wg; }
        fn atomic_load(p: ptr<workgroup, atomic<u32>>, q: Ptr) { *q = atomicLoad(p); }
        fn atomic_add(p: ptr<workgroup, atomic<u32>>, q: Ptr) { *q = atomicAdd(p, 1); }
        fn kind(q: ptr<function, ray_query>) -> u32 {
            return rayQueryGetCommittedIntersection(q).kind;
        }
        fn t_max(q: ptr<function, ray_query>, p: Ptr) { *p = u32(rayQueryGetCurrentTMax(q)); }
        fn copy(p: ptr<function, array<u32, 2>>, q: Ptr, i: u32) { *q = (*p)[i]; }
    ";
    let vars = "var x = 1u; var a = array(1u, 2u); var rq: ray_query;";
    for (before, argument) in [
        ("", "load(&wg, lid)"),
        ("", "load(&wgs[un.x], lid)"),
        ("copy(&a, &x, un.x);", "x"),
    ] {
        Case {
            items,
            before: &format!("{vars} {before}"),
            argument,
            ..CASE
        }
        .accepted_in_both();
    }
    for (before, argument) in [
        ("", "plain_load(&wg)"),
        ("private_copy(&private_u32, &x, lid);", "x"),
        ("wg_copy(&wg, &x, lid);", "x"),
        ("atomic_load(&counter, &x);", "x"),
        ("atomic_add(&counter, &x);", "x"),
        ("", "kind(&rq)"),
        ("t_max(&rq, &x);", "x"),
    ] {
        let cause = before
            .split('(')
            .next()
            .filter(|name| !name.is_empty())
            .map(|name| format!("the value that `{name}` stores through its argument 1"))
            .unwrap_or_else(|| {
                format!(
                    "the result of a call to `{}`",
                    argument.split('(').next().unwrap()
                )
            });
        Case {
            items,
            before: &format!("{vars} {before}"),
            argument,
            ..CASE
        }
        .rejected_in_both(&cause);
    }
    for (before, argument) in [
        ("copy(&a, &x, lid);", "x"),
        ("a[lid] = 3; copy(&a, &x, 0);", "x"),
    ] {
        Case {
            items,
            before: &format!("{vars} {before}"),
            argument,
            ..CASE
        }
        .rejected_in_both(LID);
    }
    let body = format!("let n = load(&wgs[lid], 1); {SET}");
    check_invalid(
        &source(MESH, items, INPUTS, &body),
        &format!(
            "Argument 0 of a call to `load` must be a uniform value, \
                but it may be non-uniform because of {LID}"
        ),
    );
}

/// The code after a loop without a `break` counts as reachable.
#[test]
fn endless_loops() {
    let items = "
        fn helper() -> u32 { loop {} return rw[0]; }
        fn find(x: u32) -> u32 {
            var i = 0u;
            loop { if i >= x { return i; } i++; }
            return 0u;
        }
    ";
    for (before, argument) in [
        ("loop {}", "un.x"),
        ("var n = 0u; loop { n++; }", "n"),
        ("loop { loop {} }", "un.x"),
        ("", "find(un.x)"),
    ] {
        Case {
            items,
            before,
            argument,
            ..CASE
        }
        .accepted_in_both();
    }
    for before in [
        "loop {} let n = lid;",
        "loop { loop {} } let n = lid;",
        "switch un.x { default { loop {} } } let n = lid;",
        "var n = 0u; loop { n = lid; }",
        "let n = find(lid);",
    ] {
        Case {
            items,
            before,
            argument: "n",
            ..CASE
        }
        .rejected_in_both(LID);
    }
    Case {
        items,
        argument: "helper()",
        ..CASE
    }
    .rejected_in_both("the result of a call to `helper`");
}

/// Ray queries aren't part of WGSL, so their results are always non-uniform.
#[test]
fn ray_queries() {
    let before = "
        var rq: ray_query;
        rayQueryInitialize(&rq, acc, RayDesc(0, 0xff, 0.0, 1.0 + f32(lid), vec3(0.0), vec3(1.0)));
        let proceeded = rayQueryProceed(&rq);
    ";
    for argument in [
        "u32(proceeded)",
        "rayQueryGetCommittedIntersection(&rq).kind",
        "u32(rayQueryGetCurrentTMax(&rq))",
    ] {
        Case {
            before,
            argument,
            ..CASE
        }
        .rejected_in_both("the result of a ray query");
    }
}

/// A `continuing` block can use a value from unreachable code in IR.
#[test]
fn unreachable_values() {
    let source = source(
        MESH,
        "",
        INPUTS,
        "var n = 0u; let x = lid * 2; setMeshOutputs(n, 1);",
    );
    let mut module = parse(&source);
    let function = &mut module.entry_points[0].function;
    let pointer = function
        .expressions
        .iter()
        .find(|(_, expression)| matches!(expression, Expression::LocalVariable(_)))
        .unwrap()
        .0;
    let value = function
        .expressions
        .iter()
        .find(|(_, expression)| matches!(expression, Expression::Binary { .. }))
        .unwrap()
        .0;
    let is_emit = |statement: &Statement| matches!(statement, Statement::Emit(range) if range.clone().any(|handle| handle == value));
    let old_body = core::mem::take(&mut function.body);
    for (statement, &span) in old_body.span_iter() {
        if !is_emit(statement) {
            function.body.push(statement.clone(), span);
            continue;
        }
        let mut body = Block::from_vec(vec![Statement::Continue]);
        body.push(statement.clone(), span);
        function.body.push(
            Statement::Loop {
                body,
                continuing: Block::from_vec(vec![Statement::Store { pointer, value }]),
                break_if: None,
            },
            Span::UNDEFINED,
        );
    }
    let error = validator(Capabilities::all())
        .validate(&module)
        .unwrap_err();
    assert_eq!(
        innermost(error.as_inner()),
        "Argument 0 of `setMeshOutputs` must be a uniform value, \
            but it may be non-uniform because of an unknown value"
    );
}

/// Indexing a binding array with a payload value needs non-uniform indexing,
/// also in mesh shaders, because the check doesn't depend on the stage.
#[test]
fn binding_array_indices() {
    let capability = Capabilities::TEXTURE_AND_SAMPLER_BINDING_ARRAY_NON_UNIFORM_INDEXING;
    let mesh = format!("{MESH} @payload(pl)");
    for (attributes, before, after) in [(TASK, "", EMIT), (&*mesh, SET, "")] {
        for (index, is_uniform) in [("un.x", true), ("pl.n", false)] {
            let body =
                format!("{before} let x = textureLoad(textures[{index}], vec2(0), 0); {after}");
            let items = "@group(0) @binding(6) var textures: binding_array<texture_2d<f32>, 4>;";
            let source = source(attributes, items, INPUTS, &body);
            let source = format!("enable wgpu_binding_array; {source}");
            check_valid(&source);
            let result = validator(!capability).validate(&parse(&source));
            assert_eq!(result.is_ok(), is_uniform, "{source}");
        }
    }
}

/// If nested loops or repeated calls took exponential time, this would never end.
#[test]
fn deep_modules() {
    let mut functions = String::from(
        "fn helper0(p: ptr<function, u32>, q: ptr<function, u32>) -> u32 { *p = pl.n + *q; return pl.n; }",
    );
    for i in 1..200 {
        let call = format!("helper{}", i - 1);
        functions += &format!(
            "fn helper{i}(p: ptr<function, u32>, q: ptr<function, u32>) -> u32 {{
                return {call}(p, q) + {call}(p, q) + {call}(q, p);
            }}\n"
        );
    }
    let case = Case {
        items: &functions,
        before: "var a: u32; var b: u32;",
        argument: "helper199(&a, &b)",
        ..CASE
    };
    case.accepted(&format!("{MESH} @payload(pl)"), "setMeshOutputs");
    case.rejected(TASK, "emitMeshTasks", PAYLOAD);

    let depth = 20;
    let nested = |inner: &str| {
        format!(
            "var n = 0u; {} {inner} {}",
            "loop { if n > un.x { break; } ".repeat(depth),
            "}".repeat(depth)
        )
    };
    for (inner, is_valid) in [("n++;", true), ("n += lid;", false)] {
        let before = &nested(inner);
        let case = Case {
            before,
            argument: "n",
            ..CASE
        };
        if is_valid {
            case.accepted_in_both();
        } else {
            case.rejected_in_both(LID);
        }
    }
}
