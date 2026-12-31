// language: metal3.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct _mslBufferSizes {
    uint draw_index;
};

struct TaskPayload {
    uint value;
};
struct VertexOutput {
    metal::float4 position;
};
struct PrimitiveOutput {
    metal::uint3 indices;
};
struct type_3 {
    VertexOutput inner[3];
};
struct type_4 {
    PrimitiveOutput inner[1];
};
struct MeshOutput {
    type_3 vertices;
    type_4 primitives;
    uint vertex_count;
    uint primitive_count;
    char _pad4[8];
};

struct ts_mainInput {
};
metal::uint3 _ts_main(
  metal::uint3 num_workgroups
, uint __local_invocation_index
, object_data TaskPayload& taskPayload
, constant _mslBufferSizes& _buffer_sizes
) {
    const uint draw_index = _buffer_sizes.draw_index;
    if (__local_invocation_index == 0u) {
        taskPayload = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    taskPayload.value = draw_index;
    return num_workgroups;
}

[[object]] void ts_main(
  metal::mesh_grid_properties nagaMeshGrid
, metal::uint3 num_workgroups [[threadgroups_per_grid]]
, uint __local_invocation_index [[thread_index_in_threadgroup]]
, object_data TaskPayload& taskPayload [[payload]]
, constant _mslBufferSizes& _buffer_sizes [[buffer(24)]]
) {
    uint3 nagaGridSize = _ts_main(num_workgroups, __local_invocation_index, taskPayload, _buffer_sizes);
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    if (__local_invocation_index == 0u) {
        if (
            nagaGridSize.x > 256u ||
            nagaGridSize.y > 256u ||
            nagaGridSize.z > 256u ||
            metal::mulhi(nagaGridSize.x, nagaGridSize.y) != 0u ||
            metal::mulhi(nagaGridSize.x * nagaGridSize.y, nagaGridSize.z) != 0u ||
            (nagaGridSize.x * nagaGridSize.y * nagaGridSize.z) > 1024u
        ) {
            nagaGridSize = metal::uint3(0u);
        }
        nagaMeshGrid.set_threadgroups_per_grid(nagaGridSize);
    }
    return;
}

struct ms_mainInput {
};
struct ms_mainVertexOutput {
    metal::float4 position [[position]];
};
struct ms_mainPrimitiveOutput {
};
void _ms_main(
  metal::uint3 num_workgroups_1
, uint __local_invocation_index
, constant _mslBufferSizes& _buffer_sizes
, threadgroup MeshOutput& mesh_output
) {
    const uint draw_index_1 = _buffer_sizes.draw_index;
    if (__local_invocation_index == 0u) {
        mesh_output = {};
    }
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    bool local = {};
    mesh_output.vertex_count = 3u;
    if (metal::all(num_workgroups_1 == metal::uint3(1u, 2u, 3u))) {
        local = draw_index_1 == 4u;
    } else {
        local = false;
    }
    bool _e18 = local;
    mesh_output.primitive_count = static_cast<uint>(_e18);
    mesh_output.vertices.inner[0].position = metal::float4(-1.0, -1.0, 0.0, 1.0);
    mesh_output.vertices.inner[1].position = metal::float4(3.0, -1.0, 0.0, 1.0);
    mesh_output.vertices.inner[2].position = metal::float4(-1.0, 3.0, 0.0, 1.0);
    mesh_output.primitives.inner[0].indices = metal::uint3(0u, 1u, 2u);
    return;
}
[[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, ms_mainPrimitiveOutput, 3, 1, metal::topology::triangle> meshOutput
, metal::uint3 num_workgroups_1 [[threadgroups_per_grid]]
, uint __local_invocation_index [[thread_index_in_threadgroup]]
, constant _mslBufferSizes& _buffer_sizes [[buffer(24)]]
) {
    threadgroup MeshOutput mesh_output;
    _ms_main(num_workgroups_1, __local_invocation_index, _buffer_sizes, mesh_output);
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    metal::threadgroup_barrier(metal::mem_flags::mem_object_data);
    for(uint vertexIndex = __local_invocation_index; vertexIndex < metal::min(mesh_output.vertex_count, 3u); vertexIndex += 1) {
        ms_mainVertexOutput vertex_;
        vertex_.position = mesh_output.vertices.inner[vertexIndex].position;
        meshOutput.set_vertex(vertexIndex, vertex_);
    }
    for(uint primitiveIndex = __local_invocation_index; primitiveIndex < metal::min(mesh_output.primitive_count, 1u); primitiveIndex += 1) {
        ms_mainPrimitiveOutput primitive;
        meshOutput.set_index(primitiveIndex * 3 + 0, mesh_output.primitives.inner[primitiveIndex].indices.x);
        meshOutput.set_index(primitiveIndex * 3 + 1, mesh_output.primitives.inner[primitiveIndex].indices.y);
        meshOutput.set_index(primitiveIndex * 3 + 2, mesh_output.primitives.inner[primitiveIndex].indices.z);
        meshOutput.set_primitive(primitiveIndex, primitive);
    }
    if (__local_invocation_index == 0u) {
        meshOutput.set_primitive_count(metal::min(mesh_output.primitive_count, 1u));
    }
}
