enable f16;
enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) fade: f16,
    @location(1) normal: vec3<f16>,
}

struct PrimitiveOutput {
    @location(2) @interpolate(per_primitive) weight: f16,
    @location(3) @interpolate(per_primitive) tint: vec3<f16>,
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, PrimitiveOutput) @workgroup_size(1, 1, 1)
fn ms_main() {
    setMeshOutputs(3u, 1u);
    setVertex(0u, VertexOutput(vec4<f32>(0f, 1f, 0f, 1f), 0.5h, vec3<f16>(1h, 0h, 0h)));
    setVertex(1u, VertexOutput(vec4<f32>(-1f, -1f, 0f, 1f), 0.5h, vec3<f16>(1h, 0h, 0h)));
    setVertex(2u, VertexOutput(vec4<f32>(1f, -1f, 0f, 1f), 0.5h, vec3<f16>(1h, 0h, 0h)));
    setPrimitiveIndices(0u, vec3<u32>(0u, 1u, 2u));
    setPrimitive(0u, PrimitiveOutput(0.25h, vec3(1h)));
    return;
}

@fragment
fn fs_main(vertex: VertexOutput, primitive: PrimitiveOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(vec3<f32>((vertex.normal * primitive.tint)), f32((vertex.fade * primitive.weight)));
}
