struct Payload {
    uint4 data[959];
};

struct VertexOutput {
    float4 position : SV_Position;
    float4 a : LOC0;
    float4 b : LOC1;
    float4 c : LOC2;
};

struct PrimitiveOutput {
    nointerpolation float4 d : LOC3;
    nointerpolation float4 e : LOC4;
    nointerpolation float4 f : LOC5;
    nointerpolation float4 g : LOC6;
};

struct TaskPayload {
    Payload inner;
    uint3 _grid;
};
groupshared TaskPayload payload_;
groupshared uint memory[3328];

struct MeshVertexOutput_ms_main {
    float4 a : LOC0;
    float4 b : LOC1;
    float4 c : LOC2;
    float4 position : SV_Position;
};

struct MeshPrimitiveOutput_ms_main {
    nointerpolation float4 d : LOC3;
    nointerpolation float4 e : LOC4;
    nointerpolation float4 f : LOC5;
    nointerpolation float4 g : LOC6;
};

struct MeshInput_ms_num_workgroups {
    uint lid_5 : SV_GroupIndex;
};

struct MeshVertexOutput_ms_num_workgroups {
    float4 a_1 : LOC0;
    float4 b_1 : LOC1;
    float4 c_1 : LOC2;
    float4 position_1 : SV_Position;
};

struct MeshPrimitiveOutput_ms_num_workgroups {
    nointerpolation float4 d_1 : LOC3;
    nointerpolation float4 e_1 : LOC4;
    nointerpolation float4 f_1 : LOC5;
    nointerpolation float4 g_1 : LOC6;
};

[numthreads(128, 1, 1)]
void ts_main(uint lid : SV_GroupIndex)
{
    [loop]
    for (uint zero_flat_index = lid; zero_flat_index < 959u; zero_flat_index += 128u) {
        uint zero_index = zero_flat_index;
        payload_.inner.data[zero_index] = (uint4)0;
    }
    GroupMemoryBarrierWithGroupSync();
    payload_.inner.data[min(uint(lid), 958u)] = (lid).xxxx;
    uint3 grid_2 = uint3(1u, 1u, 1u);
    if (any(grid_2 > 256u) || grid_2.x > 1024u / max(grid_2.y, 1u) / max(grid_2.z, 1u)) {
        grid_2 = uint3(0u, 0u, 0u);
    }
    if (lid == 0u) { payload_._grid = grid_2; }
    DispatchMesh(grid_2.x, grid_2.y, grid_2.z, payload_);
}

uint naga_mod(uint lhs, uint rhs) {
    return lhs % (rhs == 0u ? 1u : rhs);
}

VertexOutput ConstructVertexOutput(float4 arg0, float4 arg1, float4 arg2, float4 arg3) {
    VertexOutput ret = (VertexOutput)0;
    ret.position = arg0;
    ret.a = arg1;
    ret.b = arg2;
    ret.c = arg3;
    return ret;
}

PrimitiveOutput ConstructPrimitiveOutput(float4 arg0, float4 arg1, float4 arg2, float4 arg3) {
    PrimitiveOutput ret = (PrimitiveOutput)0;
    ret.d = arg0;
    ret.e = arg1;
    ret.f = arg2;
    ret.g = arg3;
    return ret;
}

