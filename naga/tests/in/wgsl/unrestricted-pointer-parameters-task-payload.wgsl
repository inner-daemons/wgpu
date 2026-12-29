enable wgpu_mesh_shader;
requires unrestricted_pointer_parameters;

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
    p.colors[0] = vec4(1.0, 0.0, 0.0, 1.0);
    p.colors[1] = vec4(0.0, 1.0, 0.0, 1.0);
    p.visible = true;
}

fn color(p: ptr<task_payload, vec4<f32>>) -> vec4<f32> {
    return *p;
}

@task
@payload(taskPayload)
@workgroup_size(1)
fn ts_main() {
    fill(&taskPayload);
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles)
@payload(taskPayload)
@vertices(3, VertexOutput)
@primitives(1)
@workgroup_size(1)
fn ms_main() {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(0.0, 1.0, 0.0, 1.0), color(&taskPayload.colors[0])));
    setVertex(1, VertexOutput(vec4(-1.0, -1.0, 0.0, 1.0), color(&taskPayload.colors[1])));
    setVertex(2, VertexOutput(vec4(1.0, -1.0, 0.0, 1.0), color(&taskPayload.colors[0])));
    setPrimitiveIndices(0, vec3(0, 1, 2));
}
