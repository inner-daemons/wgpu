///////////////////////////////////
// Entry point: "ts_main" (task) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;

struct _5
{
    vec4 _m0;
};

struct _50
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT uint _8;

void main()
{
    uvec2 _37 = uvec2(4294967295u);
    if (gl_LocalInvocationIndex == 0u)
    {
        _8 = 0u;
    }
    barrier();
    for (;;)
    {
        if (all(equal(uvec2(0u), _37)))
        {
            break;
        }
        _37 -= uvec2(uint(_37.y == 0u), 1u);
        continue;
    }
    _50 _51;
    umulExtended(1u, 1u, _51._m1, _51._m0);
    _50 _54;
    umulExtended(_51._m0, 1u, _54._m1, _54._m0);
    bool _67 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_51._m1 > 0u)) || (_54._m1 > 0u)) || (_54._m0 > 1024u);
    EmitMeshTasksEXT(_67 ? 0u : 1u, _67 ? 0u : 1u, _67 ? 0u : 1u);
}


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
};

struct _50
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT uint _8;

void main()
{
    uvec2 _93 = uvec2(4294967295u);
    uvec2 _115 = uvec2(4294967295u);
    for (;;)
    {
        if (all(equal(uvec2(0u), _93)))
        {
            break;
        }
        _93 -= uvec2(uint(_93.y == 0u), 1u);
        continue;
    }
    uint _104 = min(3u, 3u);
    uint _105 = min(1u, 1u);
    bool _108 = (_104 == 0u) || (_105 == 0u);
    uint _109 = _108 ? 0u : _104;
    uint _110 = _108 ? 0u : _105;
    SetMeshOutputsEXT(_109, _110);
    uint _85 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _115)))
        {
            break;
        }
        _115 -= uvec2(uint(_115.y == 0u), 1u);
        if (!(_85 < _109))
        {
            break;
        }
        gl_MeshVerticesEXT[_85].gl_Position = _5(vec4(0.0))._m0;
        _85++;
        continue;
    }
    if (gl_LocalInvocationIndex < _110)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
}

