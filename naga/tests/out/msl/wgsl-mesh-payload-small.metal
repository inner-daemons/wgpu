// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct Small {
    half value;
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
        metal::uint3 grid = metal::uint3(1u, 1u, 1u);
        if (metal::any(grid > 256u) || grid.x > 1024u / metal::max(grid.y, 1u) / metal::max(grid.z, 1u)) {
            grid = metal::uint3(0u);
        }
        nagaMeshGrid.set_threadgroups_per_grid(grid);
    }
}


struct ms_f16_Input {
};
struct ms_f16_VertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_f16_(
  metal::mesh<ms_f16_VertexOutput, void, 3, 1, metal::topology::triangle> meshOutput
, uint local_invocation_index [[thread_index_in_threadgroup]]
, object_data half const& payload_f16_ [[payload]]
) {
    uint zero_init_index = {};
    uint _e10 = metal::min(3u, 3u);
    uint _e11 = metal::min(1u, 1u);
    bool _e15 = (_e10 == 0u) || (_e11 == 0u);
    uint _e16 = _e15 ? 0u : _e10;
    uint _e17 = _e15 ? 0u : _e11;
    if (local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e17);
    }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e24 = zero_init_index;
            zero_init_index = _e24 + 1u;
        }
        loop_init = false;
        uint _e21 = zero_init_index;
        if (_e21 < _e16) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e21, ms_f16_VertexOutput { value.position });
    }
    if (local_invocation_index < _e17) {
        const uint first_index = local_invocation_index * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    half _e4 = payload_f16_;
    if (0u < _e16) {
        const auto value_1 = VertexOutput {metal::float4(static_cast<float>(_e4))};
        meshOutput.set_vertex(0u, ms_f16_VertexOutput { value_1.position });
    }
    return;
}


[[max_total_threads_per_threadgroup(1)]] [[object]] void ts_vec3h(
  metal::mesh_grid_properties nagaMeshGrid_1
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
        metal::uint3 grid_1 = metal::uint3(1u, 1u, 1u);
        if (metal::any(grid_1 > 256u) || grid_1.x > 1024u / metal::max(grid_1.y, 1u) / metal::max(grid_1.z, 1u)) {
            grid_1 = metal::uint3(0u);
        }
        nagaMeshGrid_1.set_threadgroups_per_grid(grid_1);
    }
}


