enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

@id(1) override max_vertices: u32 = 64u;
override max_triangles: i32 = 124i;
override group_size: u32 = 32u;

@mesh(triangles) @vertices(max_vertices, VertexOutput) @primitives((max_triangles + 2i)) @workgroup_size(group_size, 2, 1)
fn ms_main(@builtin(local_invocation_index) i: u32) {
    setMeshOutputs(max_vertices, u32(max_triangles));
    if (i < max_vertices) {
        setVertex(i, VertexOutput(vec4(1f)));
        return;
    } else {
        return;
    }
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(max_triangles) @workgroup_size(group_size, 1, 1)
fn ms_constant_vertices() {
    setMeshOutputs(3u, 1u);
    return;
}
