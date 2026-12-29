enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

@mesh(points)
@vertices(4, VertexOutput)
@primitives(4)
@workgroup_size(4)
fn ms_main(@builtin(local_invocation_index) i: u32) {
    setMeshOutputs(4, 4);
    setVertex(i, VertexOutput(vec4(f32(i) / 4.0, 0.0, 0.0, 1.0)));
    setPrimitiveIndices(i, i);
}
