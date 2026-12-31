struct VertexOutput {
    float4 position : SV_Position;
    float4 color : LOC0;
};

struct PrimitiveOutput {
    bool cull : SV_CullPrimitive;
};

struct MeshVertexOutput_ms_triangles {
    float4 color : LOC0;
    float4 position_2 : SV_Position;
};

struct MeshPrimitiveOutput_ms_triangles {
    bool cull : SV_CullPrimitive;
};

struct MeshVertexOutput_ms_lines {
    float4 color_1 : LOC0;
    float4 position_3 : SV_Position;
};

uint naga_mod(uint lhs, uint rhs) {
    return lhs % (rhs == 0u ? 1u : rhs);
}

PrimitiveOutput ConstructPrimitiveOutput(bool arg0) {
    PrimitiveOutput ret = (PrimitiveOutput)0;
    ret.cull = arg0;
    return ret;
}

VertexOutput ConstructVertexOutput(float4 arg0, float4 arg1) {
    VertexOutput ret = (VertexOutput)0;
    ret.position = arg0;
    ret.color = arg1;
    return ret;
}

uint ZeroValueuint() {
    return (uint)0;
}

float2 ZeroValuefloat2() {
    return (float2)0;
}

VertexOutput ZeroValueVertexOutput() {
    return (VertexOutput)0;
}

uint3 ZeroValueuint3() {
    return (uint3)0;
}

PrimitiveOutput ZeroValuePrimitiveOutput() {
    return (PrimitiveOutput)0;
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_triangles(uint local_invocation_index : SV_GroupIndex, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_triangles vertices_[3], out primitives MeshPrimitiveOutput_ms_triangles primitives_[1])
{
    uint count = (uint)0;
    uint count_1 = (uint)0;
    uint i = (uint)0;
    uint i_1 = (uint)0;
    float2 position = (float2)0;
    uint zero_init_index = (uint)0;

    uint _e55 = min(3u, 3u);
    uint _e56 = min(1u, 1u);
    bool _e60 = ((_e55 == 0u) || (_e56 == 0u));
    uint _e61 = (_e60 ? 0u : _e55);
    uint _e62 = (_e60 ? 0u : _e56);
    SetMeshOutputCounts(_e61, _e62);
    if (local_invocation_index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_triangles)0; primitives_[0] = (MeshPrimitiveOutput_ms_triangles)0; }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e69 = zero_init_index;
            zero_init_index = (_e69 + 1u);
        }
        loop_init = false;
        uint _e66 = zero_init_index;
        if ((_e66 < _e61)) {
        } else {
            break;
        }
        uint index = _e66;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].color = value.color;
        vertices_[index].position_2 = value.position;
    }
    if ((local_invocation_index < _e62)) {
        uint index_1 = local_invocation_index;
        triangleIndices[index_1] = ZeroValueuint3();
        uint index_2 = local_invocation_index;
        const PrimitiveOutput value_1 = ZeroValuePrimitiveOutput();
        primitives_[index_2].cull = value_1.cull;
    }
    GroupMemoryBarrierWithGroupSync();
    count = 3u;
    uint _e4 = count;
    count_1 = ZeroValueuint();
    i = ZeroValueuint();
    i_1 = ZeroValueuint();
    position = ZeroValuefloat2();
    count_1 = _e4;
    uint _e9 = count_1;
    i = 0u;
    i_1 = ZeroValueuint();
    position = ZeroValuefloat2();
    uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e23 = i;
            i = (_e23 + 1u);
        }
        loop_init_1 = false;
        uint _e12 = i;
        if ((_e12 < _e9)) {
        } else {
            break;
        }
        {
            uint _e14 = i;
            uint _e15 = i;
            uint _e17 = i;
            i_1 = _e14;
            uint _e26 = i_1;
            position = float2(float(_e15), float(naga_mod(_e17, 2u)));
            float2 _e28 = position;
            if ((_e26 < _e61)) {
                uint index_3 = _e26;
                const VertexOutput value_2 = ConstructVertexOutput(float4(_e28, 0.0, 1.0), (1.0).xxxx);
                vertices_[index_3].color = value_2.color;
                vertices_[index_3].position_2 = value_2.position;
            }
        }
    }
    if ((0u < _e62)) {
        uint index_4 = 0u;
        const PrimitiveOutput value_3 = ConstructPrimitiveOutput(false);
        primitives_[index_4].cull = value_3.cull;
    }
    if ((0u < _e62)) {
        uint index_5 = 0u;
        triangleIndices[index_5] = min(uint3(0u, 1u, 2u), ((_e61 - 1u)).xxx);
    }
    return;
}

