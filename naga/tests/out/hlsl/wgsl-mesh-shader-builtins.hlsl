struct VertexOutput {
    float4 position : SV_Position;
};

struct Cull {
    bool cull : SV_CullPrimitive;
};

struct Index {
    uint index : SV_PrimitiveID;
};

struct Both {
    uint index : SV_PrimitiveID;
    bool cull : SV_CullPrimitive;
};

struct MeshVertexOutput_ms_cull {
    float4 position : SV_Position;
};

struct MeshPrimitiveOutput_ms_cull {
    bool cull : SV_CullPrimitive;
};

struct MeshVertexOutput_ms_index {
    float4 position_1 : SV_Position;
};

struct MeshPrimitiveOutput_ms_index {
    uint index : SV_PrimitiveID;
};

struct MeshVertexOutput_ms_both {
    float4 position_2 : SV_Position;
};

struct MeshPrimitiveOutput_ms_both {
    uint index_1 : SV_PrimitiveID;
    bool cull_1 : SV_CullPrimitive;
};

Cull ConstructCull(bool arg0) {
    Cull ret = (Cull)0;
    ret.cull = arg0;
    return ret;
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

Cull ZeroValueCull() {
    return (Cull)0;
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_cull(uint local_invocation_index : SV_GroupIndex, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_cull vertices_[3], out primitives MeshPrimitiveOutput_ms_cull primitives_[1])
{
    uint zero_init_index = (uint)0;

    uint _e33 = min(3u, 3u);
    uint _e34 = min(1u, 1u);
    bool _e38 = ((_e33 == 0u) || (_e34 == 0u));
    uint _e39 = (_e38 ? 0u : _e33);
    uint _e40 = (_e38 ? 0u : _e34);
    SetMeshOutputCounts(_e39, _e40);
    if (local_invocation_index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_cull)0; primitives_[0] = (MeshPrimitiveOutput_ms_cull)0; }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e47 = zero_init_index;
            zero_init_index = (_e47 + 1u);
        }
        loop_init = false;
        uint _e44 = zero_init_index;
        if ((_e44 < _e39)) {
        } else {
            break;
        }
        uint index_2 = _e44;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index_2].position = value.position;
    }
    if ((local_invocation_index < _e40)) {
        uint index_3 = local_invocation_index;
        triangleIndices[index_3] = ZeroValueuint3();
        uint index_4 = local_invocation_index;
        const Cull value_1 = ZeroValueCull();
        primitives_[index_4].cull = value_1.cull;
    }
    GroupMemoryBarrierWithGroupSync();
    if ((0u < _e39)) {
        uint index_5 = 0u;
        const VertexOutput value_2 = ConstructVertexOutput(float4(0.0, 1.0, 0.0, 1.0));
        vertices_[index_5].position = value_2.position;
    }
    if ((1u < _e39)) {
        uint index_6 = 1u;
        const VertexOutput value_3 = ConstructVertexOutput(float4(-1.0, -1.0, 0.0, 1.0));
        vertices_[index_6].position = value_3.position;
    }
    if ((2u < _e39)) {
        uint index_7 = 2u;
        const VertexOutput value_4 = ConstructVertexOutput(float4(1.0, -1.0, 0.0, 1.0));
        vertices_[index_7].position = value_4.position;
    }
    if ((0u < _e40)) {
        uint index_8 = 0u;
        triangleIndices[index_8] = min(uint3(0u, 1u, 2u), ((_e39 - 1u)).xxx);
    }
    if ((0u < _e40)) {
        uint index_9 = 0u;
        const Cull value_5 = ConstructCull(true);
        primitives_[index_9].cull = value_5.cull;
    }
    return;
}

Index ConstructIndex(uint arg0) {
    Index ret = (Index)0;
    ret.index = arg0;
    return ret;
}

