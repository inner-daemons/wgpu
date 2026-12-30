// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct VertexOutput {
    metal::float4 position;
};

[[max_total_threads_per_threadgroup(1)]] [[object]] void ts_main(
  metal::mesh_grid_properties nagaMeshGrid
, uint __local_invocation_index [[thread_index_in_threadgroup]]
, object_data uint& payload [[payload]]
) {
    if (__local_invocation_index == 0u) {
        payload = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    uint2 loop_bound = uint2(4294967295u);
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
    }
    if (__local_invocation_index == 0u) {
        metal::uint3 grid = metal::uint3(1u, 1u, 1u);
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
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput
, uint local_invocation_index [[thread_index_in_threadgroup]]
, object_data uint const& payload [[payload]]
) {
    uint zero_init_index = {};
    uint2 loop_bound_1 = uint2(4294967295u);
    while(true) {
        if (metal::all(loop_bound_1 == uint2(0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
    }
    uint _e4 = metal::min(3u, 3u);
    uint _e5 = metal::min(1u, 1u);
    bool _e9 = (_e4 == 0u) || (_e5 == 0u);
    uint _e10 = _e9 ? 0u : _e4;
    uint _e11 = _e9 ? 0u : _e5;
    if (local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e11);
    }
    zero_init_index = local_invocation_index;
    uint2 loop_bound_2 = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound_2 == uint2(0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init) {
            uint _e18 = zero_init_index;
            zero_init_index = _e18 + 1u;
        }
        loop_init = false;
        uint _e15 = zero_init_index;
        if (_e15 < _e10) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e15, ms_mainVertexOutput { value.position });
    }
    if (local_invocation_index < _e11) {
        const uint first_index = local_invocation_index * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    return;
}
