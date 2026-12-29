enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}
struct PrimitiveOutput {
    @builtin(triangle_indices) indices: vec3<u32>,
}
struct MeshOutput {
    @builtin(vertices) vertices: array<VertexOutput, 3>,
    @builtin(primitives) primitives: array<PrimitiveOutput, 1>,
    @builtin(vertex_count) vertex_count: u32,
    @builtin(primitive_count) primitive_count: u32,
}

var<workgroup> mesh_output: MeshOutput;
var<workgroup> positions: array<vec4<f32>, 3>;

@mesh(mesh_output)
@workgroup_size(3)
fn ms_main(@builtin(local_invocation_index) index: u32) {
    // A triangle that covers the whole target.
    let x = f32(index & 1) * 4.0 - 1.0;
    let y = f32(index >> 1) * 4.0 - 1.0;
    positions[index] = vec4(x, y, 0.0, 1.0);
    workgroupBarrier();

    if index == 0 {
        mesh_output.vertex_count = 3;
        mesh_output.primitive_count = 1;
        mesh_output.primitives[0].indices = vec3(0, 1, 2);
    }
    // Writes the position of another invocation.
    let vertex = (index + 1) % 3;
    mesh_output.vertices[vertex].position = positions[vertex];
}

@fragment
fn fs_main() -> @location(0) vec4<f32> {
    return vec4(0.0, 1.0, 0.0, 1.0);
}
