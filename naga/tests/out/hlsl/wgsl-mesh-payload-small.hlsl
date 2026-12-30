struct Small {
    half value;
};

struct VertexOutput {
    float4 position : SV_Position;
};

struct TaskPayload {
    half inner;
    uint _pad;
};
groupshared TaskPayload payload_f16_;
struct TaskPayload_1 {
    half3 inner;
};
groupshared TaskPayload_1 payload_vec3h;
struct TaskPayload_2 {
    uint inner;
};
groupshared TaskPayload_2 payload_u32_;
struct TaskPayload_3 {
    bool inner;
    uint _pad;
};
groupshared TaskPayload_3 payload_bool;
struct TaskPayload_4 {
    Small inner;
    uint _pad;
};
groupshared TaskPayload_4 payload_structure;

struct MeshVertexOutput_ms_f16_ {
    float4 position : SV_Position;
};

struct MeshVertexOutput_ms_vec3h {
    float4 position_1 : SV_Position;
};

struct MeshVertexOutput_ms_u32_ {
    float4 position_2 : SV_Position;
};

struct MeshVertexOutput_ms_bool {
    float4 position_3 : SV_Position;
};

struct MeshVertexOutput_ms_structure {
    float4 position_4 : SV_Position;
};

[numthreads(1, 1, 1)]
void ts_f16_(uint local_invocation_index_5 : SV_GroupIndex)
{
    if (local_invocation_index_5 == 0) {
        payload_f16_.inner = (half)0;
    }
    GroupMemoryBarrierWithGroupSync();
    payload_f16_.inner = 1.0h;
    uint3 grid = uint3(1u, 1u, 1u);
    if (any(grid > 256u) || grid.x > 1024u / max(grid.y, 1u) / max(grid.z, 1u)) {
        grid = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid.x, grid.y, grid.z, payload_f16_);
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
void ms_f16_(uint local_invocation_index : SV_GroupIndex, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_f16_ vertices_[3], in payload TaskPayload payload_f16_1)
{
    uint zero_init_index = (uint)0;

    uint _e10 = min(3u, 3u);
    uint _e11 = min(1u, 1u);
    bool _e15 = ((_e10 == 0u) || (_e11 == 0u));
    uint _e16 = (_e15 ? 0u : _e10);
    uint _e17 = (_e15 ? 0u : _e11);
    SetMeshOutputCounts(_e16, _e17);
    if (local_invocation_index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_f16_)0; }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e24 = zero_init_index;
            zero_init_index = (_e24 + 1u);
        }
        loop_init = false;
        uint _e21 = zero_init_index;
        if ((_e21 < _e16)) {
        } else {
            break;
        }
        uint index = _e21;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].position = value.position;
    }
    if ((local_invocation_index < _e17)) {
        uint index_1 = local_invocation_index;
        triangleIndices[index_1] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    half _e4 = payload_f16_1.inner;
    if ((0u < _e16)) {
        uint index_2 = 0u;
        const VertexOutput value_1 = ConstructVertexOutput((float(_e4)).xxxx);
        vertices_[index_2].position = value_1.position;
    }
    return;
}

[numthreads(1, 1, 1)]
void ts_vec3h(uint local_invocation_index_6 : SV_GroupIndex)
{
    if (local_invocation_index_6 == 0) {
        payload_vec3h.inner = (half3)0;
    }
    GroupMemoryBarrierWithGroupSync();
    payload_vec3h.inner = half3(1.0h, 2.0h, 3.0h);
    uint3 grid_1 = uint3(1u, 1u, 1u);
    if (any(grid_1 > 256u) || grid_1.x > 1024u / max(grid_1.y, 1u) / max(grid_1.z, 1u)) {
        grid_1 = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid_1.x, grid_1.y, grid_1.z, payload_vec3h);
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_vec3h(uint local_invocation_index_1 : SV_GroupIndex, out indices uint3 triangleIndices_1[1], out vertices MeshVertexOutput_ms_vec3h vertices_1[3], in payload TaskPayload_1 payload_vec3h_1)
{
    uint zero_init_index_1 = (uint)0;

    uint _e11 = min(3u, 3u);
    uint _e12 = min(1u, 1u);
    bool _e16 = ((_e11 == 0u) || (_e12 == 0u));
    uint _e17 = (_e16 ? 0u : _e11);
    uint _e18 = (_e16 ? 0u : _e12);
    SetMeshOutputCounts(_e17, _e18);
    if (local_invocation_index_1 == 0xffffffffu) { vertices_1[0] = (MeshVertexOutput_ms_vec3h)0; }
    zero_init_index_1 = local_invocation_index_1;
    uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e25 = zero_init_index_1;
            zero_init_index_1 = (_e25 + 1u);
        }
        loop_init_1 = false;
        uint _e22 = zero_init_index_1;
        if ((_e22 < _e17)) {
        } else {
            break;
        }
        uint index_3 = _e22;
        const VertexOutput value_2 = ZeroValueVertexOutput();
        vertices_1[index_3].position_1 = value_2.position;
    }
    if ((local_invocation_index_1 < _e18)) {
        uint index_4 = local_invocation_index_1;
        triangleIndices_1[index_4] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    half _e5 = payload_vec3h_1.inner.y;
    if ((0u < _e17)) {
        uint index_5 = 0u;
        const VertexOutput value_3 = ConstructVertexOutput((float(_e5)).xxxx);
        vertices_1[index_5].position_1 = value_3.position;
    }
    return;
}

