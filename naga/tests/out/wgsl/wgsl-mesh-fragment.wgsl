enable wgpu_mesh_shader;
enable primitive_index;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

struct PrimitiveOutput {
    @builtin(primitive_index) index: u32,
    @location(1) @interpolate(per_primitive) tint: vec4<f32>,
    @location(2) @interpolate(per_primitive) material: u32,
    @location(3) @interpolate(per_primitive) offsets: vec2<i32>,
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, PrimitiveOutput) @workgroup_size(1, 1, 1)
fn ms_main() {
    setMeshOutputs(3u, 1u);
    setVertex(0u, VertexOutput(vec4<f32>(0f, 1f, 0f, 1f), vec4(1f)));
    setVertex(1u, VertexOutput(vec4<f32>(-1f, -1f, 0f, 1f), vec4(1f)));
    setVertex(2u, VertexOutput(vec4<f32>(1f, -1f, 0f, 1f), vec4(1f)));
    setPrimitiveIndices(0u, vec3<u32>(0u, 1u, 2u));
    setPrimitive(0u, PrimitiveOutput(5u, vec4(0.5f), 3u, vec2<i32>(-1i, 1i)));
    return;
}

@fragment
fn fs_structure(vertex: VertexOutput, primitive: PrimitiveOutput) -> @location(0) vec4<f32> {
    let sum = (f32((primitive.index + primitive.material)) + f32(primitive.offsets.x));
    return ((vertex.color * primitive.tint) * sum);
}

@fragment
fn fs_parameters(@location(1) @interpolate(per_primitive) tint: vec4<f32>, @location(2) @interpolate(per_primitive) material: u32, @builtin(primitive_index) index: u32) -> @location(0) vec4<f32> {
    return (tint * f32((material + index)));
}
