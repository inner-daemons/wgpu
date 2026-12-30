// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct Data {
    uint a;
    char _pad1[12];
    metal::float3 b;
};
struct VertexOutput {
    metal::float4 position;
};

[[max_total_threads_per_threadgroup(1)]] [[object]] void ts_f16_(
  metal::mesh_grid_properties nagaMeshGrid
, uint __local_invocation_index [[thread_index_in_threadgroup]]
, object_data half& payload_f16_ [[payload]]
) {
    if (__local_invocation_index == 0u) {
        payload_f16_ = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    payload_f16_ = 1.0h;
    if (__local_invocation_index == 0u) {
        metal::uint3 grid_4 = metal::uint3(1u, 1u, 1u);
        if (metal::any(grid_4 > 256u) || grid_4.x > 1024u / metal::max(grid_4.y, 1u) / metal::max(grid_4.z, 1u)) {
            grid_4 = metal::uint3(0u);
        }
        nagaMeshGrid.set_threadgroups_per_grid(grid_4);
    }
}


struct ms_f16_Input {
};
struct ms_f16_VertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_f16_(
  metal::mesh<ms_f16_VertexOutput, void, 3, 1, metal::topology::triangle> meshOutput
, metal::uint3 grid [[threadgroups_per_grid]]
, uint local_invocation_index [[thread_index_in_threadgroup]]
, object_data half const& payload_f16_ [[payload]]
) {
    uint zero_init_index = {};
    uint _e14 = metal::min(3u, 3u);
    uint _e15 = metal::min(1u, 1u);
    bool _e19 = (_e14 == 0u) || (_e15 == 0u);
    uint _e20 = _e19 ? 0u : _e14;
    uint _e21 = _e19 ? 0u : _e15;
    if (local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e21);
    }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e28 = zero_init_index;
            zero_init_index = _e28 + 1u;
        }
        loop_init = false;
        uint _e25 = zero_init_index;
        if (_e25 < _e20) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e25, ms_f16_VertexOutput { value.position });
    }
    if (local_invocation_index < _e21) {
        const uint first_index = local_invocation_index * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    half _e5 = payload_f16_;
    if (0u < _e20) {
        const auto value_1 = VertexOutput {metal::float4(static_cast<float>(_e5) + static_cast<float>(grid.x))};
        meshOutput.set_vertex(0u, ms_f16_VertexOutput { value_1.position });
    }
    return;
}


