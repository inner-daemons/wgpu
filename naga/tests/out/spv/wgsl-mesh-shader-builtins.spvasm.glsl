///////////////////////////////////
// Entry point: "ms_cull" (mesh) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

struct _5
{
    vec4 _m0;
};

struct _7
{
    bool _m0;
};

struct _9
{
    uint _m0;
};

struct _10
{
    uint _m0;
    bool _m1;
};

void main()
{
    uvec2 _69 = uvec2(4294967295u);
    uint _52 = min(3u, 3u);
    uint _53 = min(1u, 1u);
    bool _56 = (_52 == 0u) || (_53 == 0u);
    uint _57 = _56 ? 0u : _52;
    uint _58 = _56 ? 0u : _53;
    SetMeshOutputsEXT(_57, _58);
    uint _48 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _69)))
        {
            break;
        }
        _69 -= uvec2(uint(_69.y == 0u), 1u);
        if (!(_48 < _57))
        {
            break;
        }
        gl_MeshVerticesEXT[_48].gl_Position = _5(vec4(0.0))._m0;
        _48++;
        continue;
    }
    if (gl_LocalInvocationIndex < _58)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
        gl_MeshPrimitivesEXT[gl_LocalInvocationIndex].gl_CullPrimitiveEXT = _7(false)._m0;
    }
    barrier();
    if (0u < _57)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _5(vec4(0.0, 1.0, 0.0, 1.0))._m0;
    }
    if (1u < _57)
    {
        gl_MeshVerticesEXT[1u].gl_Position = _5(vec4(-1.0, -1.0, 0.0, 1.0))._m0;
    }
    if (2u < _57)
    {
        gl_MeshVerticesEXT[2u].gl_Position = _5(vec4(1.0, -1.0, 0.0, 1.0))._m0;
    }
    if (0u < _58)
    {
        gl_PrimitiveTriangleIndicesEXT[0u] = min(uvec3(0u, 1u, 2u), uvec3(_57 - 1u));
    }
    if (0u < _58)
    {
        gl_MeshPrimitivesEXT[0u].gl_CullPrimitiveEXT = _7(true)._m0;
    }
}


////////////////////////////////////
// Entry point: "ms_index" (mesh) //
////////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

struct _5
{
    vec4 _m0;
};

struct _7
{
    bool _m0;
};

struct _9
{
    uint _m0;
};

struct _10
{
    uint _m0;
    bool _m1;
};

void main()
{
    uvec2 _157 = uvec2(4294967295u);
    uint _146 = min(3u, 3u);
    uint _147 = min(1u, 1u);
    bool _150 = (_146 == 0u) || (_147 == 0u);
    uint _151 = _150 ? 0u : _146;
    uint _152 = _150 ? 0u : _147;
    SetMeshOutputsEXT(_151, _152);
    uint _143 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _157)))
        {
            break;
        }
        _157 -= uvec2(uint(_157.y == 0u), 1u);
        if (!(_143 < _151))
        {
            break;
        }
        gl_MeshVerticesEXT[_143].gl_Position = _5(vec4(0.0))._m0;
        _143++;
        continue;
    }
    if (gl_LocalInvocationIndex < _152)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
        gl_MeshPrimitivesEXT[gl_LocalInvocationIndex].gl_PrimitiveID = _9(0u)._m0;
    }
    barrier();
    if (0u < _151)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _5(vec4(0.0, 1.0, 0.0, 1.0))._m0;
    }
    if (1u < _151)
    {
        gl_MeshVerticesEXT[1u].gl_Position = _5(vec4(-1.0, -1.0, 0.0, 1.0))._m0;
    }
    if (2u < _151)
    {
        gl_MeshVerticesEXT[2u].gl_Position = _5(vec4(1.0, -1.0, 0.0, 1.0))._m0;
    }
    if (0u < _152)
    {
        gl_PrimitiveTriangleIndicesEXT[0u] = min(uvec3(0u, 1u, 2u), uvec3(_151 - 1u));
    }
    if (0u < _152)
    {
        gl_MeshPrimitivesEXT[0u].gl_PrimitiveID = _9(7u)._m0;
    }
}


///////////////////////////////////
// Entry point: "ms_both" (mesh) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

struct _5
{
    vec4 _m0;
};

struct _7
{
    bool _m0;
};

struct _9
{
    uint _m0;
};

struct _10
{
    uint _m0;
    bool _m1;
};

void main()
{
    uvec2 _242 = uvec2(4294967295u);
    uint _231 = min(3u, 3u);
    uint _232 = min(1u, 1u);
    bool _235 = (_231 == 0u) || (_232 == 0u);
    uint _236 = _235 ? 0u : _231;
    uint _237 = _235 ? 0u : _232;
    SetMeshOutputsEXT(_236, _237);
    uint _228 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _242)))
        {
            break;
        }
        _242 -= uvec2(uint(_242.y == 0u), 1u);
        if (!(_228 < _236))
        {
            break;
        }
        gl_MeshVerticesEXT[_228].gl_Position = _5(vec4(0.0))._m0;
        _228++;
        continue;
    }
    if (gl_LocalInvocationIndex < _237)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
        gl_MeshPrimitivesEXT[gl_LocalInvocationIndex].gl_PrimitiveID = _10(0u, false)._m0;
        gl_MeshPrimitivesEXT[gl_LocalInvocationIndex].gl_CullPrimitiveEXT = _10(0u, false)._m1;
    }
    barrier();
    if (0u < _236)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _5(vec4(0.0, 1.0, 0.0, 1.0))._m0;
    }
    if (1u < _236)
    {
        gl_MeshVerticesEXT[1u].gl_Position = _5(vec4(-1.0, -1.0, 0.0, 1.0))._m0;
    }
    if (2u < _236)
    {
        gl_MeshVerticesEXT[2u].gl_Position = _5(vec4(1.0, -1.0, 0.0, 1.0))._m0;
    }
    if (0u < _237)
    {
        gl_PrimitiveTriangleIndicesEXT[0u] = min(uvec3(0u, 1u, 2u), uvec3(_236 - 1u));
    }
    if (0u < _237)
    {
        gl_MeshPrimitivesEXT[0u].gl_PrimitiveID = _10(7u, false)._m0;
        gl_MeshPrimitivesEXT[0u].gl_CullPrimitiveEXT = _10(7u, false)._m1;
    }
}

