// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct VertexOutput {
    metal::float4 position;
};
constant uint max_vertices = 64u;
constant int max_triangles = 100;
constant uint group_size = 32u;

struct ms_mainInput {
};
struct ms_mainVertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(64)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, void, 64, 102, metal::topology::triangle> meshOutput
, uint i [[thread_index_in_threadgroup]]
) {
    uint zero_init_index = {};
    uint _e10 = metal::min(max_vertices, 64u);
    uint _e11 = metal::min(100u, 102u);
    bool _e15 = (_e10 == 0u) || (_e11 == 0u);
    uint _e16 = _e15 ? 0u : _e10;
    uint _e17 = _e15 ? 0u : _e11;
    if (i == 0u) {
        meshOutput.set_primitive_count(_e17);
    }
    if (i < _e16) {
        const auto value = VertexOutput {};
        meshOutput.set_vertex(i, ms_mainVertexOutput { value.position });
    }
    zero_init_index = i;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e26 = zero_init_index;
            zero_init_index = _e26 + 64u;
        }
        loop_init = false;
        uint _e23 = zero_init_index;
        if (_e23 < _e17) {
        } else {
            break;
        }
        const uint first_index = _e23 * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    if (i < max_vertices) {
        if (i < _e16) {
            const auto value_1 = VertexOutput {metal::float4(1.0)};
            meshOutput.set_vertex(i, ms_mainVertexOutput { value_1.position });
        }
        return;
    } else {
        return;
    }
}


struct ms_constant_verticesInput {
};
struct ms_constant_verticesVertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(32)]] [[mesh]] void ms_constant_vertices(
  metal::mesh<ms_constant_verticesVertexOutput, void, 3, 100, metal::topology::triangle> meshOutput_1
, uint local_invocation_index [[thread_index_in_threadgroup]]
) {
    uint zero_init_index_1 = {};
    uint _e4 = metal::min(3u, 3u);
    uint _e5 = metal::min(1u, 100u);
    bool _e9 = (_e4 == 0u) || (_e5 == 0u);
    uint _e10 = _e9 ? 0u : _e4;
    uint _e11 = _e9 ? 0u : _e5;
    if (local_invocation_index == 0u) {
        meshOutput_1.set_primitive_count(_e11);
    }
    if (local_invocation_index < _e10) {
        const auto value_2 = VertexOutput {};
        meshOutput_1.set_vertex(local_invocation_index, ms_constant_verticesVertexOutput { value_2.position });
    }
    zero_init_index_1 = local_invocation_index;
    uint2 loop_bound_1 = uint2(4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (metal::all(loop_bound_1 == uint2(0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e20 = zero_init_index_1;
            zero_init_index_1 = _e20 + 32u;
        }
        loop_init_1 = false;
        uint _e17 = zero_init_index_1;
        if (_e17 < _e11) {
        } else {
            break;
        }
        const uint first_index_1 = _e17 * 3u;
        const auto indices_1 = metal::uint3 {};
        meshOutput_1.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput_1.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
        meshOutput_1.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    return;
}