[[max_total_threads_per_threadgroup(1)]] [[object]] void ts_u32_(
  metal::mesh_grid_properties nagaMeshGrid_1
, uint __local_invocation_index [[thread_index_in_threadgroup]]
, object_data uint& payload_u32_ [[payload]]
) {
    if (__local_invocation_index == 0u) {
        payload_u32_ = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    payload_u32_ = 7u;
    if (__local_invocation_index == 0u) {
        metal::uint3 grid_5 = metal::uint3(1u, 1u, 1u);
        if (metal::any(grid_5 > 256u) || grid_5.x > 1024u / metal::max(grid_5.y, 1u) / metal::max(grid_5.z, 1u)) {
            grid_5 = metal::uint3(0u);
        }
        nagaMeshGrid_1.set_threadgroups_per_grid(grid_5);
    }
}


struct ms_u32_Input {
};
struct ms_u32_VertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_u32_(
  metal::mesh<ms_u32_VertexOutput, void, 3, 1, metal::topology::triangle> meshOutput_1
, metal::uint3 grid_1 [[threadgroups_per_grid]]
, uint local_invocation_index_1 [[thread_index_in_threadgroup]]
, object_data uint const& payload_u32_ [[payload]]
) {
    uint zero_init_index_1 = {};
    uint _e14 = metal::min(3u, 3u);
    uint _e15 = metal::min(1u, 1u);
    bool _e19 = (_e14 == 0u) || (_e15 == 0u);
    uint _e20 = _e19 ? 0u : _e14;
    uint _e21 = _e19 ? 0u : _e15;
    if (local_invocation_index_1 == 0u) {
        meshOutput_1.set_primitive_count(_e21);
    }
    zero_init_index_1 = local_invocation_index_1;
    uint2 loop_bound_1 = uint2(4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (metal::all(loop_bound_1 == uint2(0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e28 = zero_init_index_1;
            zero_init_index_1 = _e28 + 1u;
        }
        loop_init_1 = false;
        uint _e25 = zero_init_index_1;
        if (_e25 < _e20) {
        } else {
            break;
        }
        const auto value_2 = VertexOutput {};
        meshOutput_1.set_vertex(_e25, ms_u32_VertexOutput { value_2.position });
    }
    if (local_invocation_index_1 < _e21) {
        const uint first_index_1 = local_invocation_index_1 * 3u;
        const auto indices_1 = metal::uint3 {};
        meshOutput_1.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput_1.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
        meshOutput_1.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    uint _e5 = payload_u32_;
    if (0u < _e20) {
        const auto value_3 = VertexOutput {metal::float4(static_cast<float>(_e5) + static_cast<float>(grid_1.x))};
        meshOutput_1.set_vertex(0u, ms_u32_VertexOutput { value_3.position });
    }
    return;
}


[[max_total_threads_per_threadgroup(1)]] [[object]] void ts_vec3h(
  metal::mesh_grid_properties nagaMeshGrid_2
, uint __local_invocation_index [[thread_index_in_threadgroup]]
, object_data metal::half3& payload_vec3h [[payload]]
) {
    if (__local_invocation_index == 0u) {
        payload_vec3h = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    payload_vec3h = metal::half3(1.0h, 2.0h, 3.0h);
    if (__local_invocation_index == 0u) {
        metal::uint3 grid_6 = metal::uint3(1u, 1u, 1u);
        if (metal::any(grid_6 > 256u) || grid_6.x > 1024u / metal::max(grid_6.y, 1u) / metal::max(grid_6.z, 1u)) {
            grid_6 = metal::uint3(0u);
        }
        nagaMeshGrid_2.set_threadgroups_per_grid(grid_6);
    }
}


struct ms_vec3hInput {
};
struct ms_vec3hVertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_vec3h(
  metal::mesh<ms_vec3hVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput_2
, metal::uint3 grid_2 [[threadgroups_per_grid]]
, uint local_invocation_index_2 [[thread_index_in_threadgroup]]
, object_data metal::half3 const& payload_vec3h [[payload]]
) {
    uint zero_init_index_2 = {};
    uint _e15 = metal::min(3u, 3u);
    uint _e16 = metal::min(1u, 1u);
    bool _e20 = (_e15 == 0u) || (_e16 == 0u);
    uint _e21 = _e20 ? 0u : _e15;
    uint _e22 = _e20 ? 0u : _e16;
    if (local_invocation_index_2 == 0u) {
        meshOutput_2.set_primitive_count(_e22);
    }
    zero_init_index_2 = local_invocation_index_2;
    uint2 loop_bound_2 = uint2(4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (metal::all(loop_bound_2 == uint2(0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e29 = zero_init_index_2;
            zero_init_index_2 = _e29 + 1u;
        }
        loop_init_2 = false;
        uint _e26 = zero_init_index_2;
        if (_e26 < _e21) {
        } else {
            break;
        }
        const auto value_4 = VertexOutput {};
        meshOutput_2.set_vertex(_e26, ms_vec3hVertexOutput { value_4.position });
    }
    if (local_invocation_index_2 < _e22) {
        const uint first_index_2 = local_invocation_index_2 * 3u;
        const auto indices_2 = metal::uint3 {};
        meshOutput_2.set_index(first_index_2 + 0u, static_cast<metal::uchar>(indices_2.x));
        meshOutput_2.set_index(first_index_2 + 1u, static_cast<metal::uchar>(indices_2.y));
        meshOutput_2.set_index(first_index_2 + 2u, static_cast<metal::uchar>(indices_2.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    half _e6 = payload_vec3h.y;
    if (0u < _e21) {
        const auto value_5 = VertexOutput {metal::float4(static_cast<float>(_e6) + static_cast<float>(grid_2.x))};
        meshOutput_2.set_vertex(0u, ms_vec3hVertexOutput { value_5.position });
    }
    return;
}


[[max_total_threads_per_threadgroup(1)]] [[object]] void ts_structure(
  metal::mesh_grid_properties nagaMeshGrid_3
, uint __local_invocation_index [[thread_index_in_threadgroup]]
, object_data Data& payload_structure [[payload]]
) {
    if (__local_invocation_index == 0u) {
        payload_structure = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    payload_structure = Data {1u, {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}, metal::float3(2.0)};
    if (__local_invocation_index == 0u) {
        metal::uint3 grid_7 = metal::uint3(1u, 1u, 1u);
        if (metal::any(grid_7 > 256u) || grid_7.x > 1024u / metal::max(grid_7.y, 1u) / metal::max(grid_7.z, 1u)) {
            grid_7 = metal::uint3(0u);
        }
        nagaMeshGrid_3.set_threadgroups_per_grid(grid_7);
    }
}


struct ms_structureInput {
};
struct ms_structureVertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_structure(
  metal::mesh<ms_structureVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput_3
, metal::uint3 grid_3 [[threadgroups_per_grid]]
, uint local_invocation_index_3 [[thread_index_in_threadgroup]]
, object_data Data const& payload_structure [[payload]]
) {
    uint zero_init_index_3 = {};
    uint _e15 = metal::min(3u, 3u);
    uint _e16 = metal::min(1u, 1u);
    bool _e20 = (_e15 == 0u) || (_e16 == 0u);
    uint _e21 = _e20 ? 0u : _e15;
    uint _e22 = _e20 ? 0u : _e16;
    if (local_invocation_index_3 == 0u) {
        meshOutput_3.set_primitive_count(_e22);
    }
    zero_init_index_3 = local_invocation_index_3;
    uint2 loop_bound_3 = uint2(4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (metal::all(loop_bound_3 == uint2(0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            uint _e29 = zero_init_index_3;
            zero_init_index_3 = _e29 + 1u;
        }
        loop_init_3 = false;
        uint _e26 = zero_init_index_3;
        if (_e26 < _e21) {
        } else {
            break;
        }
        const auto value_6 = VertexOutput {};
        meshOutput_3.set_vertex(_e26, ms_structureVertexOutput { value_6.position });
    }
    if (local_invocation_index_3 < _e22) {
        const uint first_index_3 = local_invocation_index_3 * 3u;
        const auto indices_3 = metal::uint3 {};
        meshOutput_3.set_index(first_index_3 + 0u, static_cast<metal::uchar>(indices_3.x));
        meshOutput_3.set_index(first_index_3 + 1u, static_cast<metal::uchar>(indices_3.y));
        meshOutput_3.set_index(first_index_3 + 2u, static_cast<metal::uchar>(indices_3.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    float _e7 = payload_structure.b.x;
    if (0u < _e21) {
        const auto value_7 = VertexOutput {metal::float4(_e7 + static_cast<float>(grid_3.x))};
        meshOutput_3.set_vertex(0u, ms_structureVertexOutput { value_7.position });
    }
    return;
}
