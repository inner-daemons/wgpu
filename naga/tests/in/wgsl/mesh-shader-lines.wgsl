enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}
struct PrimitiveOutput {
    @location(1) @interpolate(per_primitive) width: f32,
}

@mesh(lines)
@vertices(2, VertexOutput)
@primitives(1, PrimitiveOutput)
@workgroup_size(1)
fn ms_main() {
    setMeshOutputs(2, 1);
    setVertex(0, VertexOutput(vec4(-1.0, 0.0, 0.0, 1.0), vec4(1.0)));
    setVertex(1, VertexOutput(vec4(1.0, 0.0, 0.0, 1.0), vec4(0.5)));
    setPrimitiveIndices(0, vec2(0, 1));
    setPrimitive(0, PrimitiveOutput(2.0));
}
