///////////////////////////////////
// Entry point: "ts_main" (task) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
#extension GL_KHR_shader_subgroup_basic : require
#extension GL_KHR_shader_subgroup_arithmetic : require
layout(local_size_x = 16, local_size_y = 1, local_size_z = 1) in;

struct _6
{
    uint _m0;
    uint _m1[4];
};

struct _9
{
    vec4 _m0;
};

struct _83
{
    uint _m0;
    uint _m1;
};

layout(set = 0, binding = 1, std430) buffer _24_23
{
    uint _m0[];
} _23;

taskPayloadSharedEXT _6 _14;
shared uint _16;

uint _26(uint _27, uint _28)
{
    return _27 / ((_28 == 0u) ? 1u : _28);
}

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        _14 = _6(0u, uint[](0u, 0u, 0u, 0u));
        _16 = 0u;
    }
    barrier();
    if (_23._m0[gl_LocalInvocationIndex] > 3u)
    {
        uint _63 = atomicAdd(_16, 1u);
    }
    uint _66 = subgroupAdd(gl_LocalInvocationIndex);
    if (gl_SubgroupInvocationID == 0u)
    {
        _14._m1[_26(gl_LocalInvocationIndex, 4u)] = _66;
    }
    memoryBarrierBuffer();
    barrier();
    barrier();
    barrier();
    uint _75 = atomicAdd(_16, 0u);
    barrier();
    if (gl_LocalInvocationIndex == 0u)
    {
        _14._m0 = _75;
        _23._m0[_75] = _66;
    }
    _83 _84;
    umulExtended(_75, 1u, _84._m1, _84._m0);
    _83 _87;
    umulExtended(_84._m0, 1u, _87._m1, _87._m0);
    bool _100 = (((((_75 > 256u) || (1u > 256u)) || (1u > 256u)) || (_84._m1 > 0u)) || (_87._m1 > 0u)) || (_87._m0 > 1024u);
    EmitMeshTasksEXT(_100 ? 0u : _75, _100 ? 0u : 1u, _100 ? 0u : 1u);
}


///////////////////////////////////
// Entry point: "ms_main" (mesh) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
#extension GL_KHR_shader_subgroup_arithmetic : require
layout(local_size_x = 16, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 16, max_primitives = 8, triangles) out;

struct _6
{
    uint _m0;
    uint _m1[4];
};

struct _9
{
    vec4 _m0;
};

struct _83
{
    uint _m0;
    uint _m1;
};

layout(set = 0, binding = 0, std430) buffer _21_20
{
    uint _m0;
} _20;

layout(set = 0, binding = 1, std430) buffer _24_23
{
    uint _m0[];
} _23;

taskPayloadSharedEXT _6 _14;
shared vec4 _18[16];

uint _26(uint _27, uint _28)
{
    return _27 / ((_28 == 0u) ? 1u : _28);
}

uint _104(uint _105, uint _106)
{
    return _105 % ((_106 == 0u) ? 1u : _106);
}

void main()
{
    uint _129 = 0u;
    if (gl_LocalInvocationIndex == 0u)
    {
        _18 = vec4[](vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0));
    }
    barrier();
    _18[gl_LocalInvocationIndex] = vec4(float(gl_LocalInvocationIndex), float(_14._m1[_26(gl_LocalInvocationIndex, 4u)]), 0.0, 1.0);
    uint _146 = subgroupMax(gl_LocalInvocationIndex);
    uint _147 = atomicMax(_20._m0, _146);
    barrier();
    uint _150 = _14._m0;
    uint _151 = min(16u, 16u);
    uint _152 = min(_150, 8u);
    bool _155 = (_151 == 0u) || (_152 == 0u);
    uint _156 = _155 ? 0u : _151;
    uint _157 = _155 ? 0u : _152;
    SetMeshOutputsEXT(_156, _157);
    if (gl_LocalInvocationIndex < _156)
    {
        gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_Position = _9(vec4(0.0))._m0;
    }
    if (gl_LocalInvocationIndex < _157)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    if (gl_LocalInvocationIndex < _156)
    {
        gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_Position = _9(_18[gl_LocalInvocationIndex] + _18[_104(gl_LocalInvocationIndex + 1u, 16u)])._m0;
    }
    if (gl_LocalInvocationIndex < _14._m0)
    {
        if (gl_LocalInvocationIndex < _157)
        {
            gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = min(uvec3(gl_LocalInvocationIndex, gl_LocalInvocationIndex + 1u, _104(_147, 16u)), uvec3(_156 - 1u));
        }
        _23._m0[gl_LocalInvocationIndex] = _146;
        return;
    }
    else
    {
        return;
    }
}

