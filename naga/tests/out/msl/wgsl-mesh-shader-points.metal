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
    float _point_size [[point_size]];
};
[[max_total_threads_per_threadgroup(4)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, void, 4, 4, metal::topology::point> meshOutput
, uint i [[thread_index_in_threadgroup]]
) {
    uint zero_init_index = {};
    uint _e13 = metal::min(4u, 4u);
    uint _e14 = metal::min(4u, 4u);
    bool _e18 = (_e13 == 0u) || (_e14 == 0u);
    uint _e19 = _e18 ? 0u : _e13;
    uint _e20 = _e18 ? 0u : _e14;
    if (i == 0u) {
        meshOutput.set_primitive_count(_e20);
    }
    if (i < _e19) {
        const auto value = VertexOutput {};
        meshOutput.set_vertex(i, ms_mainVertexOutput { value.position, 1.0 });
    }
    if (i < _e20) {
        const uint first_index = i;
        const auto indices = uint {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    if (i < _e19) {
        const auto value_1 = VertexOutput {metal::float4(static_cast<float>(i) / 4.0, 0.0, 0.0, 1.0)};
        meshOutput.set_vertex(i, ms_mainVertexOutput { value_1.position, 1.0 });
    }
    if (i < _e20) {
        const uint first_index_1 = i;
        const auto indices_1 = metal::min(i, _e19 - 1u);
        meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1));
    }
    return;
}
