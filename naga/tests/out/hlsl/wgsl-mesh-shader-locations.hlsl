struct VertexOutput {
    precise float4 position : SV_Position;
    float3 normal : LOC0;
    nointerpolation uint material : LOC2;
    noperspective centroid float2 uv : LOC3;
    nointerpolation int4 id : LOC5;
};

struct PrimitiveOutput {
    nointerpolation float weight : LOC1;
    nointerpolation uint2 cluster : LOC4;
    nointerpolation int3 offset : LOC6;
};

struct MeshVertexOutput_ms_main {
    float3 normal : LOC0;
    nointerpolation uint material : LOC2;
    noperspective centroid float2 uv : LOC3;
    nointerpolation int4 id : LOC5;
    precise float4 position : SV_Position;
};

struct MeshPrimitiveOutput_ms_main {
    nointerpolation float weight : LOC1;
    nointerpolation uint2 cluster : LOC4;
    nointerpolation int3 offset : LOC6;
};

PrimitiveOutput ConstructPrimitiveOutput(float arg0, uint2 arg1, int3 arg2) {
    PrimitiveOutput ret = (PrimitiveOutput)0;
    ret.weight = arg0;
    ret.cluster = arg1;
    ret.offset = arg2;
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
void ms_main(uint i : SV_GroupIndex, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_main vertices_[3], out primitives MeshPrimitiveOutput_ms_main primitives_[1])
{
    VertexOutput vertex = (VertexOutput)0;
    uint zero_init_index = (uint)0;

    uint _e44 = min(3u, 3u);
    uint _e45 = min(1u, 1u);
    bool _e49 = ((_e44 == 0u) || (_e45 == 0u));
    uint _e50 = (_e49 ? 0u : _e44);
    uint _e51 = (_e49 ? 0u : _e45);
    SetMeshOutputCounts(_e50, _e51);
    if (i == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; primitives_[0] = (MeshPrimitiveOutput_ms_main)0; }
    if ((i < _e50)) {
        uint index = i;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].normal = value.normal;
        vertices_[index].material = value.material;
        vertices_[index].uv = value.uv;
        vertices_[index].id = value.id;
        vertices_[index].position = value.position;
    }
    if ((i < _e51)) {
        uint index_1 = i;
        triangleIndices[index_1] = ZeroValueuint3();
        uint index_2 = i;
        const PrimitiveOutput value_1 = ZeroValuePrimitiveOutput();
        primitives_[index_2].weight = value_1.weight;
        primitives_[index_2].cluster = value_1.cluster;
        primitives_[index_2].offset = value_1.offset;
    }
    GroupMemoryBarrierWithGroupSync();
    vertex.position = float4(float(i), float((i & 1u)), 0.0, 1.0);
    vertex.normal = float3(0.0, 0.0, 1.0);
    vertex.material = i;
    vertex.uv = (float(i)).xx;
    vertex.id = (int(i)).xxxx;
    VertexOutput _e24 = vertex;
    if ((i < _e50)) {
        uint index_3 = i;
        vertices_[index_3].normal = _e24.normal;
        vertices_[index_3].material = _e24.material;
        vertices_[index_3].uv = _e24.uv;
        vertices_[index_3].id = _e24.id;
        vertices_[index_3].position = _e24.position;
    }
    if ((i == 0u)) {
        if ((0u < _e51)) {
            uint index_4 = 0u;
            triangleIndices[index_4] = min(uint3(0u, 1u, 2u), ((_e50 - 1u)).xxx);
        }
        if ((0u < _e51)) {
            uint index_5 = 0u;
            const PrimitiveOutput value_2 = ConstructPrimitiveOutput(0.5, uint2(1u, 2u), int3(int(-1), int(0), int(1)));
            primitives_[index_5].weight = value_2.weight;
            primitives_[index_5].cluster = value_2.cluster;
            primitives_[index_5].offset = value_2.offset;
        }
        return;
    } else {
        return;
    }
}
