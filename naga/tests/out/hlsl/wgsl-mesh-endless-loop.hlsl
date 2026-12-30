struct VertexOutput {
    float4 position : SV_Position;
};

struct TaskPayload {
    uint inner;
};
groupshared TaskPayload payload_;

struct MeshVertexOutput_ms_main {
    float4 position : SV_Position;
};

[numthreads(1, 1, 1)]
void ts_main(uint local_invocation_index_1 : SV_GroupIndex)
{
    if (local_invocation_index_1 == 0) {
        payload_.inner = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
    }
    uint3 grid = uint3(1u, 1u, 1u);
    if (any(grid > 256u) || grid.x > 1024u / max(grid.y, 1u) / max(grid.z, 1u)) {
        grid = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid.x, grid.y, grid.z, payload_);
}

VertexOutput ZeroValueVertexOutput() {
    return (VertexOutput)0;
}

uint3 ZeroValueuint3() {
    return (uint3)0;
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_main(uint local_invocation_index : SV_GroupIndex, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_main vertices_[3], in payload TaskPayload payload_1)
{
    uint zero_init_index = (uint)0;

    uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
    }
    uint _e4 = min(3u, 3u);
    uint _e5 = min(1u, 1u);
    bool _e9 = ((_e4 == 0u) || (_e5 == 0u));
    uint _e10 = (_e9 ? 0u : _e4);
    uint _e11 = (_e9 ? 0u : _e5);
    SetMeshOutputCounts(_e10, _e11);
    if (local_invocation_index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; }
    zero_init_index = local_invocation_index;
    uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init) {
            uint _e18 = zero_init_index;
            zero_init_index = (_e18 + 1u);
        }
        loop_init = false;
        uint _e15 = zero_init_index;
        if ((_e15 < _e10)) {
        } else {
            break;
        }
        uint index = _e15;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].position = value.position;
    }
    if ((local_invocation_index < _e11)) {
        uint index_1 = local_invocation_index;
        triangleIndices[index_1] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    return;
}
