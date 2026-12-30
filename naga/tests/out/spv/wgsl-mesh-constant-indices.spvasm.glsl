#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

struct _5
{
    vec4 _m0;
};

void main()
{
    uvec2 _52 = uvec2(4294967295u);
    uint _34 = min(300u, 3u);
    uint _35 = min(300u, 1u);
    bool _39 = (_34 == 0u) || (_35 == 0u);
    uint _40 = _39 ? 0u : _34;
    uint _41 = _39 ? 0u : _35;
    SetMeshOutputsEXT(_40, _41);
    uint _30 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _52)))
        {
            break;
        }
        _52 -= uvec2(uint(_52.y == 0u), 1u);
        if (!(_30 < _40))
        {
            break;
        }
        gl_MeshVerticesEXT[_30].gl_Position = _5(vec4(0.0))._m0;
        _30++;
        continue;
    }
    if (gl_LocalInvocationIndex < _41)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    uvec3 _80 = uvec3(_40 - 1u);
    if (300u < _40)
    {
        gl_MeshVerticesEXT[300u].gl_Position = _5(vec4(0.0))._m0;
    }
    if (300u < _41)
    {
        gl_PrimitiveTriangleIndicesEXT[300u] = min(uvec3(0u), _80);
    }
    if (0u < _41)
    {
        gl_PrimitiveTriangleIndicesEXT[0u] = min(uvec3(999u), _80);
    }
}

