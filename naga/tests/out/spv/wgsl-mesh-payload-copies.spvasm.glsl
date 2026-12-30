///////////////////////////////////
// Entry point: "ts_main" (task) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;

struct _6
{
    vec3 _m0;
    vec2 _m1;
};

struct _8
{
    _6 _m0;
    mat3 _m1;
};

struct _17
{
    vec3 _m0[4];
    _6 _m1[2];
    _8 _m2;
    mat4 _m3[2];
};

struct _18
{
    vec4 _m0;
};

struct _109
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT _17 _20;

float _24(_17 _23)
{
    return ((_23._m0[1].x + _23._m1[1]._m1.y) + _23._m2._m1[2].z) + _23._m3[1][2].w;
}

void main()
{
    _17 _51 = _17(vec3[](vec3(0.0), vec3(0.0), vec3(0.0), vec3(0.0)), _6[](_6(vec3(0.0), vec2(0.0)), _6(vec3(0.0), vec2(0.0))), _8(_6(vec3(0.0), vec2(0.0)), mat3(vec3(0.0), vec3(0.0), vec3(0.0))), mat4[](mat4(vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0)), mat4(vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0))));
    if (gl_LocalInvocationIndex == 0u)
    {
        _20 = _17(vec3[](vec3(0.0), vec3(0.0), vec3(0.0), vec3(0.0)), _6[](_6(vec3(0.0), vec2(0.0)), _6(vec3(0.0), vec2(0.0))), _8(_6(vec3(0.0), vec2(0.0)), mat3(vec3(0.0), vec3(0.0), vec3(0.0))), mat4[](mat4(vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0)), mat4(vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0))));
    }
    barrier();
    _51 = _20;
    _51._m0[2u] = vec3(1.0);
    _20 = _51;
    _20 = _17(_51._m0, _51._m1, _51._m2, _51._m3);
    _17 _84 = _20;
    _20._m1[1u] = _84._m1[0];
    _20._m2._m0 = _20._m1[1u];
    _20._m3[0u] = _84._m3[1];
    _20._m0[0u].x = _24(_20) + _24(_84);
    _109 _110;
    umulExtended(1u, 1u, _110._m1, _110._m0);
    _109 _113;
    umulExtended(_110._m0, 1u, _113._m1, _113._m0);
    bool _126 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_110._m1 > 0u)) || (_113._m1 > 0u)) || (_113._m0 > 1024u);
    EmitMeshTasksEXT(_126 ? 0u : 1u, _126 ? 0u : 1u, _126 ? 0u : 1u);
}


///////////////////////////////////
// Entry point: "ms_main" (mesh) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

struct _6
{
    vec3 _m0;
    vec2 _m1;
};

struct _8
{
    _6 _m0;
    mat3 _m1;
};

struct _17
{
    vec3 _m0[4];
    _6 _m1[2];
    _8 _m2;
    mat4 _m3[2];
};

struct _18
{
    vec4 _m0;
};

struct _109
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT _17 _20;

float _24(_17 _23)
{
    return ((_23._m0[1].x + _23._m1[1]._m1.y) + _23._m2._m1[2].z) + _23._m3[1][2].w;
}

void main()
{
    uvec2 _164 = uvec2(4294967295u);
    uint _147 = min(3u, 3u);
    uint _148 = min(1u, 1u);
    bool _151 = (_147 == 0u) || (_148 == 0u);
    uint _152 = _151 ? 0u : _147;
    uint _153 = _151 ? 0u : _148;
    SetMeshOutputsEXT(_152, _153);
    uint _143 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _164)))
        {
            break;
        }
        _164 -= uvec2(uint(_164.y == 0u), 1u);
        if (!(_143 < _152))
        {
            break;
        }
        gl_MeshVerticesEXT[_143].gl_Position = _18(vec4(0.0))._m0;
        _143++;
        continue;
    }
    if (gl_LocalInvocationIndex < _153)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    if (0u < _152)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _18(vec4(_20._m1[1u]._m0, _24(_20)))._m0;
    }
    if (1u < _152)
    {
        gl_MeshVerticesEXT[1u].gl_Position = _18(vec4(_24(_20)))._m0;
    }
}

