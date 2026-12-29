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

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, PrimitiveOutput) @workgroup_size(1)
fn ms_main() {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(0.0, 1.0, 0.0, 1.0), vec4(1.0)));
    setVertex(1, VertexOutput(vec4(-1.0, -1.0, 0.0, 1.0), vec4(1.0)));
    setVertex(2, VertexOutput(vec4(1.0, -1.0, 0.0, 1.0), vec4(1.0)));
    setPrimitiveIndices(0, vec3(0, 1, 2));
    setPrimitive(0, PrimitiveOutput(5, vec4(0.5), 3, vec2(-1, 1)));
}

@fragment
fn fs_structure(vertex: VertexOutput, primitive: PrimitiveOutput) -> @location(0) vec4<f32> {
    let sum = f32(primitive.index + primitive.material) + f32(primitive.offsets.x);
    return vertex.color * primitive.tint * sum;
}

@fragment
fn fs_parameters(
    @location(1) @interpolate(per_primitive) tint: vec4<f32>,
    @location(2) @interpolate(per_primitive) material: u32,
    @builtin(primitive_index) index: u32,
) -> @location(0) vec4<f32> {
    return tint * f32(material + index);
}