uint ZeroValueuint() {
    return (uint)0;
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

[numthreads(128, 1, 1)]
[outputtopology("triangle")]
void ms_main(uint lid_1 : SV_GroupIndex, out indices uint3 triangleIndices[256], out vertices MeshVertexOutput_ms_main vertices_[256], out primitives MeshPrimitiveOutput_ms_main primitives_[256], in payload TaskPayload payload_1)
{
    [loop]
    for (uint zero_flat_index_1 = lid_1; zero_flat_index_1 < 3328u; zero_flat_index_1 += 128u) {
        uint zero_index_1 = zero_flat_index_1;
        memory[zero_index_1] = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    uint lid_2 = (uint)0;
    uint i = (uint)0;
    uint zero_init_index = (uint)0;

    memory[min(uint(lid_1), 3327u)] = lid_1;
    GroupMemoryBarrierWithGroupSync();
    uint _e48 = min(256u, 256u);
    uint _e49 = min(256u, 256u);
    bool _e53 = ((_e48 == 0u) || (_e49 == 0u));
    uint _e54 = (_e53 ? 0u : _e48);
    uint _e55 = (_e53 ? 0u : _e49);
    SetMeshOutputCounts(_e54, _e55);
    if (lid_1 == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; primitives_[0] = (MeshPrimitiveOutput_ms_main)0; }
    zero_init_index = lid_1;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e62 = zero_init_index;
            zero_init_index = (_e62 + 128u);
        }
        loop_init = false;
        uint _e59 = zero_init_index;
        if ((_e59 < _e54)) {
        } else {
            break;
        }
        uint index = _e59;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].a = value.a;
        vertices_[index].b = value.b;
        vertices_[index].c = value.c;
        vertices_[index].position = value.position;
    }
    zero_init_index = lid_1;
    uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e70 = zero_init_index;
            zero_init_index = (_e70 + 128u);
        }
        loop_init_1 = false;
        uint _e66 = zero_init_index;
        if ((_e66 < _e55)) {
        } else {
            break;
        }
        uint index_1 = _e66;
        triangleIndices[index_1] = ZeroValueuint3();
        uint index_2 = _e66;
        const PrimitiveOutput value_1 = ZeroValuePrimitiveOutput();
        primitives_[index_2].d = value_1.d;
        primitives_[index_2].e = value_1.e;
        primitives_[index_2].f = value_1.f;
        primitives_[index_2].g = value_1.g;
    }
    GroupMemoryBarrierWithGroupSync();
    lid_2 = lid_1;
    uint _e6 = lid_2;
    i = ZeroValueuint();
    i = _e6;
    uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e41 = i;
            i = (_e41 + 128u);
        }
        loop_init_2 = false;
        uint _e8 = i;
        if ((_e8 < 256u)) {
        } else {
            break;
        }
        {
            uint _e13 = i;
            uint _e16 = payload_1.inner.data[min(uint(_e13), 958u)].x;
            uint _e18 = i;
            uint _e20 = memory[min(uint(_e18), 3327u)];
            float4 _e23 = (float((_e16 + _e20))).xxxx;
            uint _e24 = i;
            if ((_e24 < _e54)) {
                uint index_3 = _e24;
                const VertexOutput value_2 = ConstructVertexOutput(_e23, _e23, _e23, _e23);
                vertices_[index_3].a = value_2.a;
                vertices_[index_3].b = value_2.b;
                vertices_[index_3].c = value_2.c;
                vertices_[index_3].position = value_2.position;
            }
            uint _e26 = i;
            if ((_e26 < _e55)) {
                uint index_4 = _e26;
                const PrimitiveOutput value_3 = ConstructPrimitiveOutput(_e23, _e23, _e23, _e23);
                primitives_[index_4].d = value_3.d;
                primitives_[index_4].e = value_3.e;
                primitives_[index_4].f = value_3.f;
                primitives_[index_4].g = value_3.g;
            }
            uint _e28 = i;
            uint _e29 = i;
            uint _e30 = i;
            uint _e35 = i;
            if ((_e28 < _e55)) {
                uint index_5 = _e28;
                triangleIndices[index_5] = min(uint3(_e29, naga_mod((_e30 + 1u), 256u), naga_mod((_e35 + 2u), 256u)), ((_e54 - 1u)).xxx);
            }
        }
    }
    return;
}

