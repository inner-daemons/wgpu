enable wgpu_mesh_shader;
enable primitive_index;

struct Camera { view_proj: mat4x4<f32>, planes: array<vec4<f32>, 6> }
struct Meshlet {
    center: vec3<f32>,
    radius: f32,
    first_vertex: u32,
    vertex_count: u32,
    first_triangle: u32,
    triangle_count: u32,
}
struct Payload { ids: array<u32, 32> }
struct V { @builtin(position) position: vec4<f32>, @location(0) normal: vec3<f32> }
struct P { @builtin(primitive_index) index: u32, @location(1) @interpolate(per_primitive) meshlet: u32 }

@group(0) @binding(0) var<uniform> cameras: array<Camera, 2>;
@group(0) @binding(1) var<storage, read> meshlets: array<Meshlet>;
@group(0) @binding(2) var<storage, read> positions: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read> normals: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read> triangles: array<vec3<u32>>;

var<task_payload> payload: Payload;
var<workgroup> visible: atomic<u32>;

fn is_visible(m: Meshlet) -> bool {
    for (var eye = 0u; eye < 2; eye++) {
        var inside = true;
        for (var p = 0u; p < 6; p++) {
            let plane = cameras[eye].planes[p];
            inside = inside && dot(plane.xyz, m.center) + plane.w > -m.radius;
        }
        if inside { return true; }
    }
    return false;
}

@task @payload(payload) @workgroup_size(32)
fn ts_main(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) i: u32) {
    let id = group.x * 32 + i;
    if id < arrayLength(&meshlets) && is_visible(meshlets[id]) {
        payload.ids[atomicAdd(&visible, 1u)] = id;
    }
    let count = workgroupUniformLoad(&visible);
    emitMeshTasks(count, 1, 1);
}

@mesh(triangles) @payload(payload) @vertices(64, V) @primitives(124, P) @workgroup_size(64)
fn ms_main(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) i: u32,
    @builtin(view_index) view: u32,
) {
    let id = payload.ids[group.x];
    let m = meshlets[id];
    setMeshOutputs(m.vertex_count, m.triangle_count);
    for (var v = i; v < m.vertex_count; v += 64) {
        let n = m.first_vertex + v;
        setVertex(v, V(cameras[view].view_proj * positions[n], normals[n].xyz));
    }
    for (var t = i; t < m.triangle_count; t += 64) {
        setPrimitiveIndices(t, triangles[m.first_triangle + t]);
        setPrimitive(t, P(t, id));
    }
}

@fragment
fn fs_main(v: V) -> @location(0) vec4<f32> {
    return vec4(normalize(v.normal) * 0.5 + 0.5, 1.0);
}

@fragment
fn fs_debug(p: P) -> @location(0) vec4<f32> {
    let hash = (p.meshlet * 124 + p.index) * 2654435761u;
    return unpack4x8unorm(hash | 0xff000000u);
}
