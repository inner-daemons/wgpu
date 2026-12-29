enable draw_index;
enable wgpu_mesh_shader;

struct TaskPayload {
    value: u32,
}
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

var<task_payload> taskPayload: TaskPayload;
var<workgroup> mesh_output: MeshOutput;

@task
@payload(taskPayload)
@workgroup_size(1)
fn ts_main(
    @builtin(draw_index) draw_index: u32,
    @builtin(num_workgroups) num_workgroups: vec3<u32>,
) -> @builtin(mesh_task_size) vec3<u32> {
    taskPayload.value = draw_index;
    return num_workgroups;
}

@mesh(mesh_output)
@workgroup_size(1)
fn ms_main(
    @builtin(draw_index) draw_index: u32,
    @builtin(num_workgroups) num_workgroups: vec3<u32>,
) {
    mesh_output.vertex_count = 3;
    mesh_output.primitive_count = u32(all(num_workgroups == vec3(1u, 2u, 3u)) && draw_index == 4u);
    mesh_output.vertices[0].position = vec4(-1.0, -1.0, 0.0, 1.0);
    mesh_output.vertices[1].position = vec4(3.0, -1.0, 0.0, 1.0);
    mesh_output.vertices[2].position = vec4(-1.0, 3.0, 0.0, 1.0);
    mesh_output.primitives[0].indices = vec3(0u, 1u, 2u);
}
