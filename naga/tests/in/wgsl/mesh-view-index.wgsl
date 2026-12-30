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

const OFFSETS = array(-0.1, 0.1);

@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var<storage, read> visible: array<array<u32, 2>>;

fn position(i: u32, view: u32) -> vec4<f32> {
    let x = f32(i & 1) + OFFSETS[view];
    return camera.view_proj[view] * vec4(x, f32(i >> 1), 0.0, 1.0);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(3, PrimitiveOutput) @workgroup_size(3)
fn ms_main(inputs: Inputs) {
    let i = inputs.index;
    setMeshOutputs(3, 3);
    setVertex(i, VertexOutput(position(i, inputs.view), inputs.view));
    setPrimitiveIndices(i, vec3(0, 1, 2));
    if inputs.view == 1 {
        setPrimitive(i, PrimitiveOutput(visible[i][inputs.view] == 0, vec4(1.0, 0.0, 0.0, 1.0)));
    } else {
        setPrimitive(i, PrimitiveOutput(false, vec4(0.0, 0.0, 1.0, 1.0)));
    }
}

@fragment
fn fs_main(
    vertex: VertexOutput,
    @builtin(view_index) view: u32,
    @location(1) @interpolate(per_primitive) tint: vec4<f32>,
) -> @location(0) vec4<f32> {
    return tint * f32(vertex.view + view);
}
