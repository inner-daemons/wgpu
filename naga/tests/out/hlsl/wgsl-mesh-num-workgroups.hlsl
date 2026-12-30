struct Data {
    uint a;
    int _pad1_0;
    int _pad1_1;
    int _pad1_2;
    float3 b;
    int _end_pad_0;
};

struct VertexOutput {
    float4 position : SV_Position;
};

struct TaskPayload {
    half inner;
    uint3 _grid;
};
groupshared TaskPayload payload_f16_;
struct TaskPayload_1 {
    uint inner;
    uint3 _grid;
};
groupshared TaskPayload_1 payload_u32_;
struct TaskPayload_2 {
    half3 inner;
    uint3 _grid;
};
groupshared TaskPayload_2 payload_vec3h;
struct TaskPayload_3 {
    Data inner;
    uint3 _grid;
};
groupshared TaskPayload_3 payload_structure;

struct MeshInput_ms_f16_ {
    uint local_invocation_index_4 : SV_GroupIndex;
};

struct MeshVertexOutput_ms_f16_ {
    float4 position : SV_Position;
};

struct MeshInput_ms_u32_ {
    uint local_invocation_index_5 : SV_GroupIndex;
};

struct MeshVertexOutput_ms_u32_ {
    float4 position_1 : SV_Position;
};

struct MeshInput_ms_vec3h {
    uint local_invocation_index_6 : SV_GroupIndex;
};

struct MeshVertexOutput_ms_vec3h {
    float4 position_2 : SV_Position;
};

struct MeshInput_ms_structure {
    uint local_invocation_index_7 : SV_GroupIndex;
};

struct MeshVertexOutput_ms_structure {
    float4 position_3 : SV_Position;
};

[numthreads(1, 1, 1)]
void ts_f16_(uint local_invocation_index_8 : SV_GroupIndex)
{
    if (local_invocation_index_8 == 0) {
        payload_f16_.inner = (half)0;
    }
    GroupMemoryBarrierWithGroupSync();
    payload_f16_.inner = 1.0h;
    uint3 grid_8 = uint3(1u, 1u, 1u);
    if (any(grid_8 > 256u) || grid_8.x > 1024u / max(grid_8.y, 1u) / max(grid_8.z, 1u)) {
        grid_8 = uint3(0u, 0u, 0u);
    }
    if (local_invocation_index_8 == 0u) { payload_f16_._grid = grid_8; }
    DispatchMesh(grid_8.x, grid_8.y, grid_8.z, payload_f16_);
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
void ms_f16_(MeshInput_ms_f16_ meshinput_ms_f16_, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_f16_ vertices_[3], in payload TaskPayload payload_f16_1)
{
    uint3 grid = payload_f16_1._grid;
    uint local_invocation_index = meshinput_ms_f16_.local_invocation_index_4;
    uint zero_init_index = (uint)0;

    uint _e14 = min(3u, 3u);
    uint _e15 = min(1u, 1u);
    bool _e19 = ((_e14 == 0u) || (_e15 == 0u));
    uint _e20 = (_e19 ? 0u : _e14);
    uint _e21 = (_e19 ? 0u : _e15);
    SetMeshOutputCounts(_e20, _e21);
    if (meshinput_ms_f16_.local_invocation_index_4 == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_f16_)0; }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e28 = zero_init_index;
            zero_init_index = (_e28 + 1u);
        }
        loop_init = false;
        uint _e25 = zero_init_index;
        if ((_e25 < _e20)) {
        } else {
            break;
        }
        uint index = _e25;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].position = value.position;
    }
    if ((local_invocation_index < _e21)) {
        uint index_1 = local_invocation_index;
        triangleIndices[index_1] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    half _e5 = payload_f16_1.inner;
    if ((0u < _e20)) {
        uint index_2 = 0u;
        const VertexOutput value_1 = ConstructVertexOutput(((float(_e5) + float(grid.x))).xxxx);
        vertices_[index_2].position = value_1.position;
    }
    return;
}

