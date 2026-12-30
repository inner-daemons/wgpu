// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct VertexOutput {
    metal::float4 position;
    metal::float4 color;
};
struct PrimitiveOutput {
    float width;
};

struct ms_mainInput {
};
struct ms_mainVertexOutput {
    metal::float4 position [[position]];
    metal::float4 color [[user(loc0), center_perspective]];
};
struct ms_mainPrimitiveOutput {
    float width [[user(loc1), flat]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, ms_mainPrimitiveOutput, 2, 1, metal::topology::line> meshOutput
, uint local_invocation_index [[thread_index_in_threadgroup]]
) {
    uint zero_init_index = {};
    uint _e29 = metal::min(2u, 2u);
    uint _e30 = metal::min(1u, 1u);
    bool _e34 = (_e29 == 0u) || (_e30 == 0u);
    uint _e35 = _e34 ? 0u : _e29;
    uint _e36 = _e34 ? 0u : _e30;
    if (local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e36);
    }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e43 = zero_init_index;
            zero_init_index = _e43 + 1u;
        }
        loop_init = false;
        uint _e40 = zero_init_index;
        if (_e40 < _e35) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e40, ms_mainVertexOutput { value.position, value.color });
    }
    if (local_invocation_index < _e36) {
        const uint first_index = local_invocation_index * 2u;
        const auto indices = metal::uint2 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        const auto value_1 = PrimitiveOutput {};
        meshOutput.set_primitive(local_invocation_index, ms_mainPrimitiveOutput { value_1.width });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    if (0u < _e35) {
        const auto value_2 = VertexOutput {metal::float4(-1.0, 0.0, 0.0, 1.0), metal::float4(1.0)};
        meshOutput.set_vertex(0u, ms_mainVertexOutput { value_2.position, value_2.color });
    }
    if (1u < _e35) {
        const auto value_3 = VertexOutput {metal::float4(1.0, 0.0, 0.0, 1.0), metal::float4(0.5)};
        meshOutput.set_vertex(1u, ms_mainVertexOutput { value_3.position, value_3.color });
    }
    if (0u < _e36) {
        const uint first_index_1 = 0u * 2u;
        const auto indices_1 = metal::min(metal::uint2(0u, 1u), metal::uint2(_e35 - 1u));
        meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
    }
    if (0u < _e36) {
        const auto value_4 = PrimitiveOutput {2.0};
        meshOutput.set_primitive(0u, ms_mainPrimitiveOutput { value_4.width });
    }
    return;
}
