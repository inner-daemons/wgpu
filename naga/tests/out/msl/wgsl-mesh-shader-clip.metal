// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct type_2 {
    float inner[1];
};
struct OnePlane {
    metal::float4 position;
    type_2 clip;
    char _pad2[12];
};
struct type_3 {
    float inner[7];
};
struct SevenPlanes {
    metal::float4 position;
    type_3 clip;
    char _pad2[4];
};

struct ms_oneInput {
};
struct ms_oneVertexOutput {
    metal::float4 position [[position]];
    float clip [[clip_distance]] [1];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_one(
  metal::mesh<ms_oneVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput
, uint local_invocation_index [[thread_index_in_threadgroup]]
) {
    uint zero_init_index = {};
    uint _e13 = metal::min(3u, 3u);
    uint _e14 = metal::min(1u, 1u);
    bool _e18 = (_e13 == 0u) || (_e14 == 0u);
    uint _e19 = _e18 ? 0u : _e13;
    uint _e20 = _e18 ? 0u : _e14;
    if (local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e20);
    }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e27 = zero_init_index;
            zero_init_index = _e27 + 1u;
        }
        loop_init = false;
        uint _e24 = zero_init_index;
        if (_e24 < _e19) {
        } else {
            break;
        }
        const auto value = OnePlane {};
        meshOutput.set_vertex(_e24, ms_oneVertexOutput { value.position, {value.clip.inner[0]} });
    }
    if (local_invocation_index < _e20) {
        const uint first_index = local_invocation_index * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    if (0u < _e19) {
        const auto value_1 = OnePlane {metal::float4(0.0, 1.0, 0.0, 1.0), type_2 {{0.5}}, {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}};
        meshOutput.set_vertex(0u, ms_oneVertexOutput { value_1.position, {value_1.clip.inner[0]} });
    }
    return;
}


struct ms_sevenInput {
};
struct ms_sevenVertexOutput {
    metal::float4 position [[position]];
    float clip [[clip_distance]] [7];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_seven(
  metal::mesh<ms_sevenVertexOutput, void, 3, 1, metal::topology::triangle> meshOutput_1
, uint local_invocation_index_1 [[thread_index_in_threadgroup]]
) {
    SevenPlanes vertex_ = {};
    uint i = 0u;
    uint zero_init_index_1 = {};
    uint _e20 = metal::min(3u, 3u);
    uint _e21 = metal::min(1u, 1u);
    bool _e25 = (_e20 == 0u) || (_e21 == 0u);
    uint _e26 = _e25 ? 0u : _e20;
    uint _e27 = _e25 ? 0u : _e21;
    if (local_invocation_index_1 == 0u) {
        meshOutput_1.set_primitive_count(_e27);
    }
    zero_init_index_1 = local_invocation_index_1;
    uint2 loop_bound_1 = uint2(4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (metal::all(loop_bound_1 == uint2(0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e34 = zero_init_index_1;
            zero_init_index_1 = _e34 + 1u;
        }
        loop_init_1 = false;
        uint _e31 = zero_init_index_1;
        if (_e31 < _e26) {
        } else {
            break;
        }
        const auto value_2 = SevenPlanes {};
        meshOutput_1.set_vertex(_e31, ms_sevenVertexOutput { value_2.position, {value_2.clip.inner[0], value_2.clip.inner[1], value_2.clip.inner[2], value_2.clip.inner[3], value_2.clip.inner[4], value_2.clip.inner[5], value_2.clip.inner[6]} });
    }
    if (local_invocation_index_1 < _e27) {
        const uint first_index_1 = local_invocation_index_1 * 3u;
        const auto indices_1 = metal::uint3 {};
        meshOutput_1.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput_1.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
        meshOutput_1.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    uint2 loop_bound_2 = uint2(4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (metal::all(loop_bound_2 == uint2(0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e14 = i;
            i = _e14 + 1u;
        }
        loop_init_2 = false;
        uint _e5 = i;
        if (_e5 < 7u) {
        } else {
            break;
        }
        {
            uint _e9 = i;
            uint _e11 = i;
            vertex_.clip.inner[_e9] = static_cast<float>(_e11);
        }
    }
    SevenPlanes _e17 = vertex_;
    if (0u < _e26) {
        const auto value_3 = _e17;
        meshOutput_1.set_vertex(0u, ms_sevenVertexOutput { value_3.position, {value_3.clip.inner[0], value_3.clip.inner[1], value_3.clip.inner[2], value_3.clip.inner[3], value_3.clip.inner[4], value_3.clip.inner[5], value_3.clip.inner[6]} });
    }
    return;
}
