enable wgpu_mesh_shader;
enable draw_index;

struct Payload {
    sum: u32,
}
struct Inputs {
    @builtin(global_invocation_id) global_invocation_id: vec3<u32>,
    @builtin(local_invocation_id) local_invocation_id: vec3<u32>,
    @builtin(local_invocation_index) local_invocation_index: u32,
    @builtin(workgroup_id) workgroup_id: vec3<u32>,
    @builtin(num_workgroups) num_workgroups: vec3<u32>,
    @builtin(num_subgroups) num_subgroups: u32,
    @builtin(subgroup_id) subgroup_id: u32,
    @builtin(subgroup_size) subgroup_size: u32,
    @builtin(subgroup_invocation_id) subgroup_invocation_id: u32,
}
struct TaskInputs {
    @builtin(draw_index) draw_index: u32,
    @builtin(workgroup_id) workgroup_id: vec3<u32>,
}
struct MeshInputs {
    @builtin(draw_index) draw_index: u32,
    @builtin(view_index) view_index: u32,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

var<task_payload> payload: Payload;

fn sum(inputs: Inputs) -> u32 {
    return inputs.global_invocation_id.x + inputs.local_invocation_id.x + inputs.local_invocation_index
        + inputs.workgroup_id.x + inputs.num_workgroups.x + inputs.num_subgroups + inputs.subgroup_id
        + inputs.subgroup_size + inputs.subgroup_invocation_id;
}

@task @payload(payload) @workgroup_size(1)
fn ts_parameters(
    @builtin(global_invocation_id) global_invocation_id: vec3<u32>,
    @builtin(local_invocation_id) local_invocation_id: vec3<u32>,
    @builtin(local_invocation_index) local_invocation_index: u32,
    @builtin(workgroup_id) workgroup_id: vec3<u32>,
    @builtin(num_workgroups) num_workgroups: vec3<u32>,
    @builtin(num_subgroups) num_subgroups: u32,
    @builtin(subgroup_id) subgroup_id: u32,
    @builtin(subgroup_size) subgroup_size: u32,
    @builtin(subgroup_invocation_id) subgroup_invocation_id: u32,
    @builtin(draw_index) draw_index: u32,
) {
    payload.sum = global_invocation_id.x + local_invocation_id.x + local_invocation_index
        + workgroup_id.x + num_workgroups.x + num_subgroups + subgroup_id + subgroup_size
        + subgroup_invocation_id + draw_index;
    emitMeshTasks(1, 1, 1);
}

@task @payload(payload) @workgroup_size(1)
fn ts_structure(inputs: Inputs) {
    payload.sum = sum(inputs);
    emitMeshTasks(1, 1, 1);
}

@task @payload(payload) @workgroup_size(1)
fn ts_draw_index(inputs: TaskInputs) {
    payload.sum = inputs.draw_index + inputs.workgroup_id.x;
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_parameters(
    @builtin(global_invocation_id) global_invocation_id: vec3<u32>,
    @builtin(local_invocation_id) local_invocation_id: vec3<u32>,
    @builtin(local_invocation_index) local_invocation_index: u32,
    @builtin(workgroup_id) workgroup_id: vec3<u32>,
    @builtin(num_workgroups) num_workgroups: vec3<u32>,
    @builtin(num_subgroups) num_subgroups: u32,
    @builtin(subgroup_id) subgroup_id: u32,
    @builtin(subgroup_size) subgroup_size: u32,
    @builtin(subgroup_invocation_id) subgroup_invocation_id: u32,
    @builtin(draw_index) draw_index: u32,
    @builtin(view_index) view_index: u32,
) {
    setMeshOutputs(3, 1);
    let sum = global_invocation_id.x + local_invocation_id.x + local_invocation_index
        + workgroup_id.x + num_workgroups.x + num_subgroups + subgroup_id + subgroup_size
        + subgroup_invocation_id + draw_index + view_index;
    setVertex(0, VertexOutput(vec4(f32(sum))));
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_structure(inputs: Inputs) {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(f32(sum(inputs)))));
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_two_structures(inputs: Inputs, mesh_inputs: MeshInputs) {
    setMeshOutputs(3, 1);
    let sum = sum(inputs) + mesh_inputs.draw_index + mesh_inputs.view_index;
    setVertex(0, VertexOutput(vec4(f32(sum))));
}
