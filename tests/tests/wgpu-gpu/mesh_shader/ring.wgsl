// The parameters are the number of vertices and primitives, the corner that comes
// first in each triangle, and a seed.

override max_vertices: u32 = 256;
override max_primitives: u32 = 256;

struct V {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, first) data: vec2<u32>,
}
struct P {
    @location(1) @interpolate(per_primitive) data: vec2<u32>,
}

var<task_payload> payload: vec4<u32>;

fn corner(primitive: u32, c: u32) -> u32 {
    return ring_corner(primitive, (c + params.z) % 3, params.x);
}
fn output(lid: u32) {
    for (var i = lid; i < params.x; i += 64) {
        setVertex(i, V(ring(i, params.x), vec2(i, i ^ params.w)));
    }
    for (var i = lid; i < params.y; i += 64) {
        setPrimitiveIndices(i, vec3(corner(i, 0), corner(i, 1), corner(i, 2)));
        setPrimitive(i, P(vec2(i, ~i ^ params.w)));
    }
}

@mesh(triangles)
@vertices(max_vertices, V)
@primitives(max_primitives, P)
@workgroup_size(64)
fn ms_main(@builtin(local_invocation_index) lid: u32) {
    setMeshOutputs(params.x, params.y);
    output(lid);
}

@task
@payload(payload)
@workgroup_size(1)
fn ts_main() {
    payload = params;
    emitMeshTasks(params.x / params.x, 1, 1);
}
@mesh(triangles)
@vertices(max_vertices, V)
@primitives(max_primitives, P)
@payload(payload)
@workgroup_size(64)
fn ms_task(@builtin(local_invocation_index) lid: u32) {
    setMeshOutputs(payload.x, payload.y);
    output(lid);
}

@fragment
fn fs_main(v: V, p: P) -> @location(0) vec4<u32> {
    let r = p.data.x;
    atomicStore(&records[r][1], v.data.x);
    atomicStore(&records[r][2], v.data.y);
    atomicStore(&records[r][3], p.data.y);
    atomicAdd(&records[r][0], 1);
    return vec4(1);
}
