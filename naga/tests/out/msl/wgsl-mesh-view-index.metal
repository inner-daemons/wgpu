// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct _mslBufferSizes {
    uint size1;
};

struct type_2 {
    metal::float4x4 inner[2];
};
struct Camera {
    type_2 view_proj;
};
struct Inputs {
    uint index;
    uint view;
};
struct VertexOutput {
    metal::float4 position;
    uint view;
    char _pad2[12];
};
struct PrimitiveOutput {
    bool cull;
    char _pad1[15];
    metal::float4 tint;
};
struct type_6 {
    uint inner[2];
};
typedef type_6 type_7[1];
struct type_8 {
    float inner[2];
};

metal::float4 position(
    uint i,
    uint view_1,
    constant Camera& camera
) {
    float x = static_cast<float>(i & 1u) + type_8 {{-0.1, 0.1}}.inner[view_1];
    metal::float4x4 _e13 = camera.view_proj.inner[view_1];
    return _e13 * metal::float4(x, static_cast<float>(i >> 1u), 0.0, 1.0);
}

struct ms_mainInput {
};
struct ms_mainVertexOutput {
    metal::float4 position_1 [[position]];
    uint view_2 [[user(loc0), flat]];
};
struct ms_mainPrimitiveOutput {
    bool cull [[primitive_culled]];
    metal::float4 tint_1 [[user(loc1), flat]];
};
[[max_total_threads_per_threadgroup(3)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, ms_mainPrimitiveOutput, 3, 3, metal::topology::triangle> meshOutput
, uint index [[thread_index_in_threadgroup]]
, uint view_2 [[amplification_id]]
, constant Camera& camera [[user(fake0)]]
, device type_7 const& visible [[user(fake0)]]
, constant _mslBufferSizes& _buffer_sizes [[user(fake0)]]
) {
    const Inputs inputs = { index, view_2 };
    uint zero_init_index = {};
    uint i_1 = inputs.index;
    uint _e37 = metal::min(3u, 3u);
    uint _e38 = metal::min(3u, 3u);
    bool _e42 = (_e37 == 0u) || (_e38 == 0u);
    uint _e43 = _e42 ? 0u : _e37;
    uint _e44 = _e42 ? 0u : _e38;
    if (index == 0u) {
        meshOutput.set_primitive_count(_e44);
    }
    if (inputs.index < _e43) {
        const auto value = VertexOutput {};
        meshOutput.set_vertex(inputs.index, ms_mainVertexOutput { value.position, value.view });
    }
    if (inputs.index < _e44) {
        const uint first_index = inputs.index * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
        const auto value_1 = PrimitiveOutput {};
        meshOutput.set_primitive(inputs.index, ms_mainPrimitiveOutput { value_1.cull, value_1.tint });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::float4 _e5 = position(i_1, inputs.view, camera);
    if (i_1 < _e43) {
        const auto value_2 = VertexOutput {_e5, inputs.view, {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}};
        meshOutput.set_vertex(i_1, ms_mainVertexOutput { value_2.position, value_2.view });
    }
    if (i_1 < _e44) {
        const uint first_index_1 = i_1 * 3u;
        const auto indices_1 = metal::min(metal::uint3(0u, 1u, 2u), metal::uint3(_e43 - 1u));
        meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
        meshOutput.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
    }
    if (inputs.view == 1u) {
        uint _e19 = visible[i_1].inner[inputs.view];
        if (i_1 < _e44) {
            const auto value_3 = PrimitiveOutput {_e19 == 0u, {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}, metal::float4(1.0, 0.0, 0.0, 1.0)};
            meshOutput.set_primitive(i_1, ms_mainPrimitiveOutput { value_3.cull, value_3.tint });
        }
        return;
    } else {
        if (i_1 < _e44) {
            const auto value_4 = PrimitiveOutput {false, {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}, metal::float4(0.0, 0.0, 1.0, 1.0)};
            meshOutput.set_primitive(i_1, ms_mainPrimitiveOutput { value_4.cull, value_4.tint });
        }
        return;
    }
}


struct fs_mainInput {
    uint view_2 [[user(loc0), flat]];
    metal::float4 tint [[user(loc1), flat]];
};
struct fs_mainOutput {
    metal::float4 member_1 [[color(0)]];
};
fragment fs_mainOutput fs_main(
  fs_mainInput varyings_1 [[stage_in]]
, metal::float4 position_1 [[position]]
, uint view [[amplification_id]]
) {
    const VertexOutput vertex_ = { position_1, varyings_1.view_2 };
    const auto tint = varyings_1.tint;
    return fs_mainOutput { tint * static_cast<float>(vertex_.view + view) };
}
