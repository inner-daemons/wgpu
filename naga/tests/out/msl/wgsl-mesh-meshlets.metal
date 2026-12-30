// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct _mslBufferSizes {
    uint size1;
    uint size2;
    uint size3;
    uint size4;
};

struct type_3 {
    metal::float4 inner[6];
};
struct Camera {
    metal::float4x4 view_proj;
    type_3 planes;
};
struct Meshlet {
    metal::packed_float3 center;
    float radius;
    uint first_vertex;
    uint vertex_count;
    uint first_triangle;
    uint triangle_count;
};
struct type_6 {
    uint inner[32];
};
struct Payload {
    type_6 ids;
};
struct V {
    metal::float4 position;
    metal::float3 normal;
};
struct P {
    uint index;
    uint meshlet;
};
struct type_7 {
    Camera inner[2];
};
typedef Meshlet type_8[1];
typedef metal::float4 type_9[1];
typedef metal::uint3 type_11[1];

bool is_visible(
    Meshlet m,
    constant type_7& cameras
) {
    uint eye = 0u;
    bool inside = {};
    uint p_1 = {};
    bool local_1 = {};
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e39 = eye;
            eye = _e39 + 1u;
        }
        loop_init = false;
        uint _e3 = eye;
        if (_e3 < 2u) {
        } else {
            break;
        }
        {
            inside = true;
            p_1 = 0u;
            uint2 loop_bound_1 = uint2(4294967295u);
            bool loop_init_1 = true;
            while(true) {
                if (metal::all(loop_bound_1 == uint2(0u))) { break; }
                loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
                if (!loop_init_1) {
                    uint _e34 = p_1;
                    p_1 = _e34 + 1u;
                }
                loop_init_1 = false;
                uint _e10 = p_1;
                if (_e10 < 6u) {
                } else {
                    break;
                }
                {
                    uint _e14 = eye;
                    uint _e17 = p_1;
                    metal::float4 plane = cameras.inner[_e14].planes.inner[_e17];
                    bool _e20 = inside;
                    if (_e20) {
                        local_1 = (metal::dot(plane.xyz, m.center) + plane.w) > -(m.radius);
                    } else {
                        local_1 = false;
                    }
                    bool _e32 = local_1;
                    inside = _e32;
                }
            }
            bool _e36 = inside;
            if (_e36) {
                return true;
            }
        }
    }
    return false;
}

