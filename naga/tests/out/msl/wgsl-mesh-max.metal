// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct type_2 {
    metal::uint4 inner[959];
};
struct Payload {
    type_2 data;
};
struct VertexOutput {
    metal::float4 position;
    metal::float4 a;
    metal::float4 b;
    metal::float4 c;
};
struct PrimitiveOutput {
    metal::float4 d;
    metal::float4 e;
    metal::float4 f;
    metal::float4 g;
};
struct type_4 {
    uint inner[3328];
};

struct ts_mainInput {
};
[[max_total_threads_per_threadgroup(128)]] [[object]] void ts_main(
  metal::mesh_grid_properties nagaMeshGrid
, uint lid [[thread_index_in_threadgroup]]
, object_data Payload& payload [[payload]]
) {
    if (lid == 0u) {
        payload = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    payload.data.inner[lid] = metal::uint4(lid);
    if (lid == 0u) {
        metal::uint3 grid_1 = metal::uint3(1u, 1u, 1u);
        if (metal::any(grid_1 > 256u) || grid_1.x > 1024u / metal::max(grid_1.y, 1u) / metal::max(grid_1.z, 1u)) {
            grid_1 = metal::uint3(0u);
        }
        nagaMeshGrid.set_threadgroups_per_grid(grid_1);
    }
}

uint naga_mod(uint lhs, uint rhs) {
    return lhs % metal::select(rhs, 1u, rhs == 0u);
}


struct ms_mainInput {
};
struct ms_mainVertexOutput {
    metal::float4 position [[position]];
    metal::float4 a [[user(loc0), center_perspective]];
    metal::float4 b [[user(loc1), center_perspective]];
    metal::float4 c [[user(loc2), center_perspective]];
};
struct ms_mainPrimitiveOutput {
    metal::float4 d [[user(loc3), flat]];
    metal::float4 e [[user(loc4), flat]];
    metal::float4 f [[user(loc5), flat]];
    metal::float4 g [[user(loc6), flat]];
};
[[max_total_threads_per_threadgroup(128)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, ms_mainPrimitiveOutput, 256, 256, metal::topology::triangle> meshOutput
, uint lid_1 [[thread_index_in_threadgroup]]
, object_data Payload const& payload [[payload]]
) {
    threadgroup struct {
        type_4 memory;
    } nagaWorkgroupMemory;
    threadgroup type_4& memory = nagaWorkgroupMemory.memory;
    if (lid_1 == 0u) {
        memory = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    uint lid_2 = {};
    uint i = {};
    uint zero_init_index = {};
    memory.inner[lid_1] = lid_1;
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    uint _e48 = metal::min(256u, 256u);
    uint _e49 = metal::min(256u, 256u);
    bool _e53 = (_e48 == 0u) || (_e49 == 0u);
    uint _e54 = _e53 ? 0u : _e48;
    uint _e55 = _e53 ? 0u : _e49;
    if (lid_1 == 0u) {
        meshOutput.set_primitive_count(_e55);
    }
    zero_init_index = lid_1;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e62 = zero_init_index;
            zero_init_index = _e62 + 128u;
        }
        loop_init = false;
        uint _e59 = zero_init_index;
        if (_e59 < _e54) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e59, ms_mainVertexOutput { value.position, value.a, value.b, value.c });
    }
    zero_init_index = lid_1;
    uint2 loop_bound_1 = uint2(4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (metal::all(loop_bound_1 == uint2(0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e70 = zero_init_index;
            zero_init_index = _e70 + 128u;
        }
        loop_init_1 = false;
        uint _e66 = zero_init_index;
        if (_e66 < _e55) {
        } else {
            break;
        }
        const uint first_index = _e66 * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
        const auto value_1 = PrimitiveOutput {};
        meshOutput.set_primitive(_e66, ms_mainPrimitiveOutput { value_1.d, value_1.e, value_1.f, value_1.g });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    lid_2 = lid_1;
    uint _e6 = lid_2;
    i = uint {};
    i = _e6;
    uint2 loop_bound_2 = uint2(4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (metal::all(loop_bound_2 == uint2(0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e41 = i;
            i = _e41 + 128u;
        }
        loop_init_2 = false;
        uint _e8 = i;
        if (_e8 < 256u) {
        } else {
            break;
        }
        {
            uint _e13 = i;
            uint _e16 = payload.data.inner[_e13].x;
            uint _e18 = i;
            uint _e20 = memory.inner[_e18];
            metal::float4 _e23 = metal::float4(static_cast<float>(_e16 + _e20));
            uint _e24 = i;
            if (_e24 < _e54) {
                const auto value_2 = VertexOutput {_e23, _e23, _e23, _e23};
                meshOutput.set_vertex(_e24, ms_mainVertexOutput { value_2.position, value_2.a, value_2.b, value_2.c });
            }
            uint _e26 = i;
            if (_e26 < _e55) {
                const auto value_3 = PrimitiveOutput {_e23, _e23, _e23, _e23};
                meshOutput.set_primitive(_e26, ms_mainPrimitiveOutput { value_3.d, value_3.e, value_3.f, value_3.g });
            }
            uint _e28 = i;
            uint _e29 = i;
            uint _e30 = i;
            uint _e35 = i;
            if (_e28 < _e55) {
                const uint first_index_1 = _e28 * 3u;
                const auto indices_1 = metal::min(metal::uint3(_e29, naga_mod(_e30 + 1u, 256u), naga_mod(_e35 + 2u, 256u)), metal::uint3(_e54 - 1u));
                meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
                meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
                meshOutput.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
            }
        }
    }
    return;
}


struct ms_num_workgroupsInput {
};
struct ms_num_workgroupsVertexOutput {
    metal::float4 position [[position]];
    metal::float4 a [[user(loc0), center_perspective]];
    metal::float4 b [[user(loc1), center_perspective]];
    metal::float4 c [[user(loc2), center_perspective]];
};
struct ms_num_workgroupsPrimitiveOutput {
    metal::float4 d [[user(loc3), flat]];
    metal::float4 e [[user(loc4), flat]];
    metal::float4 f [[user(loc5), flat]];
    metal::float4 g [[user(loc6), flat]];
};
[[max_total_threads_per_threadgroup(128)]] [[mesh]] void ms_num_workgroups(
  metal::mesh<ms_num_workgroupsVertexOutput, ms_num_workgroupsPrimitiveOutput, 256, 256, metal::topology::triangle> meshOutput_1
, uint lid_3 [[thread_index_in_threadgroup]]
, metal::uint3 grid [[threadgroups_per_grid]]
, object_data Payload const& payload [[payload]]
) {
    threadgroup struct {
        type_4 memory;
    } nagaWorkgroupMemory_1;
    threadgroup type_4& memory = nagaWorkgroupMemory_1.memory;
    if (lid_3 == 0u) {
        memory = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    uint lid_4 = {};
    uint i_1 = {};
    uint zero_init_index_1 = {};
    memory.inner[lid_3] = grid.x;
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    uint _e50 = metal::min(256u, 256u);
    uint _e51 = metal::min(256u, 256u);
    bool _e55 = (_e50 == 0u) || (_e51 == 0u);
    uint _e56 = _e55 ? 0u : _e50;
    uint _e57 = _e55 ? 0u : _e51;
    if (lid_3 == 0u) {
        meshOutput_1.set_primitive_count(_e57);
    }
    zero_init_index_1 = lid_3;
    uint2 loop_bound_3 = uint2(4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (metal::all(loop_bound_3 == uint2(0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            uint _e64 = zero_init_index_1;
            zero_init_index_1 = _e64 + 128u;
        }
        loop_init_3 = false;
        uint _e61 = zero_init_index_1;
        if (_e61 < _e56) {
        } else {
            break;
        }
        const auto value_4 = VertexOutput {};
        meshOutput_1.set_vertex(_e61, ms_num_workgroupsVertexOutput { value_4.position, value_4.a, value_4.b, value_4.c });
    }
    zero_init_index_1 = lid_3;
    uint2 loop_bound_4 = uint2(4294967295u);
    bool loop_init_4 = true;
    while(true) {
        if (metal::all(loop_bound_4 == uint2(0u))) { break; }
        loop_bound_4 -= uint2(loop_bound_4.y == 0u, 1u);
        if (!loop_init_4) {
            uint _e72 = zero_init_index_1;
            zero_init_index_1 = _e72 + 128u;
        }
        loop_init_4 = false;
        uint _e68 = zero_init_index_1;
        if (_e68 < _e57) {
        } else {
            break;
        }
        const uint first_index_2 = _e68 * 3u;
        const auto indices_2 = metal::uint3 {};
        meshOutput_1.set_index(first_index_2 + 0u, static_cast<metal::uchar>(indices_2.x));
        meshOutput_1.set_index(first_index_2 + 1u, static_cast<metal::uchar>(indices_2.y));
        meshOutput_1.set_index(first_index_2 + 2u, static_cast<metal::uchar>(indices_2.z));
        const auto value_5 = PrimitiveOutput {};
        meshOutput_1.set_primitive(_e68, ms_num_workgroupsPrimitiveOutput { value_5.d, value_5.e, value_5.f, value_5.g });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    lid_4 = lid_3;
    uint _e8 = lid_4;
    i_1 = uint {};
    i_1 = _e8;
    uint2 loop_bound_5 = uint2(4294967295u);
    bool loop_init_5 = true;
    while(true) {
        if (metal::all(loop_bound_5 == uint2(0u))) { break; }
        loop_bound_5 -= uint2(loop_bound_5.y == 0u, 1u);
        if (!loop_init_5) {
            uint _e43 = i_1;
            i_1 = _e43 + 128u;
        }
        loop_init_5 = false;
        uint _e10 = i_1;
        if (_e10 < 256u) {
        } else {
            break;
        }
        {
            uint _e15 = i_1;
            uint _e18 = payload.data.inner[_e15].x;
            uint _e20 = i_1;
            uint _e22 = memory.inner[_e20];
            metal::float4 _e25 = metal::float4(static_cast<float>(_e18 + _e22));
            uint _e26 = i_1;
            if (_e26 < _e56) {
                const auto value_6 = VertexOutput {_e25, _e25, _e25, _e25};
                meshOutput_1.set_vertex(_e26, ms_num_workgroupsVertexOutput { value_6.position, value_6.a, value_6.b, value_6.c });
            }
            uint _e28 = i_1;
            if (_e28 < _e57) {
                const auto value_7 = PrimitiveOutput {_e25, _e25, _e25, _e25};
                meshOutput_1.set_primitive(_e28, ms_num_workgroupsPrimitiveOutput { value_7.d, value_7.e, value_7.f, value_7.g });
            }
            uint _e30 = i_1;
            uint _e31 = i_1;
            uint _e32 = i_1;
            uint _e37 = i_1;
            if (_e30 < _e57) {
                const uint first_index_3 = _e30 * 3u;
                const auto indices_3 = metal::min(metal::uint3(_e31, naga_mod(_e32 + 1u, 256u), naga_mod(_e37 + 2u, 256u)), metal::uint3(_e56 - 1u));
                meshOutput_1.set_index(first_index_3 + 0u, static_cast<metal::uchar>(indices_3.x));
                meshOutput_1.set_index(first_index_3 + 1u, static_cast<metal::uchar>(indices_3.y));
                meshOutput_1.set_index(first_index_3 + 2u, static_cast<metal::uchar>(indices_3.z));
            }
        }
    }
    return;
}
