// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct VertexOutput {
    metal::float4 position;
};
struct PrimitiveOutput {
    bool cull;
};
uint naga_mod(uint lhs, uint rhs) {
    return lhs % metal::select(rhs, 1u, rhs == 0u);
}


struct ms_mainInput {
};
struct ms_mainVertexOutput {
    metal::float4 position [[position]];
};
struct ms_mainPrimitiveOutput {
    bool cull [[primitive_culled]];
};
[[max_total_threads_per_threadgroup(16)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, ms_mainPrimitiveOutput, 64, 64, metal::topology::triangle> meshOutput
, uint lid [[thread_index_in_threadgroup]]
, constant metal::uint4& counts [[user(fake0)]]
) {
    uint i = {};
    uint i_1 = 0u;
    uint i_2 = {};
    uint zero_init_index = {};
    uint _e3 = counts.x;
    uint _e6 = counts.y;
    uint _e82 = metal::min(_e3, 64u);
    uint _e83 = metal::min(_e6, 64u);
    bool _e87 = (_e82 == 0u) || (_e83 == 0u);
    uint _e88 = _e87 ? 0u : _e82;
    uint _e89 = _e87 ? 0u : _e83;
    if (lid == 0u) {
        meshOutput.set_primitive_count(_e89);
    }
    zero_init_index = lid;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e96 = zero_init_index;
            zero_init_index = _e96 + 16u;
        }
        loop_init = false;
        uint _e93 = zero_init_index;
        if (_e93 < _e88) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e93, ms_mainVertexOutput { value.position });
    }
    zero_init_index = lid;
    uint2 loop_bound_1 = uint2(4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (metal::all(loop_bound_1 == uint2(0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e104 = zero_init_index;
            zero_init_index = _e104 + 16u;
        }
        loop_init_1 = false;
        uint _e100 = zero_init_index;
        if (_e100 < _e89) {
        } else {
            break;
        }
        const uint first_index = _e100 * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
        const auto value_1 = PrimitiveOutput {};
        meshOutput.set_primitive(_e100, ms_mainPrimitiveOutput { value_1.cull });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::uint3 _e108 = metal::uint3(_e88 - 1u);
    i = lid;
    uint2 loop_bound_2 = uint2(4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (metal::all(loop_bound_2 == uint2(0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e18 = i;
            i = _e18 + 16u;
        }
        loop_init_2 = false;
        uint _e8 = i;
        uint _e11 = counts.x;
        if (_e8 < _e11) {
        } else {
            break;
        }
        {
            uint _e13 = i;
            uint _e14 = i;
            if (_e13 < _e88) {
                const auto value_2 = VertexOutput {metal::float4(static_cast<float>(_e14))};
                meshOutput.set_vertex(_e13, ms_mainVertexOutput { value_2.position });
            }
        }
    }
    uint _e23 = counts.z;
    switch(_e23) {
        case 0u: {
            if (lid < _e89) {
                const uint first_index_1 = lid * 3u;
                const auto indices_1 = metal::min(metal::uint3(0u, 1u, 2u), _e108);
                meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
                meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
                meshOutput.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
            }
            break;
        }
        case 1u:
        case 2u: {
            if (lid == 3u) {
                break;
            }
            if (lid < _e89) {
                const uint first_index_2 = lid * 3u;
                const auto indices_2 = metal::min(metal::uint3(2u, 1u, 0u), _e108);
                meshOutput.set_index(first_index_2 + 0u, static_cast<metal::uchar>(indices_2.x));
                meshOutput.set_index(first_index_2 + 1u, static_cast<metal::uchar>(indices_2.y));
                meshOutput.set_index(first_index_2 + 2u, static_cast<metal::uchar>(indices_2.z));
            }
            break;
        }
        default: {
            break;
        }
    }
    uint _e36 = counts.x;
    if (_e36 > 3u) {
        uint _e41 = counts.y;
        if (lid < _e41) {
            i_2 = lid;
            uint _e72 = i_2;
            switch(0) {
                default: {
                    if (naga_mod(_e72, 2u) == 1u) {
                        break;
                    }
                    if (_e72 < _e89) {
                        const auto value_3 = PrimitiveOutput {true};
                        meshOutput.set_primitive(_e72, ms_mainPrimitiveOutput { value_3.cull });
                    }
                    break;
                }
            }
        } else {
            if (0u < _e88) {
                const auto value_4 = VertexOutput {};
                meshOutput.set_vertex(0u, ms_mainVertexOutput { value_4.position });
            }
        }
    }
    uint2 loop_bound_3 = uint2(4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (metal::all(loop_bound_3 == uint2(0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            uint _e52 = i_1;
            uint _e53 = i_1;
            uint _e54 = i_1;
            uint _e55 = i_1;
            if (_e52 < _e89) {
                const uint first_index_3 = _e52 * 3u;
                const auto indices_3 = metal::min(metal::uint3(_e53, _e54, _e55), _e108);
                meshOutput.set_index(first_index_3 + 0u, static_cast<metal::uchar>(indices_3.x));
                meshOutput.set_index(first_index_3 + 1u, static_cast<metal::uchar>(indices_3.y));
                meshOutput.set_index(first_index_3 + 2u, static_cast<metal::uchar>(indices_3.z));
            }
            uint _e58 = i_1;
            i_1 = _e58 + 1u;
            uint _e60 = i_1;
            uint _e63 = counts.y;
            if (_e60 >= _e63) {
                break;
            }
        }
        loop_init_3 = false;
        uint _e47 = i_1;
        if (_e47 == lid) {
            continue;
        }
        uint _e49 = i_1;
        if (_e49 < _e89) {
            const auto value_5 = PrimitiveOutput {false};
            meshOutput.set_primitive(_e49, ms_mainPrimitiveOutput { value_5.cull });
        }
    }
    if (lid != 0u) {
        return;
    }
    if (1u < _e88) {
        const auto value_6 = VertexOutput {metal::float4(1.0)};
        meshOutput.set_vertex(1u, ms_mainVertexOutput { value_6.position });
    }
    return;
}
