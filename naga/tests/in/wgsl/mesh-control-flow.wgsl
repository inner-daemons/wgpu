enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}
struct PrimitiveOutput {
    @builtin(cull_primitive) cull: bool,
}

@group(0) @binding(0) var<uniform> counts: vec4<u32>;

fn set_unless_odd(i: u32) {
    if i % 2 == 1 {
        return;
    }
    setPrimitive(i, PrimitiveOutput(true));
}

@mesh(triangles) @vertices(64, VertexOutput) @primitives(64, PrimitiveOutput) @workgroup_size(16)
fn ms_main(@builtin(local_invocation_index) lid: u32) {
    setMeshOutputs(counts.x, counts.y);

    for (var i = lid; i < counts.x; i += 16) {
        setVertex(i, VertexOutput(vec4(f32(i))));
    }

    switch counts.z {
        case 0: {
            setPrimitiveIndices(lid, vec3(0, 1, 2));
        }
        case 1, 2: {
            if lid == 3 {
                break;
            }
            setPrimitiveIndices(lid, vec3(2, 1, 0));
        }
        default: {}
    }

    if counts.x > 3 {
        if lid < counts.y {
            set_unless_odd(lid);
        } else {
            setVertex(0, VertexOutput());
        }
    }

    var i = 0u;
    loop {
        if i == lid {
            continue;
        }
        setPrimitive(i, PrimitiveOutput(false));

        continuing {
            setPrimitiveIndices(i, vec3(i, i, i));
            i++;
            break if i >= counts.y;
        }
    }

    if lid != 0 {
        return;
    }
    setVertex(1, VertexOutput(vec4(1.0)));
}
