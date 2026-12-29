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

fn sum(inputs_4: Inputs) -> u32 {
    return ((((((((inputs_4.global_invocation_id.x + inputs_4.local_invocation_id.x) + inputs_4.local_invocation_index) + inputs_4.workgroup_id.x) + inputs_4.num_workgroups.x) + inputs_4.num_subgroups) + inputs_4.subgroup_id) + inputs_4.subgroup_size) + inputs_4.subgroup_invocation_id);
}

@task @payload(payload) @workgroup_size(1, 1, 1)
fn ts_parameters(@builtin(global_invocation_id) global_invocation_id: vec3<u32>, @builtin(local_invocation_id) local_invocation_id: vec3<u32>, @builtin(local_invocation_index) local_invocation_index: u32, @builtin(workgroup_id) workgroup_id: vec3<u32>, @builtin(num_workgroups) num_workgroups: vec3<u32>, @builtin(num_subgroups) num_subgroups: u32, @builtin(subgroup_id) subgroup_id: u32, @builtin(subgroup_size) subgroup_size: u32, @builtin(subgroup_invocation_id) subgroup_invocation_id: u32, @builtin(draw_index) draw_index: u32) {
    payload.sum = (((((((((global_invocation_id.x + local_invocation_id.x) + local_invocation_index) + workgroup_id.x) + num_workgroups.x) + num_subgroups) + subgroup_id) + subgroup_size) + subgroup_invocation_id) + draw_index);
    emitMeshTasks(1u, 1u, 1u);
}

@task @payload(payload) @workgroup_size(1, 1, 1)
fn ts_structure(inputs: Inputs) {
    let _e3 = sum(inputs);
    payload.sum = _e3;
    emitMeshTasks(1u, 1u, 1u);
}

@task @payload(payload) @workgroup_size(1, 1, 1)
fn ts_draw_index(inputs_1: TaskInputs) {
    payload.sum = (inputs_1.draw_index + inputs_1.workgroup_id.x);
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1, 1, 1)
fn ms_parameters(@builtin(global_invocation_id) global_invocation_id_1: vec3<u32>, @builtin(local_invocation_id) local_invocation_id_1: vec3<u32>, @builtin(local_invocation_index) local_invocation_index_1: u32, @builtin(workgroup_id) workgroup_id_1: vec3<u32>, @builtin(num_workgroups) num_workgroups_1: vec3<u32>, @builtin(num_subgroups) num_subgroups_1: u32, @builtin(subgroup_id) subgroup_id_1: u32, @builtin(subgroup_size) subgroup_size_1: u32, @builtin(subgroup_invocation_id) subgroup_invocation_id_1: u32, @builtin(draw_index) draw_index_1: u32, @builtin(view_index) view_index: u32) {
    setMeshOutputs(3u, 1u);
    let sum_1 = ((((((((((global_invocation_id_1.x + local_invocation_id_1.x) + local_invocation_index_1) + workgroup_id_1.x) + num_workgroups_1.x) + num_subgroups_1) + subgroup_id_1) + subgroup_size_1) + subgroup_invocation_id_1) + draw_index_1) + view_index);
    setVertex(0u, VertexOutput(vec4(f32(sum_1))));
    return;
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1, 1, 1)
fn ms_structure(inputs_2: Inputs) {
    setMeshOutputs(3u, 1u);
    let _e4 = sum(inputs_2);
    setVertex(0u, VertexOutput(vec4(f32(_e4))));
    return;
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1, 1, 1)
fn ms_two_structures(inputs_3: Inputs, mesh_inputs: MeshInputs) {
    setMeshOutputs(3u, 1u);
    let _e4 = sum(inputs_3);
    let sum_2 = ((_e4 + mesh_inputs.draw_index) + mesh_inputs.view_index);
    setVertex(0u, VertexOutput(vec4(f32(sum_2))));
    return;
}
