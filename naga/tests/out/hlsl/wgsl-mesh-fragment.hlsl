struct VertexOutput {
    float4 position : SV_Position;
    float4 color : LOC0;
};

struct PrimitiveOutput {
    uint index : SV_PrimitiveID;
    nointerpolation float4 tint : LOC1;
    nointerpolation uint material : LOC2;
    nointerpolation int2 offsets : LOC3;
};

struct MeshVertexOutput_ms_main {
    float4 color : LOC0;
    float4 position : SV_Position;
};

struct MeshPrimitiveOutput_ms_main {
    nointerpolation float4 tint_1 : LOC1;
    nointerpolation uint material_1 : LOC2;
    nointerpolation int2 offsets : LOC3;
    uint index_1 : SV_PrimitiveID;
};

struct FragmentInput_fs_structure {
    float4 color_1 : LOC0;
    nointerpolation float4 tint_2 : LOC1;
    nointerpolation uint material_2 : LOC2;
    nointerpolation int2 offsets_1 : LOC3;
    uint index_2 : SV_PrimitiveID;
    float4 position_1 : SV_Position;
};

struct FragmentInput_fs_parameters {
    nointerpolation float4 tint_3 : LOC1;
    nointerpolation uint material_3 : LOC2;
    uint index_3 : SV_PrimitiveID;
};

VertexOutput ConstructVertexOutput(float4 arg0, float4 arg1) {
    VertexOutput ret = (VertexOutput)0;
    ret.position = arg0;
    ret.color = arg1;
    return ret;
}

PrimitiveOutput ConstructPrimitiveOutput(uint arg0, float4 arg1, uint arg2, int2 arg3) {
    PrimitiveOutput ret = (PrimitiveOutput)0;
    ret.index = arg0;
    ret.tint = arg1;
    ret.material = arg2;
    ret.offsets = arg3;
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

    uint _e45 = min(3u, 3u);
    uint _e46 = min(1u, 1u);
    bool _e50 = ((_e45 == 0u) || (_e46 == 0u));
    uint _e51 = (_e50 ? 0u : _e45);
    uint _e52 = (_e50 ? 0u : _e46);
    SetMeshOutputCounts(_e51, _e52);
    if (local_invocation_index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; primitives_[0] = (MeshPrimitiveOutput_ms_main)0; }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e59 = zero_init_index;
            zero_init_index = (_e59 + 1u);
        }
        loop_init = false;
        uint _e56 = zero_init_index;
        if ((_e56 < _e51)) {
        } else {
            break;
        }
        uint index_4 = _e56;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index_4].color = value.color;
        vertices_[index_4].position = value.position;
    }
    if ((local_invocation_index < _e52)) {
        uint index_5 = local_invocation_index;
        triangleIndices[index_5] = ZeroValueuint3();
        uint index_6 = local_invocation_index;
        const PrimitiveOutput value_1 = ZeroValuePrimitiveOutput();
        primitives_[index_6].tint_1 = value_1.tint;
        primitives_[index_6].material_1 = value_1.material;
        primitives_[index_6].offsets = value_1.offsets;
        primitives_[index_6].index_1 = value_1.index;
    }
    GroupMemoryBarrierWithGroupSync();
    if ((0u < _e51)) {
        uint index_7 = 0u;
        const VertexOutput value_2 = ConstructVertexOutput(float4(0.0, 1.0, 0.0, 1.0), (1.0).xxxx);
        vertices_[index_7].color = value_2.color;
        vertices_[index_7].position = value_2.position;
    }
    if ((1u < _e51)) {
        uint index_8 = 1u;
        const VertexOutput value_3 = ConstructVertexOutput(float4(-1.0, -1.0, 0.0, 1.0), (1.0).xxxx);
        vertices_[index_8].color = value_3.color;
        vertices_[index_8].position = value_3.position;
    }
    if ((2u < _e51)) {
        uint index_9 = 2u;
        const VertexOutput value_4 = ConstructVertexOutput(float4(1.0, -1.0, 0.0, 1.0), (1.0).xxxx);
        vertices_[index_9].color = value_4.color;
        vertices_[index_9].position = value_4.position;
    }
    if ((0u < _e52)) {
        uint index_10 = 0u;
        triangleIndices[index_10] = min(uint3(0u, 1u, 2u), ((_e51 - 1u)).xxx);
    }
    if ((0u < _e52)) {
        uint index_11 = 0u;
        const PrimitiveOutput value_5 = ConstructPrimitiveOutput(5u, (0.5).xxxx, 3u, int2(int(-1), int(1)));
        primitives_[index_11].tint_1 = value_5.tint;
        primitives_[index_11].material_1 = value_5.material;
        primitives_[index_11].offsets = value_5.offsets;
        primitives_[index_11].index_1 = value_5.index;
    }
    return;
}

float4 fs_structure(FragmentInput_fs_structure fragmentinput_fs_structure) : SV_Target0
{
    VertexOutput vertex = { float4(fragmentinput_fs_structure.position_1.xyz, 1.0 / fragmentinput_fs_structure.position_1.w), fragmentinput_fs_structure.color_1 };
    PrimitiveOutput primitive = { fragmentinput_fs_structure.index_2, fragmentinput_fs_structure.tint_2, fragmentinput_fs_structure.material_2, fragmentinput_fs_structure.offsets_1 };
    float sum = (float((primitive.index + primitive.material)) + float(primitive.offsets.x));
    return ((vertex.color * primitive.tint) * sum);
}

float4 fs_parameters(FragmentInput_fs_parameters fragmentinput_fs_parameters) : SV_Target0
{
    float4 tint = fragmentinput_fs_parameters.tint_3;
    uint material = fragmentinput_fs_parameters.material_3;
    uint index = fragmentinput_fs_parameters.index_3;
    return (tint * float((material + index)));
}
