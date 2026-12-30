// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct Payload {
    metal::packed_float3 packed;
    uint grid;
    metal::float3 aligned;
};
struct Inputs {
    metal::uint3 global_invocation_id;
    metal::packed_uint3 local_invocation_id;
    uint local_invocation_index;
    metal::uint3 workgroup_id;
    metal::packed_uint3 num_workgroups;
    uint num_subgroups;
    uint subgroup_id;
    uint subgroup_size;
    uint subgroup_invocation_id;
    char _pad9[4];
};
struct Vertex {
    metal::float4 position;
    metal::float4 color;
    float _point_size;
    char _pad3[12];
};
struct Primitive {
    metal::float4 color;
    metal::float4 position;
};

uint sum(
    Inputs inputs_2
) {
    return (((((((inputs_2.global_invocation_id.x + inputs_2.local_invocation_id[0]) + inputs_2.local_invocation_index) + inputs_2.workgroup_id.x) + inputs_2.num_workgroups[0]) + inputs_2.num_subgroups) + inputs_2.subgroup_id) + inputs_2.subgroup_size) + inputs_2.subgroup_invocation_id;
}

void barrier(
) {
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    return;
}

struct ts_structureInput {
};
[[max_total_threads_per_threadgroup(4)]] [[object]] void ts_structure(
  metal::mesh_grid_properties nagaMeshGrid_1
, metal::uint3 global_invocation_id_1 [[thread_position_in_grid]]
, metal::uint3 local_invocation_id_1 [[thread_position_in_threadgroup]]
, uint local_invocation_index_1 [[thread_index_in_threadgroup]]
, metal::uint3 workgroup_id_1 [[threadgroup_position_in_grid]]
, metal::uint3 num_workgroups_2 [[threadgroups_per_grid]]
, uint num_subgroups_1 [[simdgroups_per_threadgroup]]
, uint subgroup_id_1 [[simdgroup_index_in_threadgroup]]
, uint subgroup_size_1 [[threads_per_simdgroup]]
, uint subgroup_invocation_id_1 [[thread_index_in_simdgroup]]
, object_data Payload& payload [[payload]]
) {
    threadgroup struct {
        uint nagaMeshGrid;
    } nagaWorkgroupMemory;
    threadgroup uint& nagaMeshGrid = nagaWorkgroupMemory.nagaMeshGrid;
    if (local_invocation_index_1 == 0u) {
        payload = {};
        nagaMeshGrid = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    const Inputs inputs = { global_invocation_id_1, local_invocation_id_1, local_invocation_index_1, workgroup_id_1, num_workgroups_2, num_subgroups_1, subgroup_id_1, subgroup_size_1, subgroup_invocation_id_1 };
    uint component = {};
    uint component_1 = {};
    component = inputs.local_invocation_index;
    uint _e20 = component;
    reinterpret_cast<object_data float*>(&payload.packed)[_e20] = 1.0;
    reinterpret_cast<object_data float*>(&payload.packed)[2] = 2.0;
    component_1 = inputs.local_invocation_index;
    uint _e26 = component_1;
    reinterpret_cast<object_data float*>(&payload.aligned)[_e26] = 1.0;
    reinterpret_cast<object_data float*>(&payload.aligned)[2] = 2.0;
    if (inputs.local_invocation_index == 0u) {
        uint _e12 = sum(inputs);
        payload.grid = _e12;
        nagaMeshGrid = 1u;
    }
    barrier();
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    uint _e16 = nagaMeshGrid;
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    if (local_invocation_index_1 == 0u) {
        metal::uint3 grid = metal::uint3(_e16, 1u, 1u);
        if (metal::any(grid > 256u) || grid.x > 1024u / metal::max(grid.y, 1u) / metal::max(grid.z, 1u)) {
            grid = metal::uint3(0u);
        }
        nagaMeshGrid_1.set_threadgroups_per_grid(grid);
    }
}


struct ts_unused_payloadInput {
};
[[max_total_threads_per_threadgroup(4)]] [[object]] void ts_unused_payload(
  metal::mesh_grid_properties nagaMeshGrid_2
, metal::uint3 num_workgroups [[threadgroups_per_grid]]
, uint __local_invocation_index [[thread_index_in_threadgroup]]
, object_data Payload& payload [[payload]]
) {
    if (__local_invocation_index == 0u) {
        payload = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    if (__local_invocation_index == 0u) {
        metal::uint3 grid_1 = metal::uint3(num_workgroups.x, 1u, 1u);
        if (metal::any(grid_1 > 256u) || grid_1.x > 1024u / metal::max(grid_1.y, 1u) / metal::max(grid_1.z, 1u)) {
            grid_1 = metal::uint3(0u);
        }
        nagaMeshGrid_2.set_threadgroups_per_grid(grid_1);
    }
}


struct ms_parametersInput {
};
struct ms_parametersVertexOutput {
    metal::float4 position [[position]];
    metal::float4 color [[user(loc0), center_perspective]];
    float _point_size [[user(loc1), center_perspective]];
    float _point_size_1 [[point_size]];
};
struct ms_parametersPrimitiveOutput {
    metal::float4 color_1 [[user(loc2), flat]];
    metal::float4 position_1 [[user(loc3), flat]];
};
[[max_total_threads_per_threadgroup(4)]] [[mesh]] void ms_parameters(
  metal::mesh<ms_parametersVertexOutput, ms_parametersPrimitiveOutput, 4, 4, metal::topology::point> meshOutput_1
, metal::uint3 global_invocation_id [[thread_position_in_grid]]
, metal::uint3 local_invocation_id [[thread_position_in_threadgroup]]
, metal::uint3 workgroup_id [[threadgroup_position_in_grid]]
, metal::uint3 num_workgroups_1 [[threadgroups_per_grid]]
, uint num_subgroups [[simdgroups_per_threadgroup]]
, uint subgroup_id [[simdgroup_index_in_threadgroup]]
, uint subgroup_size [[threads_per_simdgroup]]
, uint subgroup_invocation_id [[thread_index_in_simdgroup]]
, uint amplification_id [[amplification_id]]
, uint local_invocation_index [[thread_index_in_threadgroup]]
, object_data Payload const& payload [[payload]]
) {
    const uint view_index_map[2] = {0u, 3u};
    const uint view_index = view_index_map[metal::min(amplification_id, 1u)];
    uint meshOutput = {};
    uint zero_init_index = {};
    uint _e38 = metal::min(4u, 4u);
    uint _e39 = metal::min(4u, 4u);
    bool _e43 = (_e38 == 0u) || (_e39 == 0u);
    uint _e44 = _e43 ? 0u : _e38;
    uint _e45 = _e43 ? 0u : _e39;
    if (local_invocation_index == 0u) {
        meshOutput_1.set_primitive_count(_e45);
    }
    if (local_invocation_index < _e44) {
        const auto value = Vertex {};
        meshOutput_1.set_vertex(local_invocation_index, ms_parametersVertexOutput { value.position, value.color, value._point_size, 1.0 });
    }
    if (local_invocation_index < _e45) {
        const uint first_index = local_invocation_index;
        const auto indices = uint {};
        meshOutput_1.set_index(first_index + 0u, static_cast<metal::uchar>(indices));
        const auto value_1 = Primitive {};
        meshOutput_1.set_primitive(local_invocation_index, ms_parametersPrimitiveOutput { value_1.color, value_1.position });
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    meshOutput = ((((((global_invocation_id.x + local_invocation_id.x) + workgroup_id.x) + num_workgroups_1.x) + num_subgroups) + subgroup_id) + subgroup_size) + subgroup_invocation_id;
    barrier();
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    uint _e24 = meshOutput;
    metal::float3 _e29 = payload.packed;
    metal::float4 value_2 = metal::float4(static_cast<float>(_e24), static_cast<float>(view_index), _e29.xy);
    uint first_index_1 = local_invocation_id.x;
    if (first_index_1 < _e44) {
        const auto value_3 = Vertex {value_2, value_2, 1.0, {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}};
        meshOutput_1.set_vertex(first_index_1, ms_parametersVertexOutput { value_3.position, value_3.color, value_3._point_size, 1.0 });
    }
    if (first_index_1 < _e45) {
        const auto value_4 = Primitive {value_2, value_2};
        meshOutput_1.set_primitive(first_index_1, ms_parametersPrimitiveOutput { value_4.color, value_4.position });
    }
    if (first_index_1 < _e45) {
        const uint first_index_2 = first_index_1;
        const auto indices_1 = metal::min(first_index_1, _e44 - 1u);
        meshOutput_1.set_index(first_index_2 + 0u, static_cast<metal::uchar>(indices_1));
    }
    return;
}


struct ms_structureInput {
};
struct ms_structureVertexOutput {
    metal::float4 position [[position]];
    metal::float4 color [[user(loc0), center_perspective]];
    float _point_size [[user(loc1), center_perspective]];
};
[[max_total_threads_per_threadgroup(4)]] [[mesh]] void ms_structure(
  metal::mesh<ms_structureVertexOutput, void, 4, 4, metal::topology::line> meshOutput_2
, metal::uint3 global_invocation_id_2 [[thread_position_in_grid]]
, metal::uint3 local_invocation_id_2 [[thread_position_in_threadgroup]]
, uint local_invocation_index_2 [[thread_index_in_threadgroup]]
, metal::uint3 workgroup_id_2 [[threadgroup_position_in_grid]]
, metal::uint3 num_workgroups_3 [[threadgroups_per_grid]]
, uint num_subgroups_2 [[simdgroups_per_threadgroup]]
, uint subgroup_id_2 [[simdgroup_index_in_threadgroup]]
, uint subgroup_size_2 [[threads_per_simdgroup]]
, uint subgroup_invocation_id_2 [[thread_index_in_simdgroup]]
) {
    const Inputs inputs_1 = { global_invocation_id_2, local_invocation_id_2, local_invocation_index_2, workgroup_id_2, num_workgroups_3, num_subgroups_2, subgroup_id_2, subgroup_size_2, subgroup_invocation_id_2 };
    uint zero_init_index_1 = {};
    uint _e17 = metal::min(4u, 4u);
    uint _e18 = metal::min(4u, 4u);
    bool _e22 = (_e17 == 0u) || (_e18 == 0u);
    uint _e23 = _e22 ? 0u : _e17;
    uint _e24 = _e22 ? 0u : _e18;
    if (local_invocation_index_2 == 0u) {
        meshOutput_2.set_primitive_count(_e24);
    }
    if (inputs_1.local_invocation_index < _e23) {
        const auto value_5 = Vertex {};
        meshOutput_2.set_vertex(inputs_1.local_invocation_index, ms_structureVertexOutput { value_5.position, value_5.color, value_5._point_size });
    }
    if (inputs_1.local_invocation_index < _e24) {
        const uint first_index_3 = inputs_1.local_invocation_index * 2u;
        const auto indices_2 = metal::uint2 {};
        meshOutput_2.set_index(first_index_3 + 0u, static_cast<metal::uchar>(indices_2.x));
        meshOutput_2.set_index(first_index_3 + 1u, static_cast<metal::uchar>(indices_2.y));
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    uint _e4 = sum(inputs_1);
    if (inputs_1.local_invocation_index < _e23) {
        const auto value_6 = Vertex {metal::float4(static_cast<float>(_e4)), metal::float4(1.0), 1.0, {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}};
        meshOutput_2.set_vertex(inputs_1.local_invocation_index, ms_structureVertexOutput { value_6.position, value_6.color, value_6._point_size });
    }
    if (inputs_1.local_invocation_index < _e24) {
        const uint first_index_4 = inputs_1.local_invocation_index * 2u;
        const auto indices_3 = metal::min(metal::uint2(0u, 1u), metal::uint2(_e23 - 1u));
        meshOutput_2.set_index(first_index_4 + 0u, static_cast<metal::uchar>(indices_3.x));
        meshOutput_2.set_index(first_index_4 + 1u, static_cast<metal::uchar>(indices_3.y));
    }
    return;
}


[[max_total_threads_per_threadgroup(4)]] kernel void cs_main(
) {
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    return;
}
