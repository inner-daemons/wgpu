struct Payload {
    float4 color_mask;
};

struct VertexOutput {
    float4 position : SV_Position;
    float4 color : LOC0;
};

struct PrimitiveOutput {
    bool cull : SV_CullPrimitive;
    nointerpolation float4 color_mask : LOC1;
};

struct PrimitiveInput {
    nointerpolation float4 color_mask : LOC1;
};

groupshared Payload payload_;

struct MeshVertexOutput_ms_main {
    float4 color : LOC0;
    float4 position : SV_Position;
};

struct MeshPrimitiveOutput_ms_main {
    nointerpolation float4 color_mask : LOC1;
    bool cull : SV_CullPrimitive;
};

struct FragmentInput_fs_main {
    float4 color_1 : LOC0;
    nointerpolation float4 color_mask_1 : LOC1;
    float4 position_1 : SV_Position;
};

[numthreads(1, 1, 1)]
void ts_main(uint local_invocation_index_1 : SV_GroupIndex)
{
    if (local_invocation_index_1 == 0) {
        payload_.color_mask = (float4)0;
    }
    GroupMemoryBarrierWithGroupSync();
    payload_.color_mask = float4(1.0, 1.0, 0.0, 1.0);
    uint3 grid = uint3(1u, 1u, 1u);
    if (any(grid > 256u) || grid.x > 1024u / max(grid.y, 1u) / max(grid.z, 1u)) {
        grid = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid.x, grid.y, grid.z, payload_);
}

typedef float4 ret_Constructarray3_float4_[3];
ret_Constructarray3_float4_ Constructarray3_float4_(float4 arg0, float4 arg1, float4 arg2) {
    float4 ret[3] = { arg0, arg1, arg2 };
    return ret;
}

VertexOutput ConstructVertexOutput(float4 arg0, float4 arg1) {
    VertexOutput ret = (VertexOutput)0;
    ret.position = arg0;
    ret.color = arg1;
    return ret;
}

PrimitiveOutput ConstructPrimitiveOutput(bool arg0, float4 arg1) {
    PrimitiveOutput ret = (PrimitiveOutput)0;
    ret.cull = arg0;
    ret.color_mask = arg1;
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

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_main(uint local_invocation_index : SV_GroupIndex, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_main vertices_[3], out primitives MeshPrimitiveOutput_ms_main primitives_[1], in payload Payload payload_1)
{
    uint i = 0u;
    uint zero_init_index = (uint)0;

    uint _e67 = min(3u, 3u);
    uint _e68 = min(1u, 1u);
    bool _e72 = ((_e67 == 0u) || (_e68 == 0u));
    uint _e73 = (_e72 ? 0u : _e67);
    uint _e74 = (_e72 ? 0u : _e68);
    SetMeshOutputCounts(_e73, _e74);
    if (local_invocation_index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; primitives_[0] = (MeshPrimitiveOutput_ms_main)0; }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e81 = zero_init_index;
            zero_init_index = (_e81 + 1u);
        }
        loop_init = false;
        uint _e78 = zero_init_index;
        if ((_e78 < _e73)) {
        } else {
            break;
        }
        uint index = _e78;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].color = value.color;
        vertices_[index].position = value.position;
    }
    if ((local_invocation_index < _e74)) {
        uint index_1 = local_invocation_index;
        triangleIndices[index_1] = ZeroValueuint3();
        uint index_2 = local_invocation_index;
        const PrimitiveOutput value_1 = ZeroValuePrimitiveOutput();
        primitives_[index_2].color_mask = value_1.color_mask;
        primitives_[index_2].cull = value_1.cull;
    }
    GroupMemoryBarrierWithGroupSync();
    uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e50 = i;
            i = (_e50 + 1u);
        }
        loop_init_1 = false;
        uint _e4 = i;
        if ((_e4 < 3u)) {
        } else {
            break;
        }
        {
            uint _e7 = i;
            uint _e8 = i;
            uint _e26 = i;
            float4 _e46 = payload_1.color_mask;
            if ((_e7 < _e73)) {
                uint index_3 = _e7;
                const VertexOutput value_2 = ConstructVertexOutput(Constructarray3_float4_(float4(0.0, 1.0, 0.0, 1.0), float4(-1.0, -1.0, 0.0, 1.0), float4(1.0, -1.0, 0.0, 1.0))[min(uint(_e8), 2u)], (Constructarray3_float4_(float4(0.0, 1.0, 0.0, 1.0), float4(0.0, 0.0, 1.0, 1.0), float4(1.0, 0.0, 0.0, 1.0))[min(uint(_e26), 2u)] * _e46));
                vertices_[index_3].color = value_2.color;
                vertices_[index_3].position = value_2.position;
            }
        }
    }
    if ((0u < _e74)) {
        uint index_4 = 0u;
        triangleIndices[index_4] = min(uint3(0u, 1u, 2u), ((_e73 - 1u)).xxx);
    }
    if ((0u < _e74)) {
        uint index_5 = 0u;
        const PrimitiveOutput value_3 = ConstructPrimitiveOutput(false, float4(1.0, 0.0, 1.0, 1.0));
        primitives_[index_5].color_mask = value_3.color_mask;
        primitives_[index_5].cull = value_3.cull;
    }
    return;
}

float4 fs_main(FragmentInput_fs_main fragmentinput_fs_main) : SV_Target0
{
    VertexOutput vertex = { float4(fragmentinput_fs_main.position_1.xyz, 1.0 / fragmentinput_fs_main.position_1.w), fragmentinput_fs_main.color_1 };
    PrimitiveInput primitive = { fragmentinput_fs_main.color_mask_1 };
    return (vertex.color * primitive.color_mask);
}
