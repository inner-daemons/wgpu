enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

var<task_payload> payload: u32;

@task @payload(payload) @workgroup_size(1)
fn ts_main() {
    loop {}
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_main() {
    loop {}
    setMeshOutputs(3, 1);
}
