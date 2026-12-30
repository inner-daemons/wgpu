///////////////////////////////////
// Entry point: "ms_main" (mesh) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 32, local_size_y = 2, local_size_z = 1) in;
layout(max_vertices = 64, max_primitives = 102, triangles) out;

struct _7
{
    vec4 _m0;
};

void main()
{
    uvec2 _62 = uvec2(4294967295u);
    uint _37 = min(64u, 64u);
    uint _38 = min(100u, 102u);
    bool _42 = (_37 == 0u) || (_38 == 0u);
    uint _43 = _42 ? 0u : _37;
    uint _44 = _42 ? 0u : _38;
    SetMeshOutputsEXT(_43, _44);
    if (gl_LocalInvocationIndex < _43)
    {
        gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_Position = _7(vec4(0.0))._m0;
    }
    uint _33 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _62)))
        {
            break;
        }
        _62 -= uvec2(uint(_62.y == 0u), 1u);
        if (!(_33 < _44))
        {
            break;
        }
        gl_PrimitiveTriangleIndicesEXT[_33] = uvec3(0u);
        _33 += 64u;
        continue;
    }
    barrier();
    if (gl_LocalInvocationIndex < 64u)
    {
        if (gl_LocalInvocationIndex < _43)
        {
            gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_Position = _7(vec4(1.0))._m0;
        }
        return;
    }
    else
    {
        return;
    }
}


////////////////////////////////////////////////
// Entry point: "ms_constant_vertices" (mesh) //
////////////////////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 32, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 100, triangles) out;

struct _7
{
    vec4 _m0;
};

void main()
{
    uvec2 _123 = uvec2(4294967295u);
    uint _107 = min(3u, 3u);
    uint _108 = min(1u, 100u);
    bool _111 = (_107 == 0u) || (_108 == 0u);
    uint _112 = _111 ? 0u : _107;
    uint _113 = _111 ? 0u : _108;
    SetMeshOutputsEXT(_112, _113);
    if (gl_LocalInvocationIndex < _112)
    {
        gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_Position = _7(vec4(0.0))._m0;
    }
    uint _104 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _123)))
        {
            break;
        }
        _123 -= uvec2(uint(_123.y == 0u), 1u);
        if (!(_104 < _113))
        {
            break;
        }
        gl_PrimitiveTriangleIndicesEXT[_104] = uvec3(0u);
        _104 += 32u;
        continue;
    }
    barrier();
}

