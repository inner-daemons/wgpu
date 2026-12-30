// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct VertexOutput {
    metal::float4 position;
};
struct Cull {
    bool cull;
};
struct Index {
    uint index;
};
struct Both {
    uint index;
    bool cull;
    char _pad2[3];
};

struct ms_cullInput {
};
struct ms_cullVertexOutput {
    metal::float4 position [[position]];
};
struct ms_cullPrimitiveOutput {
    bool cull [[primitive_culled]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_cull(
  metal::mesh<ms_cullVertexOutput, ms_cullPrimitiveOutput, 3, 1, metal::topology::triangle> meshOutput
, uint local_invocation_index [[thread_index_in_threadgroup]]
) {
    uint zero_init_index = {};
    uint _e33 = metal::min(3u, 3u);
    uint _e34 = metal::min(1u, 1u);
    bool _e38 = (_e33 == 0u) || (_e34 == 0u);
    uint _e39 = _e38 ? 0u : _e33;
    uint _e40 = _e38 ? 0u : _e34;
    if (local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e40);
    }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e47 = zero_init_index;
            zero_init_index = _e47 + 1u;
        }
        loop_init = false;
        uint _e44 = zero_init_index;
        if (_e44 < _e39) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e44, ms_cullVertexOutput { value.position });
    }
    if (local_invocation_index < _e40) {
        const uint first_index = local_invocation_index * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
        const auto value_1 = Cull {};
        meshOutput.set_primitive(local_invocation_index, ms_cullPrimitiveOutput { value_1.cull });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    if (0u < _e39) {
        const auto value_2 = VertexOutput {metal::float4(0.0, 1.0, 0.0, 1.0)};
        meshOutput.set_vertex(0u, ms_cullVertexOutput { value_2.position });
    }
    if (1u < _e39) {
        const auto value_3 = VertexOutput {metal::float4(-1.0, -1.0, 0.0, 1.0)};
        meshOutput.set_vertex(1u, ms_cullVertexOutput { value_3.position });
    }
    if (2u < _e39) {
        const auto value_4 = VertexOutput {metal::float4(1.0, -1.0, 0.0, 1.0)};
        meshOutput.set_vertex(2u, ms_cullVertexOutput { value_4.position });
    }
    if (0u < _e40) {
        const uint first_index_1 = 0u * 3u;
        const auto indices_1 = metal::min(metal::uint3(0u, 1u, 2u), metal::uint3(_e39 - 1u));
        meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
        meshOutput.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
    }
    if (0u < _e40) {
        const auto value_5 = Cull {true};
        meshOutput.set_primitive(0u, ms_cullPrimitiveOutput { value_5.cull });
    }
    return;
}


