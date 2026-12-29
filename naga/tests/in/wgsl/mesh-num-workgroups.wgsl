enable wgpu_mesh_shader;
enable f16;

struct Data {
    a: u32,
    b: vec3<f32>,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

var<task_payload> payload_f16: f16;
var<task_payload> payload_u32: u32;
var<task_payload> payload_vec3h: vec3<f16>;
var<task_payload> payload_structure: Data;

@task @payload(payload_f16) @workgroup_size(1)
fn ts_f16() {
    payload_f16 = 1.0h;
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload_f16) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_f16(@builtin(num_workgroups) grid: vec3<u32>) {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(f32(payload_f16) + f32(grid.x))));
}

@task @payload(payload_u32) @workgroup_size(1)
fn ts_u32() {
    payload_u32 = 7;
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload_u32) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_u32(@builtin(num_workgroups) grid: vec3<u32>) {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(f32(payload_u32) + f32(grid.x))));
}

@task @payload(payload_vec3h) @workgroup_size(1)
fn ts_vec3h() {
    payload_vec3h = vec3(1.0h, 2.0h, 3.0h);
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload_vec3h) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_vec3h(@builtin(num_workgroups) grid: vec3<u32>) {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(f32(payload_vec3h.y) + f32(grid.x))));
}

@task @payload(payload_structure) @workgroup_size(1)
fn ts_structure() {
    payload_structure = Data(1, vec3(2.0));
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload_structure) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_structure(@builtin(num_workgroups) grid: vec3<u32>) {
    setMeshOutputs(3, 1);
    setVertex(0, VertexOutput(vec4(payload_structure.b.x + f32(grid.x))));
}
