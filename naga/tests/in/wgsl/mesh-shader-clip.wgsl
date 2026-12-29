enable wgpu_mesh_shader;
enable clip_distances;

struct OnePlane {
    @builtin(position) position: vec4<f32>,
    @builtin(clip_distances) clip: array<f32, 1>,
}
struct SevenPlanes {
    @builtin(position) position: vec4<f32>,
    @builtin(clip_distances) clip: array<f32, 7>,
}

@mesh(triangles) @vertices(3, OnePlane) @primitives(1) @workgroup_size(1)
fn ms_one() {
    setMeshOutputs(3, 1);
    setVertex(0, OnePlane(vec4(0.0, 1.0, 0.0, 1.0), array(0.5)));
}

@mesh(triangles) @vertices(3, SevenPlanes) @primitives(1) @workgroup_size(1)
fn ms_seven() {
    setMeshOutputs(3, 1);
    var vertex: SevenPlanes;
    for (var i = 0u; i < 7; i++) {
        vertex.clip[i] = f32(i);
    }
    setVertex(0, vertex);
}