struct ms_indexInput {
};
struct ms_indexVertexOutput {
    metal::float4 position [[position]];
};
struct ms_indexPrimitiveOutput {
    uint index [[primitive_id]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_index(
  metal::mesh<ms_indexVertexOutput, ms_indexPrimitiveOutput, 3, 1, metal::topology::triangle> meshOutput_1
, uint local_invocation_index_1 [[thread_index_in_threadgroup]]
) {
    uint zero_init_index_1 = {};
    uint _e33 = metal::min(3u, 3u);
    uint _e34 = metal::min(1u, 1u);
    bool _e38 = (_e33 == 0u) || (_e34 == 0u);
    uint _e39 = _e38 ? 0u : _e33;
    uint _e40 = _e38 ? 0u : _e34;
    if (local_invocation_index_1 == 0u) {
        meshOutput_1.set_primitive_count(_e40);
    }
    zero_init_index_1 = local_invocation_index_1;
    uint2 loop_bound_1 = uint2(4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (metal::all(loop_bound_1 == uint2(0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e47 = zero_init_index_1;
            zero_init_index_1 = _e47 + 1u;
        }
        loop_init_1 = false;
        uint _e44 = zero_init_index_1;
        if (_e44 < _e39) {
        } else {
            break;
        }
        const auto value_6 = VertexOutput {};
        meshOutput_1.set_vertex(_e44, ms_indexVertexOutput { value_6.position });
    }
    if (local_invocation_index_1 < _e40) {
        const uint first_index_2 = local_invocation_index_1 * 3u;
        const auto indices_2 = metal::uint3 {};
        meshOutput_1.set_index(first_index_2 + 0u, static_cast<metal::uchar>(indices_2.x));
        meshOutput_1.set_index(first_index_2 + 1u, static_cast<metal::uchar>(indices_2.y));
        meshOutput_1.set_index(first_index_2 + 2u, static_cast<metal::uchar>(indices_2.z));
        const auto value_7 = Index {};
        meshOutput_1.set_primitive(local_invocation_index_1, ms_indexPrimitiveOutput { value_7.index });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    if (0u < _e39) {
        const auto value_8 = VertexOutput {metal::float4(0.0, 1.0, 0.0, 1.0)};
        meshOutput_1.set_vertex(0u, ms_indexVertexOutput { value_8.position });
    }
    if (1u < _e39) {
        const auto value_9 = VertexOutput {metal::float4(-1.0, -1.0, 0.0, 1.0)};
        meshOutput_1.set_vertex(1u, ms_indexVertexOutput { value_9.position });
    }
    if (2u < _e39) {
        const auto value_10 = VertexOutput {metal::float4(1.0, -1.0, 0.0, 1.0)};
        meshOutput_1.set_vertex(2u, ms_indexVertexOutput { value_10.position });
    }
    if (0u < _e40) {
        const uint first_index_3 = 0u * 3u;
        const auto indices_3 = metal::min(metal::uint3(0u, 1u, 2u), metal::uint3(_e39 - 1u));
        meshOutput_1.set_index(first_index_3 + 0u, static_cast<metal::uchar>(indices_3.x));
        meshOutput_1.set_index(first_index_3 + 1u, static_cast<metal::uchar>(indices_3.y));
        meshOutput_1.set_index(first_index_3 + 2u, static_cast<metal::uchar>(indices_3.z));
    }
    if (0u < _e40) {
        const auto value_11 = Index {7u};
        meshOutput_1.set_primitive(0u, ms_indexPrimitiveOutput { value_11.index });
    }
    return;
}


struct ms_bothInput {
};
struct ms_bothVertexOutput {
    metal::float4 position [[position]];
};
struct ms_bothPrimitiveOutput {
    uint index [[primitive_id]];
    bool cull [[primitive_culled]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_both(
  metal::mesh<ms_bothVertexOutput, ms_bothPrimitiveOutput, 3, 1, metal::topology::triangle> meshOutput_2
, uint local_invocation_index_2 [[thread_index_in_threadgroup]]
) {
    uint zero_init_index_2 = {};
    uint _e34 = metal::min(3u, 3u);
    uint _e35 = metal::min(1u, 1u);
    bool _e39 = (_e34 == 0u) || (_e35 == 0u);
    uint _e40 = _e39 ? 0u : _e34;
    uint _e41 = _e39 ? 0u : _e35;
    if (local_invocation_index_2 == 0u) {
        meshOutput_2.set_primitive_count(_e41);
    }
    zero_init_index_2 = local_invocation_index_2;
    uint2 loop_bound_2 = uint2(4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (metal::all(loop_bound_2 == uint2(0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e48 = zero_init_index_2;
            zero_init_index_2 = _e48 + 1u;
        }
        loop_init_2 = false;
        uint _e45 = zero_init_index_2;
        if (_e45 < _e40) {
        } else {
            break;
        }
        const auto value_12 = VertexOutput {};
        meshOutput_2.set_vertex(_e45, ms_bothVertexOutput { value_12.position });
    }
    if (local_invocation_index_2 < _e41) {
        const uint first_index_4 = local_invocation_index_2 * 3u;
        const auto indices_4 = metal::uint3 {};
        meshOutput_2.set_index(first_index_4 + 0u, static_cast<metal::uchar>(indices_4.x));
        meshOutput_2.set_index(first_index_4 + 1u, static_cast<metal::uchar>(indices_4.y));
        meshOutput_2.set_index(first_index_4 + 2u, static_cast<metal::uchar>(indices_4.z));
        const auto value_13 = Both {};
        meshOutput_2.set_primitive(local_invocation_index_2, ms_bothPrimitiveOutput { value_13.index, value_13.cull });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    if (0u < _e40) {
        const auto value_14 = VertexOutput {metal::float4(0.0, 1.0, 0.0, 1.0)};
        meshOutput_2.set_vertex(0u, ms_bothVertexOutput { value_14.position });
    }
    if (1u < _e40) {
        const auto value_15 = VertexOutput {metal::float4(-1.0, -1.0, 0.0, 1.0)};
        meshOutput_2.set_vertex(1u, ms_bothVertexOutput { value_15.position });
    }
    if (2u < _e40) {
        const auto value_16 = VertexOutput {metal::float4(1.0, -1.0, 0.0, 1.0)};
        meshOutput_2.set_vertex(2u, ms_bothVertexOutput { value_16.position });
    }
    if (0u < _e41) {
        const uint first_index_5 = 0u * 3u;
        const auto indices_5 = metal::min(metal::uint3(0u, 1u, 2u), metal::uint3(_e40 - 1u));
        meshOutput_2.set_index(first_index_5 + 0u, static_cast<metal::uchar>(indices_5.x));
        meshOutput_2.set_index(first_index_5 + 1u, static_cast<metal::uchar>(indices_5.y));
        meshOutput_2.set_index(first_index_5 + 2u, static_cast<metal::uchar>(indices_5.z));
    }
    if (0u < _e41) {
        const auto value_17 = Both {7u, false, {0, 0, 0}};
        meshOutput_2.set_primitive(0u, ms_bothPrimitiveOutput { value_17.index, value_17.cull });
    }
    return;
}
