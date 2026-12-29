enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

struct PrimitiveOutput {
    @builtin(cull_primitive) cull: bool,
}

@group(0) @binding(0)
var<uniform> counts: vec4<u32>;

fn set_unless_odd(i_2: u32) {
    if ((i_2 % 2u) == 1u) {
        return;
    }
    setPrimitive(i_2, PrimitiveOutput(true));
    return;
}

@mesh(triangles) @vertices(64, VertexOutput) @primitives(64, PrimitiveOutput) @workgroup_size(16, 1, 1)
fn ms_main(@builtin(local_invocation_index) lid: u32) {
    var i: u32;
    var i_1: u32 = 0u;

    let _e3 = counts.x;
    let _e6 = counts.y;
    setMeshOutputs(_e3, _e6);
    i = lid;
    loop {
        let _e8 = i;
        let _e11 = counts.x;
        if (_e8 < _e11) {
        } else {
            break;
        }
        {
            let _e13 = i;
            let _e14 = i;
            setVertex(_e13, VertexOutput(vec4(f32(_e14))));
        }
        continuing {
            let _e18 = i;
            i = (_e18 + 16u);
        }
    }
    let _e23 = counts.z;
    switch _e23 {
        case 0u: {
            setPrimitiveIndices(lid, vec3<u32>(0u, 1u, 2u));
        }
        case 1u, 2u: {
            if (lid == 3u) {
                break;
            }
            setPrimitiveIndices(lid, vec3<u32>(2u, 1u, 0u));
        }
        default: {
        }
    }
    let _e36 = counts.x;
    if (_e36 > 3u) {
        let _e41 = counts.y;
        if (lid < _e41) {
            set_unless_odd(lid);
        } else {
            setVertex(0u, VertexOutput());
        }
    }
    loop {
        let _e47 = i_1;
        if (_e47 == lid) {
            continue;
        }
        let _e49 = i_1;
        setPrimitive(_e49, PrimitiveOutput(false));
        continuing {
            let _e52 = i_1;
            let _e53 = i_1;
            let _e54 = i_1;
            let _e55 = i_1;
            setPrimitiveIndices(_e52, vec3<u32>(_e53, _e54, _e55));
            let _e58 = i_1;
            i_1 = (_e58 + 1u);
            let _e60 = i_1;
            let _e63 = counts.y;
            break if (_e60 >= _e63);
        }
    }
    if (lid != 0u) {
        return;
    }
    setVertex(1u, VertexOutput(vec4(1f)));
    return;
}
