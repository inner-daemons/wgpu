// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct Inner {
    metal::float3 a;
    metal::float2 b;
    char _pad2[8];
};
struct Nested {
    Inner inner;
    metal::float3x3 transform;
};
struct type_4 {
    metal::float3 inner[4];
};
struct type_5 {
    Inner inner[2];
};
struct type_7 {
    metal::float4x4 inner[2];
};
struct Payload {
    type_4 vectors;
    type_5 structures;
    Nested nested;
    type_7 matrices;
};
struct VertexOutput {
    metal::float4 position;
};

float sum(
    Payload p
) {
    return ((p.vectors.inner[1].x + p.structures.inner[1].b.y) + p.nested.transform[2].z) + p.matrices.inner[1][2].w;
}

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
    Payload copy = {};
    Payload _e1 = payload;
    copy = _e1;
    copy.vectors.inner[2] = metal::float3(1.0);
    Payload _e8 = copy;
    payload = _e8;
    type_4 _e11 = copy.vectors;
    type_5 _e13 = copy.structures;
    Nested _e15 = copy.nested;
    type_7 _e17 = copy.matrices;
    payload = Payload {_e11, _e13, _e15, _e17};
    Payload before = payload;
    payload.structures.inner[1] = before.structures.inner[0];
    Inner _e32 = payload.structures.inner[1];
    payload.nested.inner = _e32;
    payload.matrices.inner[0] = before.matrices.inner[1];
    Payload _e43 = payload;
    float _e44 = sum(_e43);
    float _e45 = sum(before);
    reinterpret_cast<object_data float*>(&payload.vectors.inner[0])[0] = _e44 + _e45;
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
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput
, uint local_invocation_index [[thread_index_in_threadgroup]]
, object_data Payload const& payload [[payload]]
) {
    uint zero_init_index = {};
    uint _e21 = metal::min(3u, 3u);
    uint _e22 = metal::min(1u, 1u);
    bool _e26 = (_e21 == 0u) || (_e22 == 0u);
    uint _e27 = _e26 ? 0u : _e21;
    uint _e28 = _e26 ? 0u : _e22;
    if (local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e28);
    }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e35 = zero_init_index;
            zero_init_index = _e35 + 1u;
        }
        loop_init = false;
        uint _e32 = zero_init_index;
        if (_e32 < _e27) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e32, ms_mainVertexOutput { value.position });
    }
    if (local_invocation_index < _e28) {
        const uint first_index = local_invocation_index * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    Payload p_1 = payload;
    Inner structure = payload.structures.inner[1];
    float _e10 = sum(p_1);
    if (0u < _e27) {
        const auto value_1 = VertexOutput {metal::float4(structure.a, _e10)};
        meshOutput.set_vertex(0u, ms_mainVertexOutput { value_1.position });
    }
    Payload _e15 = payload;
    float _e16 = sum(_e15);
    if (1u < _e27) {
        const auto value_2 = VertexOutput {metal::float4(_e16)};
        meshOutput.set_vertex(1u, ms_mainVertexOutput { value_2.position });
    }
    return;
}
