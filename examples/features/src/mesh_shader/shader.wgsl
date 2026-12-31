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

const positions = array(
    vec4(0., 1., 0., 1.),
    vec4(-1., -1., 0., 1.),
    vec4(1., -1., 0., 1.),
);
const colors = array(
    vec4(0., 1., 0., 1.),
    vec4(0., 0., 1., 1.),
    vec4(1., 0., 0., 1.),
);

var<task_payload> payload: Payload;

@task
@payload(payload)
@workgroup_size(1)
fn ts_main() {
    payload.color_mask = vec4(1., 1., 0., 1.);
    // One mesh shader workgroup, which receives the payload.
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles)
@payload(payload)
@vertices(3, VertexOutput)
@primitives(1, PrimitiveOutput)
@workgroup_size(1)
fn ms_main() {
    // Has to come before the other `set` functions.
    setMeshOutputs(3, 1);

    for (var i = 0u; i < 3u; i++) {
        setVertex(i, VertexOutput(positions[i], colors[i] * payload.color_mask));
    }

    setPrimitiveIndices(0, vec3(0, 1, 2));
    setPrimitive(0, PrimitiveOutput(false, vec4(1., 0., 1., 1.)));
}

@fragment
fn fs_main(vertex: VertexOutput, primitive: PrimitiveInput) -> @location(0) vec4<f32> {
    return vertex.color * primitive.color_mask;
}
