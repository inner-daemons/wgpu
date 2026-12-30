///////////////////////////////////
// Entry point: "ts_main" (task) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;

struct _7
{
    vec3 _m0;
    float _m1;
    uvec2 _m2;
};

struct _8
{
    _7 _m0;
    float _m1;
};

struct _19
{
    mat4 _m0;
    mat3 _m1;
    mat2 _m2;
    mat2x3 _m3;
    vec3 _m4;
    float _m5;
    _8 _m6;
    _7 _m7[3];
    vec3 _m8[2];
};

struct _20
{
    vec4 _m0;
    vec3 _m1;
};

struct _126
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT _19 _22;

void main()
{
    uint _50 = 0u;
    uvec2 _90 = uvec2(4294967295u);
    if (gl_LocalInvocationIndex == 0u)
    {
        _22 = _19(mat4(vec4(0.0), vec4(0.0), vec4(0.0), vec4(0.0)), mat3(vec3(0.0), vec3(0.0), vec3(0.0)), mat2(vec2(0.0), vec2(0.0)), mat2x3(vec3(0.0), vec3(0.0)), vec3(0.0), 0.0, _8(_7(vec3(0.0), 0.0, uvec2(0u)), 0.0), _7[](_7(vec3(0.0), 0.0, uvec2(0u)), _7(vec3(0.0), 0.0, uvec2(0u)), _7(vec3(0.0), 0.0, uvec2(0u))), vec3[](vec3(0.0), vec3(0.0)));
    }
    barrier();
    _22._m0 = mat4(vec4(1.0), vec4(2.0), vec4(3.0), vec4(4.0));
    _22._m1[1u] = vec3(1.0, 2.0, 3.0);
    _22._m2[0u].y = 5.0;
    _22._m3 = mat2x3(vec3(1.0), vec3(2.0));
    _22._m4 = vec3(0.0, 1.0, 0.0);
    _22._m5 = 2.0;
    _22._m6 = _8(_7(vec3(1.0), 3.0, uvec2(1u, 2u)), 4.0);
    for (;;)
    {
        if (all(equal(uvec2(0u), _90)))
        {
            break;
        }
        _90 -= uvec2(uint(_90.y == 0u), 1u);
        if (!(_50 < 3u))
        {
            break;
        }
        _22._m7[_50] = _7(vec3(float(_50)), 1.0, uvec2(_50, _50));
        _50++;
        continue;
    }
    _22._m8[1u] = vec3(0.5);
    _126 _127;
    umulExtended(1u, 1u, _127._m1, _127._m0);
    _126 _130;
    umulExtended(_127._m0, 1u, _130._m1, _130._m0);
    bool _143 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_127._m1 > 0u)) || (_130._m1 > 0u)) || (_130._m0 > 1024u);
    EmitMeshTasksEXT(_143 ? 0u : 1u, _143 ? 0u : 1u, _143 ? 0u : 1u);
}


///////////////////////////////////
// Entry point: "ms_main" (mesh) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

struct _7
{
    vec3 _m0;
    float _m1;
    uvec2 _m2;
};

struct _8
{
    _7 _m0;
    float _m1;
};

struct _19
{
    mat4 _m0;
    mat3 _m1;
    mat2 _m2;
    mat2x3 _m3;
    vec3 _m4;
    float _m5;
    _8 _m6;
    _7 _m7[3];
    vec3 _m8[2];
};

struct _20
{
    vec4 _m0;
    vec3 _m1;
};

struct _126
{
    uint _m0;
    uint _m1;
};

layout(location = 0) out vec3 _153[3];
taskPayloadSharedEXT _19 _22;

void main()
{
    uint _164 = 0u;
    uvec2 _179 = uvec2(4294967295u);
    uvec2 _213 = uvec2(4294967295u);
    uint _168 = min(3u, 3u);
    uint _169 = min(1u, 1u);
    bool _172 = (_168 == 0u) || (_169 == 0u);
    uint _173 = _172 ? 0u : _168;
    uint _174 = _172 ? 0u : _169;
    SetMeshOutputsEXT(_173, _174);
    uint _165 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _179)))
        {
            break;
        }
        _179 -= uvec2(uint(_179.y == 0u), 1u);
        if (!(_165 < _173))
        {
            break;
        }
        gl_MeshVerticesEXT[_165].gl_Position = _20(vec4(0.0), vec3(0.0))._m0;
        _153[_165] = _20(vec4(0.0), vec3(0.0))._m1;
        _165++;
        continue;
    }
    if (gl_LocalInvocationIndex < _174)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    for (;;)
    {
        if (all(equal(uvec2(0u), _213)))
        {
            break;
        }
        _213 -= uvec2(uint(_213.y == 0u), 1u);
        if (!(_164 < 3u))
        {
            break;
        }
        _20 _265 = _20(_22._m0 * vec4((((_22._m7[_164]._m0 * _22._m7[_164]._m1) + _22._m8[_164 & 1u]) + (_22._m4 * _22._m5)) + (_22._m6._m0._m0 * _22._m6._m1), _22._m2[0u].y), _22._m1 * _22._m3[0u]);
        if (_164 < _173)
        {
            gl_MeshVerticesEXT[_164].gl_Position = _265._m0;
            _153[_164] = _265._m1;
        }
        _164++;
        continue;
    }
    if (0u < _174)
    {
        gl_PrimitiveTriangleIndicesEXT[0u] = min(uvec3(0u, 1u, 2u), uvec3(_173 - 1u));
    }
}

