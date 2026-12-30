struct Payload {
    uint count;
    uint sums[4];
};

struct VertexOutput {
    float4 position : SV_Position;
};

groupshared Payload payload_;
groupshared uint visible;
groupshared float4 positions[16];
RWByteAddressBuffer total : register(u0);
RWByteAddressBuffer values : register(u1);

struct TaskInput_ts_main {
    uint i_2 : SV_GroupIndex;
};

struct MeshVertexOutput_ms_main {
    float4 position : SV_Position;
};

uint naga_div(uint lhs, uint rhs) {
    return lhs / (rhs == 0u ? 1u : rhs);
}

[numthreads(16, 1, 1)]
void ts_main(TaskInput_ts_main taskinput_ts_main)
{
    if (taskinput_ts_main.i_2 == 0) {
        payload_.count = (uint)0;
    }
    [loop]
    for (uint zero_flat_index = taskinput_ts_main.i_2; zero_flat_index < 4u; zero_flat_index += 16u) {
        uint zero_index = zero_flat_index;
        payload_.sums[zero_index] = (uint)0;
    }
    if (taskinput_ts_main.i_2 == 0) {
        visible = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    uint i = taskinput_ts_main.i_2;
    uint subgroup_i = WaveGetLaneIndex();
    uint _e4 = asuint(values.Load(i*4));
    if ((_e4 > 3u)) {
        uint _e9; InterlockedAdd(visible, 1u, _e9);
    }
    const uint _e10 = WaveActiveSum(i);
    if ((subgroup_i == 0u)) {
        payload_.sums[min(uint(naga_div(i, 4u)), 3u)] = _e10;
    }
    DeviceMemoryBarrierWithGroupSync();
    GroupMemoryBarrierWithGroupSync();
    GroupMemoryBarrierWithGroupSync();
    uint _e19 = visible;
    GroupMemoryBarrierWithGroupSync();
    if ((i == 0u)) {
        payload_.count = _e19;
        values.Store(_e19*4, asuint(_e10));
    }
    uint3 grid = uint3(_e19, 1u, 1u);
    if (any(grid > 256u) || grid.x > 1024u / max(grid.y, 1u) / max(grid.z, 1u)) {
        grid = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid.x, grid.y, grid.z, payload_);
}

uint naga_mod(uint lhs, uint rhs) {
    return lhs % (rhs == 0u ? 1u : rhs);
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

[numthreads(16, 1, 1)]
[outputtopology("triangle")]
void ms_main(uint i_1 : SV_GroupIndex, out indices uint3 triangleIndices[8], out vertices MeshVertexOutput_ms_main vertices_[16], in payload Payload payload_1)
{
    [loop]
    for (uint zero_flat_index_1 = i_1; zero_flat_index_1 < 16u; zero_flat_index_1 += 16u) {
        uint zero_index_1 = zero_flat_index_1;
        positions[zero_index_1] = (float4)0;
    }
    GroupMemoryBarrierWithGroupSync();
    uint zero_init_index = (uint)0;

    uint _e9 = payload_1.sums[min(uint(naga_div(i_1, 4u)), 3u)];
    positions[min(uint(i_1), 15u)] = float4(float(i_1), float(_e9), 0.0, 1.0);
    const uint _e14 = WaveActiveMax(i_1);
    uint _e16; total.InterlockedMax(0, _e14, _e16);
    GroupMemoryBarrierWithGroupSync();
    uint _e20 = payload_1.count;
    uint _e46 = min(16u, 16u);
    uint _e47 = min(_e20, 8u);
    bool _e51 = ((_e46 == 0u) || (_e47 == 0u));
    uint _e52 = (_e51 ? 0u : _e46);
    uint _e53 = (_e51 ? 0u : _e47);
    SetMeshOutputCounts(_e52, _e53);
    if (i_1 == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; }
    if ((i_1 < _e52)) {
        uint index = i_1;
        const VertexOutput value = ZeroValueVertexOutput();
        vertices_[index].position = value.position;
    }
    if ((i_1 < _e53)) {
        uint index_1 = i_1;
        triangleIndices[index_1] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    float4 _e23 = positions[min(uint(i_1), 15u)];
    float4 _e30 = positions[min(uint(naga_mod((i_1 + 1u), 16u)), 15u)];
    if ((i_1 < _e52)) {
        uint index_2 = i_1;
        const VertexOutput value_1 = ConstructVertexOutput((_e23 + _e30));
        vertices_[index_2].position = value_1.position;
    }
    uint _e35 = payload_1.count;
    if ((i_1 < _e35)) {
        if ((i_1 < _e53)) {
            uint index_3 = i_1;
            triangleIndices[index_3] = min(uint3(i_1, (i_1 + 1u), naga_mod(_e16, 16u)), ((_e52 - 1u)).xxx);
        }
        values.Store(i_1*4, asuint(_e14));
        return;
    } else {
        return;
    }
}