struct ts_mainInput {
};
[[max_total_threads_per_threadgroup(32)]] [[object]] void ts_main(
  metal::mesh_grid_properties nagaMeshGrid
, metal::uint3 group [[threadgroup_position_in_grid]]
, uint i [[thread_index_in_threadgroup]]
, constant type_7& cameras [[user(fake0)]]
, device type_8 const& meshlets [[user(fake0)]]
, object_data Payload& payload [[payload]]
, constant _mslBufferSizes& _buffer_sizes [[user(fake0)]]
) {
    threadgroup struct {
        metal::atomic_uint visible;
    } nagaWorkgroupMemory;
    threadgroup metal::atomic_uint& visible = nagaWorkgroupMemory.visible;
    if (i == 0u) {
        payload = {};
        metal::atomic_store_explicit(&visible, 0, metal::memory_order_relaxed);
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    bool local = {};
    uint id = (group.x * 32u) + i;
    if (id < (1 + (_buffer_sizes.size1 - 0 - 32) / 32)) {
        Meshlet _e13 = meshlets[id];
        bool _e14 = is_visible(_e13, cameras);
        local = _e14;
    } else {
        local = false;
    }
    bool _e16 = local;
    if (_e16) {
        uint _e21 = metal::atomic_fetch_add_explicit(&visible, 1u, metal::memory_order_relaxed);
        payload.ids.inner[_e21] = id;
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    uint _e24 = metal::atomic_load_explicit(&visible, metal::memory_order_relaxed);
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    if (i == 0u) {
        metal::uint3 grid = metal::uint3(_e24, 1u, 1u);
        if (metal::any(grid > 256u) || grid.x > 1024u / metal::max(grid.y, 1u) / metal::max(grid.z, 1u)) {
            grid = metal::uint3(0u);
        }
        nagaMeshGrid.set_threadgroups_per_grid(grid);
    }
}


struct ms_mainInput {
};
struct ms_mainVertexOutput {
    metal::float4 position [[position]];
    metal::float3 normal [[user(loc0), center_perspective]];
};
struct ms_mainPrimitiveOutput {
    uint index [[primitive_id]];
    uint meshlet [[user(loc1), flat]];
};
[[max_total_threads_per_threadgroup(64)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, ms_mainPrimitiveOutput, 64, 124, metal::topology::triangle> meshOutput
, metal::uint3 group_1 [[threadgroup_position_in_grid]]
, uint i_1 [[thread_index_in_threadgroup]]
, uint view [[amplification_id]]
, constant type_7& cameras [[user(fake0)]]
, device type_8 const& meshlets [[user(fake0)]]
, device type_9 const& positions [[user(fake0)]]
, device type_9 const& normals [[user(fake0)]]
, device type_11 const& triangles [[user(fake0)]]
, object_data Payload const& payload [[payload]]
, constant _mslBufferSizes& _buffer_sizes [[user(fake0)]]
) {
    uint v = {};
    uint t = {};
    uint zero_init_index = {};
    uint id_1 = payload.ids.inner[group_1.x];
    Meshlet m_1 = meshlets[id_1];
    uint _e56 = metal::min(m_1.vertex_count, 64u);
    uint _e57 = metal::min(m_1.triangle_count, 124u);
    bool _e61 = (_e56 == 0u) || (_e57 == 0u);
    uint _e62 = _e61 ? 0u : _e56;
    uint _e63 = _e61 ? 0u : _e57;
    if (i_1 == 0u) {
        meshOutput.set_primitive_count(_e63);
    }
    if (i_1 < _e62) {
        const auto value = V {};
        meshOutput.set_vertex(i_1, ms_mainVertexOutput { value.position, value.normal });
    }
    zero_init_index = i_1;
    uint2 loop_bound_2 = uint2(4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (metal::all(loop_bound_2 == uint2(0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e73 = zero_init_index;
            zero_init_index = _e73 + 64u;
        }
        loop_init_2 = false;
        uint _e69 = zero_init_index;
        if (_e69 < _e63) {
        } else {
            break;
        }
        const uint first_index = _e69 * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
        const auto value_1 = P {};
        meshOutput.set_primitive(_e69, ms_mainPrimitiveOutput { value_1.index, value_1.meshlet });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    v = i_1;
    uint2 loop_bound_3 = uint2(4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (metal::all(loop_bound_3 == uint2(0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            uint _e34 = v;
            v = _e34 + 64u;
        }
        loop_init_3 = false;
        uint _e14 = v;
        if (_e14 < m_1.vertex_count) {
        } else {
            break;
        }
        {
            uint _e18 = v;
            uint n = m_1.first_vertex + _e18;
            uint _e20 = v;
            metal::float4x4 _e24 = cameras.inner[view].view_proj;
            metal::float4 _e27 = positions[n];
            metal::float4 _e31 = normals[n];
            if (_e20 < _e62) {
                const auto value_2 = V {_e24 * _e27, _e31.xyz};
                meshOutput.set_vertex(_e20, ms_mainVertexOutput { value_2.position, value_2.normal });
            }
        }
    }
    t = i_1;
    uint2 loop_bound_4 = uint2(4294967295u);
    bool loop_init_4 = true;
    while(true) {
        if (metal::all(loop_bound_4 == uint2(0u))) { break; }
        loop_bound_4 -= uint2(loop_bound_4.y == 0u, 1u);
        if (!loop_init_4) {
            uint _e51 = t;
            t = _e51 + 64u;
        }
        loop_init_4 = false;
        uint _e38 = t;
        if (_e38 < m_1.triangle_count) {
        } else {
            break;
        }
        {
            uint _e41 = t;
            uint _e44 = t;
            metal::uint3 _e47 = triangles[m_1.first_triangle + _e44];
            if (_e41 < _e63) {
                const uint first_index_1 = _e41 * 3u;
                const auto indices_1 = metal::min(_e47, metal::uint3(_e62 - 1u));
                meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
                meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
                meshOutput.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
            }
            uint _e48 = t;
            uint _e49 = t;
            if (_e48 < _e63) {
                const auto value_3 = P {_e49, id_1};
                meshOutput.set_primitive(_e48, ms_mainPrimitiveOutput { value_3.index, value_3.meshlet });
            }
        }
    }
    return;
}


struct fs_mainInput {
    metal::float3 normal [[user(loc0), center_perspective]];
};
struct fs_mainOutput {
    metal::float4 member_2 [[color(0)]];
};
fragment fs_mainOutput fs_main(
  fs_mainInput varyings_2 [[stage_in]]
, metal::float4 position [[position]]
) {
    const V v_1 = { position, varyings_2.normal };
    return fs_mainOutput { metal::float4((metal::normalize(v_1.normal) * 0.5) + metal::float3(0.5), 1.0) };
}


struct fs_debugInput {
    uint meshlet [[user(loc1), flat]];
};
struct fs_debugOutput {
    metal::float4 member_3 [[color(0)]];
};
fragment fs_debugOutput fs_debug(
  fs_debugInput varyings_3 [[stage_in]]
, uint index [[primitive_id]]
) {
    const P p = { index, varyings_3.meshlet };
    uint hash = ((p.meshlet * 124u) + p.index) * 2654435761u;
    return fs_debugOutput { metal::unpack_unorm4x8_to_float(hash | 4278190080u) };
}
