struct VertexOutput {
    float4 position : SV_Position;
};

struct MeshVertexOutput_ms_main {
    float4 position : SV_Position;
};

VertexOutput ZeroValueVertexOutput() {
    return (VertexOutput)0;
}

uint3 ZeroValueuint3() {
    return (uint3)0;
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_main(uint local_invocation_index : SV_GroupIndex, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_main vertices_[3])
{
    uint zero_init_index = (uint)0;

    uint _e12 = min(300u, 3u);
    uint _e13 = min(300u, 1u);
    bool _e17 = ((_e12 == 0u) || (_e13 == 0u));
    uint _e18 = (_e17 ? 0u : _e12);
    uint _e19 = (_e17 ? 0u : _e13);
    SetMeshOutputCounts(_e18, _e19);
    if (local_invocation_index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e26 = zero_init_index;
            zero_init_index = (_e26 + 1u);
        }
        loop_init = false;
        uint _e23 = zero_init_index;
        if ((_e23 < _e18)) {
        } else {
            break;
        }
        uint index = _e23;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].position = value.position;
    }
    if ((local_invocation_index < _e19)) {
        uint index_1 = local_invocation_index;
        triangleIndices[index_1] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    uint3 _e32 = ((_e18 - 1u)).xxx;
    if ((300u < _e18)) {
        uint index_2 = 300u;
        const VertexOutput value_1 = ZeroValueVertexOutput();
        vertices_[index_2].position = value_1.position;
    }
    if ((300u < _e19)) {
        uint index_3 = 300u;
        triangleIndices[index_3] = min((0u).xxx, _e32);
    }
    if ((0u < _e19)) {
        uint index_4 = 0u;
        triangleIndices[index_4] = min((999u).xxx, _e32);
    }
    return;
}
