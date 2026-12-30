struct VertexOutput {
    float4 position : SV_Position;
};

static const uint max_vertices = 64u;
static const int max_triangles = int(100);
static const uint group_size = 32u;

struct MeshVertexOutput_ms_main {
    float4 position : SV_Position;
};

struct MeshVertexOutput_ms_constant_vertices {
    float4 position_1 : SV_Position;
};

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

[numthreads(32, 2, 1)]
[outputtopology("triangle")]
void ms_main(uint i : SV_GroupIndex, out indices uint3 triangleIndices[102], out vertices MeshVertexOutput_ms_main vertices_[64])
{
    uint zero_init_index = (uint)0;

    uint _e10 = min(max_vertices, 64u);
    uint _e11 = min(100u, 102u);
    bool _e15 = ((_e10 == 0u) || (_e11 == 0u));
    uint _e16 = (_e15 ? 0u : _e10);
    uint _e17 = (_e15 ? 0u : _e11);
    SetMeshOutputCounts(_e16, _e17);
    if (i == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; }
    if ((i < _e16)) {
        uint index = i;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].position = value.position;
    }
    zero_init_index = i;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e26 = zero_init_index;
            zero_init_index = (_e26 + 64u);
        }
        loop_init = false;
        uint _e23 = zero_init_index;
        if ((_e23 < _e17)) {
        } else {
            break;
        }
        uint index_1 = _e23;
        triangleIndices[index_1] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    if ((i < max_vertices)) {
        if ((i < _e16)) {
            uint index_2 = i;
            const VertexOutput value_1 = ConstructVertexOutput((1.0).xxxx);
            vertices_[index_2].position = value_1.position;
        }
        return;
    } else {
        return;
    }
}

[numthreads(32, 1, 1)]
[outputtopology("triangle")]
void ms_constant_vertices(uint local_invocation_index : SV_GroupIndex, out indices uint3 triangleIndices_1[100], out vertices MeshVertexOutput_ms_constant_vertices vertices_1[3])
{
    uint zero_init_index_1 = (uint)0;

    uint _e4 = min(3u, 3u);
    uint _e5 = min(1u, 100u);
    bool _e9 = ((_e4 == 0u) || (_e5 == 0u));
    uint _e10 = (_e9 ? 0u : _e4);
    uint _e11 = (_e9 ? 0u : _e5);
    SetMeshOutputCounts(_e10, _e11);
    if (local_invocation_index == 0xffffffffu) { vertices_1[0] = (MeshVertexOutput_ms_constant_vertices)0; }
    if ((local_invocation_index < _e10)) {
        uint index_3 = local_invocation_index;
        const VertexOutput value_2 = ZeroValueVertexOutput();
        vertices_1[index_3].position_1 = value_2.position;
    }
    zero_init_index_1 = local_invocation_index;
    uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e20 = zero_init_index_1;
            zero_init_index_1 = (_e20 + 32u);
        }
        loop_init_1 = false;
        uint _e17 = zero_init_index_1;
        if ((_e17 < _e11)) {
        } else {
            break;
        }
        uint index_4 = _e17;
        triangleIndices_1[index_4] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    return;
}
