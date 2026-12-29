enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_main() {
    setMeshOutputs(300, 300);
    setVertex(300, VertexOutput());
    setPrimitiveIndices(300, vec3(0));
    setPrimitiveIndices(0, vec3(999));
}
