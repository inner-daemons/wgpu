enable wgpu_mesh_shader;

const positions = array(
    vec4(0., 1., 0., 1.),
    vec4(-1., -1., 0., 1.),
    vec4(1., -1., 0., 1.)
);
const colors = array(
    vec4(0., 1., 0., 1.),
    vec4(0., 0., 1., 1.),
    vec4(1., 0., 0., 1.)
);

struct TaskPayload {
    color_mask: vec4<f32>,
    visible: bool,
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

var<task_payload> payload: TaskPayload;

@task
@payload(payload)
@workgroup_size(1)
fn ts_main() {
    payload.color_mask = vec4(1.0, 1.0, 0.0, 1.0);
    payload.visible = true;
    emitMeshTasks(1, 1, 1);
}

fn write_triangle(vertex_mask: vec4<f32>, cull: bool) {
    for (var i = 0u; i < 3; i++) {
        setVertex(i, VertexOutput(positions[i], colors[i] * vertex_mask));
    }
    setPrimitiveIndices(0, vec3(0, 1, 2));
    setPrimitive(0, PrimitiveOutput(cull, vec4(1.0, 0.0, 1.0, 1.0)));
}

@mesh(triangles)
@vertices(3, VertexOutput)
@primitives(1, PrimitiveOutput)
@payload(payload)
@workgroup_size(1)
fn ms_main() {
    setMeshOutputs(3, 1);
    write_triangle(payload.color_mask, !payload.visible);
}

// Pipelines without a task shader need a mesh shader without a payload.
@mesh(triangles)
@vertices(3, VertexOutput)
@primitives(1, PrimitiveOutput)
@workgroup_size(1)
fn ms_no_ts() {
    setMeshOutputs(3, 1);
    write_triangle(vec4(1.0), false);
}

@fragment
fn fs_main(vertex: VertexOutput, primitive: PrimitiveInput) -> @location(0) vec4<f32> {
    return vertex.color * primitive.color_mask;
}
