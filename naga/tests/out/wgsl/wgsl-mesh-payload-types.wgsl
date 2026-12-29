enable wgpu_mesh_shader;

struct Inner {
    direction: vec3<f32>,
    length: f32,
    flags: vec2<u32>,
}

struct Nested {
    inner: Inner,
    scale: f32,
}

struct Payload {
    transform: mat4x4<f32>,
    normal_matrix: mat3x3<f32>,
    small: mat2x2<f32>,
    tall: mat2x3<f32>,
    direction: vec3<f32>,
    length: f32,
    nested: Nested,
    items: array<Inner, 3>,
    offsets: array<vec3<f32>, 2>,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec3<f32>,
}

var<task_payload> payload: Payload;

@task @payload(payload) @workgroup_size(1, 1, 1)
fn ts_main() {
    var i: u32 = 0u;

    payload.transform = mat4x4<f32>(vec4(1f), vec4(2f), vec4(3f), vec4(4f));
    payload.normal_matrix[1] = vec3<f32>(1f, 2f, 3f);
    payload.small[0][1] = 5f;
    payload.tall = mat2x3<f32>(vec3(1f), vec3(2f));
    payload.direction = vec3<f32>(0f, 1f, 0f);
    payload.length = 2f;
    payload.nested = Nested(Inner(vec3(1f), 3f, vec2<u32>(1u, 2u)), 4f);
    loop {
        let _e52 = i;
        if (_e52 < 3u) {
        } else {
            break;
        }
        {
            let _e57 = i;
            let _e59 = i;
            let _e62 = i;
            let _e63 = i;
            payload.items[_e57] = Inner(vec3(f32(_e59)), 1f, vec2<u32>(_e62, _e63));
        }
        continuing {
            let _e68 = i;
            i = (_e68 + 1u);
        }
    }
    payload.offsets[1] = vec3(0.5f);
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @payload(payload) @workgroup_size(1, 1, 1)
fn ms_main() {
    var i_1: u32 = 0u;

    setMeshOutputs(3u, 1u);
    loop {
        let _e4 = i_1;
        if (_e4 < 3u) {
        } else {
            break;
        }
        {
            let _e9 = i_1;
            let item = payload.items[_e9];
            let _e17 = i_1;
            let _e21 = payload.offsets[(_e17 & 1u)];
            let _e25 = payload.direction;
            let _e28 = payload.length;
            let _e35 = payload.nested.inner.direction;
            let _e39 = payload.nested.scale;
            let position = ((((item.direction * item.length) + _e21) + (_e25 * _e28)) + (_e35 * _e39));
            let _e42 = i_1;
            let _e45 = payload.transform;
            let _e50 = payload.small[0][1];
            let _e55 = payload.normal_matrix;
            let _e59 = payload.tall[0];
            setVertex(_e42, VertexOutput((_e45 * vec4<f32>(position, _e50)), (_e55 * _e59)));
        }
        continuing {
            let _e63 = i_1;
            i_1 = (_e63 + 1u);
        }
    }
    setPrimitiveIndices(0u, vec3<u32>(0u, 1u, 2u));
    return;
}
