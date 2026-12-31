struct Camera {
    row_major float4x4 view_proj[2];
};

struct Inputs {
    uint index : SV_GroupIndex;
    uint view : SV_ViewID;
};

struct VertexOutput {
    float4 position : SV_Position;
    nointerpolation uint view : LOC0;
};

struct PrimitiveOutput {
    bool cull : SV_CullPrimitive;
    nointerpolation float4 tint : LOC1;
};

cbuffer camera : register(b0) { Camera camera; }
ByteAddressBuffer visible : register(t1);

struct MeshInput_ms_main {
    uint view_2 : SV_ViewID;
    uint index : SV_GroupIndex;
};

struct MeshVertexOutput_ms_main {
    nointerpolation uint view_3 : LOC0;
    float4 position_1 : SV_Position;
};

struct MeshPrimitiveOutput_ms_main {
    nointerpolation float4 tint_1 : LOC1;
    bool cull : SV_CullPrimitive;
};

struct FragmentInput_fs_main {
    nointerpolation uint view_4 : LOC0;
    nointerpolation float4 tint_2 : LOC1;
    float4 position_2 : SV_Position;
    uint view_5 : SV_ViewID;
};

typedef float ret_Constructarray2_float_[2];
ret_Constructarray2_float_ Constructarray2_float_(float arg0, float arg1) {
    float ret[2] = { arg0, arg1 };
    return ret;
}

static const float constant[2] = { -0.1, 0.1 };
float4 position(uint i, uint view_1)
{
    float x = (float((i & 1u)) + constant[min(uint(view_1), 1u)]);
    float4x4 _e13 = camera.view_proj[view_1];
    return mul(float4(x, float((i >> 1u)), 0.0, 1.0), _e13);
}

VertexOutput ConstructVertexOutput(float4 arg0, uint arg1) {
    VertexOutput ret = (VertexOutput)0;
    ret.position = arg0;
    ret.view = arg1;
    return ret;
}

PrimitiveOutput ConstructPrimitiveOutput(bool arg0, float4 arg1) {
    PrimitiveOutput ret = (PrimitiveOutput)0;
    ret.cull = arg0;
    ret.tint = arg1;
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

[numthreads(3, 1, 1)]
[outputtopology("triangle")]
void ms_main(MeshInput_ms_main meshinput_ms_main, out indices uint3 triangleIndices[3], out vertices MeshVertexOutput_ms_main vertices_[3], out primitives MeshPrimitiveOutput_ms_main primitives_[3])
{
    Inputs inputs = { meshinput_ms_main.index, meshinput_ms_main.view_2 };
    uint zero_init_index = (uint)0;

    uint i_1 = inputs.index;
    uint _e37 = min(3u, 3u);
    uint _e38 = min(3u, 3u);
    bool _e42 = ((_e37 == 0u) || (_e38 == 0u));
    uint _e43 = (_e42 ? 0u : _e37);
    uint _e44 = (_e42 ? 0u : _e38);
    SetMeshOutputCounts(_e43, _e44);
    if (meshinput_ms_main.index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; primitives_[0] = (MeshPrimitiveOutput_ms_main)0; }
    if ((inputs.index < _e43)) {
        uint index_1 = inputs.index;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index_1].view_3 = value.view;
        vertices_[index_1].position_1 = value.position;
    }
    if ((inputs.index < _e44)) {
        uint index_2 = inputs.index;
        triangleIndices[index_2] = ZeroValueuint3();
        uint index_3 = inputs.index;
        const PrimitiveOutput value_1 = ZeroValuePrimitiveOutput();
        primitives_[index_3].tint_1 = value_1.tint;
        primitives_[index_3].cull = value_1.cull;
    }
    GroupMemoryBarrierWithGroupSync();
    const float4 _e5 = position(i_1, inputs.view);
    if ((i_1 < _e43)) {
        uint index_4 = i_1;
        const VertexOutput value_2 = ConstructVertexOutput(_e5, inputs.view);
        vertices_[index_4].view_3 = value_2.view;
        vertices_[index_4].position_1 = value_2.position;
    }
    if ((i_1 < _e44)) {
        uint index_5 = i_1;
        triangleIndices[index_5] = min(uint3(0u, 1u, 2u), ((_e43 - 1u)).xxx);
    }
    if ((inputs.view == 1u)) {
        uint _e19 = asuint(visible.Load(inputs.view*4+i_1*8));
        if ((i_1 < _e44)) {
            uint index_6 = i_1;
            const PrimitiveOutput value_3 = ConstructPrimitiveOutput((_e19 == 0u), float4(1.0, 0.0, 0.0, 1.0));
            primitives_[index_6].tint_1 = value_3.tint;
            primitives_[index_6].cull = value_3.cull;
        }
        return;
    } else {
        if ((i_1 < _e44)) {
            uint index_7 = i_1;
            const PrimitiveOutput value_4 = ConstructPrimitiveOutput(false, float4(0.0, 0.0, 1.0, 1.0));
            primitives_[index_7].tint_1 = value_4.tint;
            primitives_[index_7].cull = value_4.cull;
        }
        return;
    }
}

float4 fs_main(FragmentInput_fs_main fragmentinput_fs_main) : SV_Target0
{
    VertexOutput vertex = { float4(fragmentinput_fs_main.position_2.xyz, 1.0 / fragmentinput_fs_main.position_2.w), fragmentinput_fs_main.view_4 };
    uint view = fragmentinput_fs_main.view_5;
    float4 tint = fragmentinput_fs_main.tint_2;
    return (tint * float((vertex.view + view)));
}
