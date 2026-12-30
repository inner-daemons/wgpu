// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct VertexOutput {
    metal::float4 position;
    metal::float4 color;
};
struct PrimitiveOutput {
    uint index;
    char _pad1[12];
    metal::float4 tint;
    uint material;
    char _pad3[4];
    metal::int2 offsets;
};

struct ms_mainInput {
};
struct ms_mainVertexOutput {
    metal::float4 position [[position]];
    metal::float4 color [[user(loc0), center_perspective]];
};
struct ms_mainPrimitiveOutput {
    uint index_1 [[primitive_id]];
    metal::float4 tint_1 [[user(loc1), flat]];
    uint material_1 [[user(loc2), flat]];
    metal::int2 offsets [[user(loc3), flat]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, ms_mainPrimitiveOutput, 3, 1, metal::topology::triangle> meshOutput
, uint local_invocation_index [[thread_index_in_threadgroup]]
) {
    uint zero_init_index = {};
    uint _e45 = metal::min(3u, 3u);
    uint _e46 = metal::min(1u, 1u);
    bool _e50 = (_e45 == 0u) || (_e46 == 0u);
    uint _e51 = _e50 ? 0u : _e45;
    uint _e52 = _e50 ? 0u : _e46;
    if (local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e52);
    }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e59 = zero_init_index;
            zero_init_index = _e59 + 1u;
        }
        loop_init = false;
        uint _e56 = zero_init_index;
        if (_e56 < _e51) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e56, ms_mainVertexOutput { value.position, value.color });
    }
    if (local_invocation_index < _e52) {
        const uint first_index = local_invocation_index * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
        const auto value_1 = PrimitiveOutput {};
        meshOutput.set_primitive(local_invocation_index, ms_mainPrimitiveOutput { value_1.index, value_1.tint, value_1.material, value_1.offsets });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    if (0u < _e51) {
        const auto value_2 = VertexOutput {metal::float4(0.0, 1.0, 0.0, 1.0), metal::float4(1.0)};
        meshOutput.set_vertex(0u, ms_mainVertexOutput { value_2.position, value_2.color });
    }
    if (1u < _e51) {
        const auto value_3 = VertexOutput {metal::float4(-1.0, -1.0, 0.0, 1.0), metal::float4(1.0)};
        meshOutput.set_vertex(1u, ms_mainVertexOutput { value_3.position, value_3.color });
    }
    if (2u < _e51) {
        const auto value_4 = VertexOutput {metal::float4(1.0, -1.0, 0.0, 1.0), metal::float4(1.0)};
        meshOutput.set_vertex(2u, ms_mainVertexOutput { value_4.position, value_4.color });
    }
    if (0u < _e52) {
        const uint first_index_1 = 0u * 3u;
        const auto indices_1 = metal::min(metal::uint3(0u, 1u, 2u), metal::uint3(_e51 - 1u));
        meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
        meshOutput.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
    }
    if (0u < _e52) {
        const auto value_5 = PrimitiveOutput {5u, {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}, metal::float4(0.5), 3u, {0, 0, 0, 0}, metal::int2(-1, 1)};
        meshOutput.set_primitive(0u, ms_mainPrimitiveOutput { value_5.index, value_5.tint, value_5.material, value_5.offsets });
    }
    return;
}


struct fs_structureInput {
    metal::float4 color [[user(loc0), center_perspective]];
    metal::float4 tint_1 [[user(loc1), flat]];
    uint material_1 [[user(loc2), flat]];
    metal::int2 offsets [[user(loc3), flat]];
};
struct fs_structureOutput {
    metal::float4 member_1 [[color(0)]];
};
fragment fs_structureOutput fs_structure(
  fs_structureInput varyings_1 [[stage_in]]
, metal::float4 position [[position]]
, uint index_1 [[primitive_id]]
) {
    const VertexOutput vertex_ = { position, varyings_1.color };
    const PrimitiveOutput primitive = { index_1, {}, varyings_1.tint_1, varyings_1.material_1, {}, varyings_1.offsets };
    float sum = static_cast<float>(primitive.index + primitive.material) + static_cast<float>(primitive.offsets.x);
    return fs_structureOutput { (vertex_.color * primitive.tint) * sum };
}


struct fs_parametersInput {
    metal::float4 tint [[user(loc1), flat]];
    uint material [[user(loc2), flat]];
};
struct fs_parametersOutput {
    metal::float4 member_2 [[color(0)]];
};
fragment fs_parametersOutput fs_parameters(
  fs_parametersInput varyings_2 [[stage_in]]
, uint index [[primitive_id]]
) {
    const auto tint = varyings_2.tint;
    const auto material = varyings_2.material;
    return fs_parametersOutput { tint * static_cast<float>(material + index) };
}
