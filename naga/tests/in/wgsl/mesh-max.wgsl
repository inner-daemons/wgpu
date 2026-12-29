enable wgpu_mesh_shader;

struct Payload {
    data: array<vec4<u32>, 959>,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) a: vec4<f32>,
    @location(1) b: vec4<f32>,
    @location(2) c: vec4<f32>,
}
struct PrimitiveOutput {
    @location(3) @interpolate(per_primitive) d: vec4<f32>,
    @location(4) @interpolate(per_primitive) e: vec4<f32>,
    @location(5) @interpolate(per_primitive) f: vec4<f32>,
    @location(6) @interpolate(per_primitive) g: vec4<f32>,
}

var<task_payload> payload: Payload;
var<workgroup> memory: array<u32, 3328>;

fn set_all(lid: u32) {
    for (var i = lid; i < 256; i += 128) {
        let value = vec4(f32(payload.data[i].x + memory[i]));
        setVertex(i, VertexOutput(value, value, value, value));
        setPrimitive(i, PrimitiveOutput(value, value, value, value));
        setPrimitiveIndices(i, vec3(i, (i + 1) % 256, (i + 2) % 256));
    }
}

@task @payload(payload) @workgroup_size(128)
fn ts_main(@builtin(local_invocation_index) lid: u32) {
    payload.data[lid] = vec4(lid);
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles)
@payload(payload)
@vertices(256, VertexOutput)
@primitives(256, PrimitiveOutput)
@workgroup_size(128)
fn ms_main(@builtin(local_invocation_index) lid: u32) {
    memory[lid] = lid;
    workgroupBarrier();
    setMeshOutputs(256, 256);
    set_all(lid);
}

@mesh(triangles)
@payload(payload)
@vertices(256, VertexOutput)
@primitives(256, PrimitiveOutput)
@workgroup_size(128)
fn ms_num_workgroups(
    @builtin(local_invocation_index) lid: u32,
    @builtin(num_workgroups) grid: vec3<u32>,
) {
    memory[lid] = grid.x;
    workgroupBarrier();
    setMeshOutputs(256, 256);
    set_all(lid);
}
