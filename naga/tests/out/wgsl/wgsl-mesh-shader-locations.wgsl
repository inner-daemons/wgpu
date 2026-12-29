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

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, PrimitiveOutput) @workgroup_size(3, 1, 1)
fn ms_main(@builtin(local_invocation_index) i: u32) {
    var vertex: VertexOutput;

    setMeshOutputs(3u, 1u);
    vertex.position = vec4<f32>(f32(i), f32((i & 1u)), 0f, 1f);
    vertex.normal = vec3<f32>(0f, 0f, 1f);
    vertex.material = i;
    vertex.uv = vec2(f32(i));
    vertex.id = vec4(i32(i));
    let _e24 = vertex;
    setVertex(i, _e24);
    if (i == 0u) {
        setPrimitiveIndices(0u, vec3<u32>(0u, 1u, 2u));
        setPrimitive(0u, PrimitiveOutput(0.5f, vec2<u32>(1u, 2u), vec3<i32>(-1i, 0i, 1i)));
        return;
    } else {
        return;
    }
}
