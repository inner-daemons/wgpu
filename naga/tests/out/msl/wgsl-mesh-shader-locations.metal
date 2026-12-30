// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct VertexOutput {
    metal::float4 position;
    metal::packed_float3 normal;
    uint material;
    metal::float2 uv;
    char _pad4[8];
    metal::int4 id;
};
struct PrimitiveOutput {
    float weight;
    char _pad1[4];
    metal::uint2 cluster;
    metal::int3 offset;
};

struct ms_mainInput {
};
struct ms_mainVertexOutput {
    metal::float4 position [[position, invariant]];
    metal::float3 normal [[user(loc0), center_perspective]];
    uint material [[user(loc2), flat]];
    metal::float2 uv [[user(loc3), centroid_no_perspective]];
    metal::int4 id [[user(loc5), flat]];
};
struct ms_mainPrimitiveOutput {
    float weight [[user(loc1), flat]];
    metal::uint2 cluster [[user(loc4), flat]];
    metal::int3 offset [[user(loc6), flat]];
};
[[max_total_threads_per_threadgroup(3)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, ms_mainPrimitiveOutput, 3, 1, metal::topology::triangle> meshOutput
, uint i [[thread_index_in_threadgroup]]
) {
    VertexOutput vertex_ = {};
    uint zero_init_index = {};
    uint _e44 = metal::min(3u, 3u);
    uint _e45 = metal::min(1u, 1u);
    bool _e49 = (_e44 == 0u) || (_e45 == 0u);
    uint _e50 = _e49 ? 0u : _e44;
    uint _e51 = _e49 ? 0u : _e45;
    if (i == 0u) {
        meshOutput.set_primitive_count(_e51);
    }
    if (i < _e50) {
        const auto value = VertexOutput {};
        meshOutput.set_vertex(i, ms_mainVertexOutput { value.position, value.normal, value.material, value.uv, value.id });
    }
    if (i < _e51) {
        const uint first_index = i * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
        const auto value_1 = PrimitiveOutput {};
        meshOutput.set_primitive(i, ms_mainPrimitiveOutput { value_1.weight, value_1.cluster, value_1.offset });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    vertex_.position = metal::float4(static_cast<float>(i), static_cast<float>(i & 1u), 0.0, 1.0);
    vertex_.normal = metal::float3(0.0, 0.0, 1.0);
    vertex_.material = i;
    vertex_.uv = metal::float2(static_cast<float>(i));
    vertex_.id = metal::int4(static_cast<int>(i));
    VertexOutput _e24 = vertex_;
    if (i < _e50) {
        const auto value_2 = _e24;
        meshOutput.set_vertex(i, ms_mainVertexOutput { value_2.position, value_2.normal, value_2.material, value_2.uv, value_2.id });
    }
    if (i == 0u) {
        if (0u < _e51) {
            const uint first_index_1 = 0u * 3u;
            const auto indices_1 = metal::min(metal::uint3(0u, 1u, 2u), metal::uint3(_e50 - 1u));
            meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
            meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
            meshOutput.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
        }
        if (0u < _e51) {
            const auto value_3 = PrimitiveOutput {0.5, {0, 0, 0, 0}, metal::uint2(1u, 2u), metal::int3(-1, 0, 1)};
            meshOutput.set_primitive(0u, ms_mainPrimitiveOutput { value_3.weight, value_3.cluster, value_3.offset });
        }
        return;
    } else {
        return;
    }
}
