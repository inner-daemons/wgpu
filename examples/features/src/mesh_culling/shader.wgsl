enable wgpu_mesh_shader;

// `INSTANCES_PER_ROW` and `MESHLETS_PER_TASK` must match `mod.rs`.
const INSTANCES_PER_ROW = 8u;
const INSTANCE_SPACING = 3.5;
const MESHLETS_PER_TASK = 32u;

struct Scene {
    view_proj: mat4x4<f32>,
    // The camera that culling and levels of detail use. It is the camera that
    // draws, unless it has been frozen.
    planes: array<vec4<f32>, 6>,
    eye: vec3<f32>,
    // 0 is off and 1 is on. 2 draws only what 1 would cull, for the test.
    culling: u32,
    // The first meshlet and the meshlet count of each level of detail.
    lods: array<vec4<u32>, 3>,
}

struct Meshlet {
    // A sphere around all vertices: center and radius.
    sphere: vec4<f32>,
    // A cone around all triangle normals: axis, and the sine of its half angle.
    cone: vec4<f32>,
    vertex_offset: u32,
    vertex_count: u32,
    triangle_offset: u32,
    triangle_count: u32,
}

struct Vertex {
    position: vec3<f32>,
    normal: vec3<f32>,
}

@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var<storage> meshlets: array<Meshlet>;
@group(0) @binding(2) var<storage> vertices: array<Vertex>;
// For each meshlet, the indices into `vertices` of the vertices that it uses.
@group(0) @binding(3) var<storage> meshlet_vertices: array<u32>;
// For each meshlet, its triangles as three 8-bit indices into its own vertices.
@group(0) @binding(4) var<storage> meshlet_triangles: array<u32>;

struct Payload {
    offset: vec3<f32>,
    meshlets: array<u32, MESHLETS_PER_TASK>,
}
var<task_payload> payload: Payload;

var<workgroup> visible: atomic<u32>;
var<workgroup> visible_total: u32;

fn instance_offset(instance: u32) -> vec3<f32> {
    let cell = vec2(instance % INSTANCES_PER_ROW, instance / INSTANCES_PER_ROW);
    let grid = (vec2<f32>(cell) - f32(INSTANCES_PER_ROW - 1u) / 2.0) * INSTANCE_SPACING;
    return vec3(grid.x, 0.0, grid.y);
}

fn is_visible(center: vec3<f32>, radius: f32, cone: vec4<f32>) -> bool {
    // Frustum: the sphere is entirely outside one of the planes.
    for (var i = 0u; i < 6u; i++) {
        if dot(scene.planes[i], vec4(center, 1.0)) < -radius {
            return false;
        }
    }
    // Cone: every triangle faces away from the camera, wherever it is in the sphere.
    let to_center = center - scene.eye;
    return dot(to_center, cone.xyz) < cone.w * length(to_center) + radius;
}

// Each task workgroup tests up to `MESHLETS_PER_TASK` meshlets of one instance,
// and dispatches one mesh workgroup for each visible one.
@task
@payload(payload)
@workgroup_size(MESHLETS_PER_TASK)
fn ts_main(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) index: u32,
) {
    let offset = instance_offset(group.y);
    let distance = length(offset - scene.eye);
    let lod = scene.lods[u32(distance > 12.0) + u32(distance > 20.0)];

    let meshlet_in_lod = group.x * MESHLETS_PER_TASK + index;
    if meshlet_in_lod < lod.y {
        let meshlet = meshlets[lod.x + meshlet_in_lod];
        let center = meshlet.sphere.xyz + offset;
        let culled = scene.culling != 0u && !is_visible(center, meshlet.sphere.w, meshlet.cone);
        if culled == (scene.culling == 2u) {
            // The meshlets to draw have to be next to each other in the payload.
            let slot = atomicAdd(&visible, 1u);
            payload.meshlets[slot] = lod.x + meshlet_in_lod;
        }
    }
    if index == 0u {
        payload.offset = offset;
    }

    workgroupBarrier();
    if index == 0u {
        visible_total = atomicLoad(&visible);
    }
    // The arguments of `emitMeshTasks` must be the same for all invocations.
    emitMeshTasks(workgroupUniformLoad(&visible_total), 1, 1);
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec3<f32>,
}
struct PrimitiveOutput {
    @location(1) @interpolate(per_primitive) color: vec3<f32>,
}

@mesh(triangles)
@payload(payload)
@vertices(64, VertexOutput)
@primitives(124, PrimitiveOutput)
@workgroup_size(64)
fn ms_main(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) index: u32,
) {
    let meshlet_index = payload.meshlets[group.x];
    let meshlet = meshlets[meshlet_index];
    setMeshOutputs(meshlet.vertex_count, meshlet.triangle_count);

    if index < meshlet.vertex_count {
        let vertex = vertices[meshlet_vertices[meshlet.vertex_offset + index]];
        let position = scene.view_proj * vec4(vertex.position + payload.offset, 1.0);
        setVertex(index, VertexOutput(position, vertex.normal));
    }

    // A pseudo-random color for each meshlet.
    let color = unpack4x8unorm((meshlet_index + 1u) * 0x9e3779b9u).xyz;
    // There are up to twice as many triangles as invocations.
    for (var i = index; i < meshlet.triangle_count; i += 64u) {
        let corners = unpack4xU8(meshlet_triangles[meshlet.triangle_offset + i]);
        setPrimitiveIndices(i, corners.xyz);
        setPrimitive(i, PrimitiveOutput(color * 0.8 + 0.2));
    }
}

struct FragmentInput {
    @location(0) normal: vec3<f32>,
    @location(1) @interpolate(per_primitive) color: vec3<f32>,
}

@fragment
fn fs_main(input: FragmentInput) -> @location(0) vec4<f32> {
    let light = max(dot(normalize(input.normal), normalize(vec3(0.4, 1.0, 0.3))), 0.0);
    return vec4(input.color * (0.2 + 0.8 * light), 1.0);
}
