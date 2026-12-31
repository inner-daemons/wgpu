struct Camera {
    row_major float4x4 view_proj;
    float4 planes[6];
};

struct Meshlet {
    float3 center_;
    float radius;
    uint first_vertex;
    uint vertex_count;
    uint first_triangle;
    uint triangle_count;
};

struct Payload {
    uint ids[32];
};

struct V {
    float4 position : SV_Position;
    float3 normal : LOC0;
};

struct P {
    uint index : SV_PrimitiveID;
    nointerpolation uint meshlet : LOC1;
};

cbuffer cameras : register(b0) { Camera cameras[2]; }
ByteAddressBuffer meshlets : register(t1);
ByteAddressBuffer positions : register(t2);
ByteAddressBuffer normals : register(t3);
ByteAddressBuffer triangles : register(t4);
groupshared Payload payload_;
groupshared uint visible;

struct MeshVertexOutput_ms_main {
    float3 normal : LOC0;
    float4 position : SV_Position;
};

struct MeshPrimitiveOutput_ms_main {
    nointerpolation uint meshlet : LOC1;
    uint index : SV_PrimitiveID;
};

struct FragmentInput_fs_main {
    float3 normal_1 : LOC0;
    float4 position_1 : SV_Position;
};

struct FragmentInput_fs_debug {
    nointerpolation uint meshlet_1 : LOC1;
    uint index_1 : SV_PrimitiveID;
};

bool is_visible(Meshlet m)
{
    uint eye = 0u;
    bool inside = (bool)0;
    uint p_1 = (uint)0;
    bool local_1 = (bool)0;

    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e39 = eye;
            eye = (_e39 + 1u);
        }
        loop_init = false;
        uint _e3 = eye;
        if ((_e3 < 2u)) {
        } else {
            break;
        }
        {
            inside = true;
            p_1 = 0u;
            uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
            bool loop_init_1 = true;
            while(true) {
                if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
                loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
                if (!loop_init_1) {
                    uint _e34 = p_1;
                    p_1 = (_e34 + 1u);
                }
                loop_init_1 = false;
                uint _e10 = p_1;
                if ((_e10 < 6u)) {
                } else {
                    break;
                }
                {
                    uint _e14 = eye;
                    uint _e17 = p_1;
                    float4 plane = cameras[_e14].planes[_e17];
                    bool _e20 = inside;
                    if (_e20) {
                        local_1 = ((dot(plane.xyz, m.center_) + plane.w) > -(m.radius));
                    } else {
                        local_1 = false;
                    }
                    bool _e32 = local_1;
                    inside = _e32;
                }
            }
            bool _e36 = inside;
            if (_e36) {
                return true;
            }
        }
    }
    return false;
}

uint NagaBufferLength(ByteAddressBuffer buffer)
{
    uint ret;
    buffer.GetDimensions(ret);
    return ret;
}

Meshlet ConstructMeshlet(float3 arg0, float arg1, uint arg2, uint arg3, uint arg4, uint arg5) {
    Meshlet ret = (Meshlet)0;
    ret.center_ = arg0;
    ret.radius = arg1;
    ret.first_vertex = arg2;
    ret.vertex_count = arg3;
    ret.first_triangle = arg4;
    ret.triangle_count = arg5;
    return ret;
}

[numthreads(32, 1, 1)]
void ts_main(uint3 group : SV_GroupID, uint i : SV_GroupIndex)
{
    [loop]
    for (uint zero_flat_index = i; zero_flat_index < 32u; zero_flat_index += 32u) {
        uint zero_index = zero_flat_index;
        payload_.ids[zero_index] = (uint)0;
    }
    if (i == 0) {
        visible = (uint)0;
    }
    GroupMemoryBarrierWithGroupSync();
    bool local = (bool)0;

    uint id = ((group.x * 32u) + i);
    if ((id < ((NagaBufferLength(meshlets) - 0) / 32))) {
        Meshlet _e13 = ConstructMeshlet(asfloat(meshlets.Load3(id*32+0)), asfloat(meshlets.Load(id*32+12)), asuint(meshlets.Load(id*32+16)), asuint(meshlets.Load(id*32+20)), asuint(meshlets.Load(id*32+24)), asuint(meshlets.Load(id*32+28)));
        const bool _e14 = is_visible(_e13);
        local = _e14;
    } else {
        local = false;
    }
    bool _e16 = local;
    if (_e16) {
        uint _e21; InterlockedAdd(visible, 1u, _e21);
        payload_.ids[min(uint(_e21), 31u)] = id;
    }
    GroupMemoryBarrierWithGroupSync();
    uint _e24 = visible;
    GroupMemoryBarrierWithGroupSync();
    uint3 grid = uint3(_e24, 1u, 1u);
    if (any(grid > 256u) || grid.x > 1024u / max(grid.y, 1u) / max(grid.z, 1u)) {
        grid = uint3(0u, 0u, 0u);
    }
    DispatchMesh(grid.x, grid.y, grid.z, payload_);
}

V ConstructV(float4 arg0, float3 arg1) {
    V ret = (V)0;
    ret.position = arg0;
    ret.normal = arg1;
    return ret;
}

P ConstructP(uint arg0, uint arg1) {
    P ret = (P)0;
    ret.index = arg0;
    ret.meshlet = arg1;
    return ret;
}

V ZeroValueV() {
    return (V)0;
}

uint3 ZeroValueuint3() {
    return (uint3)0;
}

