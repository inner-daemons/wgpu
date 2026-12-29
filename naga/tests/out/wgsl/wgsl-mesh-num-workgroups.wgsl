enable f16;
enable wgpu_mesh_shader;

struct Data {
    a: u32,
    b: vec3<f32>,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

var<task_payload> payload_f16_: f16;
var<task_payload> payload_u32_: u32;
var<task_payload> payload_vec3h: vec3<f16>;
var<task_payload> payload_structure: Data;

@task @payload(payload_f16_) @workgroup_size(1, 1, 1)
fn ts_f16_() {
    payload_f16_ = 1h;
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @payload(payload_f16_) @workgroup_size(1, 1, 1)
fn ms_f16_(@builtin(num_workgroups) grid: vec3<u32>) {
    setMeshOutputs(3u, 1u);
    let _e5 = payload_f16_;
    setVertex(0u, VertexOutput(vec4((f32(_e5) + f32(grid.x)))));
    return;
}

@task @payload(payload_u32_) @workgroup_size(1, 1, 1)
fn ts_u32_() {
    payload_u32_ = 7u;
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @payload(payload_u32_) @workgroup_size(1, 1, 1)
fn ms_u32_(@builtin(num_workgroups) grid_1: vec3<u32>) {
    setMeshOutputs(3u, 1u);
    let _e5 = payload_u32_;
    setVertex(0u, VertexOutput(vec4((f32(_e5) + f32(grid_1.x)))));
    return;
}

@task @payload(payload_vec3h) @workgroup_size(1, 1, 1)
fn ts_vec3h() {
    payload_vec3h = vec3<f16>(1h, 2h, 3h);
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @payload(payload_vec3h) @workgroup_size(1, 1, 1)
fn ms_vec3h(@builtin(num_workgroups) grid_2: vec3<u32>) {
    setMeshOutputs(3u, 1u);
    let _e6 = payload_vec3h.y;
    setVertex(0u, VertexOutput(vec4((f32(_e6) + f32(grid_2.x)))));
    return;
}

@task @payload(payload_structure) @workgroup_size(1, 1, 1)
fn ts_structure() {
    payload_structure = Data(1u, vec3(2f));
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @payload(payload_structure) @workgroup_size(1, 1, 1)
fn ms_structure(@builtin(num_workgroups) grid_3: vec3<u32>) {
    setMeshOutputs(3u, 1u);
    let _e7 = payload_structure.b.x;
    setVertex(0u, VertexOutput(vec4((_e7 + f32(grid_3.x)))));
    return;
}
