enable wgpu_mesh_shader;

struct Payload {
    count: u32,
    sums: array<u32, 4>,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

var<task_payload> payload: Payload;
var<workgroup> visible: atomic<u32>;
var<workgroup> positions: array<vec4<f32>, 16>;
@group(0) @binding(0) var<storage, read_write> total: atomic<u32>;
@group(0) @binding(1) var<storage, read_write> values: array<u32>;

@task @payload(payload) @workgroup_size(16)
fn ts_main(
    @builtin(local_invocation_index) i: u32,
    @builtin(subgroup_invocation_id) subgroup_i: u32,
) {
    if values[i] > 3 {
        atomicAdd(&visible, 1);
    }
    let sum = subgroupAdd(i);
    if subgroup_i == 0 {
        payload.sums[i / 4] = sum;
    }
    storageBarrier();
    workgroupBarrier();
    let count = workgroupUniformLoad(&visible);
    if i == 0 {
        payload.count = count;
        values[count] = sum;
    }
    emitMeshTasks(count, 1, 1);
}

@mesh(triangles) @payload(payload) @vertices(16, VertexOutput) @primitives(8) @workgroup_size(16)
fn ms_main(@builtin(local_invocation_index) i: u32) {
    positions[i] = vec4(f32(i), f32(payload.sums[i / 4]), 0.0, 1.0);
    let largest = subgroupMax(i);
    let old = atomicMax(&total, largest);
    workgroupBarrier();
    setMeshOutputs(16, payload.count);
    setVertex(i, VertexOutput(positions[i] + positions[(i + 1) % 16]));
    if i < payload.count {
        setPrimitiveIndices(i, vec3(i, i + 1, old % 16));
        values[i] = largest;
    }
}
