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
, uint __local_invocation_index [[thread_index_in_threadgroup]]
, object_data Payload const& payload [[payload]]
) {
    uint i = 0u;
    if (__local_invocation_index == 0u) {
        meshOutput.set_primitive_count(1u);
    }
    uint2 loop_bound = uint2(4294967295u);
    bool loop_init = true;
    while(true) {
        if (metal::all(loop_bound == uint2(0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e50 = i;
            i = _e50 + 1u;
        }
        loop_init = false;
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
            const auto value = VertexOutput {type_3 {{metal::float4(0.0, 1.0, 0.0, 1.0), metal::float4(-1.0, -1.0, 0.0, 1.0), metal::float4(1.0, -1.0, 0.0, 1.0)}}.inner[_e8], type_3 {{metal::float4(0.0, 1.0, 0.0, 1.0), metal::float4(0.0, 0.0, 1.0, 1.0), metal::float4(1.0, 0.0, 0.0, 1.0)}}.inner[_e26] * _e46};
            meshOutput.set_vertex(_e7, ms_mainVertexOutput { value.position, value.color });
        }
    }
    const uint first_index = 0u * 3u;
    const auto indices = metal::uint3(0u, 1u, 2u);
    meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
    meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
    meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
    const auto value_1 = PrimitiveOutput {false, {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}, metal::float4(1.0, 0.0, 1.0, 1.0)};
    meshOutput.set_primitive(0u, ms_mainPrimitiveOutput { value_1.cull, value_1.color_mask });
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
