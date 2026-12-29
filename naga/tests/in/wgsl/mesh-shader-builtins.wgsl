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
    setVertex(0, VertexOutput(vec4(0.0, 1.0, 0.0, 1.0)));
    setVertex(1, VertexOutput(vec4(-1.0, -1.0, 0.0, 1.0)));
    setVertex(2, VertexOutput(vec4(1.0, -1.0, 0.0, 1.0)));
    setPrimitiveIndices(0, vec3(0, 1, 2));
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, Cull) @workgroup_size(1)
fn ms_cull() {
    setMeshOutputs(3, 1);
    set_triangle();
    setPrimitive(0, Cull(true));
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, Index) @workgroup_size(1)
fn ms_index() {
    setMeshOutputs(3, 1);
    set_triangle();
    setPrimitive(0, Index(7));
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, Both) @workgroup_size(1)
fn ms_both() {
    setMeshOutputs(3, 1);
    set_triangle();
    setPrimitive(0, Both(7, false));
}