uint2 ZeroValueuint2() {
    return (uint2)0;
}

[numthreads(1, 1, 1)]
[outputtopology("line")]
void ms_lines(uint local_invocation_index_1 : SV_GroupIndex, out indices uint2 lineIndices[63], out vertices MeshVertexOutput_ms_lines vertices_1[64])
{
    uint i_2 = 0u;
    uint count_2 = (uint)0;
    uint i_3 = (uint)0;
    uint i_4 = (uint)0;
    float2 position_1 = (float2)0;
    uint zero_init_index_1 = (uint)0;

    uint _e51 = min(64u, 64u);
    uint _e52 = min(63u, 63u);
    bool _e56 = ((_e51 == 0u) || (_e52 == 0u));
    uint _e57 = (_e56 ? 0u : _e51);
    uint _e58 = (_e56 ? 0u : _e52);
    SetMeshOutputCounts(_e57, _e58);
    if (local_invocation_index_1 == 0xffffffffu) { vertices_1[0] = (MeshVertexOutput_ms_lines)0; }
    zero_init_index_1 = local_invocation_index_1;
    uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e65 = zero_init_index_1;
            zero_init_index_1 = (_e65 + 1u);
        }
        loop_init_2 = false;
        uint _e62 = zero_init_index_1;
        if ((_e62 < _e57)) {
        } else {
            break;
        }
        uint index_6 = _e62;
        const VertexOutput value_4 = ZeroValueVertexOutput();
        vertices_1[index_6].color_1 = value_4.color;
        vertices_1[index_6].position_3 = value_4.position;
    }
    zero_init_index_1 = local_invocation_index_1;
    uint2 loop_bound_3 = uint2(4294967295u, 4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (all(loop_bound_3 == uint2(0u, 0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            uint _e72 = zero_init_index_1;
            zero_init_index_1 = (_e72 + 1u);
        }
        loop_init_3 = false;
        uint _e69 = zero_init_index_1;
        if ((_e69 < _e58)) {
        } else {
            break;
        }
        uint index_7 = _e69;
        lineIndices[index_7] = ZeroValueuint2();
    }
    GroupMemoryBarrierWithGroupSync();
    count_2 = 64u;
    uint _e18 = count_2;
    i_3 = 0u;
    i_4 = ZeroValueuint();
    position_1 = ZeroValuefloat2();
    uint2 loop_bound_4 = uint2(4294967295u, 4294967295u);
    bool loop_init_4 = true;
    while(true) {
        if (all(loop_bound_4 == uint2(0u, 0u))) { break; }
        loop_bound_4 -= uint2(loop_bound_4.y == 0u, 1u);
        if (!loop_init_4) {
            uint _e32 = i_3;
            i_3 = (_e32 + 1u);
        }
        loop_init_4 = false;
        uint _e21 = i_3;
        if ((_e21 < _e18)) {
        } else {
            break;
        }
        {
            uint _e23 = i_3;
            uint _e24 = i_3;
            uint _e26 = i_3;
            i_4 = _e23;
            uint _e35 = i_4;
            position_1 = float2(float(_e24), float(naga_mod(_e26, 2u)));
            float2 _e37 = position_1;
            if ((_e35 < _e57)) {
                uint index_8 = _e35;
                const VertexOutput value_5 = ConstructVertexOutput(float4(_e37, 0.0, 1.0), (1.0).xxxx);
                vertices_1[index_8].color_1 = value_5.color;
                vertices_1[index_8].position_3 = value_5.position;
            }
        }
    }
    uint2 loop_bound_5 = uint2(4294967295u, 4294967295u);
    bool loop_init_5 = true;
    while(true) {
        if (all(loop_bound_5 == uint2(0u, 0u))) { break; }
        loop_bound_5 -= uint2(loop_bound_5.y == 0u, 1u);
        if (!loop_init_5) {
            uint _e15 = i_2;
            i_2 = (_e15 + 1u);
        }
        loop_init_5 = false;
        uint _e5 = i_2;
        if ((_e5 < 63u)) {
        } else {
            break;
        }
        {
            uint _e8 = i_2;
            uint _e9 = i_2;
            uint _e10 = i_2;
            if ((_e8 < _e58)) {
                uint index_9 = _e8;
                lineIndices[index_9] = min(uint2(_e9, (_e10 + 1u)), ((_e57 - 1u)).xx);
            }
        }
    }
    return;
}
