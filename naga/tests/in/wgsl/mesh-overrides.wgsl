enable wgpu_mesh_shader;

@id(1) override max_vertices: u32 = 64;
override max_triangles: i32 = 124;
override group_size: u32 = 32;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

@mesh(triangles)
@vertices(max_vertices, VertexOutput)
@primitives(max_triangles + 2)
@workgroup_size(group_size, 2)
fn ms_main(@builtin(local_invocation_index) i: u32) {
    setMeshOutputs(max_vertices, u32(max_triangles));
    if i < max_vertices {
        setVertex(i, VertexOutput(vec4(1.0)));
    }
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(max_triangles) @workgroup_size(group_size)
fn ms_constant_vertices() {
    setMeshOutputs(3, 1);
}
