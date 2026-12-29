enable wgpu_mesh_shader;

struct Payload {
    color_mask: vec4<f32>,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

struct PrimitiveOutput {
    @builtin(cull_primitive) cull: bool,
    @location(1) @interpolate(per_primitive) color_mask: vec4<f32>,
}

struct PrimitiveInput {
    @location(1) @interpolate(per_primitive) color_mask: vec4<f32>,
}

var<task_payload> payload: Payload;

@task @payload(payload) @workgroup_size(1, 1, 1)
fn ts_main() {
    payload.color_mask = vec4<f32>(1f, 1f, 0f, 1f);
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, PrimitiveOutput) @payload(payload) @workgroup_size(1, 1, 1)
fn ms_main() {
    var i: u32 = 0u;

    setMeshOutputs(3u, 1u);
    loop {
        let _e4 = i;
        if (_e4 < 3u) {
        } else {
            break;
        }
        {
            let _e7 = i;
            let _e8 = i;
            let _e26 = i;
            let _e46 = payload.color_mask;
            setVertex(_e7, VertexOutput(array<vec4<f32>, 3>(vec4<f32>(0f, 1f, 0f, 1f), vec4<f32>(-1f, -1f, 0f, 1f), vec4<f32>(1f, -1f, 0f, 1f))[_e8], (array<vec4<f32>, 3>(vec4<f32>(0f, 1f, 0f, 1f), vec4<f32>(0f, 0f, 1f, 1f), vec4<f32>(1f, 0f, 0f, 1f))[_e26] * _e46)));
        }
        continuing {
            let _e50 = i;
            i = (_e50 + 1u);
        }
    }
    setPrimitiveIndices(0u, vec3<u32>(0u, 1u, 2u));
    setPrimitive(0u, PrimitiveOutput(false, vec4<f32>(1f, 0f, 1f, 1f)));
    return;
}

@fragment
fn fs_main(vertex: VertexOutput, primitive: PrimitiveInput) -> @location(0) vec4<f32> {
    return (vertex.color * primitive.color_mask);
}
