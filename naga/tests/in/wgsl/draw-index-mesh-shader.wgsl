enable draw_index;
enable wgpu_mesh_shader;

struct TaskPayload {
    value: u32,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

var<task_payload> taskPayload: TaskPayload;

@task
@payload(taskPayload)
@workgroup_size(1)
fn ts_main(
    @builtin(draw_index) draw_index: u32,
    @builtin(num_workgroups) num_workgroups: vec3<u32>,
) {
    taskPayload.value = draw_index;
    emitMeshTasks(num_workgroups.x, num_workgroups.y, num_workgroups.z);
}

@mesh(triangles)
@vertices(3, VertexOutput)
@primitives(1)
@workgroup_size(1)
fn ms_main(
    @builtin(draw_index) draw_index: u32,
    @builtin(num_workgroups) num_workgroups: vec3<u32>,
) {
    setMeshOutputs(3, u32(all(num_workgroups == vec3(1u, 2u, 3u))));
    setVertex(0, VertexOutput(vec4(-1.0, -1.0, 0.0, f32(draw_index))));
    setVertex(1, VertexOutput(vec4(3.0, -1.0, 0.0, 1.0)));
    setVertex(2, VertexOutput(vec4(-1.0, 3.0, 0.0, 1.0)));
    setPrimitiveIndices(0, vec3(0u, 1u, 2u));
}
