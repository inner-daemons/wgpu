enable wgpu_mesh_shader;
enable primitive_index;

struct Camera {
    view_proj: mat4x4<f32>,
    planes: array<vec4<f32>, 6>,
}

struct Meshlet {
    center: vec3<f32>,
    radius: f32,
    first_vertex: u32,
    vertex_count: u32,
    first_triangle: u32,
    triangle_count: u32,
}

struct Payload {
    ids: array<u32, 32>,
}

struct V {
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec3<f32>,
}

struct P {
    @builtin(primitive_index) index: u32,
    @location(1) @interpolate(per_primitive) meshlet: u32,
}

@group(0) @binding(0)
var<uniform> cameras: array<Camera, 2>;
@group(0) @binding(1)
var<storage> meshlets: array<Meshlet>;
@group(0) @binding(2)
var<storage> positions: array<vec4<f32>>;
@group(0) @binding(3)
var<storage> normals: array<vec4<f32>>;
@group(0) @binding(4)
var<storage> triangles: array<vec3<u32>>;
var<task_payload> payload: Payload;
var<workgroup> visible: atomic<u32>;

fn is_visible(m: Meshlet) -> bool {
    var eye: u32 = 0u;
    var inside: bool;
    var p_1: u32;
    var local_1: bool;

    loop {
        let _e3 = eye;
        if (_e3 < 2u) {
        } else {
            break;
        }
        {
            inside = true;
            p_1 = 0u;
            loop {
                let _e10 = p_1;
                if (_e10 < 6u) {
                } else {
                    break;
                }
                {
                    let _e14 = eye;
                    let _e17 = p_1;
                    let plane = cameras[_e14].planes[_e17];
                    let _e20 = inside;
                    if _e20 {
                        local_1 = ((dot(plane.xyz, m.center) + plane.w) > -(m.radius));
                    } else {
                        local_1 = false;
                    }
                    let _e32 = local_1;
                    inside = _e32;
                }
                continuing {
                    let _e34 = p_1;
                    p_1 = (_e34 + 1u);
                }
            }
            let _e36 = inside;
            if _e36 {
                return true;
            }
        }
        continuing {
            let _e39 = eye;
            eye = (_e39 + 1u);
        }
    }
    return false;
}

@task @payload(payload) @workgroup_size(32, 1, 1)
fn ts_main(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) i: u32) {
    var local: bool;

    let id = ((group.x * 32u) + i);
    if (id < arrayLength((&meshlets))) {
        let _e13 = meshlets[id];
        let _e14 = is_visible(_e13);
        local = _e14;
    } else {
        local = false;
    }
    let _e16 = local;
    if _e16 {
        let _e21 = atomicAdd((&visible), 1u);
        payload.ids[_e21] = id;
    }
    let _e24 = workgroupUniformLoad((&visible));
    emitMeshTasks(_e24, 1u, 1u);
}

@mesh(triangles) @vertices(64, V) @primitives(124, P) @payload(payload) @workgroup_size(64, 1, 1)
fn ms_main(@builtin(workgroup_id) group_1: vec3<u32>, @builtin(local_invocation_index) i_1: u32, @builtin(view_index) view: u32) {
    var v: u32;
    var t: u32;

    let id_1 = payload.ids[group_1.x];
    let m_1 = meshlets[id_1];
    setMeshOutputs(m_1.vertex_count, m_1.triangle_count);
    v = i_1;
    loop {
        let _e14 = v;
        if (_e14 < m_1.vertex_count) {
        } else {
            break;
        }
        {
            let _e18 = v;
            let n = (m_1.first_vertex + _e18);
            let _e20 = v;
            let _e24 = cameras[view].view_proj;
            let _e27 = positions[n];
            let _e31 = normals[n];
            setVertex(_e20, V((_e24 * _e27), _e31.xyz));
        }
        continuing {
            let _e34 = v;
            v = (_e34 + 64u);
        }
    }
    t = i_1;
    loop {
        let _e38 = t;
        if (_e38 < m_1.triangle_count) {
        } else {
            break;
        }
        {
            let _e41 = t;
            let _e44 = t;
            let _e47 = triangles[(m_1.first_triangle + _e44)];
            setPrimitiveIndices(_e41, _e47);
            let _e48 = t;
            let _e49 = t;
            setPrimitive(_e48, P(_e49, id_1));
        }
        continuing {
            let _e51 = t;
            t = (_e51 + 64u);
        }
    }
    return;
}

@fragment
fn fs_main(v_1: V) -> @location(0) vec4<f32> {
    return vec4<f32>(((normalize(v_1.normal) * 0.5f) + vec3(0.5f)), 1f);
}

@fragment
fn fs_debug(p: P) -> @location(0) vec4<f32> {
    let hash = (((p.meshlet * 124u) + p.index) * 2654435761u);
    return unpack4x8unorm((hash | 4278190080u));
}