[numthreads(1, 1, 1)]
void ts_u32_(uint local_invocation_index_7 : SV_GroupIndex)
{
    if (local_invocation_index_7 == 0) {
        payload_u32_.inner = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    payload_u32_.inner = 7u;
    uint3 grid_2 = uint3(1u, 1u, 1u);
    if (any(grid_2 > 256u) || grid_2.x > 1024u / max(grid_2.y, 1u) / max(grid_2.z, 1u)) {
        grid_2 = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid_2.x, grid_2.y, grid_2.z, payload_u32_);
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_u32_(uint local_invocation_index_2 : SV_GroupIndex, out indices uint3 triangleIndices_2[1], out vertices MeshVertexOutput_ms_u32_ vertices_2[3], in payload TaskPayload_2 payload_u32_1)
{
    uint zero_init_index_2 = (uint)0;

    uint _e10 = min(3u, 3u);
    uint _e11 = min(1u, 1u);
    bool _e15 = ((_e10 == 0u) || (_e11 == 0u));
    uint _e16 = (_e15 ? 0u : _e10);
    uint _e17 = (_e15 ? 0u : _e11);
    SetMeshOutputCounts(_e16, _e17);
    if (local_invocation_index_2 == 0xffffffffu) { vertices_2[0] = (MeshVertexOutput_ms_u32_)0; }
    zero_init_index_2 = local_invocation_index_2;
    uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e24 = zero_init_index_2;
            zero_init_index_2 = (_e24 + 1u);
        }
        loop_init_2 = false;
        uint _e21 = zero_init_index_2;
        if ((_e21 < _e16)) {
        } else {
            break;
        }
        uint index_6 = _e21;
        const VertexOutput value_4 = ZeroValueVertexOutput();
        vertices_2[index_6].position_2 = value_4.position;
    }
    if ((local_invocation_index_2 < _e17)) {
        uint index_7 = local_invocation_index_2;
        triangleIndices_2[index_7] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    uint _e4 = payload_u32_1.inner;
    if ((0u < _e16)) {
        uint index_8 = 0u;
        const VertexOutput value_5 = ConstructVertexOutput((float(_e4)).xxxx);
        vertices_2[index_8].position_2 = value_5.position;
    }
    return;
}

[numthreads(1, 1, 1)]
void ts_bool(uint local_invocation_index_8 : SV_GroupIndex)
{
    if (local_invocation_index_8 == 0) {
        payload_bool.inner = (bool)0;
    }
    GroupMemoryBarrierWithGroupSync();
    payload_bool.inner = true;
    uint3 grid_3 = uint3(1u, 1u, 1u);
    if (any(grid_3 > 256u) || grid_3.x > 1024u / max(grid_3.y, 1u) / max(grid_3.z, 1u)) {
        grid_3 = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid_3.x, grid_3.y, grid_3.z, payload_bool);
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_bool(uint local_invocation_index_3 : SV_GroupIndex, out indices uint3 triangleIndices_3[1], out vertices MeshVertexOutput_ms_bool vertices_3[3], in payload TaskPayload_3 payload_bool_1)
{
    uint zero_init_index_3 = (uint)0;

    uint _e10 = min(3u, 3u);
    uint _e11 = min(1u, 1u);
    bool _e15 = ((_e10 == 0u) || (_e11 == 0u));
    uint _e16 = (_e15 ? 0u : _e10);
    uint _e17 = (_e15 ? 0u : _e11);
    SetMeshOutputCounts(_e16, _e17);
    if (local_invocation_index_3 == 0xffffffffu) { vertices_3[0] = (MeshVertexOutput_ms_bool)0; }
    zero_init_index_3 = local_invocation_index_3;
    uint2 loop_bound_3 = uint2(4294967295u, 4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (all(loop_bound_3 == uint2(0u, 0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            uint _e24 = zero_init_index_3;
            zero_init_index_3 = (_e24 + 1u);
        }
        loop_init_3 = false;
        uint _e21 = zero_init_index_3;
        if ((_e21 < _e16)) {
        } else {
            break;
        }
        uint index_9 = _e21;
        const VertexOutput value_6 = ZeroValueVertexOutput();
        vertices_3[index_9].position_3 = value_6.position;
    }
    if ((local_invocation_index_3 < _e17)) {
        uint index_10 = local_invocation_index_3;
        triangleIndices_3[index_10] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    bool _e4 = payload_bool_1.inner;
    if ((0u < _e16)) {
        uint index_11 = 0u;
        const VertexOutput value_7 = ConstructVertexOutput((float(_e4)).xxxx);
        vertices_3[index_11].position_3 = value_7.position;
    }
    return;
}

Small ConstructSmall(half arg0) {
    Small ret = (Small)0;
    ret.value = arg0;
    return ret;
}

[numthreads(1, 1, 1)]
void ts_structure(uint local_invocation_index_9 : SV_GroupIndex)
{
    if (local_invocation_index_9 == 0) {
        payload_structure.inner.value = (half)0;
    }
    GroupMemoryBarrierWithGroupSync();
    const Small value_8 = ConstructSmall(1.0h);
    payload_structure.inner.value = value_8.value;
    uint3 grid_4 = uint3(1u, 1u, 1u);
    if (any(grid_4 > 256u) || grid_4.x > 1024u / max(grid_4.y, 1u) / max(grid_4.z, 1u)) {
        grid_4 = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid_4.x, grid_4.y, grid_4.z, payload_structure);
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_structure(uint local_invocation_index_4 : SV_GroupIndex, out indices uint3 triangleIndices_4[1], out vertices MeshVertexOutput_ms_structure vertices_4[3], in payload TaskPayload_4 payload_structure_1)
{
    uint zero_init_index_4 = (uint)0;

    uint _e11 = min(3u, 3u);
    uint _e12 = min(1u, 1u);
    bool _e16 = ((_e11 == 0u) || (_e12 == 0u));
    uint _e17 = (_e16 ? 0u : _e11);
    uint _e18 = (_e16 ? 0u : _e12);
    SetMeshOutputCounts(_e17, _e18);
    if (local_invocation_index_4 == 0xffffffffu) { vertices_4[0] = (MeshVertexOutput_ms_structure)0; }
    zero_init_index_4 = local_invocation_index_4;
    uint2 loop_bound_4 = uint2(4294967295u, 4294967295u);
    bool loop_init_4 = true;
    while(true) {
        if (all(loop_bound_4 == uint2(0u, 0u))) { break; }
        loop_bound_4 -= uint2(loop_bound_4.y == 0u, 1u);
        if (!loop_init_4) {
            uint _e25 = zero_init_index_4;
            zero_init_index_4 = (_e25 + 1u);
        }
        loop_init_4 = false;
        uint _e22 = zero_init_index_4;
        if ((_e22 < _e17)) {
        } else {
            break;
        }
        uint index_12 = _e22;
        const VertexOutput value_9 = ZeroValueVertexOutput();
        vertices_4[index_12].position_4 = value_9.position;
    }
    if ((local_invocation_index_4 < _e18)) {
        uint index_13 = local_invocation_index_4;
        triangleIndices_4[index_13] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    half _e5 = payload_structure_1.inner.value;
    if ((0u < _e17)) {
        uint index_14 = 0u;
        const VertexOutput value_10 = ConstructVertexOutput((float(_e5)).xxxx);
        vertices_4[index_14].position_4 = value_10.position;
    }
    return;
}
