enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

@mesh(triangles)
@vertices(3, VertexOutput)
@primitives(1)
@workgroup_size(1)
fn ms_main() {
    setMeshOutputs(0, 0);
}
