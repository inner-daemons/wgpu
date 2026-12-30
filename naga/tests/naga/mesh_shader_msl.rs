//! The MSL code of task and mesh shaders.

#![cfg(all(msl_out, feature = "wgsl-in"))]

use alloc::borrow::Cow;

use naga::{
    back::{
        msl::{Options, PipelineOptions},
        MeshOutputOptions, PassOptions, TaskDispatchLimits,
    },
    valid::{Capabilities, ValidationFlags, Validator},
    ShaderStage,
};

const LIMITS: TaskDispatchLimits = TaskDispatchLimits {
    max_mesh_workgroups_per_dim: 65535,
    max_mesh_workgroups_total: (1 << 20) - 1,
};

/// Every check is on, and the code has nothing that isn't about mesh shaders.
fn options() -> Options {
    Options {
        lang_version: (3, 0),
        fake_missing_bindings: true,
        zero_initialize_workgroup_memory: false,
        force_loop_bounding: false,
        task_dispatch_limits: Some(LIMITS),
        ..Default::default()
    }
}

/// Write one entry point.
fn write(source: &str, options: &Options, stage: ShaderStage, name: &str) -> String {
    let module = naga::front::wgsl::parse_str(source)
        .unwrap_or_else(|error| panic!("{}", error.emit_to_string(source)));
    let info = Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .unwrap();
    let pipeline_options = PipelineOptions {
        entry_point: Some((stage, name.into())),
        ..Default::default()
    };
    let (output, _) =
        naga::back::msl::write_string(Cow::Borrowed(&module), &info, options, &pipeline_options)
            .unwrap();
    output
}

/// The lines of the body of the entry point `name`.
fn body(output: &str, name: &str) -> Vec<String> {
    let start = output.find(&format!("void {name}(")).unwrap();
    let body = &output[start..];
    let body = &body[body.find(") {\n").unwrap()..];
    let body = &body[..body.find("\n}").unwrap()];
    body.lines()
        .skip(1)
        .map(|line| line.trim().into())
        .collect()
}

fn count(lines: &[String], text: &str) -> usize {
    lines.iter().filter(|line| line.contains(text)).count()
}

const SOURCE: &str = "
    enable wgpu_mesh_shader;
    struct Payload { value: u32 }
    struct V { @builtin(position) position: vec4<f32> }
    struct P { @location(0) @interpolate(per_primitive) color: vec4<f32> }
    @group(0) @binding(0) var<uniform> grid: vec3<u32>;
    var<task_payload> payload: Payload;
    var<workgroup> shared_value: u32;
    @task @payload(payload) @workgroup_size(1)
    fn ts() {
        shared_value = 1;
        payload.value = 1;
        emitMeshTasks(grid.x, grid.y, grid.z);
    }
    @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload) @workgroup_size(1)
    fn ms() {
        shared_value = 1;
        let i = grid.x;
        setMeshOutputs(grid.y, grid.z);
        setVertex(i, V());
        setPrimitiveIndices(i, grid);
        setPrimitive(i, P());
    }";

fn write_both(options: &Options) -> [Vec<String>; 2] {
    [(ShaderStage::Task, "ts"), (ShaderStage::Mesh, "ms")]
        .map(|(stage, name)| body(&write(SOURCE, options, stage, name), name))
}

/// I06
#[test]
fn flags() {
    let write = |task_dispatch_limits, checks, zero_init| {
        write_both(&Options {
            task_dispatch_limits,
            mesh_output: MeshOutputOptions { checks, zero_init },
            ..options()
        })
    };
    let [task, mesh] = write(Some(LIMITS), true, true);
    let [task_no_limits, mesh_no_limits] = write(None, true, true);
    let [task_no_checks, mesh_no_checks] = write(Some(LIMITS), false, true);
    let [task_no_zero, mesh_no_zero] = write(Some(LIMITS), true, false);
    let [task_none, mesh_none] = write(None, false, false);

    assert_eq!(mesh_no_limits, mesh);
    assert_eq!(task_no_checks, task);
    assert_eq!(task_no_zero, task);
    assert_eq!(task_none, task_no_limits);

    // The check comes right before the call that sets the grid.
    let user = task_no_limits.len() - 2;
    assert!(task_no_limits[user].contains(".set_threadgroups_per_grid(grid_1)"));
    assert_eq!(task[..user], task_no_limits[..user]);
    assert_eq!(task[user + 3..], task_no_limits[user..]);
    assert!(task[user].starts_with("if (metal::any(grid_1 > 65535u) ||"));

    const BARRIER: &str = "threadgroup_barrier";
    assert_eq!(count(&mesh, BARRIER), 1);
    assert_eq!(count(&mesh_no_checks, BARRIER), 1);
    assert_eq!(count(&mesh_no_zero, BARRIER), 0);
    assert_eq!(count(&mesh_no_zero, "while"), 0);
    // Three setters, and the primitive count.
    assert_eq!(count(&mesh_no_zero, "if ("), 4);
    assert_eq!(count(&mesh_no_zero, "min("), 3);

    assert_eq!(count(&mesh_none, "if ("), 1);
    assert_eq!(count(&mesh_none, "min("), 0);
    assert_eq!(count(&mesh_none, BARRIER), 0);

    // Only the first invocation sets the counts, whatever the flags are.
    for body in [&task, &task_none, &mesh, &mesh_none] {
        assert_eq!(count(body, "local_invocation_index == 0u) {"), 1);
    }
}

