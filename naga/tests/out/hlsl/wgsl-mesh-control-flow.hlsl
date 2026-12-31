struct VertexOutput {
    float4 position : SV_Position;
};

struct PrimitiveOutput {
    bool cull : SV_CullPrimitive;
};

cbuffer counts : register(b0) { uint4 counts; }

struct MeshVertexOutput_ms_main {
    float4 position : SV_Position;
};

struct MeshPrimitiveOutput_ms_main {
    bool cull : SV_CullPrimitive;
};

uint naga_mod(uint lhs, uint rhs) {
    return lhs % (rhs == 0u ? 1u : rhs);
}

VertexOutput ConstructVertexOutput(float4 arg0) {
    VertexOutput ret = (VertexOutput)0;
    ret.position = arg0;
    return ret;
}

PrimitiveOutput ConstructPrimitiveOutput(bool arg0) {
    PrimitiveOutput ret = (PrimitiveOutput)0;
    ret.cull = arg0;
    return ret;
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

[numthreads(16, 1, 1)]
[outputtopology("triangle")]
void ms_main(uint lid : SV_GroupIndex, out indices uint3 triangleIndices[64], out vertices MeshVertexOutput_ms_main vertices_[64], out primitives MeshPrimitiveOutput_ms_main primitives_[64])
{
    uint i = (uint)0;
    uint i_1 = 0u;
    uint i_2 = (uint)0;
    uint zero_init_index = (uint)0;

    uint _e3 = counts.x;
    uint _e6 = counts.y;
    uint _e82 = min(_e3, 64u);
    uint _e83 = min(_e6, 64u);
    bool _e87 = ((_e82 == 0u) || (_e83 == 0u));
    uint _e88 = (_e87 ? 0u : _e82);
    uint _e89 = (_e87 ? 0u : _e83);
    SetMeshOutputCounts(_e88, _e89);
    if (lid == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; primitives_[0] = (MeshPrimitiveOutput_ms_main)0; }
    zero_init_index = lid;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e96 = zero_init_index;
            zero_init_index = (_e96 + 16u);
        }
        loop_init = false;
        uint _e93 = zero_init_index;
        if ((_e93 < _e88)) {
        } else {
            break;
        }
        uint index = _e93;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].position = value.position;
    }
    zero_init_index = lid;
    uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e104 = zero_init_index;
            zero_init_index = (_e104 + 16u);
        }
        loop_init_1 = false;
        uint _e100 = zero_init_index;
        if ((_e100 < _e89)) {
        } else {
            break;
        }
        uint index_1 = _e100;
        triangleIndices[index_1] = ZeroValueuint3();
        uint index_2 = _e100;
        const PrimitiveOutput value_1 = ZeroValuePrimitiveOutput();
        primitives_[index_2].cull = value_1.cull;
    }
    GroupMemoryBarrierWithGroupSync();
    uint3 _e108 = ((_e88 - 1u)).xxx;
    i = lid;
    uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e18 = i;
            i = (_e18 + 16u);
        }
        loop_init_2 = false;
        uint _e8 = i;
        uint _e11 = counts.x;
        if ((_e8 < _e11)) {
        } else {
            break;
        }
        {
            uint _e13 = i;
            uint _e14 = i;
            if ((_e13 < _e88)) {
                uint index_3 = _e13;
                const VertexOutput value_2 = ConstructVertexOutput((float(_e14)).xxxx);
                vertices_[index_3].position = value_2.position;
            }
        }
    }
    uint _e23 = counts.z;
    switch(_e23) {
        case 0u: {
            if ((lid < _e89)) {
                uint index_4 = lid;
                triangleIndices[index_4] = min(uint3(0u, 1u, 2u), _e108);
            }
            break;
        }
        case 1u:
        case 2u: {
            if ((lid == 3u)) {
                break;
            }
            if ((lid < _e89)) {
                uint index_5 = lid;
                triangleIndices[index_5] = min(uint3(2u, 1u, 0u), _e108);
            }
            break;
        }
        default: {
            break;
        }
    }
    uint _e36 = counts.x;
    if ((_e36 > 3u)) {
        uint _e41 = counts.y;
        if ((lid < _e41)) {
            i_2 = lid;
            uint _e72 = i_2;
            do {
                if ((naga_mod(_e72, 2u) == 1u)) {
                    break;
                }
                if ((_e72 < _e89)) {
                    uint index_6 = _e72;
                    const PrimitiveOutput value_3 = ConstructPrimitiveOutput(true);
                    primitives_[index_6].cull = value_3.cull;
                }
            } while(false);
        } else {
            if ((0u < _e88)) {
                uint index_7 = 0u;
                const VertexOutput value_4 = ZeroValueVertexOutput();
                vertices_[index_7].position = value_4.position;
            }
        }
    }
    uint2 loop_bound_3 = uint2(4294967295u, 4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (all(loop_bound_3 == uint2(0u, 0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            uint _e52 = i_1;
            uint _e53 = i_1;
            uint _e54 = i_1;
            uint _e55 = i_1;
            if ((_e52 < _e89)) {
                uint index_8 = _e52;
                triangleIndices[index_8] = min(uint3(_e53, _e54, _e55), _e108);
            }
            uint _e58 = i_1;
            i_1 = (_e58 + 1u);
            uint _e60 = i_1;
            uint _e63 = counts.y;
            if ((_e60 >= _e63)) {
                break;
            }
        }
        loop_init_3 = false;
        uint _e47 = i_1;
        if ((_e47 == lid)) {
            continue;
        }
        uint _e49 = i_1;
        if ((_e49 < _e89)) {
            uint index_9 = _e49;
            const PrimitiveOutput value_5 = ConstructPrimitiveOutput(false);
            primitives_[index_9].cull = value_5.cull;
        }
    }
    if ((lid != 0u)) {
        return;
    }
    if ((1u < _e88)) {
        uint index_10 = 1u;
        const VertexOutput value_6 = ConstructVertexOutput((1.0).xxxx);
        vertices_[index_10].position = value_6.position;
    }
    return;
}
