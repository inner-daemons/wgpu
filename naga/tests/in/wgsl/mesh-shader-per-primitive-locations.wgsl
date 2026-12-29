enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}
struct PrimitiveOutput {
    @builtin(triangle_indices) indices: vec3<u32>,
    @per_primitive @location(0) color: vec4<f32>,
    @per_primitive @location(1) @interpolate(flat) id: u32,
}
struct PrimitiveInput {
    @per_primitive @location(0) color: vec4<f32>,
    @per_primitive @location(1) @interpolate(flat) id: u32,
}
struct MeshOutput {
    @builtin(vertices) vertices: array<VertexOutput, 3>,
    @builtin(primitives) primitives: array<PrimitiveOutput, 1>,
    @builtin(vertex_count) vertex_count: u32,
    @builtin(primitive_count) primitive_count: u32,
}

var<workgroup> mesh_output: MeshOutput;

@mesh(mesh_output)
@workgroup_size(1)
fn ms_main() {
    mesh_output.vertex_count = 3;
    mesh_output.primitive_count = 1;

    mesh_output.vertices[0].position = vec4(0.0, 1.0, 0.0, 1.0);
    mesh_output.vertices[1].position = vec4(-1.0, -1.0, 0.0, 1.0);
    mesh_output.vertices[2].position = vec4(1.0, -1.0, 0.0, 1.0);

    mesh_output.primitives[0].indices = vec3<u32>(0, 1, 2);
    mesh_output.primitives[0].color = vec4(1.0, 0.0, 1.0, 1.0);
    mesh_output.primitives[0].id = 1u;
}

@fragment
fn fs_main(primitive: PrimitiveInput) -> @location(0) vec4<f32> {
    return primitive.color * f32(primitive.id);
}
