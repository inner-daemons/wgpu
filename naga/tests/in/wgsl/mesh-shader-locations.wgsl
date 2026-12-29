enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) @invariant position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(2) @interpolate(flat) material: u32,
    @location(3) @interpolate(linear, centroid) uv: vec2<f32>,
    @location(5) @interpolate(flat, either) id: vec4<i32>,
}
struct PrimitiveOutput {
    @location(1) @interpolate(per_primitive) weight: f32,
    @location(4) @interpolate(per_primitive) cluster: vec2<u32>,
    @location(6) @interpolate(per_primitive) offset: vec3<i32>,
}

@mesh(triangles)
@vertices(3, VertexOutput)
@primitives(1, PrimitiveOutput)
@workgroup_size(3)
fn ms_main(@builtin(local_invocation_index) i: u32) {
    setMeshOutputs(3, 1);
    var vertex: VertexOutput;
    vertex.position = vec4(f32(i), f32(i & 1), 0.0, 1.0);
    vertex.normal = vec3(0.0, 0.0, 1.0);
    vertex.material = i;
    vertex.uv = vec2(f32(i));
    vertex.id = vec4(i32(i));
    setVertex(i, vertex);
    if i == 0 {
        setPrimitiveIndices(0, vec3(0, 1, 2));
        setPrimitive(0, PrimitiveOutput(0.5, vec2(1, 2), vec3(-1, 0, 1)));
    }
}
