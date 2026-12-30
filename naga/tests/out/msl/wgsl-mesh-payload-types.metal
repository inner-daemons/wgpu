// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct Inner {
    metal::packed_float3 direction;
    float length;
    metal::uint2 flags;
    char _pad3[8];
};
struct Nested {
    Inner inner;
    float scale;
    char _pad2[12];
};
struct type_8 {
    Inner inner[3];
};
struct type_9 {
    metal::float3 inner[2];
};
struct Payload {
    metal::float4x4 transform;
    metal::float3x3 normal_matrix;
    metal::float2x2 small;
    metal::float2x3 tall;
    metal::packed_float3 direction;
    float length;
    Nested nested;
    type_8 items;
    type_9 offsets;
};
struct VertexOutput {
    metal::float4 position;
    metal::float3 normal;
};

[[max_total_threads_per_threadgroup(1)]] [[object]] void ts_main(
  metal::mesh_grid_properties nagaMeshGrid
, uint __local_invocation_index [[thread_index_in_threadgroup]]
, object_data Payload& payload [[payload]]
) {
    if (__local_invocation_index == 0u) {
        payload = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    uint i = 0u;
    payload.transform = metal::float4x4(metal::float4(1.0), metal::float4(2.0), metal::float4(3.0), metal::float4(4.0));
    payload.normal_matrix[1] = metal::float3(1.0, 2.0, 3.0);
    reinterpret_cast<object_data float*>(&payload.small[0])[1] = 5.0;
    payload.tall = metal::float2x3(metal::float3(1.0), metal::float3(2.0));
    payload.direction = metal::float3(0.0, 1.0, 0.0);
    payload.length = 2.0;
    payload.nested = Nested {Inner {metal::float3(1.0), 3.0, metal::uint2(1u, 2u), {0, 0, 0, 0, 0, 0, 0, 0}}, 4.0, {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}};
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e68 = i;
            i = _e68 + 1u;
        }
        loop_init = false;
        uint _e52 = i;
        if (_e52 < 3u) {
        } else {
            break;
        }
        {
            uint _e57 = i;
            uint _e59 = i;
            uint _e62 = i;
            uint _e63 = i;
            payload.items.inner[_e57] = Inner {metal::float3(static_cast<float>(_e59)), 1.0, metal::uint2(_e62, _e63), {0, 0, 0, 0, 0, 0, 0, 0}};
        }
    }
    payload.offsets.inner[1] = metal::float3(0.5);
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
    metal::float3 normal [[user(loc0), center_perspective]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput
, uint local_invocation_index [[thread_index_in_threadgroup]]
, object_data Payload const& payload [[payload]]
) {
    uint i_1 = 0u;
    uint zero_init_index = {};
    uint _e72 = metal::min(3u, 3u);
    uint _e73 = metal::min(1u, 1u);
    bool _e77 = (_e72 == 0u) || (_e73 == 0u);
    uint _e78 = _e77 ? 0u : _e72;
    uint _e79 = _e77 ? 0u : _e73;
    if (local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e79);
    }
    zero_init_index = local_invocation_index;
    uint2 loop_bound_1 = uint2(4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (metal::all(loop_bound_1 == uint2(0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e86 = zero_init_index;
            zero_init_index = _e86 + 1u;
        }
        loop_init_1 = false;
        uint _e83 = zero_init_index;
        if (_e83 < _e78) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e83, ms_mainVertexOutput { value.position, value.normal });
    }
    if (local_invocation_index < _e79) {
        const uint first_index = local_invocation_index * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    uint2 loop_bound_2 = uint2(4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (metal::all(loop_bound_2 == uint2(0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e63 = i_1;
            i_1 = _e63 + 1u;
        }
        loop_init_2 = false;
        uint _e4 = i_1;
        if (_e4 < 3u) {
        } else {
            break;
        }
        {
            uint _e9 = i_1;
            Inner item = payload.items.inner[_e9];
            uint _e17 = i_1;
            metal::float3 _e21 = payload.offsets.inner[_e17 & 1u];
            metal::float3 _e25 = payload.direction;
            float _e28 = payload.length;
            metal::float3 _e35 = payload.nested.inner.direction;
            float _e39 = payload.nested.scale;
            metal::float3 position = (((item.direction * item.length) + _e21) + (_e25 * _e28)) + (_e35 * _e39);
            uint _e42 = i_1;
            metal::float4x4 _e45 = payload.transform;
            float _e50 = payload.small[0].y;
            metal::float3x3 _e55 = payload.normal_matrix;
            metal::float3 _e59 = payload.tall[0];
            if (_e42 < _e78) {
                const auto value_1 = VertexOutput {_e45 * metal::float4(position, _e50), _e55 * _e59};
                meshOutput.set_vertex(_e42, ms_mainVertexOutput { value_1.position, value_1.normal });
            }
        }
    }
    if (0u < _e79) {
        const uint first_index_1 = 0u * 3u;
        const auto indices_1 = metal::min(metal::uint3(0u, 1u, 2u), metal::uint3(_e78 - 1u));
        meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
        meshOutput.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
    }
    return;
}
