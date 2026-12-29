enable clip_distances;
enable wgpu_mesh_shader;

struct OnePlane {
    @builtin(position) position: vec4<f32>,
    @builtin(clip_distances) clip: array<f32, 1>,
}

struct SevenPlanes {
    @builtin(position) position: vec4<f32>,
    @builtin(clip_distances) clip: array<f32, 7>,
}

@mesh(triangles) @vertices(3, OnePlane) @primitives(1) @workgroup_size(1, 1, 1)
fn ms_one() {
    setMeshOutputs(3u, 1u);
    setVertex(0u, OnePlane(vec4<f32>(0f, 1f, 0f, 1f), array<f32, 1>(0.5f)));
    return;
}

@mesh(triangles) @vertices(3, SevenPlanes) @primitives(1) @workgroup_size(1, 1, 1)
fn ms_seven() {
    var vertex: SevenPlanes;
    var i: u32 = 0u;

    setMeshOutputs(3u, 1u);
    loop {
        let _e5 = i;
        if (_e5 < 7u) {
        } else {
            break;
        }
        {
            let _e9 = i;
            let _e11 = i;
            vertex.clip[_e9] = f32(_e11);
        }
        continuing {
            let _e14 = i;
            i = (_e14 + 1u);
        }
    }
    let _e17 = vertex;
    setVertex(0u, _e17);
    return;
}
