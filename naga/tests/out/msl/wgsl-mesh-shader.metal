// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct Payload {
    metal::float4 color_mask;
};
struct VertexOutput {
    metal::float4 position;
    metal::float4 color;
};
struct PrimitiveOutput {
    bool cull;
    char _pad1[15];
    metal::float4 color_mask;
};
struct PrimitiveInput {
    metal::float4 color_mask;
};
struct type_3 {
    metal::float4 inner[3];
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
    payload.color_mask = metal::float4(1.0, 1.0, 0.0, 1.0);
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
    metal::float4 color [[user(loc0), center_perspective]];
};
struct ms_mainPrimitiveOutput {
    bool cull [[primitive_culled]];
    metal::float4 color_mask [[user(loc1), flat]];
};
[[max_total_threads_per_threadgroup(1)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, ms_mainPrimitiveOutput, 3, 1, metal::topology::triangle> meshOutput
, uint local_invocation_index [[thread_index_in_threadgroup]]
, object_data Payload const& payload [[payload]]
) {
    uint i = 0u;
    uint zero_init_index = {};
    uint _e67 = metal::min(3u, 3u);
    uint _e68 = metal::min(1u, 1u);
    bool _e72 = (_e67 == 0u) || (_e68 == 0u);
    uint _e73 = _e72 ? 0u : _e67;
    uint _e74 = _e72 ? 0u : _e68;
    if (local_invocation_index == 0u) {
        meshOutput.set_primitive_count(_e74);
    }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e81 = zero_init_index;
            zero_init_index = _e81 + 1u;
        }
        loop_init = false;
        uint _e78 = zero_init_index;
        if (_e78 < _e73) {
        } else {
            break;
        }
        const auto value = VertexOutput {};
        meshOutput.set_vertex(_e78, ms_mainVertexOutput { value.position, value.color });
    }
    if (local_invocation_index < _e74) {
        const uint first_index = local_invocation_index * 3u;
        const auto indices = metal::uint3 {};
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
        const auto value_1 = PrimitiveOutput {};
        meshOutput.set_primitive(local_invocation_index, ms_mainPrimitiveOutput { value_1.cull, value_1.color_mask });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    uint2 loop_bound_1 = uint2(4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (metal::all(loop_bound_1 == uint2(0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e50 = i;
            i = _e50 + 1u;
        }
        loop_init_1 = false;
        uint _e4 = i;
        if (_e4 < 3u) {
        } else {
            break;
        }
        {
            uint _e7 = i;
            uint _e8 = i;
            uint _e26 = i;
            metal::float4 _e46 = payload.color_mask;
            if (_e7 < _e73) {
                const auto value_2 = VertexOutput {type_3 {{metal::float4(0.0, 1.0, 0.0, 1.0), metal::float4(-1.0, -1.0, 0.0, 1.0), metal::float4(1.0, -1.0, 0.0, 1.0)}}.inner[_e8], type_3 {{metal::float4(0.0, 1.0, 0.0, 1.0), metal::float4(0.0, 0.0, 1.0, 1.0), metal::float4(1.0, 0.0, 0.0, 1.0)}}.inner[_e26] * _e46};
                meshOutput.set_vertex(_e7, ms_mainVertexOutput { value_2.position, value_2.color });
            }
        }
    }
    if (0u < _e74) {
        const uint first_index_1 = 0u * 3u;
        const auto indices_1 = metal::min(metal::uint3(0u, 1u, 2u), metal::uint3(_e73 - 1u));
        meshOutput.set_index(first_index_1 + 0u, static_cast<metal::uchar>(indices_1.x));
        meshOutput.set_index(first_index_1 + 1u, static_cast<metal::uchar>(indices_1.y));
        meshOutput.set_index(first_index_1 + 2u, static_cast<metal::uchar>(indices_1.z));
    }
    if (0u < _e74) {
        const auto value_3 = PrimitiveOutput {false, {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}, metal::float4(1.0, 0.0, 1.0, 1.0)};
        meshOutput.set_primitive(0u, ms_mainPrimitiveOutput { value_3.cull, value_3.color_mask });
    }
    return;
}


struct fs_mainInput {
    metal::float4 color [[user(loc0), center_perspective]];
    metal::float4 color_mask [[user(loc1), flat]];
};
struct fs_mainOutput {
    metal::float4 member_2 [[color(0)]];
};
fragment fs_mainOutput fs_main(
  fs_mainInput varyings_2 [[stage_in]]
, metal::float4 position [[position]]
) {
    const VertexOutput vertex_ = { position, varyings_2.color };
    const PrimitiveInput primitive = { varyings_2.color_mask };
    return fs_mainOutput { vertex_.color * primitive.color_mask };
}
