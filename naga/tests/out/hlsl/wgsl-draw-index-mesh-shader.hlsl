struct NagaConstants {
    int first_vertex;
    int first_instance;
    uint other;
};
ConstantBuffer<NagaConstants> _NagaConstants: register(b0, space1);

struct TaskPayload {
    uint value;
};

struct VertexOutput {
    float4 position : SV_Position;
};

struct PrimitiveOutput {
    uint3 indices_;
};

struct MeshOutput {
    VertexOutput vertices_[3];
    PrimitiveOutput primitives_[1];
    uint vertex_count;
    uint primitive_count;
};

groupshared TaskPayload taskPayload;
groupshared MeshOutput mesh_output;

struct TaskInput_ts_main {
    uint3 num_workgroups_2 : SV_GroupID;
};

struct MeshInput_ms_main {
    uint3 num_workgroups_3 : SV_GroupID;
};

struct MeshVertexOutput_ms_main {
    float4 position : SV_Position;
};

struct MeshPrimitiveOutput_ms_main {
};

uint3 _ts_main(TaskInput_ts_main taskinput_ts_main, uint local_invocation_index : SV_GroupIndex)
{
    uint draw_index = _NagaConstants.other;
    uint3 num_workgroups = taskinput_ts_main.num_workgroups_2;
    taskPayload.value = draw_index;
    return uint3(uint(_NagaConstants.first_vertex) & 0xFFFFu, uint(_NagaConstants.first_vertex) >> 16u, _NagaConstants.first_instance);
}
[numthreads(1, 1, 1)]
void ts_main(TaskInput_ts_main taskinput_ts_main, uint local_invocation_index : SV_GroupIndex) {
    if (local_invocation_index == 0) {
        taskPayload.value = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    uint3 gridSize = _ts_main(taskinput_ts_main, local_invocation_index);
    GroupMemoryBarrierWithGroupSync();
    if (
        gridSize.x > 256 ||
        gridSize.y > 256 ||
        gridSize.z > 256 ||
        ((uint64_t)gridSize.x) * ((uint64_t)gridSize.y) > 1024 ||
        ((uint64_t)gridSize.x) * ((uint64_t)gridSize.y) * ((uint64_t)gridSize.z) > 1024
    ) {
        gridSize = uint3(0, 0, 0);
    }
    DispatchMesh(gridSize.x, gridSize.y, gridSize.z, taskPayload);
}

void _ms_main(MeshInput_ms_main meshinput_ms_main, uint local_invocation_index_1 : SV_GroupIndex)
{
    uint draw_index_1 = _NagaConstants.other;
    uint3 num_workgroups_1 = meshinput_ms_main.num_workgroups_3;
    bool local = (bool)0;

    mesh_output.vertex_count = 3u;
    if (all((uint3(uint(_NagaConstants.first_vertex) & 0xFFFFu, uint(_NagaConstants.first_vertex) >> 16u, _NagaConstants.first_instance) == uint3(1u, 2u, 3u)))) {
        local = (draw_index_1 == 4u);
    } else {
        local = false;
    }
    bool _e18 = local;
    mesh_output.primitive_count = uint(_e18);
    mesh_output.vertices_[0].position = float4(-1.0, -1.0, 0.0, 1.0);
    mesh_output.vertices_[1].position = float4(3.0, -1.0, 0.0, 1.0);
    mesh_output.vertices_[2].position = float4(-1.0, 3.0, 0.0, 1.0);
    mesh_output.primitives_[0].indices_ = uint3(0u, 1u, 2u);
    return;
}
[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_main(MeshInput_ms_main meshinput_ms_main, uint local_invocation_index_1 : SV_GroupIndex, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_main vertices_[3], out primitives MeshPrimitiveOutput_ms_main primitives_[1]) {
    [loop]
    for (uint zero_flat_index = local_invocation_index_1; zero_flat_index < 3u; zero_flat_index += 1u) {
        uint zero_index = zero_flat_index;
        mesh_output.vertices_[zero_index].position = (float4)0;
    }
    [loop]
    for (uint zero_flat_index_1 = local_invocation_index_1; zero_flat_index_1 < 1u; zero_flat_index_1 += 1u) {
        uint zero_index_1 = zero_flat_index_1;
        mesh_output.primitives_[zero_index_1].indices_ = (uint3)0;
    }
    if (local_invocation_index_1 == 0) {
        mesh_output.vertex_count = (uint)0;
    }
    if (local_invocation_index_1 == 0) {
        mesh_output.primitive_count = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    _ms_main(meshinput_ms_main, local_invocation_index_1);
    GroupMemoryBarrierWithGroupSync();
    SetMeshOutputCounts(mesh_output.vertex_count, mesh_output.primitive_count);
    for (int vertIndex = local_invocation_index_1; vertIndex < mesh_output.vertex_count; vertIndex += 1) {
        vertices_[vertIndex].position = mesh_output.vertices_[vertIndex].position;
    }
    for (int primIndex = local_invocation_index_1; primIndex < mesh_output.primitive_count; primIndex += 1) {
        triangleIndices[primIndex] = mesh_output.primitives_[primIndex].indices_;
    }
}
