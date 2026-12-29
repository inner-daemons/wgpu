//! Tests that `bool` counts as 4 bytes towards workgroup memory and task payload limits.

use wgpu::*;
use wgpu_test::{fail, valid};

const LIMIT: u32 = 256;

/// Creates a compute pipeline using a `var<workgroup>` of type `ty`.
fn workgroup_variable(ty: &str, fits: bool) {
    let (device, _queue) = Device::noop(&DeviceDescriptor {
        required_limits: Limits {
            max_compute_workgroup_storage_size: LIMIT,
            ..Default::default()
        },
        ..Default::default()
    });

    let source = format!(
        "
        struct S {{ a: bool, b: bool, c: u32 }}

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
    // `S` is 12 bytes, and the total is rounded up to 16.
    workgroup_variable("array<S, 21>", true);
    workgroup_variable("array<S, 22>", false);
}

/// Creates a mesh pipeline with a task payload of type `array<bool, len>`.
fn task_payload_bool_array(len: u32, fits: bool) {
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

        var<task_payload> payload: array<bool, {len}>;

        @task @payload(payload) @workgroup_size(1)
        fn ts_main() -> @builtin(mesh_task_size) vec3<u32> {{
            payload[0] = true;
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

        @mesh(mesh_output) @payload(payload) @workgroup_size(1)
        fn ms_main() {{
            mesh_output.vertex_count = u32(payload[0]);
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
            multiview: None,
            cache: None,
        })
    };

    if fits {
        valid(&device, create);
    } else {
        fail(&device, create, Some("max_task_payload_size"));
    }
}

#[test]
fn task_payload_bool_array_limit() {
    task_payload_bool_array(64, true);
    task_payload_bool_array(65, false);
}
