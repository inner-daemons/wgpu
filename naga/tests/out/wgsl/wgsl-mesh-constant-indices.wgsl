enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1, 1, 1)
fn ms_main() {
    setMeshOutputs(300u, 300u);
    setVertex(300u, VertexOutput());
    setPrimitiveIndices(300u, vec3(0u));
    setPrimitiveIndices(0u, vec3(999u));
    return;
}
