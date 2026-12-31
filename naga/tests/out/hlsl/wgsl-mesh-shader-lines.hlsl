struct VertexOutput {
    float4 position : SV_Position;
    float4 color : LOC0;
};

struct PrimitiveOutput {
    nointerpolation float width : LOC1;
};

struct MeshVertexOutput_ms_main {
    float4 color : LOC0;
    float4 position : SV_Position;
};

struct MeshPrimitiveOutput_ms_main {
    nointerpolation float width : LOC1;
};

VertexOutput ConstructVertexOutput(float4 arg0, float4 arg1) {
    VertexOutput ret = (VertexOutput)0;
    ret.position = arg0;
    ret.color = arg1;
    return ret;
}

PrimitiveOutput ConstructPrimitiveOutput(float arg0) {
    PrimitiveOutput ret = (PrimitiveOutput)0;
    ret.width = arg0;
    return ret;
}

VertexOutput ZeroValueVertexOutput() {
    return (VertexOutput)0;
}

uint2 ZeroValueuint2() {
    return (uint2)0;
}

PrimitiveOutput ZeroValuePrimitiveOutput() {
    return (PrimitiveOutput)0;
}

[numthreads(1, 1, 1)]
[outputtopology("line")]
void ms_main(uint local_invocation_index : SV_GroupIndex, out indices uint2 lineIndices[1], out vertices MeshVertexOutput_ms_main vertices_[2], out primitives MeshPrimitiveOutput_ms_main primitives_[1])
{
    uint zero_init_index = (uint)0;

    uint _e29 = min(2u, 2u);
    uint _e30 = min(1u, 1u);
    bool _e34 = ((_e29 == 0u) || (_e30 == 0u));
    uint _e35 = (_e34 ? 0u : _e29);
    uint _e36 = (_e34 ? 0u : _e30);
    SetMeshOutputCounts(_e35, _e36);
    if (local_invocation_index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; primitives_[0] = (MeshPrimitiveOutput_ms_main)0; }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e43 = zero_init_index;
            zero_init_index = (_e43 + 1u);
        }
        loop_init = false;
        uint _e40 = zero_init_index;
        if ((_e40 < _e35)) {
        } else {
            break;
        }
        uint index = _e40;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].color = value.color;
        vertices_[index].position = value.position;
    }
    if ((local_invocation_index < _e36)) {
        uint index_1 = local_invocation_index;
        lineIndices[index_1] = ZeroValueuint2();
        uint index_2 = local_invocation_index;
        const PrimitiveOutput value_1 = ZeroValuePrimitiveOutput();
        primitives_[index_2].width = value_1.width;
    }
    GroupMemoryBarrierWithGroupSync();
    if ((0u < _e35)) {
        uint index_3 = 0u;
        const VertexOutput value_2 = ConstructVertexOutput(float4(-1.0, 0.0, 0.0, 1.0), (1.0).xxxx);
        vertices_[index_3].color = value_2.color;
        vertices_[index_3].position = value_2.position;
    }
    if ((1u < _e35)) {
        uint index_4 = 1u;
        const VertexOutput value_3 = ConstructVertexOutput(float4(1.0, 0.0, 0.0, 1.0), (0.5).xxxx);
        vertices_[index_4].color = value_3.color;
        vertices_[index_4].position = value_3.position;
    }
    if ((0u < _e36)) {
        uint index_5 = 0u;
        lineIndices[index_5] = min(uint2(0u, 1u), ((_e35 - 1u)).xx);
    }
    if ((0u < _e36)) {
        uint index_6 = 0u;
        const PrimitiveOutput value_4 = ConstructPrimitiveOutput(2.0);
        primitives_[index_6].width = value_4.width;
    }
    return;
}
