// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct VertexOutput {
    metal::float4 position;
};

struct ms_mainInput {
};
struct ms_mainVertexOutput {
    metal::float4 position [[position]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput
, uint local_invocation_index [[thread_index_in_threadgroup]]
) {
    uint zero_init_index = {};
    uint _e12 = metal::min(300u, 3u);
    uint _e13 = metal::min(300u, 1u);
    bool _e17 = (_e12 == 0u) || (_e13 == 0u);
    uint _e18 = _e17 ? 0u : _e12;
    uint _e19 = _e17 ? 0u : _e13;
    if (local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e19);
    }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e26 = zero_init_index;
            zero_init_index = _e26 + 1u;
        }
        loop_init = false;
        uint _e23 = zero_init_index;
        if (_e23 < _e18) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e23, ms_mainVertexOutput { value.position });
    }
    if (local_invocation_index < _e19) {
        const uint first_index = local_invocation_index * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::uint3 _e32 = metal::uint3(_e18 - 1u);
    if (300u < _e18) {
        const auto value_1 = VertexOutput {};
        meshOutput.set_vertex(300u, ms_mainVertexOutput { value_1.position });
    }
    if (300u < _e19) {
        const uint first_index_1 = 300u * 3u;
        const auto indices_1 = metal::min(metal::uint3(0u), _e32);
        meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
        meshOutput.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
    }
    if (0u < _e19) {
        const uint first_index_2 = 0u * 3u;
        const auto indices_2 = metal::min(metal::uint3(999u), _e32);
        meshOutput.set_index(first_index_2 + 0u, static_cast<metal::uchar>(indices_2.x));
        meshOutput.set_index(first_index_2 + 1u, static_cast<metal::uchar>(indices_2.y));
        meshOutput.set_index(first_index_2 + 2u, static_cast<metal::uchar>(indices_2.z));
    }
    return;
}
