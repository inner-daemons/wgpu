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

fn set_all(lid_3: u32) {
    var i: u32;

    i = lid_3;
    loop {
        let _e2 = i;
        if (_e2 < 256u) {
        } else {
            break;
        }
        {
            let _e7 = i;
            let _e10 = payload.data[_e7].x;
            let _e12 = i;
            let _e14 = memory[_e12];
            let value = vec4(f32((_e10 + _e14)));
            let _e18 = i;
            setVertex(_e18, VertexOutput(value, value, value, value));
            let _e20 = i;
            setPrimitive(_e20, PrimitiveOutput(value, value, value, value));
            let _e22 = i;
            let _e23 = i;
            let _e24 = i;
            let _e29 = i;
            setPrimitiveIndices(_e22, vec3<u32>(_e23, ((_e24 + 1u) % 256u), ((_e29 + 2u) % 256u)));
        }
        continuing {
            let _e35 = i;
            i = (_e35 + 128u);
        }
    }
    return;
}

@task @payload(payload) @workgroup_size(128, 1, 1)
fn ts_main(@builtin(local_invocation_index) lid: u32) {
    payload.data[lid] = vec4(lid);
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(256, VertexOutput) @primitives(256, PrimitiveOutput) @payload(payload) @workgroup_size(128, 1, 1)
fn ms_main(@builtin(local_invocation_index) lid_1: u32) {
    memory[lid_1] = lid_1;
    workgroupBarrier();
    setMeshOutputs(256u, 256u);
    set_all(lid_1);
    return;
}

@mesh(triangles) @vertices(256, VertexOutput) @primitives(256, PrimitiveOutput) @payload(payload) @workgroup_size(128, 1, 1)
fn ms_num_workgroups(@builtin(local_invocation_index) lid_2: u32, @builtin(num_workgroups) grid: vec3<u32>) {
    memory[lid_2] = grid.x;
    workgroupBarrier();
    setMeshOutputs(256u, 256u);
    set_all(lid_2);
    return;
}
