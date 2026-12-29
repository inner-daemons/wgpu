//! Tests that `bool` counts as 4 bytes towards workgroup memory and task payload limits.

use wgpu::*;
use wgpu_test::{fail, valid};

const LIMIT: u32 = 256;

const STRUCTS: &str = "
    struct S { a: bool, b: bool, c: u32 }
    struct I { a: bool }
    struct O { i: I, j: I, k: I, l: I }
    struct V { b: bool, a: vec3<bool> }
    struct P { a: array<bool, 4>, @size(16) b: u32, c: u32 }
    struct Q { a: array<bool, 5>, @align(16) b: u32 }
";

/// Creates a compute pipeline using a `var<workgroup>` of type `ty`.
fn workgroup_variable(ty: &str, fits: bool) {
    workgroup_variable_with_limit(ty, LIMIT, fits);
}

fn workgroup_variable_with_limit(ty: &str, limit: u32, fits: bool) {
    let (device, _queue) = Device::noop(&DeviceDescriptor {
        required_limits: Limits {
            max_compute_workgroup_storage_size: limit,
            ..Default::default()
        },
        ..Default::default()
    });

    let source = format!(
        "
        {STRUCTS}

        var<workgroup> w: {ty};

        @compute @workgroup_size(1)
        fn main() {{
            _ = &w;
        }}
        "
    );
    let module = device.create_shader_module(ShaderModuleDescriptor {
        label: None,
        source: ShaderSource::Wgsl(source.into()),
    });
    let create = || {
        device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &module,
            entry_point: None,
            compilation_options: Default::default(),
            cache: None,
        })
    };

    if fits {
        valid(&device, create);
    } else {
        fail(&device, create, Some("max_compute_workgroup_storage_size"));
    }
}

#[test]
fn workgroup_bool_array() {
    workgroup_variable("array<bool, 64>", true);
    workgroup_variable("array<bool, 65>", false);
}

#[test]
fn workgroup_bool_vector_array() {
    workgroup_variable("array<vec2<bool>, 32>", true);
    workgroup_variable("array<vec2<bool>, 33>", false);
    workgroup_variable("array<vec3<bool>, 16>", true);
    workgroup_variable("array<vec3<bool>, 17>", false);
    workgroup_variable("array<vec4<bool>, 16>", true);
    workgroup_variable("array<vec4<bool>, 17>", false);
}

#[test]
fn workgroup_struct_with_bools_array() {
    // `S` is 12 bytes, and the total is rounded up to a multiple of 16.
    workgroup_variable("array<S, 21>", true);
    workgroup_variable("array<S, 22>", false);
}

#[test]
fn workgroup_nested_struct_with_bools_array() {
    workgroup_variable("array<O, 16>", true);
    workgroup_variable("array<O, 17>", false);
}

#[test]
fn workgroup_struct_with_bool_vector_array() {
    workgroup_variable("array<V, 8>", true);
    workgroup_variable("array<V, 9>", false);
}

/// Structs with `bool` and `@size` or `@align` count as 4 times naga's size,
/// which is 96 bytes for `P` and 128 for `Q`.
#[test]
fn workgroup_struct_with_bools_and_explicit_layout_array() {
    workgroup_variable_with_limit("array<P, 2>", 192, true);
    workgroup_variable_with_limit("array<P, 3>", 192, false);
    workgroup_variable("array<P, 8>", false);
    workgroup_variable("array<Q, 2>", true);
    workgroup_variable("array<Q, 3>", false);
    workgroup_variable("array<Q, 6>", false);
}

/// Creates a mesh pipeline whose task and mesh stages declare payloads of the
/// given types.
fn task_payload(task_ty: &str, mesh_ty: &str, expected_error: Option<&str>) {
    let (device, _queue) = Device::noop(&DeviceDescriptor {
        required_features: Features::EXPERIMENTAL_MESH_SHADER,
        required_limits: Limits {
            max_task_payload_size: LIMIT,
            ..Limits::defaults().using_recommended_minimum_mesh_shader_values()
        },
        // SAFETY: the noop backend does not execute anything.
        experimental_features: unsafe { ExperimentalFeatures::enabled() },
        ..Default::default()
    });

    let source = format!(
        "
        enable wgpu_mesh_shader;

        var<task_payload> task_data: {task_ty};
        var<task_payload> mesh_data: {mesh_ty};

        @task @payload(task_data) @workgroup_size(1)
        fn ts_main() -> @builtin(mesh_task_size) vec3<u32> {{
            _ = &task_data;
            return vec3(1);
        }}

        struct VertexOutput {{
            @builtin(position) position: vec4<f32>,
        }}
        struct PrimitiveOutput {{
            @builtin(triangle_indices) indices: vec3<u32>,
        }}
        struct MeshOutput {{
            @builtin(vertices) vertices: array<VertexOutput, 3>,
            @builtin(primitives) primitives: array<PrimitiveOutput, 1>,
            @builtin(vertex_count) vertex_count: u32,
            @builtin(primitive_count) primitive_count: u32,
        }}

        var<workgroup> mesh_output: MeshOutput;

        @mesh(mesh_output) @payload(mesh_data) @workgroup_size(1)
        fn ms_main() {{
            _ = &mesh_data;
            mesh_output.vertex_count = 0;
        }}
        "
    );
    let module = device.create_shader_module(ShaderModuleDescriptor {
        label: None,
        source: ShaderSource::Wgsl(source.into()),
    });
    let create = || {
        device.create_mesh_pipeline(&MeshPipelineDescriptor {
            label: None,
            layout: None,
            task: Some(TaskState {
                module: &module,
                entry_point: None,
                compilation_options: Default::default(),
            }),
            mesh: MeshState {
                module: &module,
                entry_point: None,
                compilation_options: Default::default(),
            },
            fragment: None,
            primitive: PrimitiveState::default(),
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Always),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        })
    };

    match expected_error {
        Some(msg) => {
            fail(&device, create, Some(msg));
        }
        None => {
            valid(&device, create);
        }
    }
}

#[test]
#[ignore = "uses the old mesh shader syntax, ported in step 10 of docs/mesh-shader-rework-plan.md"]
fn task_payload_bool_array_limit() {
    task_payload("array<bool, 64>", "array<bool, 64>", None);
    task_payload(
        "array<bool, 65>",
        "array<bool, 65>",
        Some("max_task_payload_size"),
    );
}

#[test]
#[ignore = "uses the old mesh shader syntax, ported in step 10 of docs/mesh-shader-rework-plan.md"]
fn task_payload_sizes_must_match() {
    // Equal in WGSL only, then equal in naga only.
    for mesh_ty in ["vec4<u32>", "u32"] {
        task_payload("array<bool, 4>", mesh_ty, Some("doesn't match"));
    }
}
