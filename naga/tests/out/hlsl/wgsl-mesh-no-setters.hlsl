struct VertexOutput {
    float4 position : SV_Position;
    float4 color : LOC0;
};

struct PrimitiveOutput {
    bool cull : SV_CullPrimitive;
};

cbuffer counts : register(b0) { uint2 counts; }

struct MeshVertexOutput_ms_main {
    float4 color : LOC0;
    float4 position : SV_Position;
};

struct MeshPrimitiveOutput_ms_main {
    bool cull : SV_CullPrimitive;
};

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_main(uint local_invocation_index : SV_GroupIndex, out indices uint3 triangleIndices[124], out vertices MeshVertexOutput_ms_main vertices_[64], out primitives MeshPrimitiveOutput_ms_main primitives_[124])
{
    uint _e2 = counts.x;
    uint _e5 = counts.y;
    uint _e8 = min(_e2, 64u);
    uint _e9 = min(_e5, 124u);
    bool _e13 = ((_e8 == 0u) || (_e9 == 0u));
    SetMeshOutputCounts((_e13 ? 0u : _e8), (_e13 ? 0u : _e9));
    if (local_invocation_index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; primitives_[0] = (MeshPrimitiveOutput_ms_main)0; }
    return;
}