[numthreads(128, 1, 1)]
[outputtopology("triangle")]
void ms_num_workgroups(MeshInput_ms_num_workgroups meshinput_ms_num_workgroups, out indices uint3 triangleIndices_1[256], out vertices MeshVertexOutput_ms_num_workgroups vertices_1[256], out primitives MeshPrimitiveOutput_ms_num_workgroups primitives_1[256], in payload TaskPayload payload_2)
{
    [loop]
    for (uint zero_flat_index_2 = meshinput_ms_num_workgroups.lid_5; zero_flat_index_2 < 3328u; zero_flat_index_2 += 128u) {
        uint zero_index_2 = zero_flat_index_2;
        memory[zero_index_2] = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    uint lid_3 = meshinput_ms_num_workgroups.lid_5;
    uint3 grid = payload_2._grid;
    uint lid_4 = (uint)0;
    uint i_1 = (uint)0;
    uint zero_init_index_1 = (uint)0;

    memory[min(uint(lid_3), 3327u)] = grid.x;
    GroupMemoryBarrierWithGroupSync();
    uint _e50 = min(256u, 256u);
    uint _e51 = min(256u, 256u);
    bool _e55 = ((_e50 == 0u) || (_e51 == 0u));
    uint _e56 = (_e55 ? 0u : _e50);
    uint _e57 = (_e55 ? 0u : _e51);
    SetMeshOutputCounts(_e56, _e57);
    if (meshinput_ms_num_workgroups.lid_5 == 0xffffffffu) { vertices_1[0] = (MeshVertexOutput_ms_num_workgroups)0; primitives_1[0] = (MeshPrimitiveOutput_ms_num_workgroups)0; }
    zero_init_index_1 = lid_3;
    uint2 loop_bound_3 = uint2(4294967295u, 4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (all(loop_bound_3 == uint2(0u, 0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            uint _e64 = zero_init_index_1;
            zero_init_index_1 = (_e64 + 128u);
        }
        loop_init_3 = false;
        uint _e61 = zero_init_index_1;
        if ((_e61 < _e56)) {
        } else {
            break;
        }
        uint index_6 = _e61;
        const VertexOutput value_4 = ZeroValueVertexOutput();
        vertices_1[index_6].a_1 = value_4.a;
        vertices_1[index_6].b_1 = value_4.b;
        vertices_1[index_6].c_1 = value_4.c;
        vertices_1[index_6].position_1 = value_4.position;
    }
    zero_init_index_1 = lid_3;
    uint2 loop_bound_4 = uint2(4294967295u, 4294967295u);
    bool loop_init_4 = true;
    while(true) {
        if (all(loop_bound_4 == uint2(0u, 0u))) { break; }
        loop_bound_4 -= uint2(loop_bound_4.y == 0u, 1u);
        if (!loop_init_4) {
            uint _e72 = zero_init_index_1;
            zero_init_index_1 = (_e72 + 128u);
        }
        loop_init_4 = false;
        uint _e68 = zero_init_index_1;
        if ((_e68 < _e57)) {
        } else {
            break;
        }
        uint index_7 = _e68;
        triangleIndices_1[index_7] = ZeroValueuint3();
        uint index_8 = _e68;
        const PrimitiveOutput value_5 = ZeroValuePrimitiveOutput();
        primitives_1[index_8].d_1 = value_5.d;
        primitives_1[index_8].e_1 = value_5.e;
        primitives_1[index_8].f_1 = value_5.f;
        primitives_1[index_8].g_1 = value_5.g;
    }
    GroupMemoryBarrierWithGroupSync();
    lid_4 = lid_3;
    uint _e8 = lid_4;
    i_1 = ZeroValueuint();
    i_1 = _e8;
    uint2 loop_bound_5 = uint2(4294967295u, 4294967295u);
    bool loop_init_5 = true;
    while(true) {
        if (all(loop_bound_5 == uint2(0u, 0u))) { break; }
        loop_bound_5 -= uint2(loop_bound_5.y == 0u, 1u);
        if (!loop_init_5) {
            uint _e43 = i_1;
            i_1 = (_e43 + 128u);
        }
        loop_init_5 = false;
        uint _e10 = i_1;
        if ((_e10 < 256u)) {
        } else {
            break;
        }
        {
            uint _e15 = i_1;
            uint _e18 = payload_2.inner.data[min(uint(_e15), 958u)].x;
            uint _e20 = i_1;
            uint _e22 = memory[min(uint(_e20), 3327u)];
            float4 _e25 = (float((_e18 + _e22))).xxxx;
            uint _e26 = i_1;
            if ((_e26 < _e56)) {
                uint index_9 = _e26;
                const VertexOutput value_6 = ConstructVertexOutput(_e25, _e25, _e25, _e25);
                vertices_1[index_9].a_1 = value_6.a;
                vertices_1[index_9].b_1 = value_6.b;
                vertices_1[index_9].c_1 = value_6.c;
                vertices_1[index_9].position_1 = value_6.position;
            }
            uint _e28 = i_1;
            if ((_e28 < _e57)) {
                uint index_10 = _e28;
                const PrimitiveOutput value_7 = ConstructPrimitiveOutput(_e25, _e25, _e25, _e25);
                primitives_1[index_10].d_1 = value_7.d;
                primitives_1[index_10].e_1 = value_7.e;
                primitives_1[index_10].f_1 = value_7.f;
                primitives_1[index_10].g_1 = value_7.g;
            }
            uint _e30 = i_1;
            uint _e31 = i_1;
            uint _e32 = i_1;
            uint _e37 = i_1;
            if ((_e30 < _e57)) {
                uint index_11 = _e30;
                triangleIndices_1[index_11] = min(uint3(_e31, naga_mod((_e32 + 1u), 256u), naga_mod((_e37 + 2u), 256u)), ((_e56 - 1u)).xxx);
            }
        }
    }
    return;
}
