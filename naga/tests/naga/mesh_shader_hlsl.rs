//! The HLSL code of task and mesh shaders.

#![cfg(all(hlsl_out, feature = "wgsl-in"))]

use alloc::borrow::Cow;

use naga::{
    back::{
        hlsl::{BindTarget, Error, FragmentEntryPoint, Options, ShaderModel, Writer},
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
        shader_model: ShaderModel::V6_5,
        fake_missing_bindings: true,
        special_constants_binding: Some(BindTarget::default()),
        zero_initialize_workgroup_memory: false,
        force_loop_bounding: false,
        task_dispatch_limits: Some(LIMITS),
        ..Default::default()
    }
}

/// Write one entry point.
fn write(source: &str, options: &Options, stage: ShaderStage, name: &str) -> Result<String, Error> {
    let module = naga::front::wgsl::parse_str(source)
        .unwrap_or_else(|error| panic!("{}", error.emit_to_string(source)));
    let info = Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .unwrap();
    let pipeline_options = naga::back::hlsl::PipelineOptions {
        entry_point: Some((stage, name.into())),
        ..Default::default()
    };
    let mut output = String::new();
    Writer::new(&mut output, options, &pipeline_options).write(
        Cow::Borrowed(&module),
        &info,
        None::<&FragmentEntryPoint<'_>>,
    )?;
    Ok(output)
}

/// The lines of the body of the entry point `name`.
fn body(output: &str, name: &str) -> Vec<String> {
    let start = output.find(&format!("void {name}(")).unwrap();
    let body = &output[start..];
    let body = &body[..body.find("\n}").unwrap()];
    body.lines()
        .skip(2)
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
    [(ShaderStage::Task, "ts"), (ShaderStage::Mesh, "ms")].map(|(stage, name)| {
        let output = write(SOURCE, options, stage, name).unwrap();
        body(&output, name)
    })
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

    // The check comes right before the last statement.
    let user = task_no_limits.len() - 1;
    assert_eq!(task[..user], task_no_limits[..user]);
    assert_eq!(task[user + 3..], task_no_limits[user..]);
    assert!(task[user].starts_with("if (any(grid_1 > 65535u) ||"));

    const BARRIER: &str = "GroupMemoryBarrierWithGroupSync";
    assert_eq!(count(&mesh, BARRIER), 1);
    assert_eq!(count(&mesh_no_checks, BARRIER), 1);
    assert_eq!(count(&mesh_no_zero, BARRIER), 0);
    assert_eq!(count(&mesh_no_zero, "while"), 0);
    // Three setters, and the store that never runs.
    assert_eq!(count(&mesh_no_zero, "if ("), 4);
    assert_eq!(count(&mesh_no_zero, "min("), 3);

    assert_eq!(count(&mesh_none, "if ("), 1);
    assert_eq!(count(&mesh_none, "min("), 0);
    assert_eq!(count(&mesh_none, BARRIER), 0);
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
        assert_eq!(count(&task, "shared_value = (uint)0;"), expected);
        assert_eq!(count(&task, "payload_.value = (uint)0;"), expected);
        assert_eq!(count(&mesh, "shared_value = (uint)0;"), expected);
        assert_eq!(count(&mesh, "payload_.value = (uint)0;"), 0);
        for output in ["vertices_", "primitives_"] {
            assert!(count(&mesh, &format!("{output}[")) >= 2, "{mesh:#?}");
        }
    }
}

/// I13
#[test]
fn task_grid_limits() {
    let small = TaskDispatchLimits {
        max_mesh_workgroups_per_dim: 1024,
        max_mesh_workgroups_total: 1024,
    };
    let largest = TaskDispatchLimits {
        max_mesh_workgroups_per_dim: u32::MAX,
        max_mesh_workgroups_total: u32::MAX,
    };
    let interesting = [
        0,
        1,
        2,
        3,
        15,
        16,
        1023,
        1024,
        2048,
        65535,
        65536,
        (1 << 20) - 1,
        1 << 20,
        1 << 31,
        u32::MAX,
    ];
    for limits in [LIMITS, small, largest] {
        let per_dim = limits.max_mesh_workgroups_per_dim;
        let total = limits.max_mesh_workgroups_total;
        let [task, _] = write_both(&Options {
            task_dispatch_limits: Some(limits),
            ..options()
        });
        let check = format!(
            "if (any(grid_1 > {per_dim}u) || grid_1.x > {total}u / max(grid_1.y, 1u) / max(grid_1.z, 1u)) {{"
        );
        assert_eq!(count(&task, &check), 1, "{task:#?}");

        // The same in Rust.
        let is_rejected = |[x, y, z]: [u32; 3]| {
            [x, y, z].iter().any(|&count| count > per_dim) || x > total / y.max(1) / z.max(1)
        };
        for x in interesting {
            for y in interesting {
                for z in interesting {
                    let product = u128::from(x) * u128::from(y) * u128::from(z);
                    let is_allowed = x.max(y).max(z) <= per_dim && product <= u128::from(total);
                    // An empty grid stays empty either way.
                    if product != 0 {
                        assert_eq!(is_rejected([x, y, z]), !is_allowed, "{x} {y} {z}");
                    }
                }
            }
        }
    }
}

const NUM_WORKGROUPS: &str = "
    enable wgpu_mesh_shader;
    struct Payload { value: u32 }
    struct V { @builtin(position) position: vec4<f32> }
    var<task_payload> payload: Payload;
    @mesh(triangles) @vertices(3, V) @primitives(1) @workgroup_size(1)
    fn alone(@builtin(num_workgroups) grid: vec3<u32>) {
        setMeshOutputs(grid.x, grid.y);
    }
    @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload) @workgroup_size(1)
    fn with_task(@builtin(num_workgroups) grid: vec3<u32>) {
        setMeshOutputs(grid.x, grid.y);
    }
    @mesh(points) @vertices(3, V) @primitives(3) @workgroup_size(1)
    fn points() {
        setMeshOutputs(0, 0);
    }";

#[test]
fn num_workgroups_needs_a_source() {
    let write = |options: &Options, name| write(NUM_WORKGROUPS, options, ShaderStage::Mesh, name);
    let with_grid = Options {
        mesh_grid_in_payload: true,
        ..options()
    };
    let without_constants = Options {
        special_constants_binding: None,
        ..options()
    };
    assert!(write(&options(), "alone").is_ok());
    assert!(write(&with_grid, "with_task").unwrap().contains("._grid"));

    let error = write(&options(), "with_task").unwrap_err().to_string();
    assert!(error.contains("requires `mesh_grid_in_payload`"), "{error}");
    let error = write(&without_constants, "alone").unwrap_err().to_string();
    assert!(
        error.contains("requires `special_constants_binding`"),
        "{error}"
    );
}

#[test]
fn points_are_unsupported() {
    let error = write(NUM_WORKGROUPS, &options(), ShaderStage::Mesh, "points").unwrap_err();
    assert!(error.to_string().contains("can't output points"), "{error}");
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
            passes: PassOptions {
                compact,
                ..Default::default()
            },
            ..options()
        };
        let output = write(SOURCE, &options, ShaderStage::Fragment, "fs").unwrap();
        assert!(!output.contains("SetMeshOutputCounts"), "{output}");
        write(SOURCE, &options, ShaderStage::Mesh, "ms").unwrap();
    }
}