[numthreads(1, 1, 1)]
void ts_u32_(uint local_invocation_index_9 : SV_GroupIndex)
{
    if (local_invocation_index_9 == 0) {
        payload_u32_.inner = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    payload_u32_.inner = 7u;
    uint3 grid_9 = uint3(1u, 1u, 1u);
    if (any(grid_9 > 256u) || grid_9.x > 1024u / max(grid_9.y, 1u) / max(grid_9.z, 1u)) {
        grid_9 = uint3(0u, 0u, 0u);
    }
    if (local_invocation_index_9 == 0u) { payload_u32_._grid = grid_9; }
    DispatchMesh(grid_9.x, grid_9.y, grid_9.z, payload_u32_);
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_u32_(MeshInput_ms_u32_ meshinput_ms_u32_, out indices uint3 triangleIndices_1[1], out vertices MeshVertexOutput_ms_u32_ vertices_1[3], in payload TaskPayload_1 payload_u32_1)
{
    uint3 grid_1 = payload_u32_1._grid;
    uint local_invocation_index_1 = meshinput_ms_u32_.local_invocation_index_5;
    uint zero_init_index_1 = (uint)0;

    uint _e14 = min(3u, 3u);
    uint _e15 = min(1u, 1u);
    bool _e19 = ((_e14 == 0u) || (_e15 == 0u));
    uint _e20 = (_e19 ? 0u : _e14);
    uint _e21 = (_e19 ? 0u : _e15);
    SetMeshOutputCounts(_e20, _e21);
    if (meshinput_ms_u32_.local_invocation_index_5 == 0xffffffffu) { vertices_1[0] = (MeshVertexOutput_ms_u32_)0; }
    zero_init_index_1 = local_invocation_index_1;
    uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e28 = zero_init_index_1;
            zero_init_index_1 = (_e28 + 1u);
        }
        loop_init_1 = false;
        uint _e25 = zero_init_index_1;
        if ((_e25 < _e20)) {
        } else {
            break;
        }
        uint index_3 = _e25;
        const VertexOutput value_2 = ZeroValueVertexOutput();
        vertices_1[index_3].position_1 = value_2.position;
    }
    if ((local_invocation_index_1 < _e21)) {
        uint index_4 = local_invocation_index_1;
        triangleIndices_1[index_4] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    uint _e5 = payload_u32_1.inner;
    if ((0u < _e20)) {
        uint index_5 = 0u;
        const VertexOutput value_3 = ConstructVertexOutput(((float(_e5) + float(grid_1.x))).xxxx);
        vertices_1[index_5].position_1 = value_3.position;
    }
    return;
}

[numthreads(1, 1, 1)]
void ts_vec3h(uint local_invocation_index_10 : SV_GroupIndex)
{
    if (local_invocation_index_10 == 0) {
        payload_vec3h.inner = (half3)0;
    }
    GroupMemoryBarrierWithGroupSync();
    payload_vec3h.inner = half3(1.0h, 2.0h, 3.0h);
    uint3 grid_10 = uint3(1u, 1u, 1u);
    if (any(grid_10 > 256u) || grid_10.x > 1024u / max(grid_10.y, 1u) / max(grid_10.z, 1u)) {
        grid_10 = uint3(0u, 0u, 0u);
    }
    if (local_invocation_index_10 == 0u) { payload_vec3h._grid = grid_10; }
    DispatchMesh(grid_10.x, grid_10.y, grid_10.z, payload_vec3h);
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_vec3h(MeshInput_ms_vec3h meshinput_ms_vec3h, out indices uint3 triangleIndices_2[1], out vertices MeshVertexOutput_ms_vec3h vertices_2[3], in payload TaskPayload_2 payload_vec3h_1)
{
    uint3 grid_2 = payload_vec3h_1._grid;
    uint local_invocation_index_2 = meshinput_ms_vec3h.local_invocation_index_6;
    uint zero_init_index_2 = (uint)0;

    uint _e15 = min(3u, 3u);
    uint _e16 = min(1u, 1u);
    bool _e20 = ((_e15 == 0u) || (_e16 == 0u));
    uint _e21 = (_e20 ? 0u : _e15);
    uint _e22 = (_e20 ? 0u : _e16);
    SetMeshOutputCounts(_e21, _e22);
    if (meshinput_ms_vec3h.local_invocation_index_6 == 0xffffffffu) { vertices_2[0] = (MeshVertexOutput_ms_vec3h)0; }
    zero_init_index_2 = local_invocation_index_2;
    uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e29 = zero_init_index_2;
            zero_init_index_2 = (_e29 + 1u);
        }
        loop_init_2 = false;
        uint _e26 = zero_init_index_2;
        if ((_e26 < _e21)) {
        } else {
            break;
        }
        uint index_6 = _e26;
        const VertexOutput value_4 = ZeroValueVertexOutput();
        vertices_2[index_6].position_2 = value_4.position;
    }
    if ((local_invocation_index_2 < _e22)) {
        uint index_7 = local_invocation_index_2;
        triangleIndices_2[index_7] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    half _e6 = payload_vec3h_1.inner.y;
    if ((0u < _e21)) {
        uint index_8 = 0u;
        const VertexOutput value_5 = ConstructVertexOutput(((float(_e6) + float(grid_2.x))).xxxx);
        vertices_2[index_8].position_2 = value_5.position;
    }
    return;
}

Data ConstructData(uint arg0, float3 arg1) {
    Data ret = (Data)0;
    ret.a = arg0;
    ret.b = arg1;
    return ret;
}

[numthreads(1, 1, 1)]
void ts_structure(uint local_invocation_index_11 : SV_GroupIndex)
{
    if (local_invocation_index_11 == 0) {
        payload_structure.inner.a = (uint)0;
    }
    if (local_invocation_index_11 == 0) {
        payload_structure.inner.b = (float3)0;
    }
    GroupMemoryBarrierWithGroupSync();
    const Data value_6 = ConstructData(1u, (2.0).xxx);
    payload_structure.inner.a = value_6.a;
    payload_structure.inner.b = value_6.b;
    uint3 grid_11 = uint3(1u, 1u, 1u);
    if (any(grid_11 > 256u) || grid_11.x > 1024u / max(grid_11.y, 1u) / max(grid_11.z, 1u)) {
        grid_11 = uint3(0u, 0u, 0u);
    }
    if (local_invocation_index_11 == 0u) { payload_structure._grid = grid_11; }
    DispatchMesh(grid_11.x, grid_11.y, grid_11.z, payload_structure);
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_structure(MeshInput_ms_structure meshinput_ms_structure, out indices uint3 triangleIndices_3[1], out vertices MeshVertexOutput_ms_structure vertices_3[3], in payload TaskPayload_3 payload_structure_1)
{
    uint3 grid_3 = payload_structure_1._grid;
    uint local_invocation_index_3 = meshinput_ms_structure.local_invocation_index_7;
    uint zero_init_index_3 = (uint)0;

    uint _e15 = min(3u, 3u);
    uint _e16 = min(1u, 1u);
    bool _e20 = ((_e15 == 0u) || (_e16 == 0u));
    uint _e21 = (_e20 ? 0u : _e15);
    uint _e22 = (_e20 ? 0u : _e16);
    SetMeshOutputCounts(_e21, _e22);
    if (meshinput_ms_structure.local_invocation_index_7 == 0xffffffffu) { vertices_3[0] = (MeshVertexOutput_ms_structure)0; }
    zero_init_index_3 = local_invocation_index_3;
    uint2 loop_bound_3 = uint2(4294967295u, 4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (all(loop_bound_3 == uint2(0u, 0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            uint _e29 = zero_init_index_3;
            zero_init_index_3 = (_e29 + 1u);
        }
        loop_init_3 = false;
        uint _e26 = zero_init_index_3;
        if ((_e26 < _e21)) {
        } else {
            break;
        }
        uint index_9 = _e26;
        const VertexOutput value_7 = ZeroValueVertexOutput();
        vertices_3[index_9].position_3 = value_7.position;
    }
    if ((local_invocation_index_3 < _e22)) {
        uint index_10 = local_invocation_index_3;
        triangleIndices_3[index_10] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    float _e7 = payload_structure_1.inner.b.x;
    if ((0u < _e21)) {
        uint index_11 = 0u;
        const VertexOutput value_8 = ConstructVertexOutput(((_e7 + float(grid_3.x))).xxxx);
        vertices_3[index_11].position_3 = value_8.position;
    }
    return;
}
