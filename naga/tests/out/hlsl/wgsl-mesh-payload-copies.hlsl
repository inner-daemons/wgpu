struct Inner {
    float3 a;
    int _pad1_0;
    float2 b;
    int _end_pad_0;
    int _end_pad_1;
};

struct Nested {
    Inner inner;
    row_major float3x3 transform;
    int _end_pad_0;
};

struct Payload {
    float3 vectors[4];
    int _pad1_0;
    Inner structures[2];
    Nested nested;
    row_major float4x4 matrices[2];
};

struct VertexOutput {
    float4 position : SV_Position;
};

groupshared Payload payload_;

struct MeshVertexOutput_ms_main {
    float4 position : SV_Position;
};

float sum(Payload p)
{
    return (((p.vectors[1].x + p.structures[1].b.y) + p.nested.transform[2].z) + p.matrices[1][2].w);
}

Payload ConstructPayload(float3 arg0[4], Inner arg1[2], Nested arg2, float4x4 arg3[2]) {
    Payload ret = (Payload)0;
    ret.vectors = arg0;
    ret.structures = arg1;
    ret.nested = arg2;
    ret.matrices = arg3;
    return ret;
}

[numthreads(1, 1, 1)]
void ts_main(uint local_invocation_index_1 : SV_GroupIndex)
{
    [loop]
    for (uint zero_flat_index = local_invocation_index_1; zero_flat_index < 4u; zero_flat_index += 1u) {
        uint zero_index = zero_flat_index;
        payload_.vectors[zero_index] = (float3)0;
    }
    [loop]
    for (uint zero_flat_index_1 = local_invocation_index_1; zero_flat_index_1 < 2u; zero_flat_index_1 += 1u) {
        uint zero_index_1 = zero_flat_index_1;
        payload_.structures[zero_index_1].a = (float3)0;
    }
    [loop]
    for (uint zero_flat_index_2 = local_invocation_index_1; zero_flat_index_2 < 2u; zero_flat_index_2 += 1u) {
        uint zero_index_1 = zero_flat_index_2;
        payload_.structures[zero_index_1].b = (float2)0;
    }
    if (local_invocation_index_1 == 0) {
        payload_.nested.inner.a = (float3)0;
    }
    if (local_invocation_index_1 == 0) {
        payload_.nested.inner.b = (float2)0;
    }
    if (local_invocation_index_1 == 0) {
        payload_.nested.transform = (float3x3)0;
    }
    [loop]
    for (uint zero_flat_index_3 = local_invocation_index_1; zero_flat_index_3 < 2u; zero_flat_index_3 += 1u) {
        uint zero_index_2 = zero_flat_index_3;
        payload_.matrices[zero_index_2] = (float4x4)0;
    }
    GroupMemoryBarrierWithGroupSync();
    Payload copy = (Payload)0;

    Payload _e1;
    for (uint i = 0u; i < 4u; i++) {
        _e1.vectors[i] = payload_.vectors[i];
    }
    for (uint i_1 = 0u; i_1 < 2u; i_1++) {
        _e1.structures[i_1].a = payload_.structures[i_1].a;
        _e1.structures[i_1].b = payload_.structures[i_1].b;
    }
    _e1.nested.inner.a = payload_.nested.inner.a;
    _e1.nested.inner.b = payload_.nested.inner.b;
    _e1.nested.transform = payload_.nested.transform;
    for (uint i_2 = 0u; i_2 < 2u; i_2++) {
        _e1.matrices[i_2] = payload_.matrices[i_2];
    }
    copy = _e1;
    copy.vectors[2] = (1.0).xxx;
    Payload _e8 = copy;
    for (uint i_3 = 0u; i_3 < 4u; i_3++) {
        payload_.vectors[i_3] = _e8.vectors[i_3];
    }
    for (uint i_4 = 0u; i_4 < 2u; i_4++) {
        payload_.structures[i_4].a = _e8.structures[i_4].a;
        payload_.structures[i_4].b = _e8.structures[i_4].b;
    }
    payload_.nested.inner.a = _e8.nested.inner.a;
    payload_.nested.inner.b = _e8.nested.inner.b;
    payload_.nested.transform = _e8.nested.transform;
    for (uint i_5 = 0u; i_5 < 2u; i_5++) {
        payload_.matrices[i_5] = _e8.matrices[i_5];
    }
    float3 _e11[4] = copy.vectors;
    Inner _e13[2] = copy.structures;
    Nested _e15 = copy.nested;
    float4x4 _e17[2] = copy.matrices;
    const Payload value = ConstructPayload(_e11, _e13, _e15, _e17);
    for (uint i_6 = 0u; i_6 < 4u; i_6++) {
        payload_.vectors[i_6] = value.vectors[i_6];
    }
    for (uint i_7 = 0u; i_7 < 2u; i_7++) {
        payload_.structures[i_7].a = value.structures[i_7].a;
        payload_.structures[i_7].b = value.structures[i_7].b;
    }
    payload_.nested.inner.a = value.nested.inner.a;
    payload_.nested.inner.b = value.nested.inner.b;
    payload_.nested.transform = value.nested.transform;
    for (uint i_8 = 0u; i_8 < 2u; i_8++) {
        payload_.matrices[i_8] = value.matrices[i_8];
    }
    Payload before;
    for (uint i_9 = 0u; i_9 < 4u; i_9++) {
        before.vectors[i_9] = payload_.vectors[i_9];
    }
    for (uint i_10 = 0u; i_10 < 2u; i_10++) {
        before.structures[i_10].a = payload_.structures[i_10].a;
        before.structures[i_10].b = payload_.structures[i_10].b;
    }
    before.nested.inner.a = payload_.nested.inner.a;
    before.nested.inner.b = payload_.nested.inner.b;
    before.nested.transform = payload_.nested.transform;
    for (uint i_11 = 0u; i_11 < 2u; i_11++) {
        before.matrices[i_11] = payload_.matrices[i_11];
    }
    const Inner value_1 = before.structures[0];
    payload_.structures[1].a = value_1.a;
    payload_.structures[1].b = value_1.b;
    Inner _e32;
    _e32.a = payload_.structures[1].a;
    _e32.b = payload_.structures[1].b;
    payload_.nested.inner.a = _e32.a;
    payload_.nested.inner.b = _e32.b;
    payload_.matrices[0] = before.matrices[1];
    Payload _e43;
    for (uint i_12 = 0u; i_12 < 4u; i_12++) {
        _e43.vectors[i_12] = payload_.vectors[i_12];
    }
    for (uint i_13 = 0u; i_13 < 2u; i_13++) {
        _e43.structures[i_13].a = payload_.structures[i_13].a;
        _e43.structures[i_13].b = payload_.structures[i_13].b;
    }
    _e43.nested.inner.a = payload_.nested.inner.a;
    _e43.nested.inner.b = payload_.nested.inner.b;
    _e43.nested.transform = payload_.nested.transform;
    for (uint i_14 = 0u; i_14 < 2u; i_14++) {
        _e43.matrices[i_14] = payload_.matrices[i_14];
    }
    const float _e44 = sum(_e43);
    const float _e45 = sum(before);
    payload_.vectors[0].x = (_e44 + _e45);
    uint3 grid = uint3(1u, 1u, 1u);
    if (any(grid > 256u) || grid.x > 1024u / max(grid.y, 1u) / max(grid.z, 1u)) {
        grid = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid.x, grid.y, grid.z, payload_);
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
void ms_main(uint local_invocation_index : SV_GroupIndex, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_main vertices_[3], in payload Payload payload_1)
{
    uint zero_init_index = (uint)0;

    uint _e21 = min(3u, 3u);
    uint _e22 = min(1u, 1u);
    bool _e26 = ((_e21 == 0u) || (_e22 == 0u));
    uint _e27 = (_e26 ? 0u : _e21);
    uint _e28 = (_e26 ? 0u : _e22);
    SetMeshOutputCounts(_e27, _e28);
    if (local_invocation_index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; }
    zero_init_index = local_invocation_index;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e35 = zero_init_index;
            zero_init_index = (_e35 + 1u);
        }
        loop_init = false;
        uint _e32 = zero_init_index;
        if ((_e32 < _e27)) {
        } else {
            break;
        }
        uint index = _e32;
        const VertexOutput value_2 = ZeroValueVertexOutput();
        vertices_[index].position = value_2.position;
    }
    if ((local_invocation_index < _e28)) {
        uint index_1 = local_invocation_index;
        triangleIndices[index_1] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    Payload p_1;
    for (uint i_15 = 0u; i_15 < 4u; i_15++) {
        p_1.vectors[i_15] = payload_1.vectors[i_15];
    }
    for (uint i_16 = 0u; i_16 < 2u; i_16++) {
        p_1.structures[i_16].a = payload_1.structures[i_16].a;
        p_1.structures[i_16].b = payload_1.structures[i_16].b;
    }
    p_1.nested.inner.a = payload_1.nested.inner.a;
    p_1.nested.inner.b = payload_1.nested.inner.b;
    p_1.nested.transform = payload_1.nested.transform;
    for (uint i_17 = 0u; i_17 < 2u; i_17++) {
        p_1.matrices[i_17] = payload_1.matrices[i_17];
    }
    Inner structure;
    structure.a = payload_1.structures[1].a;
    structure.b = payload_1.structures[1].b;
    const float _e10 = sum(p_1);
    if ((0u < _e27)) {
        uint index_2 = 0u;
        const VertexOutput value_3 = ConstructVertexOutput(float4(structure.a, _e10));
        vertices_[index_2].position = value_3.position;
    }
    Payload _e15;
    for (uint i_18 = 0u; i_18 < 4u; i_18++) {
        _e15.vectors[i_18] = payload_1.vectors[i_18];
    }
    for (uint i_19 = 0u; i_19 < 2u; i_19++) {
        _e15.structures[i_19].a = payload_1.structures[i_19].a;
        _e15.structures[i_19].b = payload_1.structures[i_19].b;
    }
    _e15.nested.inner.a = payload_1.nested.inner.a;
    _e15.nested.inner.b = payload_1.nested.inner.b;
    _e15.nested.transform = payload_1.nested.transform;
    for (uint i_20 = 0u; i_20 < 2u; i_20++) {
        _e15.matrices[i_20] = payload_1.matrices[i_20];
    }
    const float _e16 = sum(_e15);
    if ((1u < _e27)) {
        uint index_3 = 1u;
        const VertexOutput value_4 = ConstructVertexOutput((_e16).xxxx);
        vertices_[index_3].position = value_4.position;
    }
    return;
}
