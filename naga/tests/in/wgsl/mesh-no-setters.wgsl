enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}
struct PrimitiveOutput {
    @builtin(cull_primitive) cull: bool,
}

@group(0) @binding(0) var<uniform> counts: vec2<u32>;

@mesh(triangles) @vertices(64, VertexOutput) @primitives(124, PrimitiveOutput) @workgroup_size(1)
fn ms_main() {
    setMeshOutputs(counts.x, counts.y);
}
