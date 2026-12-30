enable wgpu_mesh_shader;
enable f16;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) fade: f16,
    @location(1) normal: vec3<f16>,
}
struct PrimitiveOutput {
    @location(2) @interpolate(per_primitive) weight: f16,
    @location(3) @interpolate(per_primitive) tint: vec3<f16>,
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, PrimitiveOutput) @workgroup_size(1)
fn ms_main() {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(0.0, 1.0, 0.0, 1.0), 0.5h, vec3(1.0h, 0.0h, 0.0h)));
    setVertex(1, VertexOutput(vec4(-1.0, -1.0, 0.0, 1.0), 0.5h, vec3(1.0h, 0.0h, 0.0h)));
    setVertex(2, VertexOutput(vec4(1.0, -1.0, 0.0, 1.0), 0.5h, vec3(1.0h, 0.0h, 0.0h)));
    setPrimitiveIndices(0, vec3(0, 1, 2));
    setPrimitive(0, PrimitiveOutput(0.25h, vec3(1.0h)));
}

@fragment
fn fs_main(vertex: VertexOutput, primitive: PrimitiveOutput) -> @location(0) vec4<f32> {
    return vec4(vec3<f32>(vertex.normal * primitive.tint), f32(vertex.fade * primitive.weight));
}
