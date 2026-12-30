///////////////////////////////////
// Entry point: "ms_main" (mesh) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

struct _5
{
    vec4 _m0;
    vec4 _m1;
};

struct _9
{
    uint _m0;
    vec4 _m1;
    uint _m2;
    ivec2 _m3;
};

layout(location = 0) out vec4 _20[3];
layout(location = 1) perprimitiveEXT out vec4 _31[1];
layout(location = 2) perprimitiveEXT out uint _34[1];
layout(location = 3) perprimitiveEXT out ivec2 _37[1];

void main()
{
    uvec2 _87 = uvec2(4294967295u);
    uint _69 = min(3u, 3u);
    uint _70 = min(1u, 1u);
    bool _74 = (_69 == 0u) || (_70 == 0u);
    uint _75 = _74 ? 0u : _69;
    uint _76 = _74 ? 0u : _70;
    SetMeshOutputsEXT(_75, _76);
    uint _65 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _87)))
        {
            break;
        }
        _87 -= uvec2(uint(_87.y == 0u), 1u);
        if (!(_65 < _75))
        {
            break;
        }
        gl_MeshVerticesEXT[_65].gl_Position = _5(vec4(0.0), vec4(0.0))._m0;
        _20[_65] = _5(vec4(0.0), vec4(0.0))._m1;
        _65++;
        continue;
    }
    if (gl_LocalInvocationIndex < _76)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
        gl_MeshPrimitivesEXT[gl_LocalInvocationIndex].gl_PrimitiveID = _9(0u, vec4(0.0), 0u, ivec2(0))._m0;
        _31[gl_LocalInvocationIndex] = _9(0u, vec4(0.0), 0u, ivec2(0))._m1;
        _34[gl_LocalInvocationIndex] = _9(0u, vec4(0.0), 0u, ivec2(0))._m2;
        _37[gl_LocalInvocationIndex] = _9(0u, vec4(0.0), 0u, ivec2(0))._m3;
    }
    barrier();
    if (0u < _75)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _5(vec4(0.0, 1.0, 0.0, 1.0), vec4(1.0))._m0;
        _20[0u] = _5(vec4(0.0, 1.0, 0.0, 1.0), vec4(1.0))._m1;
    }
    if (1u < _75)
    {
        gl_MeshVerticesEXT[1u].gl_Position = _5(vec4(-1.0, -1.0, 0.0, 1.0), vec4(1.0))._m0;
        _20[1u] = _5(vec4(-1.0, -1.0, 0.0, 1.0), vec4(1.0))._m1;
    }
    if (2u < _75)
    {
        gl_MeshVerticesEXT[2u].gl_Position = _5(vec4(1.0, -1.0, 0.0, 1.0), vec4(1.0))._m0;
        _20[2u] = _5(vec4(1.0, -1.0, 0.0, 1.0), vec4(1.0))._m1;
    }
    if (0u < _76)
    {
        gl_PrimitiveTriangleIndicesEXT[0u] = min(uvec3(0u, 1u, 2u), uvec3(_75 - 1u));
    }
    if (0u < _76)
    {
        gl_MeshPrimitivesEXT[0u].gl_PrimitiveID = _9(5u, vec4(0.5), 3u, ivec2(-1, 1))._m0;
        _31[0u] = _9(5u, vec4(0.5), 3u, ivec2(-1, 1))._m1;
        _34[0u] = _9(5u, vec4(0.5), 3u, ivec2(-1, 1))._m2;
        _37[0u] = _9(5u, vec4(0.5), 3u, ivec2(-1, 1))._m3;
    }
}


////////////////////////////////////////
// Entry point: "fs_structure" (frag) //
////////////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require

struct _5
{
    vec4 _m0;
    vec4 _m1;
};

struct _9
{
    uint _m0;
    vec4 _m1;
    uint _m2;
    ivec2 _m3;
};

layout(location = 0) in vec4 _169;
layout(location = 1) perprimitiveEXT in vec4 _174;
layout(location = 2) flat perprimitiveEXT in uint _176;
layout(location = 3) flat perprimitiveEXT in ivec2 _178;
layout(location = 0) out vec4 _181;

void main()
{
    _9 _171 = _9(uint(gl_PrimitiveID), _174, _176, _178);
    _181 = (_5(gl_FragCoord, _169)._m1 * _171._m1) * (float(_171._m0 + _171._m2) + float(_171._m3.x));
}


/////////////////////////////////////////
// Entry point: "fs_parameters" (frag) //
/////////////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require

struct _5
{
    vec4 _m0;
    vec4 _m1;
};

struct _9
{
    uint _m0;
    vec4 _m1;
    uint _m2;
    ivec2 _m3;
};

layout(location = 1) perprimitiveEXT in vec4 _197;
layout(location = 2) flat perprimitiveEXT in uint _199;
layout(location = 0) out vec4 _203;

void main()
{
    _203 = _197 * float(_199 + uint(gl_PrimitiveID));
}

