struct VertexOutput {
    float4 position : SV_Position;
    half fade : LOC0;
    half3 normal : LOC1;
};

struct PrimitiveOutput {
    nointerpolation half weight : LOC2;
    nointerpolation half3 tint : LOC3;
};

struct MeshVertexOutput_ms_main {
    half fade : LOC0;
    half3 normal : LOC1;
    float4 position : SV_Position;
};

struct MeshPrimitiveOutput_ms_main {
    nointerpolation half weight : LOC2;
    nointerpolation half3 tint : LOC3;
};

struct FragmentInput_fs_main {
    half fade_1 : LOC0;
    half3 normal_1 : LOC1;
    nointerpolation half weight_1 : LOC2;
    nointerpolation half3 tint_1 : LOC3;
    float4 position_1 : SV_Position;
};

VertexOutput ConstructVertexOutput(float4 arg0, half arg1, half3 arg2) {
    VertexOutput ret = (VertexOutput)0;
    ret.position = arg0;
    ret.fade = arg1;
    ret.normal = arg2;
    return ret;
}

PrimitiveOutput ConstructPrimitiveOutput(half arg0, half3 arg1) {
    PrimitiveOutput ret = (PrimitiveOutput)0;
    ret.weight = arg0;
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

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_main(uint local_invocation_index : SV_GroupIndex, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_main vertices_[3], out primitives MeshPrimitiveOutput_ms_main primitives_[1])
{
    uint zero_init_index = (uint)0;

    uint _e50 = min(3u, 3u);
    uint _e51 = min(1u, 1u);
    bool _e55 = ((_e50 == 0u) || (_e51 == 0u));
    uint _e56 = (_e55 ? 0u : _e50);
    uint _e57 = (_e55 ? 0u : _e51);
    SetMeshOutputCounts(_e56, _e57);
    if (local_invocation_index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; primitives_[0] = (MeshPrimitiveOutput_ms_main)0; }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e64 = zero_init_index;
            zero_init_index = (_e64 + 1u);
        }
        loop_init = false;
        uint _e61 = zero_init_index;
        if ((_e61 < _e56)) {
        } else {
            break;
        }
        uint index = _e61;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].fade = value.fade;
        vertices_[index].normal = value.normal;
        vertices_[index].position = value.position;
    }
    if ((local_invocation_index < _e57)) {
        uint index_1 = local_invocation_index;
        triangleIndices[index_1] = ZeroValueuint3();
        uint index_2 = local_invocation_index;
        const PrimitiveOutput value_1 = ZeroValuePrimitiveOutput();
        primitives_[index_2].weight = value_1.weight;
        primitives_[index_2].tint = value_1.tint;
    }
    GroupMemoryBarrierWithGroupSync();
    if ((0u < _e56)) {
        uint index_3 = 0u;
        const VertexOutput value_2 = ConstructVertexOutput(float4(0.0, 1.0, 0.0, 1.0), 0.5h, half3(1.0h, 0.0h, 0.0h));
        vertices_[index_3].fade = value_2.fade;
        vertices_[index_3].normal = value_2.normal;
        vertices_[index_3].position = value_2.position;
    }
    if ((1u < _e56)) {
        uint index_4 = 1u;
        const VertexOutput value_3 = ConstructVertexOutput(float4(-1.0, -1.0, 0.0, 1.0), 0.5h, half3(1.0h, 0.0h, 0.0h));
        vertices_[index_4].fade = value_3.fade;
        vertices_[index_4].normal = value_3.normal;
        vertices_[index_4].position = value_3.position;
    }
    if ((2u < _e56)) {
        uint index_5 = 2u;
        const VertexOutput value_4 = ConstructVertexOutput(float4(1.0, -1.0, 0.0, 1.0), 0.5h, half3(1.0h, 0.0h, 0.0h));
        vertices_[index_5].fade = value_4.fade;
        vertices_[index_5].normal = value_4.normal;
        vertices_[index_5].position = value_4.position;
    }
    if ((0u < _e57)) {
        uint index_6 = 0u;
        triangleIndices[index_6] = min(uint3(0u, 1u, 2u), ((_e56 - 1u)).xxx);
    }
    if ((0u < _e57)) {
        uint index_7 = 0u;
        const PrimitiveOutput value_5 = ConstructPrimitiveOutput(0.25h, (1.0h).xxx);
        primitives_[index_7].weight = value_5.weight;
        primitives_[index_7].tint = value_5.tint;
    }
    return;
}

float4 fs_main(FragmentInput_fs_main fragmentinput_fs_main) : SV_Target0
{
    VertexOutput vertex = { float4(fragmentinput_fs_main.position_1.xyz, 1.0 / fragmentinput_fs_main.position_1.w), fragmentinput_fs_main.fade_1, fragmentinput_fs_main.normal_1 };
    PrimitiveOutput primitive = { fragmentinput_fs_main.weight_1, fragmentinput_fs_main.tint_1 };
    return float4(float3((vertex.normal * primitive.tint)), float((vertex.fade * primitive.weight)));
}