struct ms_vec3hInput {
};
struct ms_vec3hVertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_vec3h(
  metal::mesh<ms_vec3hVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput_1
, uint local_invocation_index_1 [[thread_index_in_threadgroup]]
, object_data metal::half3 const& payload_vec3h [[payload]]
) {
    uint zero_init_index_1 = {};
    uint _e11 = metal::min(3u, 3u);
    uint _e12 = metal::min(1u, 1u);
    bool _e16 = (_e11 == 0u) || (_e12 == 0u);
    uint _e17 = _e16 ? 0u : _e11;
    uint _e18 = _e16 ? 0u : _e12;
    if (local_invocation_index_1 == 0u) {
        meshOutput_1.set_primitive_count(_e18);
    }
    zero_init_index_1 = local_invocation_index_1;
    uint2 loop_bound_1 = uint2(4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (metal::all(loop_bound_1 == uint2(0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e25 = zero_init_index_1;
            zero_init_index_1 = _e25 + 1u;
        }
        loop_init_1 = false;
        uint _e22 = zero_init_index_1;
        if (_e22 < _e17) {
        } else {
            break;
        }
        const auto value_2 = VertexOutput {};
        meshOutput_1.set_vertex(_e22, ms_vec3hVertexOutput { value_2.position });
    }
    if (local_invocation_index_1 < _e18) {
        const uint first_index_1 = local_invocation_index_1 * 3u;
        const auto indices_1 = metal::uint3 {};
        meshOutput_1.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput_1.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
        meshOutput_1.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    half _e5 = payload_vec3h.y;
    if (0u < _e17) {
        const auto value_3 = VertexOutput {metal::float4(static_cast<float>(_e5))};
        meshOutput_1.set_vertex(0u, ms_vec3hVertexOutput { value_3.position });
    }
    return;
}


[[max_total_threads_per_threadgroup(1)]] [[object]] void ts_u32_(
  metal::mesh_grid_properties nagaMeshGrid_2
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
        metal::uint3 grid_2 = metal::uint3(1u, 1u, 1u);
        if (metal::any(grid_2 > 256u) || grid_2.x > 1024u / metal::max(grid_2.y, 1u) / metal::max(grid_2.z, 1u)) {
            grid_2 = metal::uint3(0u);
        }
        nagaMeshGrid_2.set_threadgroups_per_grid(grid_2);
    }
}


struct ms_u32_Input {
};
struct ms_u32_VertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_u32_(
  metal::mesh<ms_u32_VertexOutput, void, 3, 1, metal::topology::triangle> meshOutput_2
, uint local_invocation_index_2 [[thread_index_in_threadgroup]]
, object_data uint const& payload_u32_ [[payload]]
) {
    uint zero_init_index_2 = {};
    uint _e10 = metal::min(3u, 3u);
    uint _e11 = metal::min(1u, 1u);
    bool _e15 = (_e10 == 0u) || (_e11 == 0u);
    uint _e16 = _e15 ? 0u : _e10;
    uint _e17 = _e15 ? 0u : _e11;
    if (local_invocation_index_2 == 0u) {
        meshOutput_2.set_primitive_count(_e17);
    }
    zero_init_index_2 = local_invocation_index_2;
    uint2 loop_bound_2 = uint2(4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (metal::all(loop_bound_2 == uint2(0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e24 = zero_init_index_2;
            zero_init_index_2 = _e24 + 1u;
        }
        loop_init_2 = false;
        uint _e21 = zero_init_index_2;
        if (_e21 < _e16) {
        } else {
            break;
        }
        const auto value_4 = VertexOutput {};
        meshOutput_2.set_vertex(_e21, ms_u32_VertexOutput { value_4.position });
    }
    if (local_invocation_index_2 < _e17) {
        const uint first_index_2 = local_invocation_index_2 * 3u;
        const auto indices_2 = metal::uint3 {};
        meshOutput_2.set_index(first_index_2 + 0u, static_cast<metal::uchar>(indices_2.x));
        meshOutput_2.set_index(first_index_2 + 1u, static_cast<metal::uchar>(indices_2.y));
        meshOutput_2.set_index(first_index_2 + 2u, static_cast<metal::uchar>(indices_2.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    uint _e4 = payload_u32_;
    if (0u < _e16) {
        const auto value_5 = VertexOutput {metal::float4(static_cast<float>(_e4))};
        meshOutput_2.set_vertex(0u, ms_u32_VertexOutput { value_5.position });
    }
    return;
}


[[max_total_threads_per_threadgroup(1)]] [[object]] void ts_bool(
  metal::mesh_grid_properties nagaMeshGrid_3
, uint __local_invocation_index [[thread_index_in_threadgroup]]
, object_data bool& payload_bool [[payload]]
) {
    if (__local_invocation_index == 0u) {
        payload_bool = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    payload_bool = true;
    if (__local_invocation_index == 0u) {
        metal::uint3 grid_3 = metal::uint3(1u, 1u, 1u);
        if (metal::any(grid_3 > 256u) || grid_3.x > 1024u / metal::max(grid_3.y, 1u) / metal::max(grid_3.z, 1u)) {
            grid_3 = metal::uint3(0u);
        }
        nagaMeshGrid_3.set_threadgroups_per_grid(grid_3);
    }
}


struct ms_boolInput {
};
struct ms_boolVertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_bool(
  metal::mesh<ms_boolVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput_3
, uint local_invocation_index_3 [[thread_index_in_threadgroup]]
, object_data bool const& payload_bool [[payload]]
) {
    uint zero_init_index_3 = {};
    uint _e10 = metal::min(3u, 3u);
    uint _e11 = metal::min(1u, 1u);
    bool _e15 = (_e10 == 0u) || (_e11 == 0u);
    uint _e16 = _e15 ? 0u : _e10;
    uint _e17 = _e15 ? 0u : _e11;
    if (local_invocation_index_3 == 0u) {
        meshOutput_3.set_primitive_count(_e17);
    }
    zero_init_index_3 = local_invocation_index_3;
    uint2 loop_bound_3 = uint2(4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (metal::all(loop_bound_3 == uint2(0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            uint _e24 = zero_init_index_3;
            zero_init_index_3 = _e24 + 1u;
        }
        loop_init_3 = false;
        uint _e21 = zero_init_index_3;
        if (_e21 < _e16) {
        } else {
            break;
        }
        const auto value_6 = VertexOutput {};
        meshOutput_3.set_vertex(_e21, ms_boolVertexOutput { value_6.position });
    }
    if (local_invocation_index_3 < _e17) {
        const uint first_index_3 = local_invocation_index_3 * 3u;
        const auto indices_3 = metal::uint3 {};
        meshOutput_3.set_index(first_index_3 + 0u, static_cast<metal::uchar>(indices_3.x));
        meshOutput_3.set_index(first_index_3 + 1u, static_cast<metal::uchar>(indices_3.y));
        meshOutput_3.set_index(first_index_3 + 2u, static_cast<metal::uchar>(indices_3.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    bool _e4 = payload_bool;
    if (0u < _e16) {
        const auto value_7 = VertexOutput {metal::float4(static_cast<float>(_e4))};
        meshOutput_3.set_vertex(0u, ms_boolVertexOutput { value_7.position });
    }
    return;
}


[[max_total_threads_per_threadgroup(1)]] [[object]] void ts_structure(
  metal::mesh_grid_properties nagaMeshGrid_4
, uint __local_invocation_index [[thread_index_in_threadgroup]]
, object_data Small& payload_structure [[payload]]
) {
    if (__local_invocation_index == 0u) {
        payload_structure = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    payload_structure = Small {1.0h};
    if (__local_invocation_index == 0u) {
        metal::uint3 grid_4 = metal::uint3(1u, 1u, 1u);
        if (metal::any(grid_4 > 256u) || grid_4.x > 1024u / metal::max(grid_4.y, 1u) / metal::max(grid_4.z, 1u)) {
            grid_4 = metal::uint3(0u);
        }
        nagaMeshGrid_4.set_threadgroups_per_grid(grid_4);
    }
}


struct ms_structureInput {
};
struct ms_structureVertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_structure(
  metal::mesh<ms_structureVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput_4
, uint local_invocation_index_4 [[thread_index_in_threadgroup]]
, object_data Small const& payload_structure [[payload]]
) {
    uint zero_init_index_4 = {};
    uint _e11 = metal::min(3u, 3u);
    uint _e12 = metal::min(1u, 1u);
    bool _e16 = (_e11 == 0u) || (_e12 == 0u);
    uint _e17 = _e16 ? 0u : _e11;
    uint _e18 = _e16 ? 0u : _e12;
    if (local_invocation_index_4 == 0u) {
        meshOutput_4.set_primitive_count(_e18);
    }
    zero_init_index_4 = local_invocation_index_4;
    uint2 loop_bound_4 = uint2(4294967295u);
    bool loop_init_4 = true;
    while(true) {
        if (metal::all(loop_bound_4 == uint2(0u))) { break; }
        loop_bound_4 -= uint2(loop_bound_4.y == 0u, 1u);
        if (!loop_init_4) {
            uint _e25 = zero_init_index_4;
            zero_init_index_4 = _e25 + 1u;
        }
        loop_init_4 = false;
        uint _e22 = zero_init_index_4;
        if (_e22 < _e17) {
        } else {
            break;
        }
        const auto value_8 = VertexOutput {};
        meshOutput_4.set_vertex(_e22, ms_structureVertexOutput { value_8.position });
    }
    if (local_invocation_index_4 < _e18) {
        const uint first_index_4 = local_invocation_index_4 * 3u;
        const auto indices_4 = metal::uint3 {};
        meshOutput_4.set_index(first_index_4 + 0u, static_cast<metal::uchar>(indices_4.x));
        meshOutput_4.set_index(first_index_4 + 1u, static_cast<metal::uchar>(indices_4.y));
        meshOutput_4.set_index(first_index_4 + 2u, static_cast<metal::uchar>(indices_4.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    half _e5 = payload_structure.value;
    if (0u < _e17) {
        const auto value_9 = VertexOutput {metal::float4(static_cast<float>(_e5))};
        meshOutput_4.set_vertex(0u, ms_structureVertexOutput { value_9.position });
    }
    return;
}
