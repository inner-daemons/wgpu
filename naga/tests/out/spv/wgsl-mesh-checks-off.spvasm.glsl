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

struct _6
{
    vec4 _m0;
    vec4 _m1;
};

struct _8
{
    bool _m0;
    vec4 _m1;
};

struct _9
{
    vec4 _m0;
};

struct _39
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT _5 _14;

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        _14 = _5(vec4(0.0));
    }
    barrier();
    _14._m0 = vec4(1.0, 1.0, 0.0, 1.0);
    _39 _40;
    umulExtended(1u, 1u, _40._m1, _40._m0);
    _39 _43;
    umulExtended(_40._m0, 1u, _43._m1, _43._m0);
    bool _56 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_40._m1 > 0u)) || (_43._m1 > 0u)) || (_43._m0 > 1024u);
    EmitMeshTasksEXT(_56 ? 0u : 1u, _56 ? 0u : 1u, _56 ? 0u : 1u);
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

struct _6
{
    vec4 _m0;
    vec4 _m1;
};

struct _8
{
    bool _m0;
    vec4 _m1;
};

struct _9
{
    vec4 _m0;
};

struct _39
{
    uint _m0;
    uint _m1;
};

const vec4 _83[3] = vec4[](vec4(0.0, 1.0, 0.0, 1.0), vec4(-1.0, -1.0, 0.0, 1.0), vec4(1.0, -1.0, 0.0, 1.0));
const vec4 _86[3] = vec4[](vec4(0.0, 1.0, 0.0, 1.0), vec4(0.0, 0.0, 1.0, 1.0), vec4(1.0, 0.0, 0.0, 1.0));

layout(location = 0) out vec4 _64[3];
layout(location = 1) perprimitiveEXT out vec4 _74[1];
taskPayloadSharedEXT _5 _14;

void main()
{
    uint _91 = 0u;
    uvec2 _104 = uvec2(4294967295u);
    SetMeshOutputsEXT(3u, 1u);
    for (;;)
    {
        if (all(equal(uvec2(0u), _104)))
        {
            break;
        }
        _104 -= uvec2(uint(_104.y == 0u), 1u);
        if (!(_91 < 3u))
        {
            break;
        }
        _6 _135 = _6(_83[_91], _86[_91] * _14._m0);
        gl_MeshVerticesEXT[_91].gl_Position = _135._m0;
        _64[_91] = _135._m1;
        _91++;
        continue;
    }
    gl_PrimitiveTriangleIndicesEXT[0u] = uvec3(0u, 1u, 2u);
    gl_MeshPrimitivesEXT[0u].gl_CullPrimitiveEXT = _8(false, vec4(1.0, 0.0, 1.0, 1.0))._m0;
    _74[0u] = _8(false, vec4(1.0, 0.0, 1.0, 1.0))._m1;
}


///////////////////////////////////
// Entry point: "fs_main" (frag) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require

struct _5
{
    vec4 _m0;
};

struct _6
{
    vec4 _m0;
    vec4 _m1;
};

struct _8
{
    bool _m0;
    vec4 _m1;
};

struct _9
{
    vec4 _m0;
};

struct _39
{
    uint _m0;
    uint _m1;
};

layout(location = 0) in vec4 _155;
layout(location = 1) perprimitiveEXT in vec4 _158;
layout(location = 0) out vec4 _160;

void main()
{
    _160 = _6(gl_FragCoord, _155)._m1 * _9(_158)._m0;
}

