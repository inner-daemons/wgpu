enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

struct PrimitiveOutput {
    @location(1) @interpolate(per_primitive) width: f32,
}

@mesh(lines) @vertices(2, VertexOutput) @primitives(1, PrimitiveOutput) @workgroup_size(1, 1, 1)
fn ms_main() {
    setMeshOutputs(2u, 1u);
    setVertex(0u, VertexOutput(vec4<f32>(-1f, 0f, 0f, 1f), vec4(1f)));
    setVertex(1u, VertexOutput(vec4<f32>(1f, 0f, 0f, 1f), vec4(0.5f)));
    setPrimitiveIndices(0u, vec2<u32>(0u, 1u));
    setPrimitive(0u, PrimitiveOutput(2f));
    return;
}
