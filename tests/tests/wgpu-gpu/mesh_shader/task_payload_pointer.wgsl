enable wgpu_mesh_shader;
requires unrestricted_pointer_parameters;

struct TaskPayload {
    color: vec4<f32>,
    visible: bool,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}
struct PrimitiveOutput {
    @builtin(cull_primitive) cull: bool,
}

var<task_payload> payload: TaskPayload;

fn fill(p: ptr<task_payload, TaskPayload>) {
    p.color = vec4(1.0, 0.0, 1.0, 1.0);
    p.visible = true;
}

fn read_visible(p: ptr<task_payload, bool>) -> bool {
    return *p;
}

@task
@payload(payload)
@workgroup_size(1)
fn ts_main() {
    fill(&payload);
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles)
@vertices(3, VertexOutput)
@primitives(1, PrimitiveOutput)
@payload(payload)
@workgroup_size(1)
fn ms_main() {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(-1.0, -1.0, 0.0, 1.0), payload.color));
    setVertex(1, VertexOutput(vec4(3.0, -1.0, 0.0, 1.0), payload.color));
    setVertex(2, VertexOutput(vec4(-1.0, 3.0, 0.0, 1.0), payload.color));
    setPrimitiveIndices(0, vec3(0, 1, 2));
    setPrimitive(0, PrimitiveOutput(!read_visible(&payload.visible)));
}

@fragment
fn fs_main(vertex: VertexOutput) -> @location(0) vec4<f32> {
    return vertex.color;
}
