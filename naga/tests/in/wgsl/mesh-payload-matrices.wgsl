// Matrices in payloads, in all the ways that HLSL needs its own code for.
enable wgpu_mesh_shader;

struct Item {
    small: mat2x2<f32>,
    m: mat3x3<f32>,
    f: f32,
}
struct Payload {
    small: mat3x2<f32>,
    smalls: array<mat4x2<f32>, 2>,
    big: mat3x3<f32>,
    bigs: array<mat4x4<f32>, 2>,
    items: array<Item, 2>,
    v: vec3<f32>,
    flags: array<array<u32, 2>, 3>,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

var<task_payload> payload: Payload;
var<task_payload> array_payload: array<mat2x2<f32>, 3>;
var<task_payload> matrix_payload: mat2x2<f32>;

fn load(p: ptr<task_payload, Payload>, i: u32) -> Payload {
    let q = *p;
    return q;
}

fn pick(i: u32) -> f32 {
    return payload.big[i][i];
}

@task @payload(payload) @workgroup_size(4)
fn ts_main(@builtin(local_invocation_index) i: u32, @builtin(workgroup_id) id: vec3<u32>) {
    let j = i32(id.x);
    payload.small = mat3x2<f32>();
    payload.small[1] = vec2(1.0);
    payload.small[i] = vec2(2.0);
    payload.small[i][j] = 3.0;
    payload.small[i].y = 4.0;
    payload.smalls[i] = payload.smalls[1];
    payload.smalls[i][1] = payload.smalls[i][j];
    payload.smalls[i][j] = payload.smalls[i][2];
    payload.smalls[i][j][i] = payload.smalls[i][2][i];
    payload.big[1] = payload.big[i];
    payload.big[i] = payload.big[1];
    payload.big[i][i] = payload.big[1][j];
    payload.big[1][2] = payload.big[j][2];
    payload.bigs[i][1] = payload.bigs[i][j];
    payload.bigs[i][j][i] = 5.0;
    payload.bigs[i][1][j] = 6.0;
    payload.bigs[i][j].z = 7.0;
    payload.items[i].m[j][i] = 8.0;
    payload.items[i].small[i] = payload.items[j].small[1];
    payload.items[i].m[i] = payload.items[j].m[1];
    payload.items[i] = payload.items[j];
    let s = payload.smalls;
    let b = payload.bigs;
    let t = payload.items[i].small;
    payload.smalls = s;
    payload.bigs = b;
    payload.small = payload.small * t[0].x;
    payload.v[i] = payload.v[j];
    payload.flags[i] = payload.flags[1];
    let whole = load(&payload, i);
    payload.bigs = whole.bigs;
    payload.v = whole.v * pick(i);
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(4)
fn ms_main(@builtin(local_invocation_index) i: u32, @builtin(workgroup_id) id: vec3<u32>) {
    let j = i32(id.x);
    setMeshOutputs(3, 1);
    let s = payload.smalls;
    let b = payload.bigs;
    let w = load(&payload, i);
    var x = payload.small[i][j] + payload.small[i].x + payload.smalls[i][j].y;
    x += payload.big[i][i] + payload.items[i].small[i][i] + payload.items[j].m[1][i];
    x += payload.v[i] + pick(i) + s[1][i].x + b[i][1].x;
    x += w.v.x + w.items[i].m[1].x + w.smalls[1][1].x;
    x += (payload.items[i].small * payload.small[2]).x + payload.bigs[j][i].x + payload.bigs[j][0].x;
    x += determinant(payload.big);
    setVertex(i, VertexOutput(vec4(x)));
}

@task @payload(array_payload) @workgroup_size(4)
fn ts_array(@builtin(local_invocation_index) i: u32) {
    array_payload[i][1] = array_payload[1][i];
    let q = array_payload;
    array_payload = q;
    array_payload[2] = q[i];
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(array_payload) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(4)
fn ms_array(@builtin(local_invocation_index) i: u32) {
    setMeshOutputs(3, 1);
    let q = array_payload;
    setVertex(i, VertexOutput(vec4(array_payload[i][i], q[i][1])));
}

@task @payload(matrix_payload) @workgroup_size(4)
fn ts_matrix(@builtin(local_invocation_index) i: u32) {
    matrix_payload[i] = matrix_payload[1];
    matrix_payload = matrix_payload * 2.0;
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(matrix_payload) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(4)
fn ms_matrix(@builtin(local_invocation_index) i: u32) {
    setMeshOutputs(3, 1);
    setVertex(i, VertexOutput(vec4(matrix_payload[i], matrix_payload[1])));
}
