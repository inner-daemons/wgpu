enable wgpu_mesh_shader;
enable f16;

struct Small {
    value: f16,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

var<task_payload> payload_f16: f16;
var<task_payload> payload_vec3h: vec3<f16>;
var<task_payload> payload_u32: u32;
var<task_payload> payload_bool: bool;
var<task_payload> payload_structure: Small;

@task @payload(payload_f16) @workgroup_size(1)
fn ts_f16() {
    payload_f16 = 1.0h;
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload_f16) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_f16() {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(f32(payload_f16))));
}

@task @payload(payload_vec3h) @workgroup_size(1)
fn ts_vec3h() {
    payload_vec3h = vec3(1.0h, 2.0h, 3.0h);
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload_vec3h) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_vec3h() {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(f32(payload_vec3h.y))));
}

@task @payload(payload_u32) @workgroup_size(1)
fn ts_u32() {
    payload_u32 = 7;
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload_u32) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_u32() {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(f32(payload_u32))));
}

@task @payload(payload_bool) @workgroup_size(1)
fn ts_bool() {
    payload_bool = true;
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload_bool) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_bool() {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(f32(payload_bool))));
}

@task @payload(payload_structure) @workgroup_size(1)
fn ts_structure() {
    payload_structure = Small(1.0h);
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload_structure) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_structure() {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(f32(payload_structure.value))));
}
