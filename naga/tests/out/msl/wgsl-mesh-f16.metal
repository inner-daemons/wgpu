// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct VertexOutput {
    metal::float4 position;
    half fade;
    char _pad2[6];
    metal::half3 normal;
};
struct PrimitiveOutput {
    half weight;
    char _pad1[6];
    metal::half3 tint;
};

struct ms_mainInput {
};
struct ms_mainVertexOutput {
    metal::float4 position [[position]];
    half fade [[user(loc0), center_perspective]];
    metal::half3 normal [[user(loc1), center_perspective]];
};
struct ms_mainPrimitiveOutput {
    half weight [[user(loc2), flat]];
    metal::half3 tint [[user(loc3), flat]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, ms_mainPrimitiveOutput, 3, 1, metal::topology::triangle> meshOutput
, uint local_invocation_index [[thread_index_in_threadgroup]]
) {
    uint zero_init_index = {};
    uint _e50 = metal::min(3u, 3u);
    uint _e51 = metal::min(1u, 1u);
    bool _e55 = (_e50 == 0u) || (_e51 == 0u);
    uint _e56 = _e55 ? 0u : _e50;
    uint _e57 = _e55 ? 0u : _e51;
    if (local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e57);
    }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e64 = zero_init_index;
            zero_init_index = _e64 + 1u;
        }
        loop_init = false;
        uint _e61 = zero_init_index;
        if (_e61 < _e56) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e61, ms_mainVertexOutput { value.position, value.fade, value.normal });
    }
    if (local_invocation_index < _e57) {
        const uint first_index = local_invocation_index * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
        const auto value_1 = PrimitiveOutput {};
        meshOutput.set_primitive(local_invocation_index, ms_mainPrimitiveOutput { value_1.weight, value_1.tint });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    if (0u < _e56) {
        const auto value_2 = VertexOutput {metal::float4(0.0, 1.0, 0.0, 1.0), 0.5h, {0, 0, 0, 0, 0, 0}, metal::half3(1.0h, 0.0h, 0.0h)};
        meshOutput.set_vertex(0u, ms_mainVertexOutput { value_2.position, value_2.fade, value_2.normal });
    }
    if (1u < _e56) {
        const auto value_3 = VertexOutput {metal::float4(-1.0, -1.0, 0.0, 1.0), 0.5h, {0, 0, 0, 0, 0, 0}, metal::half3(1.0h, 0.0h, 0.0h)};
        meshOutput.set_vertex(1u, ms_mainVertexOutput { value_3.position, value_3.fade, value_3.normal });
    }
    if (2u < _e56) {
        const auto value_4 = VertexOutput {metal::float4(1.0, -1.0, 0.0, 1.0), 0.5h, {0, 0, 0, 0, 0, 0}, metal::half3(1.0h, 0.0h, 0.0h)};
        meshOutput.set_vertex(2u, ms_mainVertexOutput { value_4.position, value_4.fade, value_4.normal });
    }
    if (0u < _e57) {
        const uint first_index_1 = 0u * 3u;
        const auto indices_1 = metal::min(metal::uint3(0u, 1u, 2u), metal::uint3(_e56 - 1u));
        meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
        meshOutput.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
    }
    if (0u < _e57) {
        const auto value_5 = PrimitiveOutput {0.25h, {0, 0, 0, 0, 0, 0}, metal::half3(1.0h)};
        meshOutput.set_primitive(0u, ms_mainPrimitiveOutput { value_5.weight, value_5.tint });
    }
    return;
}


struct fs_mainInput {
    half fade [[user(loc0), center_perspective]];
    metal::half3 normal [[user(loc1), center_perspective]];
    half weight [[user(loc2), flat]];
    metal::half3 tint [[user(loc3), flat]];
};
struct fs_mainOutput {
    metal::float4 member_1 [[color(0)]];
};
fragment fs_mainOutput fs_main(
  fs_mainInput varyings_1 [[stage_in]]
, metal::float4 position [[position]]
) {
    const VertexOutput vertex_ = { position, varyings_1.fade, {}, varyings_1.normal };
    const PrimitiveOutput primitive = { varyings_1.weight, {}, varyings_1.tint };
    return fs_mainOutput { metal::float4(static_cast<metal::float3>(vertex_.normal * primitive.tint), static_cast<float>(vertex_.fade * primitive.weight)) };
}
