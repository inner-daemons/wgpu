#version 460
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;

struct _6
{
    float _m0;
    mat3x2 _m1;
};

struct _7
{
    mat3x2 _m0;
};

struct _11
{
    vec2 _m0;
    vec2 _m1;
    vec2 _m2;
};

struct _12
{
    float _m0;
    vec2 _m1;
    vec2 _m2;
    vec2 _m3;
};

struct _13
{
    vec2 _m0;
    vec2 _m1;
    vec2 _m2;
};

layout(set = 0, binding = 0, std140) uniform _17_16
{
    _11 _m0;
} _16;

layout(set = 0, binding = 1, std140) uniform _20_19
{
    _12 _m0;
} _19;

layout(set = 0, binding = 2, std140) uniform _23_22
{
    _13 _m0[2];
} _22;

layout(set = 0, binding = 3, std430) buffer _26_25
{
    vec2 _m0[8];
} _25;

void main()
{
    mat3x2 _52 = mat3x2(_16._m0._m0, _16._m0._m1, _16._m0._m2);
    vec2 _62;
    if (gl_LocalInvocationIndex < 3u)
    {
        _62 = _52[gl_LocalInvocationIndex];
    }
    else
    {
        _62 = vec2(0.0);
    }
    _25._m0[0u] = _62;
    mat3x2 _73 = mat3x2(_19._m0._m1, _19._m0._m2, _19._m0._m3);
    vec2 _79;
    if (gl_LocalInvocationIndex < 3u)
    {
        _79 = _73[gl_LocalInvocationIndex];
    }
    else
    {
        _79 = vec2(0.0);
    }
    _25._m0[1u] = _79;
    mat3x2 _86 = mat3x2(_16._m0._m0, _16._m0._m1, _16._m0._m2);
    float _96;
    if ((gl_LocalInvocationIndex < 2u) && (gl_LocalInvocationIndex < 3u))
    {
        _96 = _86[gl_LocalInvocationIndex][gl_LocalInvocationIndex];
    }
    else
    {
        _96 = 0.0;
    }
    mat3x2 _104 = mat3x2(_19._m0._m1, _19._m0._m2, _19._m0._m3);
    float _112;
    if ((gl_LocalInvocationIndex < 2u) && (gl_LocalInvocationIndex < 3u))
    {
        _112 = _104[gl_LocalInvocationIndex][gl_LocalInvocationIndex];
    }
    else
    {
        _112 = 0.0;
    }
    _25._m0[2u] = vec2(_96, _112);
    vec2 _121;
    if (gl_LocalInvocationIndex < 2u)
    {
        _121 = _22._m0[gl_LocalInvocationIndex]._m0;
    }
    else
    {
        _121 = vec2(0.0);
    }
    vec2 _127;
    if (gl_LocalInvocationIndex < 2u)
    {
        _127 = _22._m0[gl_LocalInvocationIndex]._m1;
    }
    else
    {
        _127 = vec2(0.0);
    }
    vec2 _133;
    if (gl_LocalInvocationIndex < 2u)
    {
        _133 = _22._m0[gl_LocalInvocationIndex]._m2;
    }
    else
    {
        _133 = vec2(0.0);
    }
    mat3x2 _135 = mat3x2(_121, _127, _133);
    vec2 _141;
    if (gl_LocalInvocationIndex < 3u)
    {
        _141 = _135[gl_LocalInvocationIndex];
    }
    else
    {
        _141 = vec2(0.0);
    }
    _25._m0[3u] = _141;
    vec2 _148;
    if (gl_LocalInvocationIndex < 2u)
    {
        _148 = _22._m0[gl_LocalInvocationIndex]._m0;
    }
    else
    {
        _148 = vec2(0.0);
    }
    vec2 _154;
    if (gl_LocalInvocationIndex < 2u)
    {
        _154 = _22._m0[gl_LocalInvocationIndex]._m1;
    }
    else
    {
        _154 = vec2(0.0);
    }
    vec2 _160;
    if (gl_LocalInvocationIndex < 2u)
    {
        _160 = _22._m0[gl_LocalInvocationIndex]._m2;
    }
    else
    {
        _160 = vec2(0.0);
    }
    mat3x2 _162 = mat3x2(_148, _154, _160);
    float _170;
    if ((gl_LocalInvocationIndex < 2u) && (gl_LocalInvocationIndex < 3u))
    {
        _170 = _162[gl_LocalInvocationIndex][gl_LocalInvocationIndex];
    }
    else
    {
        _170 = 0.0;
    }
    _25._m0[4u] = vec2(_170, 0.0);
}