P ZeroValueP() {
    return (P)0;
}

[numthreads(64, 1, 1)]
[outputtopology("triangle")]
void ms_main(uint3 group_1 : SV_GroupID, uint i_1 : SV_GroupIndex, uint view : SV_ViewID, out indices uint3 triangleIndices[124], out vertices MeshVertexOutput_ms_main vertices_[64], out primitives MeshPrimitiveOutput_ms_main primitives_[124], in payload Payload payload_1)
{
    uint v = (uint)0;
    uint t = (uint)0;
    uint zero_init_index = (uint)0;

    uint id_1 = payload_1.ids[min(uint(group_1.x), 31u)];
    Meshlet m_1 = ConstructMeshlet(asfloat(meshlets.Load3(id_1*32+0)), asfloat(meshlets.Load(id_1*32+12)), asuint(meshlets.Load(id_1*32+16)), asuint(meshlets.Load(id_1*32+20)), asuint(meshlets.Load(id_1*32+24)), asuint(meshlets.Load(id_1*32+28)));
    uint _e56 = min(m_1.vertex_count, 64u);
    uint _e57 = min(m_1.triangle_count, 124u);
    bool _e61 = ((_e56 == 0u) || (_e57 == 0u));
    uint _e62 = (_e61 ? 0u : _e56);
    uint _e63 = (_e61 ? 0u : _e57);
    SetMeshOutputCounts(_e62, _e63);
    if (i_1 == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; primitives_[0] = (MeshPrimitiveOutput_ms_main)0; }
    if ((i_1 < _e62)) {
        uint index_2 = i_1;
        const V value = ZeroValueV();
        vertices_[index_2].normal = value.normal;
        vertices_[index_2].position = value.position;
    }
    zero_init_index = i_1;
    uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e73 = zero_init_index;
            zero_init_index = (_e73 + 64u);
        }
        loop_init_2 = false;
        uint _e69 = zero_init_index;
        if ((_e69 < _e63)) {
        } else {
            break;
        }
        uint index_3 = _e69;
        triangleIndices[index_3] = ZeroValueuint3();
        uint index_4 = _e69;
        const P value_1 = ZeroValueP();
        primitives_[index_4].meshlet = value_1.meshlet;
        primitives_[index_4].index = value_1.index;
    }
    GroupMemoryBarrierWithGroupSync();
    v = i_1;
    uint2 loop_bound_3 = uint2(4294967295u, 4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (all(loop_bound_3 == uint2(0u, 0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_3) {
            uint _e34 = v;
            v = (_e34 + 64u);
        }
        loop_init_3 = false;
        uint _e14 = v;
        if ((_e14 < m_1.vertex_count)) {
        } else {
            break;
        }
        {
            uint _e18 = v;
            uint n = (m_1.first_vertex + _e18);
            uint _e20 = v;
            float4x4 _e24 = cameras[view].view_proj;
            float4 _e27 = asfloat(positions.Load4(n*16));
            float4 _e31 = asfloat(normals.Load4(n*16));
            if ((_e20 < _e62)) {
                uint index_5 = _e20;
                const V value_2 = ConstructV(mul(_e27, _e24), _e31.xyz);
                vertices_[index_5].normal = value_2.normal;
                vertices_[index_5].position = value_2.position;
            }
        }
    }
    t = i_1;
    uint2 loop_bound_4 = uint2(4294967295u, 4294967295u);
    bool loop_init_4 = true;
    while(true) {
        if (all(loop_bound_4 == uint2(0u, 0u))) { break; }
        loop_bound_4 -= uint2(loop_bound_4.y == 0u, 1u);
        if (!loop_init_4) {
            uint _e51 = t;
            t = (_e51 + 64u);
        }
        loop_init_4 = false;
        uint _e38 = t;
        if ((_e38 < m_1.triangle_count)) {
        } else {
            break;
        }
        {
            uint _e41 = t;
            uint _e44 = t;
            uint3 _e47 = asuint(triangles.Load3((m_1.first_triangle + _e44)*16));
            if ((_e41 < _e63)) {
                uint index_6 = _e41;
                triangleIndices[index_6] = min(_e47, ((_e62 - 1u)).xxx);
            }
            uint _e48 = t;
            uint _e49 = t;
            if ((_e48 < _e63)) {
                uint index_7 = _e48;
                const P value_3 = ConstructP(_e49, id_1);
                primitives_[index_7].meshlet = value_3.meshlet;
                primitives_[index_7].index = value_3.index;
            }
        }
    }
    return;
}

float4 fs_main(FragmentInput_fs_main fragmentinput_fs_main) : SV_Target0
{
    V v_1 = { float4(fragmentinput_fs_main.position_1.xyz, 1.0 / fragmentinput_fs_main.position_1.w), fragmentinput_fs_main.normal_1 };
    return float4(((normalize(v_1.normal) * 0.5) + (0.5).xxx), 1.0);
}

float4 fs_debug(FragmentInput_fs_debug fragmentinput_fs_debug) : SV_Target0
{
    P p = { fragmentinput_fs_debug.index_1, fragmentinput_fs_debug.meshlet_1 };
    uint hash = (((p.meshlet * 124u) + p.index) * 2654435761u);
    uint _e9 = (hash | 4278190080u);
    return (float4(_e9 & 0xFF, _e9 >> 8 & 0xFF, _e9 >> 16 & 0xFF, _e9 >> 24) / 255.0);
}
