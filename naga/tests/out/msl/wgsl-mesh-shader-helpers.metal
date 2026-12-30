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
uint naga_mod(uint lhs, uint rhs) {
    return lhs % metal::select(rhs, 1u, rhs == 0u);
}


struct ms_trianglesInput {
};
struct ms_trianglesVertexOutput {
    metal::float4 position_2 [[position]];
    metal::float4 color [[user(loc0), center_perspective]];
};
struct ms_trianglesPrimitiveOutput {
    bool cull [[primitive_culled]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_triangles(
  metal::mesh<ms_trianglesVertexOutput, ms_trianglesPrimitiveOutput, 3, 1, metal::topology::triangle> meshOutput
, uint local_invocation_index [[thread_index_in_threadgroup]]
) {
    uint count = {};
    uint count_1 = {};
    uint i = {};
    uint i_1 = {};
    metal::float2 position = {};
    uint zero_init_index = {};
    uint _e55 = metal::min(3u, 3u);
    uint _e56 = metal::min(1u, 1u);
    bool _e60 = (_e55 == 0u) || (_e56 == 0u);
    uint _e61 = _e60 ? 0u : _e55;
    uint _e62 = _e60 ? 0u : _e56;
    if (local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e62);
    }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e69 = zero_init_index;
            zero_init_index = _e69 + 1u;
        }
        loop_init = false;
        uint _e66 = zero_init_index;
        if (_e66 < _e61) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e66, ms_trianglesVertexOutput { value.position, value.color });
    }
    if (local_invocation_index < _e62) {
        const uint first_index = local_invocation_index * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
        const auto value_1 = PrimitiveOutput {};
        meshOutput.set_primitive(local_invocation_index, ms_trianglesPrimitiveOutput { value_1.cull });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    count = 3u;
    uint _e4 = count;
    count_1 = uint {};
    i = uint {};
    i_1 = uint {};
    position = metal::float2 {};
    count_1 = _e4;
    uint _e9 = count_1;
    i = 0u;
    i_1 = uint {};
    position = metal::float2 {};
    uint2 loop_bound_1 = uint2(4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (metal::all(loop_bound_1 == uint2(0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e23 = i;
            i = _e23 + 1u;
        }
        loop_init_1 = false;
        uint _e12 = i;
        if (_e12 < _e9) {
        } else {
            break;
        }
        {
            uint _e14 = i;
            uint _e15 = i;
            uint _e17 = i;
            i_1 = _e14;
            uint _e26 = i_1;
            position = metal::float2(static_cast<float>(_e15), static_cast<float>(naga_mod(_e17, 2u)));
            metal::float2 _e28 = position;
            if (_e26 < _e61) {
                const auto value_2 = VertexOutput {metal::float4(_e28, 0.0, 1.0), metal::float4(1.0)};
                meshOutput.set_vertex(_e26, ms_trianglesVertexOutput { value_2.position, value_2.color });
            }
        }
    }
    if (0u < _e62) {
        const auto value_3 = PrimitiveOutput {false};
        meshOutput.set_primitive(0u, ms_trianglesPrimitiveOutput { value_3.cull });
    }
    if (0u < _e62) {
        const uint first_index_1 = 0u * 3u;
        const auto indices_1 = metal::min(metal::uint3(0u, 1u, 2u), metal::uint3(_e61 - 1u));
        meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
        meshOutput.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
    }
    return;
}


struct ms_linesInput {
};
struct ms_linesVertexOutput {
    metal::float4 position_2 [[position]];
    metal::float4 color [[user(loc0), center_perspective]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_lines(
  metal::mesh<ms_linesVertexOutput, void, 64, 63, metal::topology::line> meshOutput_1
, uint local_invocation_index_1 [[thread_index_in_threadgroup]]
) {
    uint i_2 = 0u;
    uint count_2 = {};
    uint i_3 = {};
    uint i_4 = {};
    metal::float2 position_1 = {};
    uint zero_init_index_1 = {};
    uint _e51 = metal::min(64u, 64u);
    uint _e52 = metal::min(63u, 63u);
    bool _e56 = (_e51 == 0u) || (_e52 == 0u);
    uint _e57 = _e56 ? 0u : _e51;
    uint _e58 = _e56 ? 0u : _e52;
    if (local_invocation_index_1 == 0u) {
        meshOutput_1.set_primitive_count(_e58);
    }
    zero_init_index_1 = local_invocation_index_1;
    uint2 loop_bound_2 = uint2(4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (metal::all(loop_bound_2 == uint2(0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e65 = zero_init_index_1;
            zero_init_index_1 = _e65 + 1u;
        }
        loop_init_2 = false;
        uint _e62 = zero_init_index_1;
        if (_e62 < _e57) {
        } else {
            break;
        }
        const auto value_4 = VertexOutput {};
        meshOutput_1.set_vertex(_e62, ms_linesVertexOutput { value_4.position, value_4.color });
    }
    zero_init_index_1 = local_invocation_index_1;
    uint2 loop_bound_3 = uint2(4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (metal::all(loop_bound_3 == uint2(0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            uint _e72 = zero_init_index_1;
            zero_init_index_1 = _e72 + 1u;
        }
        loop_init_3 = false;
        uint _e69 = zero_init_index_1;
        if (_e69 < _e58) {
        } else {
            break;
        }
        const uint first_index_2 = _e69 * 2u;
        const auto indices_2 = metal::uint2 {};
        meshOutput_1.set_index(first_index_2 + 0u, static_cast<metal::uchar>(indices_2.x));
        meshOutput_1.set_index(first_index_2 + 1u, static_cast<metal::uchar>(indices_2.y));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    count_2 = 64u;
    uint _e18 = count_2;
    i_3 = 0u;
    i_4 = uint {};
    position_1 = metal::float2 {};
    uint2 loop_bound_4 = uint2(4294967295u);
    bool loop_init_4 = true;
    while(true) {
        if (metal::all(loop_bound_4 == uint2(0u))) { break; }
        loop_bound_4 -= uint2(loop_bound_4.y == 0u, 1u);
        if (!loop_init_4) {
            uint _e32 = i_3;
            i_3 = _e32 + 1u;
        }
        loop_init_4 = false;
        uint _e21 = i_3;
        if (_e21 < _e18) {
        } else {
            break;
        }
        {
            uint _e23 = i_3;
            uint _e24 = i_3;
            uint _e26 = i_3;
            i_4 = _e23;
            uint _e35 = i_4;
            position_1 = metal::float2(static_cast<float>(_e24), static_cast<float>(naga_mod(_e26, 2u)));
            metal::float2 _e37 = position_1;
            if (_e35 < _e57) {
                const auto value_5 = VertexOutput {metal::float4(_e37, 0.0, 1.0), metal::float4(1.0)};
                meshOutput_1.set_vertex(_e35, ms_linesVertexOutput { value_5.position, value_5.color });
            }
        }
    }
    uint2 loop_bound_5 = uint2(4294967295u);
    bool loop_init_5 = true;
    while(true) {
        if (metal::all(loop_bound_5 == uint2(0u))) { break; }
        loop_bound_5 -= uint2(loop_bound_5.y == 0u, 1u);
        if (!loop_init_5) {
            uint _e15 = i_2;
            i_2 = _e15 + 1u;
        }
        loop_init_5 = false;
        uint _e5 = i_2;
        if (_e5 < 63u) {
        } else {
            break;
        }
        {
            uint _e8 = i_2;
            uint _e9 = i_2;
            uint _e10 = i_2;
            if (_e8 < _e58) {
                const uint first_index_3 = _e8 * 2u;
                const auto indices_3 = metal::min(metal::uint2(_e9, _e10 + 1u), metal::uint2(_e57 - 1u));
                meshOutput_1.set_index(first_index_3 + 0u, static_cast<metal::uchar>(indices_3.x));
                meshOutput_1.set_index(first_index_3 + 1u, static_cast<metal::uchar>(indices_3.y));
            }
        }
    }
    return;
}
