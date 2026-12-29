enable wgpu_mesh_shader;
enable draw_index;

struct TaskPayload {
    value: u32,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

var<task_payload> taskPayload: TaskPayload;

@task @payload(taskPayload) @workgroup_size(1, 1, 1)
fn ts_main(@builtin(draw_index) draw_index: u32, @builtin(num_workgroups) num_workgroups: vec3<u32>) {
    taskPayload.value = draw_index;
    emitMeshTasks(num_workgroups.x, num_workgroups.y, num_workgroups.z);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1, 1, 1)
fn ms_main(@builtin(draw_index) draw_index_1: u32, @builtin(num_workgroups) num_workgroups_1: vec3<u32>) {
    setMeshOutputs(3u, u32(all((num_workgroups_1 == vec3<u32>(1u, 2u, 3u)))));
    setVertex(0u, VertexOutput(vec4<f32>(-1f, -1f, 0f, f32(draw_index_1))));
    setVertex(1u, VertexOutput(vec4<f32>(3f, -1f, 0f, 1f)));
    setVertex(2u, VertexOutput(vec4<f32>(-1f, 3f, 0f, 1f)));
    setPrimitiveIndices(0u, vec3<u32>(0u, 1u, 2u));
    return;
}
