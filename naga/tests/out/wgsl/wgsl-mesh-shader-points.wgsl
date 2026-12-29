enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

@mesh(points) @vertices(4, VertexOutput) @primitives(4) @workgroup_size(4, 1, 1)
fn ms_main(@builtin(local_invocation_index) i: u32) {
    setMeshOutputs(4u, 4u);
    setVertex(i, VertexOutput(vec4<f32>((f32(i) / 4f), 0f, 0f, 1f)));
    setPrimitiveIndices(i, i);
    return;
}
