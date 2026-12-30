enable wgpu_mesh_shader;

struct Camera {
    view_proj: array<mat4x4<f32>, 2>,
}

struct Inputs {
    @builtin(local_invocation_index) index: u32,
    @builtin(view_index) view: u32,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) view: u32,
}

struct PrimitiveOutput {
    @builtin(cull_primitive) cull: bool,
    @location(1) @interpolate(per_primitive) tint: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> camera: Camera;
@group(0) @binding(1)
var<storage> visible: array<array<u32, 2>>;

fn position(i: u32, view_1: u32) -> vec4<f32> {
    let x = (f32((i & 1u)) + array<f32, 2>(-0.1f, 0.1f)[view_1]);
    let _e13 = camera.view_proj[view_1];
    return (_e13 * vec4<f32>(x, f32((i >> 1u)), 0f, 1f));
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(3, PrimitiveOutput) @workgroup_size(3, 1, 1)
fn ms_main(inputs: Inputs) {
    let i_1 = inputs.index;
    setMeshOutputs(3u, 3u);
    let _e5 = position(i_1, inputs.view);
    setVertex(i_1, VertexOutput(_e5, inputs.view));
    setPrimitiveIndices(i_1, vec3<u32>(0u, 1u, 2u));
    if (inputs.view == 1u) {
        let _e19 = visible[i_1][inputs.view];
        setPrimitive(i_1, PrimitiveOutput((_e19 == 0u), vec4<f32>(1f, 0f, 0f, 1f)));
        return;
    } else {
        setPrimitive(i_1, PrimitiveOutput(false, vec4<f32>(0f, 0f, 1f, 1f)));
        return;
    }
}

@fragment
fn fs_main(vertex: VertexOutput, @builtin(view_index) view: u32, @location(1) @interpolate(per_primitive) tint: vec4<f32>) -> @location(0) vec4<f32> {
    return (tint * f32((vertex.view + view)));
}
