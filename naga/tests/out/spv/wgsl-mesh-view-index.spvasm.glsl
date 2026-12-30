///////////////////////////////////
// Entry point: "ms_main" (mesh) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
#extension GL_EXT_multiview : require
layout(local_size_x = 3, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 3, triangles) out;

struct _9
{
    mat4 _m0[2];
};

struct _10
{
    uint _m0;
    uint _m1;
};

struct _11
{
    vec4 _m0;
    uint _m1;
};

struct _13
{
    bool _m0;
    vec4 _m1;
};

const float _35[2] = float[](-0.100000001490116119384765625, 0.100000001490116119384765625);

layout(set = 0, binding = 0, std140) uniform _19_18
{
    _9 _m0;
} _18;

layout(set = 0, binding = 1, std430) readonly buffer _22_21
{
    uint _m0[][2];
} _21;

layout(location = 0) flat out uint _66[3];
layout(location = 1) perprimitiveEXT out vec4 _76[3];

vec4 _27(uint _25, uint _26)
{
    return _18._m0._m0[_26] * vec4(float(_25 & 1u) + _35[_26], float(_25 >> 1u), 0.0, 1.0);
}

void main()
{
    uint _93 = 0u;
    _10 _56 = _10(gl_LocalInvocationIndex, gl_ViewIndex);
    uint _97 = _56._m0;
    uint _98 = min(3u, 3u);
    uint _99 = min(3u, 3u);
    bool _102 = (_98 == 0u) || (_99 == 0u);
    uint _103 = _102 ? 0u : _98;
    uint _104 = _102 ? 0u : _99;
    SetMeshOutputsEXT(_103, _104);
    uint _105 = _56._m0;
    if (_105 < _103)
    {
        gl_MeshVerticesEXT[_105].gl_Position = _11(vec4(0.0), 0u)._m0;
        _66[_105] = _11(vec4(0.0), 0u)._m1;
    }
    if (_105 < _104)
    {
        gl_PrimitiveTriangleIndicesEXT[_105] = uvec3(0u);
        gl_MeshPrimitivesEXT[_105].gl_CullPrimitiveEXT = _13(false, vec4(0.0))._m0;
        _76[_105] = _13(false, vec4(0.0))._m1;
    }
    barrier();
    _11 _131 = _11(_27(_97, _56._m1), _56._m1);
    if (_97 < _103)
    {
        gl_MeshVerticesEXT[_97].gl_Position = _131._m0;
        _66[_97] = _131._m1;
    }
    if (_97 < _104)
    {
        gl_PrimitiveTriangleIndicesEXT[_97] = min(uvec3(0u, 1u, 2u), uvec3(_103 - 1u));
    }
    if (_56._m1 == 1u)
    {
        _13 _155 = _13(_21._m0[_97][_56._m1] == 0u, vec4(1.0, 0.0, 0.0, 1.0));
        if (_97 < _104)
        {
            gl_MeshPrimitivesEXT[_97].gl_CullPrimitiveEXT = _155._m0;
            _76[_97] = _155._m1;
        }
        return;
    }
    else
    {
        if (_97 < _104)
        {
            gl_MeshPrimitivesEXT[_97].gl_CullPrimitiveEXT = _13(false, vec4(0.0, 0.0, 1.0, 1.0))._m0;
            _76[_97] = _13(false, vec4(0.0, 0.0, 1.0, 1.0))._m1;
        }
        return;
    }
}


///////////////////////////////////
// Entry point: "fs_main" (frag) //
///////////////////////////////////
#version 460
#extension GL_EXT_multiview : require
#extension GL_EXT_mesh_shader : require

struct _9
{
    mat4 _m0[2];
};

struct _10
{
    uint _m0;
    uint _m1;
};

struct _11
{
    vec4 _m0;
    uint _m1;
};

struct _13
{
    bool _m0;
    vec4 _m1;
};

layout(location = 0) flat in uint _175;
layout(location = 1) perprimitiveEXT in vec4 _179;
layout(location = 0) out vec4 _181;

void main()
{
    _181 = _179 * float(_11(gl_FragCoord, _175)._m1 + gl_ViewIndex);
}

