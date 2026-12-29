enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}
struct PrimitiveOutput {
    @builtin(cull_primitive) cull: bool,
}

fn set_vertex(i: u32, position: vec2<f32>) {
    setVertex(i, VertexOutput(vec4(position, 0.0, 1.0), vec4(1.0)));
}

fn set_vertices(count: u32) {
    for (var i = 0u; i < count; i++) {
        set_vertex(i, vec2(f32(i), f32(i % 2)));
    }
}

fn set_vertices_and_cull(count: u32) {
    set_vertices(count);
    setPrimitive(0, PrimitiveOutput(false));
}

fn set_first_triangle() {
    setPrimitiveIndices(0, vec3(0, 1, 2));
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, PrimitiveOutput) @workgroup_size(1)
fn ms_triangles() {
    setMeshOutputs(3, 1);
    set_vertices_and_cull(3);
    set_first_triangle();
}

@mesh(lines) @vertices(64, VertexOutput) @primitives(63) @workgroup_size(1)
fn ms_lines() {
    setMeshOutputs(64, 63);
    set_vertices(64);
    for (var i = 0u; i < 63; i++) {
        setPrimitiveIndices(i, vec2(i, i + 1));
    }
}
