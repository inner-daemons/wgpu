enable wgpu_mesh_shader;

struct TaskPayload {
    colors: array<vec4<f32>, 2>,
    visible: bool,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

var<task_payload> taskPayload: TaskPayload;

fn fill(p: ptr<task_payload, TaskPayload>) {
    (*p).colors[0] = vec4<f32>(1f, 0f, 0f, 1f);
    (*p).colors[1] = vec4<f32>(0f, 1f, 0f, 1f);
    (*p).visible = true;
    return;
}

fn color(p_1: ptr<task_payload, vec4<f32>>) -> vec4<f32> {
    let _e1 = (*p_1);
    return _e1;
}

@task @payload(taskPayload) @workgroup_size(1, 1, 1)
fn ts_main() {
    fill((&taskPayload));
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @payload(taskPayload) @workgroup_size(1, 1, 1)
fn ms_main() {
    setMeshOutputs(3u, 1u);
    let _e6 = color((&taskPayload.colors[0]));
    setVertex(0u, VertexOutput(vec4<f32>(0f, 1f, 0f, 1f), _e6));
    let _e17 = color((&taskPayload.colors[1]));
    setVertex(1u, VertexOutput(vec4<f32>(-1f, -1f, 0f, 1f), _e17));
    let _e28 = color((&taskPayload.colors[0]));
    setVertex(2u, VertexOutput(vec4<f32>(1f, -1f, 0f, 1f), _e28));
    setPrimitiveIndices(0u, vec3<u32>(0u, 1u, 2u));
    return;
}
