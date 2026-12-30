struct NagaConstants {
    int first_vertex;
    int first_instance;
    uint other;
};
ConstantBuffer<NagaConstants> _NagaConstants: register(b0, space1);

struct Payload {
    uint sum;
};

struct Inputs {
    uint3 global_invocation_id : SV_DispatchThreadID;
    uint3 local_invocation_id : SV_GroupThreadID;
    uint local_invocation_index : SV_GroupIndex;
    uint3 workgroup_id : SV_GroupID;
    uint3 num_workgroups : SV_GroupID;
    uint num_subgroups;
    uint subgroup_id;
    uint subgroup_size;
    uint subgroup_invocation_id;
};

struct TaskInputs {
    uint draw_index;
    uint3 workgroup_id : SV_GroupID;
};

struct MeshInputs {
    uint draw_index;
    uint view_index : SV_ViewID;
};

struct VertexOutput {
    float4 position : SV_Position;
};

groupshared Payload payload_;

struct TaskInput_ts_parameters {
    uint3 global_invocation_id_2 : SV_DispatchThreadID;
    uint3 local_invocation_id_2 : SV_GroupThreadID;
    uint local_invocation_index_2 : SV_GroupIndex;
    uint3 workgroup_id_2 : SV_GroupID;
};

struct TaskInput_ts_structure {
    uint3 global_invocation_id_3 : SV_DispatchThreadID;
    uint3 local_invocation_id_3 : SV_GroupThreadID;
    uint local_invocation_index_3 : SV_GroupIndex;
    uint3 workgroup_id_3 : SV_GroupID;
};

struct TaskInput_ts_draw_index {
    uint3 workgroup_id_4 : SV_GroupID;
};

struct MeshInput_ms_parameters {
    uint view_index_1 : SV_ViewID;
    uint3 global_invocation_id_4 : SV_DispatchThreadID;
    uint3 local_invocation_id_4 : SV_GroupThreadID;
    uint local_invocation_index_4 : SV_GroupIndex;
    uint3 workgroup_id_5 : SV_GroupID;
};

struct MeshVertexOutput_ms_parameters {
    float4 position : SV_Position;
};

struct MeshInput_ms_structure {
    uint3 global_invocation_id_5 : SV_DispatchThreadID;
    uint3 local_invocation_id_5 : SV_GroupThreadID;
    uint local_invocation_index_5 : SV_GroupIndex;
    uint3 workgroup_id_6 : SV_GroupID;
};

struct MeshVertexOutput_ms_structure {
    float4 position_1 : SV_Position;
};

struct MeshInput_ms_two_structures {
    uint view_index_2 : SV_ViewID;
    uint3 global_invocation_id_6 : SV_DispatchThreadID;
    uint3 local_invocation_id_6 : SV_GroupThreadID;
    uint local_invocation_index_6 : SV_GroupIndex;
    uint3 workgroup_id_7 : SV_GroupID;
};

struct MeshVertexOutput_ms_two_structures {
    float4 position_2 : SV_Position;
};

uint sum(Inputs inputs_4)
{
    return ((((((((inputs_4.global_invocation_id.x + inputs_4.local_invocation_id.x) + inputs_4.local_invocation_index) + inputs_4.workgroup_id.x) + inputs_4.num_workgroups.x) + inputs_4.num_subgroups) + inputs_4.subgroup_id) + inputs_4.subgroup_size) + inputs_4.subgroup_invocation_id);
}

