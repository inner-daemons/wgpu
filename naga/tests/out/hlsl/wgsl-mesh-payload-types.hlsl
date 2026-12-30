struct Inner {
    float3 direction;
    float length_;
    uint2 flags;
    int _end_pad_0;
    int _end_pad_1;
};

struct Nested {
    Inner inner;
    float scale;
    int _end_pad_0;
    int _end_pad_1;
    int _end_pad_2;
};

struct Payload {
    row_major float4x4 transform;
    row_major float3x3 normal_matrix;
    int _pad2_0;
    float2 small_0; float2 small_1;
    row_major float2x3 tall;
    int _pad4_0;
    float3 direction;
    float length_;
    Nested nested;
    Inner items[3];
    float3 offsets[2];
    int _end_pad_0;
};

struct VertexOutput {
    float4 position : SV_Position;
    float3 normal : LOC0;
};

groupshared Payload payload_;

struct MeshVertexOutput_ms_main {
    float3 normal : LOC0;
    float4 position : SV_Position;
};

Inner ConstructInner(float3 arg0, float arg1, uint2 arg2) {
    Inner ret = (Inner)0;
    ret.direction = arg0;
    ret.length_ = arg1;
    ret.flags = arg2;
    return ret;
}

Nested ConstructNested(Inner arg0, float arg1) {
    Nested ret = (Nested)0;
    ret.inner = arg0;
    ret.scale = arg1;
    return ret;
}

float2x2 GetMatsmallOnPayload(Payload obj) {
    return float2x2(obj.small_0, obj.small_1);
}

void SetMatsmallOnPayload(Payload obj, float2x2 mat) {
    obj.small_0 = mat[0];
    obj.small_1 = mat[1];
}

void SetMatVecsmallOnPayload(Payload obj, float2 vec, uint mat_idx) {
    switch(mat_idx) {
    case 0: { obj.small_0 = vec; break; }
    case 1: { obj.small_1 = vec; break; }
    }
}

void SetMatScalarsmallOnPayload(Payload obj, float scalar, uint mat_idx, uint vec_idx) {
    switch(mat_idx) {
    case 0: { obj.small_0[vec_idx] = scalar; break; }
    case 1: { obj.small_1[vec_idx] = scalar; break; }
    }
}

[numthreads(1, 1, 1)]
void ts_main(uint local_invocation_index_1 : SV_GroupIndex)
{
    if (local_invocation_index_1 == 0) {
        payload_.transform = (float4x4)0;
    }
    if (local_invocation_index_1 == 0) {
        payload_.normal_matrix = (float3x3)0;
    }
    if (local_invocation_index_1 == 0) {
        payload_.small_0 = (float2)0;
    }
    if (local_invocation_index_1 == 0) {
        payload_.small_1 = (float2)0;
    }
    if (local_invocation_index_1 == 0) {
        payload_.tall = (float2x3)0;
    }
    if (local_invocation_index_1 == 0) {
        payload_.direction = (float3)0;
    }
    if (local_invocation_index_1 == 0) {
        payload_.length_ = (float)0;
    }
    if (local_invocation_index_1 == 0) {
        payload_.nested.inner.direction = (float3)0;
    }
    if (local_invocation_index_1 == 0) {
        payload_.nested.inner.length_ = (float)0;
    }
    if (local_invocation_index_1 == 0) {
        payload_.nested.inner.flags = (uint2)0;
    }
    if (local_invocation_index_1 == 0) {
        payload_.nested.scale = (float)0;
    }
    [loop]
    for (uint zero_flat_index = local_invocation_index_1; zero_flat_index < 3u; zero_flat_index += 1u) {
        uint zero_index = zero_flat_index;
        payload_.items[zero_index].direction = (float3)0;
    }
    [loop]
    for (uint zero_flat_index_1 = local_invocation_index_1; zero_flat_index_1 < 3u; zero_flat_index_1 += 1u) {
        uint zero_index = zero_flat_index_1;
        payload_.items[zero_index].length_ = (float)0;
    }
    [loop]
    for (uint zero_flat_index_2 = local_invocation_index_1; zero_flat_index_2 < 3u; zero_flat_index_2 += 1u) {
        uint zero_index = zero_flat_index_2;
        payload_.items[zero_index].flags = (uint2)0;
    }
    [loop]
    for (uint zero_flat_index_3 = local_invocation_index_1; zero_flat_index_3 < 2u; zero_flat_index_3 += 1u) {
        uint zero_index_1 = zero_flat_index_3;
        payload_.offsets[zero_index_1] = (float3)0;
    }
    GroupMemoryBarrierWithGroupSync();
    uint i = 0u;

    payload_.transform = float4x4((1.0).xxxx, (2.0).xxxx, (3.0).xxxx, (4.0).xxxx);
    payload_.normal_matrix._m10_m11_m12 = float3(1.0, 2.0, 3.0);
    payload_.small_0.y = 5.0;
    payload_.tall = float2x3((1.0).xxx, (2.0).xxx);
    payload_.direction = float3(0.0, 1.0, 0.0);
    payload_.length_ = 2.0;
    const Nested value = ConstructNested(ConstructInner((1.0).xxx, 3.0, uint2(1u, 2u)), 4.0);
    payload_.nested.inner.direction = value.inner.direction;
    payload_.nested.inner.length_ = value.inner.length_;
    payload_.nested.inner.flags = value.inner.flags;
    payload_.nested.scale = value.scale;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e68 = i;
            i = (_e68 + 1u);
        }
        loop_init = false;
        uint _e52 = i;
        if ((_e52 < 3u)) {
        } else {
            break;
        }
        {
            uint _e57 = i;
            uint _e59 = i;
            uint _e62 = i;
            uint _e63 = i;
            const Inner value_1 = ConstructInner((float(_e59)).xxx, 1.0, uint2(_e62, _e63));
            payload_.items[min(uint(_e57), 2u)].direction = value_1.direction;
            payload_.items[min(uint(_e57), 2u)].length_ = value_1.length_;
            payload_.items[min(uint(_e57), 2u)].flags = value_1.flags;
        }
    }
    payload_.offsets[1] = (0.5).xxx;
    uint3 grid = uint3(1u, 1u, 1u);
    if (any(grid > 256u) || grid.x > 1024u / max(grid.y, 1u) / max(grid.z, 1u)) {
        grid = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid.x, grid.y, grid.z, payload_);
}

