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

groupshared TaskPayload taskPayload;

struct MeshInput_ms_main {
    uint local_invocation_index_1 : SV_GroupIndex;
};

struct MeshVertexOutput_ms_main {
    float4 position : SV_Position;
};

[numthreads(1, 1, 1)]
void ts_main(uint local_invocation_index_2 : SV_GroupIndex)
{
    if (local_invocation_index_2 == 0) {
        taskPayload.value = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    uint draw_index = _NagaConstants.other;
    uint3 num_workgroups = uint3(uint(_NagaConstants.first_vertex) & 0xFFFFu, uint(_NagaConstants.first_vertex) >> 16u, _NagaConstants.first_instance);
    taskPayload.value = draw_index;
    uint3 grid = uint3(num_workgroups.x, num_workgroups.y, num_workgroups.z);
    if (any(grid > 256u) || grid.x > 1024u / max(grid.y, 1u) / max(grid.z, 1u)) {
        grid = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid.x, grid.y, grid.z, taskPayload);
}

VertexOutput ConstructVertexOutput(float4 arg0) {
    VertexOutput ret = (VertexOutput)0;
    ret.position = arg0;
    return ret;
}

VertexOutput ZeroValueVertexOutput() {
    return (VertexOutput)0;
}

uint3 ZeroValueuint3() {
    return (uint3)0;
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_main(MeshInput_ms_main meshinput_ms_main, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_main vertices_[3])
{
    uint draw_index_1 = _NagaConstants.other;
    uint3 num_workgroups_1 = uint3(uint(_NagaConstants.first_vertex) & 0xFFFFu, uint(_NagaConstants.first_vertex) >> 16u, _NagaConstants.first_instance);
    uint local_invocation_index = meshinput_ms_main.local_invocation_index_1;
    uint zero_init_index = (uint)0;

    uint _e38 = min(3u, 3u);
    uint _e39 = min(uint(all((num_workgroups_1 == uint3(1u, 2u, 3u)))), 1u);
    bool _e43 = ((_e38 == 0u) || (_e39 == 0u));
    uint _e44 = (_e43 ? 0u : _e38);
    uint _e45 = (_e43 ? 0u : _e39);
    SetMeshOutputCounts(_e44, _e45);
    if (meshinput_ms_main.local_invocation_index_1 == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e52 = zero_init_index;
            zero_init_index = (_e52 + 1u);
        }
        loop_init = false;
        uint _e49 = zero_init_index;
        if ((_e49 < _e44)) {
        } else {
            break;
        }
        uint index = _e49;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].position = value.position;
    }
    if ((local_invocation_index < _e45)) {
        uint index_1 = local_invocation_index;
        triangleIndices[index_1] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    if ((0u < _e44)) {
        uint index_2 = 0u;
        const VertexOutput value_1 = ConstructVertexOutput(float4(-1.0, -1.0, 0.0, float(draw_index_1)));
        vertices_[index_2].position = value_1.position;
    }
    if ((1u < _e44)) {
        uint index_3 = 1u;
        const VertexOutput value_2 = ConstructVertexOutput(float4(3.0, -1.0, 0.0, 1.0));
        vertices_[index_3].position = value_2.position;
    }
    if ((2u < _e44)) {
        uint index_4 = 2u;
        const VertexOutput value_3 = ConstructVertexOutput(float4(-1.0, 3.0, 0.0, 1.0));
        vertices_[index_4].position = value_3.position;
    }
    if ((0u < _e45)) {
        uint index_5 = 0u;
        triangleIndices[index_5] = min(uint3(0u, 1u, 2u), ((_e44 - 1u)).xxx);
    }
    return;
}