/// I09
#[test]
fn workgroup_memory() {
    for zero_initialize_workgroup_memory in [true, false] {
        let [task, mesh] = write_both(&Options {
            zero_initialize_workgroup_memory,
            ..options()
        });
        let expected = usize::from(zero_initialize_workgroup_memory);
        assert_eq!(count(&task, "shared_value = {};"), expected);
        assert_eq!(count(&task, "payload = {};"), expected);
        assert_eq!(count(&mesh, "shared_value = {};"), expected);
        assert_eq!(count(&mesh, "payload = {};"), 0);
        for output in ["set_vertex(", "set_primitive("] {
            assert!(count(&mesh, output) >= 2, "{mesh:#?}");
        }
        assert_eq!(count(&mesh, ".set_index("), 6);
    }
}

/// I13. The check is the same as in HLSL, which `mesh_shader_hlsl.rs` compares with the right
/// answers.
#[test]
fn task_grid_limits() {
    for (per_dim, total) in [(65535, (1 << 20) - 1), (1024, 1024), (u32::MAX, u32::MAX)] {
        let [task, _] = write_both(&Options {
            task_dispatch_limits: Some(TaskDispatchLimits {
                max_mesh_workgroups_per_dim: per_dim,
                max_mesh_workgroups_total: total,
            }),
            ..options()
        });
        let check = format!(
            "if (metal::any(grid_1 > {per_dim}u) || grid_1.x > {total}u / metal::max(grid_1.y, 1u) / metal::max(grid_1.z, 1u)) {{"
        );
        assert_eq!(count(&task, &check), 1, "{task:#?}");
    }
}

/// `mem_object_data` is only for the entry points of task shaders. A function doesn't know who
/// calls it.
#[test]
fn barriers() {
    const SOURCE: &str = "
        enable wgpu_mesh_shader;
        struct V { @builtin(position) position: vec4<f32> }
        var<task_payload> payload: u32;
        @task @payload(payload) @workgroup_size(2)
        fn ts() { workgroupBarrier(); emitMeshTasks(1, 1, 1); }
        @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload) @workgroup_size(2)
        fn ms() { workgroupBarrier(); setMeshOutputs(0, 0); }
        @compute @workgroup_size(2)
        fn cs() { workgroupBarrier(); }";
    let options = Options {
        mesh_output: MeshOutputOptions {
            checks: true,
            zero_init: false,
        },
        ..options()
    };
    for (stage, name, expected) in [
        (ShaderStage::Task, "ts", 1),
        (ShaderStage::Mesh, "ms", 0),
        (ShaderStage::Compute, "cs", 0),
    ] {
        let body = body(&write(SOURCE, &options, stage, name), name);
        assert_eq!(count(&body, "mem_flags::mem_threadgroup"), 1, "{body:#?}");
        assert_eq!(count(&body, "mem_flags::mem_object_data"), expected);
    }
}

/// Metal's compiler writes a whole vector for `vector.x = value`, so stores to components of a
/// payload go through a pointer to a scalar.
#[test]
fn payload_components() {
    const SOURCE: &str = "
        enable wgpu_mesh_shader;
        enable f16;
        struct Payload {
            packed: vec3<f32>, i: u32, v: vec4<i32>, h: array<vec2<f16>, 2>, m: array<mat3x3<f32>, 2>,
        }
        var<task_payload> payload: Payload;
        @task @payload(payload) @workgroup_size(2)
        fn ts(@builtin(local_invocation_index) i: u32) {
            payload.packed.y = 1.0;
            payload.v[i] = 1;
            payload.h[i].x = 1.0;
            payload.m[i][1][i] = 1.0;
            payload.v = vec4(1);
            payload.m[i][1] = vec3(1.0);
            payload.i = 1;
            emitMeshTasks(1, 1, 1);
        }";
    let body = body(&write(SOURCE, &options(), ShaderStage::Task, "ts"), "ts");
    let expected = [
        "reinterpret_cast<object_data float*>(&payload.packed)[1] = 1.0;",
        "reinterpret_cast<object_data int*>(&payload.v)[i] = 1;",
        "reinterpret_cast<object_data half*>(&payload.h.inner[i])[0] = 1.0h;",
        "reinterpret_cast<object_data float*>(&payload.m.inner[i][1])[i] = 1.0;",
        "payload.v = metal::int4(1);",
        "payload.m.inner[i][1] = metal::float3(1.0);",
        "payload.i = 1u;",
    ];
    assert_eq!(body[..expected.len()], expected);
}

/// Entry points of other stages can be written, whatever the module has besides them.
#[test]
fn unused_mesh_helpers() {
    const SOURCE: &str = "
        enable wgpu_mesh_shader;
        struct Payload { value: u32 }
        struct V { @builtin(position) position: vec4<f32> }
        var<task_payload> payload: Payload;
        fn set_vertex(i: u32) { setVertex(i, V()); }
        fn read_payload() -> u32 { return payload.value; }
        fn unused() { set_vertex(read_payload()); }
        @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload) @workgroup_size(1)
        fn ms() { setMeshOutputs(3, 1); set_vertex(read_payload()); }
        @fragment
        fn fs() -> @location(0) vec4<f32> { return vec4(1.0); }";
    for compact in [false, true] {
        let options = Options {
            passes: PassOptions { compact },
            ..options()
        };
        let output = write(SOURCE, &options, ShaderStage::Fragment, "fs");
        assert!(!output.contains("set_vertex("), "{output}");
        write(SOURCE, &options, ShaderStage::Mesh, "ms");
    }
}