VertexOutput ConstructVertexOutput(float4 arg0, float3 arg1) {
    VertexOutput ret = (VertexOutput)0;
    ret.position = arg0;
    ret.normal = arg1;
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
    uint i_1 = 0u;
    uint zero_init_index = (uint)0;

    uint _e72 = min(3u, 3u);
    uint _e73 = min(1u, 1u);
    bool _e77 = ((_e72 == 0u) || (_e73 == 0u));
    uint _e78 = (_e77 ? 0u : _e72);
    uint _e79 = (_e77 ? 0u : _e73);
    SetMeshOutputCounts(_e78, _e79);
    if (local_invocation_index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; }
    zero_init_index = local_invocation_index;
    uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e86 = zero_init_index;
            zero_init_index = (_e86 + 1u);
        }
        loop_init_1 = false;
        uint _e83 = zero_init_index;
        if ((_e83 < _e78)) {
        } else {
            break;
        }
        uint index = _e83;
        const VertexOutput value_2 = ZeroValueVertexOutput();
        vertices_[index].normal = value_2.normal;
        vertices_[index].position = value_2.position;
    }
    if ((local_invocation_index < _e79)) {
        uint index_1 = local_invocation_index;
        triangleIndices[index_1] = ZeroValueuint3();
    }
    GroupMemoryBarrierWithGroupSync();
    uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e63 = i_1;
            i_1 = (_e63 + 1u);
        }
        loop_init_2 = false;
        uint _e4 = i_1;
        if ((_e4 < 3u)) {
        } else {
            break;
        }
        {
            uint _e9 = i_1;
            Inner item;
            item.direction = payload_1.items[min(uint(_e9), 2u)].direction;
            item.length_ = payload_1.items[min(uint(_e9), 2u)].length_;
            item.flags = payload_1.items[min(uint(_e9), 2u)].flags;
            uint _e17 = i_1;
            float3 _e21 = payload_1.offsets[min(uint((_e17 & 1u)), 1u)];
            float3 _e25 = payload_1.direction;
            float _e28 = payload_1.length_;
            float3 _e35 = payload_1.nested.inner.direction;
            float _e39 = payload_1.nested.scale;
            float3 position_1 = ((((item.direction * item.length_) + _e21) + (_e25 * _e28)) + (_e35 * _e39));
            uint _e42 = i_1;
            float4x4 _e45 = payload_1.transform;
            float _e50 = payload_1.small_0.y;
            float3x3 _e55 = payload_1.normal_matrix;
            float3 _e59 = payload_1.tall._m00_m01_m02;
            if ((_e42 < _e78)) {
                uint index_2 = _e42;
                const VertexOutput value_3 = ConstructVertexOutput(mul(float4(position_1, _e50), _e45), mul(_e59, _e55));
                vertices_[index_2].normal = value_3.normal;
                vertices_[index_2].position = value_3.position;
            }
        }
    }
    if ((0u < _e79)) {
        uint index_3 = 0u;
        triangleIndices[index_3] = min(uint3(0u, 1u, 2u), ((_e78 - 1u)).xxx);
    }
    return;
}
