struct VertexOutput {
    float4 position : SV_Position;
};

struct PrimitiveOutput {
    uint3 indices_;
    nointerpolation float4 color : LOC0;
    nointerpolation uint id : LOC1;
};

struct PrimitiveInput {
    nointerpolation float4 color : LOC0;
    nointerpolation uint id : LOC1;
};

struct MeshOutput {
    VertexOutput vertices_[3];
    PrimitiveOutput primitives_[1];
    uint vertex_count;
    uint primitive_count;
};

groupshared MeshOutput mesh_output;

struct MeshVertexOutput_ms_main {
    float4 position : SV_Position;
};

struct MeshPrimitiveOutput_ms_main {
    nointerpolation float4 color : LOC0;
    nointerpolation uint id : LOC1;
};

struct FragmentInput_fs_main {
    nointerpolation float4 color_1 : LOC0;
    nointerpolation uint id_1 : LOC1;
};

void _ms_main(uint local_invocation_index : SV_GroupIndex)
{
    mesh_output.vertex_count = 3u;
    mesh_output.primitive_count = 1u;
    mesh_output.vertices_[0].position = float4(0.0, 1.0, 0.0, 1.0);
    mesh_output.vertices_[1].position = float4(-1.0, -1.0, 0.0, 1.0);
    mesh_output.vertices_[2].position = float4(1.0, -1.0, 0.0, 1.0);
    mesh_output.primitives_[0].indices_ = uint3(0u, 1u, 2u);
    mesh_output.primitives_[0].color = float4(1.0, 0.0, 1.0, 1.0);
    mesh_output.primitives_[0].id = 1u;
    return;
}
[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_main(uint local_invocation_index : SV_GroupIndex, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_main vertices_[3], out primitives MeshPrimitiveOutput_ms_main primitives_[1]) {
    [loop]
    for (uint zero_flat_index = local_invocation_index; zero_flat_index < 3u; zero_flat_index += 1u) {
        uint zero_index = zero_flat_index;
        mesh_output.vertices_[zero_index].position = (float4)0;
    }
    [loop]
    for (uint zero_flat_index_1 = local_invocation_index; zero_flat_index_1 < 1u; zero_flat_index_1 += 1u) {
        uint zero_index_1 = zero_flat_index_1;
        mesh_output.primitives_[zero_index_1].indices_ = (uint3)0;
    }
    [loop]
    for (uint zero_flat_index_2 = local_invocation_index; zero_flat_index_2 < 1u; zero_flat_index_2 += 1u) {
        uint zero_index_1 = zero_flat_index_2;
        mesh_output.primitives_[zero_index_1].color = (float4)0;
    }
    [loop]
    for (uint zero_flat_index_3 = local_invocation_index; zero_flat_index_3 < 1u; zero_flat_index_3 += 1u) {
        uint zero_index_1 = zero_flat_index_3;
        mesh_output.primitives_[zero_index_1].id = (uint)0;
    }
    if (local_invocation_index == 0) {
        mesh_output.vertex_count = (uint)0;
    }
    if (local_invocation_index == 0) {
        mesh_output.primitive_count = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    _ms_main(local_invocation_index);
    GroupMemoryBarrierWithGroupSync();
    SetMeshOutputCounts(mesh_output.vertex_count, mesh_output.primitive_count);
    for (int vertIndex = local_invocation_index; vertIndex < mesh_output.vertex_count; vertIndex += 1) {
        vertices_[vertIndex].position = mesh_output.vertices_[vertIndex].position;
    }
    for (int primIndex = local_invocation_index; primIndex < mesh_output.primitive_count; primIndex += 1) {
        primitives_[primIndex].color = mesh_output.primitives_[primIndex].color;
        primitives_[primIndex].id = mesh_output.primitives_[primIndex].id;
        triangleIndices[primIndex] = mesh_output.primitives_[primIndex].indices_;
    }
}

float4 fs_main(FragmentInput_fs_main fragmentinput_fs_main) : SV_Target0
{
    PrimitiveInput primitive = { fragmentinput_fs_main.color_1, fragmentinput_fs_main.id_1 };
    return (primitive.color * float(primitive.id));
}
