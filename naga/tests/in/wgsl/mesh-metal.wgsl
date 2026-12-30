// What only matters in MSL: built-in inputs without `draw_index`, a view mask with a gap,
// pointers to vectors that may be packed, and names that Metal or naga use too.

enable wgpu_mesh_shader;

struct Payload {
    packed: vec3<f32>,
    grid: u32,
    aligned: vec3<f32>,
}
struct Inputs {
    @builtin(global_invocation_id) global_invocation_id: vec3<u32>,
    @builtin(local_invocation_id) local_invocation_id: vec3<u32>,
    @builtin(local_invocation_index) local_invocation_index: u32,
    @builtin(workgroup_id) workgroup_id: vec3<u32>,
    @builtin(num_workgroups) num_workgroups: vec3<u32>,
    @builtin(num_subgroups) num_subgroups: u32,
    @builtin(subgroup_id) subgroup_id: u32,
    @builtin(subgroup_size) subgroup_size: u32,
    @builtin(subgroup_invocation_id) subgroup_invocation_id: u32,
}
struct Vertex {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) _point_size: f32,
}
struct Primitive {
    @location(2) @interpolate(per_primitive) color: vec4<f32>,
    @location(3) @interpolate(per_primitive) position: vec4<f32>,
}

var<task_payload> payload: Payload;
var<workgroup> nagaMeshGrid: u32;
var<private> meshOutput: u32;

fn sum(inputs: Inputs) -> u32 {
    return inputs.global_invocation_id.x + inputs.local_invocation_id.x + inputs.local_invocation_index
        + inputs.workgroup_id.x + inputs.num_workgroups.x + inputs.num_subgroups + inputs.subgroup_id
        + inputs.subgroup_size + inputs.subgroup_invocation_id;
}
fn store(vector: ptr<task_payload, vec3<f32>>, component: u32) {
    (*vector)[component] = 1.0;
    (*vector).z = 2.0;
}
fn barrier() {
    workgroupBarrier();
}

@task @payload(payload) @workgroup_size(4)
fn ts_structure(inputs: Inputs) {
    store(&payload.packed, inputs.local_invocation_index);
    store(&payload.aligned, inputs.local_invocation_index);
    if inputs.local_invocation_index == 0 {
        payload.grid = sum(inputs);
        nagaMeshGrid = 1;
    }
    barrier();
    let grid = workgroupUniformLoad(&nagaMeshGrid);
    emitMeshTasks(grid, 1, 1);
}

@task @payload(payload) @workgroup_size(4)
fn ts_unused_payload(@builtin(num_workgroups) num_workgroups: vec3<u32>) {
    emitMeshTasks(num_workgroups.x, 1, 1);
}

@mesh(points) @payload(payload) @vertices(4, Vertex) @primitives(4, Primitive) @workgroup_size(4)
fn ms_parameters(
    @builtin(global_invocation_id) global_invocation_id: vec3<u32>,
    @builtin(local_invocation_id) local_invocation_id: vec3<u32>,
    @builtin(workgroup_id) workgroup_id: vec3<u32>,
    @builtin(num_workgroups) num_workgroups: vec3<u32>,
    @builtin(num_subgroups) num_subgroups: u32,
    @builtin(subgroup_id) subgroup_id: u32,
    @builtin(subgroup_size) subgroup_size: u32,
    @builtin(subgroup_invocation_id) subgroup_invocation_id: u32,
    @builtin(view_index) view_index: u32,
) {
    setMeshOutputs(4, 4);
    meshOutput = global_invocation_id.x + local_invocation_id.x + workgroup_id.x + num_workgroups.x
        + num_subgroups + subgroup_id + subgroup_size + subgroup_invocation_id;
    barrier();
    workgroupBarrier();
    let value = vec4(f32(meshOutput), f32(view_index), payload.packed.xy);
    let first_index = local_invocation_id.x;
    setVertex(first_index, Vertex(value, value, 1.0));
    setPrimitive(first_index, Primitive(value, value));
    setPrimitiveIndices(first_index, first_index);
}

@mesh(lines) @vertices(4, Vertex) @primitives(4) @workgroup_size(4)
fn ms_structure(inputs: Inputs) {
    setMeshOutputs(4, 4);
    setVertex(inputs.local_invocation_index, Vertex(vec4(f32(sum(inputs))), vec4(1.0), 1.0));
    setPrimitiveIndices(inputs.local_invocation_index, vec2(0, 1));
}

@compute @workgroup_size(4)
fn cs_main() {
    workgroupBarrier();
}
