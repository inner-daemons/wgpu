enable wgpu_mesh_shader;

const triangles = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));

struct VertexOutput {
    @builtin(position) position: vec4f,
    @location(0) value: f32,
}

@mesh(triangles)
@vertices(3, VertexOutput)
@primitives(1)
@workgroup_size(1)
fn ms_main(@builtin(view_index) view_index: u32) {
    setMeshOutputs(3, 1);
    for (var i = 0u; i < 3; i++) {
        let value = f32(view_index) * 0.25 + 0.125;
        setVertex(i, VertexOutput(vec4f(triangles[i], 0.0, 1.0), value));
    }
    setPrimitiveIndices(0, vec3(0, 1, 2));
}

@fragment
fn fs_main(vertex: VertexOutput) -> @location(0) vec4f {
    return vec4f(vertex.value);
}
