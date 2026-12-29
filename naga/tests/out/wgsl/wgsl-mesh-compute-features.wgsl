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
@group(0) @binding(0)
var<storage, read_write> total: atomic<u32>;
@group(0) @binding(1)
var<storage, read_write> values: array<u32>;

@task @payload(payload) @workgroup_size(16, 1, 1)
fn ts_main(@builtin(local_invocation_index) i: u32, @builtin(subgroup_invocation_id) subgroup_i: u32) {
    let _e4 = values[i];
    if (_e4 > 3u) {
        let _e9 = atomicAdd((&visible), 1u);
    }
    let _e10 = subgroupAdd(i);
    if (subgroup_i == 0u) {
        payload.sums[(i / 4u)] = _e10;
    }
    storageBarrier();
    workgroupBarrier();
    let _e19 = workgroupUniformLoad((&visible));
    if (i == 0u) {
        payload.count = _e19;
        values[_e19] = _e10;
    }
    emitMeshTasks(_e19, 1u, 1u);
}

@mesh(triangles) @vertices(16, VertexOutput) @primitives(8) @payload(payload) @workgroup_size(16, 1, 1)
fn ms_main(@builtin(local_invocation_index) i_1: u32) {
    let _e9 = payload.sums[(i_1 / 4u)];
    positions[i_1] = vec4<f32>(f32(i_1), f32(_e9), 0f, 1f);
    let _e14 = subgroupMax(i_1);
    let _e16 = atomicMax((&total), _e14);
    workgroupBarrier();
    let _e20 = payload.count;
    setMeshOutputs(16u, _e20);
    let _e23 = positions[i_1];
    let _e30 = positions[((i_1 + 1u) % 16u)];
    setVertex(i_1, VertexOutput((_e23 + _e30)));
    let _e35 = payload.count;
    if (i_1 < _e35) {
        setPrimitiveIndices(i_1, vec3<u32>(i_1, (i_1 + 1u), (_e16 % 16u)));
        values[i_1] = _e14;
        return;
    } else {
        return;
    }
}