Index ZeroValueIndex() {
    return (Index)0;
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_index(uint local_invocation_index_1 : SV_GroupIndex, out indices uint3 triangleIndices_1[1], out vertices MeshVertexOutput_ms_index vertices_1[3], out primitives MeshPrimitiveOutput_ms_index primitives_1[1])
{
    uint zero_init_index_1 = (uint)0;

    uint _e33 = min(3u, 3u);
    uint _e34 = min(1u, 1u);
    bool _e38 = ((_e33 == 0u) || (_e34 == 0u));
    uint _e39 = (_e38 ? 0u : _e33);
    uint _e40 = (_e38 ? 0u : _e34);
    SetMeshOutputCounts(_e39, _e40);
    if (local_invocation_index_1 == 0xffffffffu) { vertices_1[0] = (MeshVertexOutput_ms_index)0; primitives_1[0] = (MeshPrimitiveOutput_ms_index)0; }
    zero_init_index_1 = local_invocation_index_1;
    uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e47 = zero_init_index_1;
            zero_init_index_1 = (_e47 + 1u);
        }
        loop_init_1 = false;
        uint _e44 = zero_init_index_1;
        if ((_e44 < _e39)) {
        } else {
            break;
        }
        uint index_10 = _e44;
        const VertexOutput value_6 = ZeroValueVertexOutput();
        vertices_1[index_10].position_1 = value_6.position;
    }
    if ((local_invocation_index_1 < _e40)) {
        uint index_11 = local_invocation_index_1;
        triangleIndices_1[index_11] = ZeroValueuint3();
        uint index_12 = local_invocation_index_1;
        const Index value_7 = ZeroValueIndex();
        primitives_1[index_12].index = value_7.index;
    }
    GroupMemoryBarrierWithGroupSync();
    if ((0u < _e39)) {
        uint index_13 = 0u;
        const VertexOutput value_8 = ConstructVertexOutput(float4(0.0, 1.0, 0.0, 1.0));
        vertices_1[index_13].position_1 = value_8.position;
    }
    if ((1u < _e39)) {
        uint index_14 = 1u;
        const VertexOutput value_9 = ConstructVertexOutput(float4(-1.0, -1.0, 0.0, 1.0));
        vertices_1[index_14].position_1 = value_9.position;
    }
    if ((2u < _e39)) {
        uint index_15 = 2u;
        const VertexOutput value_10 = ConstructVertexOutput(float4(1.0, -1.0, 0.0, 1.0));
        vertices_1[index_15].position_1 = value_10.position;
    }
    if ((0u < _e40)) {
        uint index_16 = 0u;
        triangleIndices_1[index_16] = min(uint3(0u, 1u, 2u), ((_e39 - 1u)).xxx);
    }
    if ((0u < _e40)) {
        uint index_17 = 0u;
        const Index value_11 = ConstructIndex(7u);
        primitives_1[index_17].index = value_11.index;
    }
    return;
}

Both ConstructBoth(uint arg0, bool arg1) {
    Both ret = (Both)0;
    ret.index = arg0;
    ret.cull = arg1;
    return ret;
}

Both ZeroValueBoth() {
    return (Both)0;
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_both(uint local_invocation_index_2 : SV_GroupIndex, out indices uint3 triangleIndices_2[1], out vertices MeshVertexOutput_ms_both vertices_2[3], out primitives MeshPrimitiveOutput_ms_both primitives_2[1])
{
    uint zero_init_index_2 = (uint)0;

    uint _e34 = min(3u, 3u);
    uint _e35 = min(1u, 1u);
    bool _e39 = ((_e34 == 0u) || (_e35 == 0u));
    uint _e40 = (_e39 ? 0u : _e34);
    uint _e41 = (_e39 ? 0u : _e35);
    SetMeshOutputCounts(_e40, _e41);
    if (local_invocation_index_2 == 0xffffffffu) { vertices_2[0] = (MeshVertexOutput_ms_both)0; primitives_2[0] = (MeshPrimitiveOutput_ms_both)0; }
    zero_init_index_2 = local_invocation_index_2;
    uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e48 = zero_init_index_2;
            zero_init_index_2 = (_e48 + 1u);
        }
        loop_init_2 = false;
        uint _e45 = zero_init_index_2;
        if ((_e45 < _e40)) {
        } else {
            break;
        }
        uint index_18 = _e45;
        const VertexOutput value_12 = ZeroValueVertexOutput();
        vertices_2[index_18].position_2 = value_12.position;
    }
    if ((local_invocation_index_2 < _e41)) {
        uint index_19 = local_invocation_index_2;
        triangleIndices_2[index_19] = ZeroValueuint3();
        uint index_20 = local_invocation_index_2;
        const Both value_13 = ZeroValueBoth();
        primitives_2[index_20].index_1 = value_13.index;
        primitives_2[index_20].cull_1 = value_13.cull;
    }
    GroupMemoryBarrierWithGroupSync();
    if ((0u < _e40)) {
        uint index_21 = 0u;
        const VertexOutput value_14 = ConstructVertexOutput(float4(0.0, 1.0, 0.0, 1.0));
        vertices_2[index_21].position_2 = value_14.position;
    }
    if ((1u < _e40)) {
        uint index_22 = 1u;
        const VertexOutput value_15 = ConstructVertexOutput(float4(-1.0, -1.0, 0.0, 1.0));
        vertices_2[index_22].position_2 = value_15.position;
    }
    if ((2u < _e40)) {
        uint index_23 = 2u;
        const VertexOutput value_16 = ConstructVertexOutput(float4(1.0, -1.0, 0.0, 1.0));
        vertices_2[index_23].position_2 = value_16.position;
    }
    if ((0u < _e41)) {
        uint index_24 = 0u;
        triangleIndices_2[index_24] = min(uint3(0u, 1u, 2u), ((_e40 - 1u)).xxx);
    }
    if ((0u < _e41)) {
        uint index_25 = 0u;
        const Both value_17 = ConstructBoth(7u, false);
        primitives_2[index_25].index_1 = value_17.index;
        primitives_2[index_25].cull_1 = value_17.cull;
    }
    return;
}