[numthreads(1, 1, 1)]
void ts_parameters(TaskInput_ts_parameters taskinput_ts_parameters)
{
    if (taskinput_ts_parameters.local_invocation_index_2 == 0) {
        payload_.sum = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    uint3 global_invocation_id = taskinput_ts_parameters.global_invocation_id_2;
    uint3 local_invocation_id = taskinput_ts_parameters.local_invocation_id_2;
    uint local_invocation_index = taskinput_ts_parameters.local_invocation_index_2;
    uint3 workgroup_id = taskinput_ts_parameters.workgroup_id_2;
    uint3 num_workgroups = uint3(uint(_NagaConstants.first_vertex) & 0xFFFFu, uint(_NagaConstants.first_vertex) >> 16u, _NagaConstants.first_instance);
    uint num_subgroups = (1u + WaveGetLaneCount() - 1u) / WaveGetLaneCount();
    uint subgroup_id = taskinput_ts_parameters.local_invocation_index_2 / WaveGetLaneCount();
    uint subgroup_size = WaveGetLaneCount();
    uint subgroup_invocation_id = WaveGetLaneIndex();
    uint draw_index = _NagaConstants.other;
    payload_.sum = (((((((((global_invocation_id.x + local_invocation_id.x) + local_invocation_index) + workgroup_id.x) + num_workgroups.x) + num_subgroups) + subgroup_id) + subgroup_size) + subgroup_invocation_id) + draw_index);
    uint3 grid = uint3(1u, 1u, 1u);
    if (any(grid > 256u) || grid.x > 1024u / max(grid.y, 1u) / max(grid.z, 1u)) {
        grid = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid.x, grid.y, grid.z, payload_);
}

[numthreads(1, 1, 1)]
void ts_structure(TaskInput_ts_structure taskinput_ts_structure)
{
    if (taskinput_ts_structure.local_invocation_index_3 == 0) {
        payload_.sum = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    Inputs inputs = { taskinput_ts_structure.global_invocation_id_3, taskinput_ts_structure.local_invocation_id_3, taskinput_ts_structure.local_invocation_index_3, taskinput_ts_structure.workgroup_id_3, uint3(uint(_NagaConstants.first_vertex) & 0xFFFFu, uint(_NagaConstants.first_vertex) >> 16u, _NagaConstants.first_instance), (1u + WaveGetLaneCount() - 1u) / WaveGetLaneCount(), taskinput_ts_structure.local_invocation_index_3 / WaveGetLaneCount(), WaveGetLaneCount(), WaveGetLaneIndex() };
    const uint _e3 = sum(inputs);
    payload_.sum = _e3;
    uint3 grid_1 = uint3(1u, 1u, 1u);
    if (any(grid_1 > 256u) || grid_1.x > 1024u / max(grid_1.y, 1u) / max(grid_1.z, 1u)) {
        grid_1 = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid_1.x, grid_1.y, grid_1.z, payload_);
}

[numthreads(1, 1, 1)]
void ts_draw_index(TaskInput_ts_draw_index taskinput_ts_draw_index, uint local_invocation_index_7 : SV_GroupIndex)
{
    if (local_invocation_index_7 == 0) {
        payload_.sum = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    TaskInputs inputs_1 = { _NagaConstants.other, taskinput_ts_draw_index.workgroup_id_4 };
    payload_.sum = (inputs_1.draw_index + inputs_1.workgroup_id.x);
    uint3 grid_2 = uint3(1u, 1u, 1u);
    if (any(grid_2 > 256u) || grid_2.x > 1024u / max(grid_2.y, 1u) / max(grid_2.z, 1u)) {
        grid_2 = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid_2.x, grid_2.y, grid_2.z, payload_);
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
void ms_parameters(MeshInput_ms_parameters meshinput_ms_parameters, out indices uint3 triangleIndices[1], out vertices MeshVertexOutput_ms_parameters vertices_[3])
{
    uint3 global_invocation_id_1 = meshinput_ms_parameters.global_invocation_id_4;
    uint3 local_invocation_id_1 = meshinput_ms_parameters.local_invocation_id_4;
    uint local_invocation_index_1 = meshinput_ms_parameters.local_invocation_index_4;
    uint3 workgroup_id_1 = meshinput_ms_parameters.workgroup_id_5;
    uint3 num_workgroups_1 = uint3(uint(_NagaConstants.first_vertex) & 0xFFFFu, uint(_NagaConstants.first_vertex) >> 16u, _NagaConstants.first_instance);
    uint num_subgroups_1 = (1u + WaveGetLaneCount() - 1u) / WaveGetLaneCount();
    uint subgroup_id_1 = meshinput_ms_parameters.local_invocation_index_4 / WaveGetLaneCount();
    uint subgroup_size_1 = WaveGetLaneCount();
    uint subgroup_invocation_id_1 = WaveGetLaneIndex();
    uint draw_index_1 = _NagaConstants.other;
    uint view_index = meshinput_ms_parameters.view_index_1;
    uint zero_init_index = (uint)0;

    uint _e33 = min(3u, 3u);
    uint _e34 = min(1u, 1u);
    bool _e38 = ((_e33 == 0u) || (_e34 == 0u));
    uint _e39 = (_e38 ? 0u : _e33);
    uint _e40 = (_e38 ? 0u : _e34);
    SetMeshOutputCounts(_e39, _e40);
    if (meshinput_ms_parameters.local_invocation_index_4 == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_parameters)0; }
    zero_init_index = local_invocation_index_1;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e47 = zero_init_index;
            zero_init_index = (_e47 + 1u);
        }
        loop_init = false;
        uint _e44 = zero_init_index;
        if ((_e44 < _e39)) {
        } else {
            break;
        }
        uint index = _e44;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].position = value.position;
    }
    if ((local_invocation_index_1 < _e40)) {
        uint index_1 = local_invocation_index_1;
        triangleIndices[index_1] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    uint sum_1 = ((((((((((global_invocation_id_1.x + local_invocation_id_1.x) + local_invocation_index_1) + workgroup_id_1.x) + num_workgroups_1.x) + num_subgroups_1) + subgroup_id_1) + subgroup_size_1) + subgroup_invocation_id_1) + draw_index_1) + view_index);
    if ((0u < _e39)) {
        uint index_2 = 0u;
        const VertexOutput value_1 = ConstructVertexOutput((float(sum_1)).xxxx);
        vertices_[index_2].position = value_1.position;
    }
    return;
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_structure(MeshInput_ms_structure meshinput_ms_structure, out indices uint3 triangleIndices_1[1], out vertices MeshVertexOutput_ms_structure vertices_1[3])
{
    Inputs inputs_2 = { meshinput_ms_structure.global_invocation_id_5, meshinput_ms_structure.local_invocation_id_5, meshinput_ms_structure.local_invocation_index_5, meshinput_ms_structure.workgroup_id_6, uint3(uint(_NagaConstants.first_vertex) & 0xFFFFu, uint(_NagaConstants.first_vertex) >> 16u, _NagaConstants.first_instance), (1u + WaveGetLaneCount() - 1u) / WaveGetLaneCount(), meshinput_ms_structure.local_invocation_index_5 / WaveGetLaneCount(), WaveGetLaneCount(), WaveGetLaneIndex() };
    uint zero_init_index_1 = (uint)0;

    uint _e10 = min(3u, 3u);
    uint _e11 = min(1u, 1u);
    bool _e15 = ((_e10 == 0u) || (_e11 == 0u));
    uint _e16 = (_e15 ? 0u : _e10);
    uint _e17 = (_e15 ? 0u : _e11);
    SetMeshOutputCounts(_e16, _e17);
    if (meshinput_ms_structure.local_invocation_index_5 == 0xffffffffu) { vertices_1[0] = (MeshVertexOutput_ms_structure)0; }
    zero_init_index_1 = inputs_2.local_invocation_index;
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
        if ((_e22 < _e16)) {
        } else {
            break;
        }
        uint index_3 = _e22;
        const VertexOutput value_2 = ZeroValueVertexOutput();
        vertices_1[index_3].position_1 = value_2.position;
    }
    if ((inputs_2.local_invocation_index < _e17)) {
        uint index_4 = inputs_2.local_invocation_index;
        triangleIndices_1[index_4] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    const uint _e4 = sum(inputs_2);
    if ((0u < _e16)) {
        uint index_5 = 0u;
        const VertexOutput value_3 = ConstructVertexOutput((float(_e4)).xxxx);
        vertices_1[index_5].position_1 = value_3.position;
    }
    return;
}

[numthreads(1, 1, 1)]
[outputtopology("triangle")]
void ms_two_structures(MeshInput_ms_two_structures meshinput_ms_two_structures, out indices uint3 triangleIndices_2[1], out vertices MeshVertexOutput_ms_two_structures vertices_2[3])
{
    Inputs inputs_3 = { meshinput_ms_two_structures.global_invocation_id_6, meshinput_ms_two_structures.local_invocation_id_6, meshinput_ms_two_structures.local_invocation_index_6, meshinput_ms_two_structures.workgroup_id_7, uint3(uint(_NagaConstants.first_vertex) & 0xFFFFu, uint(_NagaConstants.first_vertex) >> 16u, _NagaConstants.first_instance), (1u + WaveGetLaneCount() - 1u) / WaveGetLaneCount(), meshinput_ms_two_structures.local_invocation_index_6 / WaveGetLaneCount(), WaveGetLaneCount(), WaveGetLaneIndex() };
    MeshInputs mesh_inputs = { _NagaConstants.other, meshinput_ms_two_structures.view_index_2 };
    uint zero_init_index_2 = (uint)0;

    uint _e15 = min(3u, 3u);
    uint _e16 = min(1u, 1u);
    bool _e20 = ((_e15 == 0u) || (_e16 == 0u));
    uint _e21 = (_e20 ? 0u : _e15);
    uint _e22 = (_e20 ? 0u : _e16);
    SetMeshOutputCounts(_e21, _e22);
    if (meshinput_ms_two_structures.local_invocation_index_6 == 0xffffffffu) { vertices_2[0] = (MeshVertexOutput_ms_two_structures)0; }
    zero_init_index_2 = inputs_3.local_invocation_index;
    uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e30 = zero_init_index_2;
            zero_init_index_2 = (_e30 + 1u);
        }
        loop_init_2 = false;
        uint _e27 = zero_init_index_2;
        if ((_e27 < _e21)) {
        } else {
            break;
        }
        uint index_6 = _e27;
        const VertexOutput value_4 = ZeroValueVertexOutput();
        vertices_2[index_6].position_2 = value_4.position;
    }
    if ((inputs_3.local_invocation_index < _e22)) {
        uint index_7 = inputs_3.local_invocation_index;
        triangleIndices_2[index_7] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    const uint _e4 = sum(inputs_3);
    uint sum_2 = ((_e4 + mesh_inputs.draw_index) + mesh_inputs.view_index);
    if ((0u < _e21)) {
        uint index_8 = 0u;
        const VertexOutput value_5 = ConstructVertexOutput((float(sum_2)).xxxx);
        vertices_2[index_8].position_2 = value_5.position;
    }
    return;
}
