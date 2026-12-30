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
    uvec2 _48 = uvec2(4294967295u);
    uint _30 = min(0u, 3u);
    uint _31 = min(0u, 1u);
    bool _35 = (_30 == 0u) || (_31 == 0u);
    uint _36 = _35 ? 0u : _30;
    uint _37 = _35 ? 0u : _31;
    SetMeshOutputsEXT(_36, _37);
    uint _26 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _48)))
        {
            break;
        }
        _48 -= uvec2(uint(_48.y == 0u), 1u);
        if (!(_26 < _36))
        {
            break;
        }
        gl_MeshVerticesEXT[_26].gl_Position = _5(vec4(0.0))._m0;
        _26++;
        continue;
    }
    if (gl_LocalInvocationIndex < _37)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
}

