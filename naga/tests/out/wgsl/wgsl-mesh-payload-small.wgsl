enable f16;
enable wgpu_mesh_shader;

struct Small {
    value: f16,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

var<task_payload> payload_f16_: f16;
var<task_payload> payload_vec3h: vec3<f16>;
var<task_payload> payload_u32_: u32;
var<task_payload> payload_bool: bool;
var<task_payload> payload_structure: Small;

@task @payload(payload_f16_) @workgroup_size(1, 1, 1)
fn ts_f16_() {
    payload_f16_ = 1h;
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @payload(payload_f16_) @workgroup_size(1, 1, 1)
fn ms_f16_() {
    setMeshOutputs(3u, 1u);
    let _e4 = payload_f16_;
    setVertex(0u, VertexOutput(vec4(f32(_e4))));
    return;
}

@task @payload(payload_vec3h) @workgroup_size(1, 1, 1)
fn ts_vec3h() {
    payload_vec3h = vec3<f16>(1h, 2h, 3h);
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @payload(payload_vec3h) @workgroup_size(1, 1, 1)
fn ms_vec3h() {
    setMeshOutputs(3u, 1u);
    let _e5 = payload_vec3h.y;
    setVertex(0u, VertexOutput(vec4(f32(_e5))));
    return;
}

@task @payload(payload_u32_) @workgroup_size(1, 1, 1)
fn ts_u32_() {
    payload_u32_ = 7u;
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @payload(payload_u32_) @workgroup_size(1, 1, 1)
fn ms_u32_() {
    setMeshOutputs(3u, 1u);
    let _e4 = payload_u32_;
    setVertex(0u, VertexOutput(vec4(f32(_e4))));
    return;
}

@task @payload(payload_bool) @workgroup_size(1, 1, 1)
fn ts_bool() {
    payload_bool = true;
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @payload(payload_bool) @workgroup_size(1, 1, 1)
fn ms_bool() {
    setMeshOutputs(3u, 1u);
    let _e4 = payload_bool;
    setVertex(0u, VertexOutput(vec4(f32(_e4))));
    return;
}

@task @payload(payload_structure) @workgroup_size(1, 1, 1)
fn ts_structure() {
    payload_structure = Small(1h);
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @payload(payload_structure) @workgroup_size(1, 1, 1)
fn ms_structure() {
    setMeshOutputs(3u, 1u);
    let _e5 = payload_structure.value;
    setVertex(0u, VertexOutput(vec4(f32(_e5))));
    return;
}
