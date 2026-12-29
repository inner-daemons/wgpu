enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

struct PrimitiveOutput {
    @builtin(cull_primitive) cull: bool,
}

fn set_vertex(i_1: u32, position: vec2<f32>) {
    setVertex(i_1, VertexOutput(vec4<f32>(position, 0f, 1f), vec4(1f)));
    return;
}

fn set_vertices(count: u32) {
    var i_2: u32 = 0u;

    loop {
        let _e3 = i_2;
        if (_e3 < count) {
        } else {
            break;
        }
        {
            let _e5 = i_2;
            let _e6 = i_2;
            let _e8 = i_2;
            set_vertex(_e5, vec2<f32>(f32(_e6), f32((_e8 % 2u))));
        }
        continuing {
            let _e14 = i_2;
            i_2 = (_e14 + 1u);
        }
    }
    return;
}

fn set_vertices_and_cull(count_1: u32) {
    set_vertices(count_1);
    setPrimitive(0u, PrimitiveOutput(false));
    return;
}

fn set_first_triangle() {
    setPrimitiveIndices(0u, vec3<u32>(0u, 1u, 2u));
    return;
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1, PrimitiveOutput) @workgroup_size(1, 1, 1)
fn ms_triangles() {
    setMeshOutputs(3u, 1u);
    set_vertices_and_cull(3u);
    set_first_triangle();
    return;
}

@mesh(lines) @vertices(64, VertexOutput) @primitives(63) @workgroup_size(1, 1, 1)
fn ms_lines() {
    var i: u32 = 0u;

    setMeshOutputs(64u, 63u);
    set_vertices(64u);
    loop {
        let _e5 = i;
        if (_e5 < 63u) {
        } else {
            break;
        }
        {
            let _e8 = i;
            let _e9 = i;
            let _e10 = i;
            setPrimitiveIndices(_e8, vec2<u32>(_e9, (_e10 + 1u)));
        }
        continuing {
            let _e15 = i;
            i = (_e15 + 1u);
        }
    }
    return;
}
