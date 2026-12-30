// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct VertexOutput {
    metal::float4 position;
    metal::float4 color;
};
struct PrimitiveOutput {
    bool cull;
};

struct ms_mainVertexOutput {
    metal::float4 position [[position]];
    metal::float4 color [[user(loc0), center_perspective]];
};
struct ms_mainPrimitiveOutput {
    bool cull [[primitive_culled]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, ms_mainPrimitiveOutput, 64, 124, metal::topology::triangle> meshOutput
, uint __local_invocation_index [[thread_index_in_threadgroup]]
, constant metal::uint2& counts [[user(fake0)]]
) {
    uint _e2 = counts.x;
    uint _e5 = counts.y;
    uint _e8 = metal::min(_e2, 64u);
    uint _e9 = metal::min(_e5, 124u);
    bool _e13 = (_e8 == 0u) || (_e9 == 0u);
    if (__local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e13 ? 0u : _e9);
    }
    return;
}
