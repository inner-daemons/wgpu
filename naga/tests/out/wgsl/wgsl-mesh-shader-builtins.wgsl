enable wgpu_mesh_shader;
enable primitive_index;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

struct Cull {
    @builtin(cull_primitive) cull: bool,
}

struct Index {
    @builtin(primitive_index) index: u32,
}

struct Both {
    @builtin(primitive_index) index: u32,
    @builtin(cull_primitive) cull: bool,
}

fn set_triangle() {
    setVertex(0u, VertexOutput(vec4<f32>(0f, 1f, 0f, 1f)));
    setVertex(1u, VertexOutput(vec4<f32>(-1f, -1f, 0f, 1f)));
    setVertex(2u, VertexOutput(vec4<f32>(1f, -1f, 0f, 1f)));
    setPrimitiveIndices(0u, vec3<u32>(0u, 1u, 2u));
    return;
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, Cull) @workgroup_size(1, 1, 1)
fn ms_cull() {
    setMeshOutputs(3u, 1u);
    set_triangle();
    setPrimitive(0u, Cull(true));
    return;
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, Index) @workgroup_size(1, 1, 1)
fn ms_index() {
    setMeshOutputs(3u, 1u);
    set_triangle();
    setPrimitive(0u, Index(7u));
    return;
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, Both) @workgroup_size(1, 1, 1)
fn ms_both() {
    setMeshOutputs(3u, 1u);
    set_triangle();
    setPrimitive(0u, Both(7u, false));
    return;
}
