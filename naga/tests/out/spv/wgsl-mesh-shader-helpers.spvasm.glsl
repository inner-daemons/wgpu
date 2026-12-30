////////////////////////////////////////
// Entry point: "ms_triangles" (mesh) //
////////////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

struct _5
{
    vec4 _m0;
    vec4 _m1;
};

struct _7
{
    bool _m0;
};

layout(location = 0) out vec4 _30[3];

uint _12(uint _13, uint _14)
{
    return _13 % ((_14 == 0u) ? 1u : _14);
}

void main()
{
    vec2 _64 = vec2(0.0);
    uint _58 = 0u;
    uint _62 = 0u;
    uint _55 = 0u;
    uvec2 _86 = uvec2(4294967295u);
    uvec2 _125 = uvec2(4294967295u);
    uint _70 = min(3u, 3u);
    uint _71 = min(1u, 1u);
    bool _74 = (_70 == 0u) || (_71 == 0u);
    uint _75 = _74 ? 0u : _70;
    uint _76 = _74 ? 0u : _71;
    SetMeshOutputsEXT(_75, _76);
    uint _67 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _86)))
        {
            break;
        }
        _86 -= uvec2(uint(_86.y == 0u), 1u);
        if (!(_67 < _75))
        {
            break;
        }
        gl_MeshVerticesEXT[_67].gl_Position = _5(vec4(0.0), vec4(0.0))._m0;
        _30[_67] = _5(vec4(0.0), vec4(0.0))._m1;
        _67++;
        continue;
    }
    if (gl_LocalInvocationIndex < _76)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
        gl_MeshPrimitivesEXT[gl_LocalInvocationIndex].gl_CullPrimitiveEXT = _7(false)._m0;
    }
    barrier();
    _55 = 3u;
    _58 = 0u;
    _62 = 0u;
    _64 = vec2(0.0);
    _58 = _55;
    _62 = 0u;
    _64 = vec2(0.0);
    uint _60 = 0u;
    for (;;)
    {
        if (all(equal(uvec2(0u), _125)))
        {
            break;
        }
        _125 -= uvec2(uint(_125.y == 0u), 1u);
        if (!(_60 < _58))
        {
            break;
        }
        _62 = _60;
        _64 = vec2(float(_60), float(_12(_60, 2u)));
        _5 _152 = _5(vec4(_64, 0.0, 1.0), vec4(1.0));
        if (_62 < _75)
        {
            gl_MeshVerticesEXT[_62].gl_Position = _152._m0;
            _30[_62] = _152._m1;
        }
        _60++;
        continue;
    }
    if (0u < _76)
    {
        gl_MeshPrimitivesEXT[0u].gl_CullPrimitiveEXT = _7(false)._m0;
    }
    if (0u < _76)
    {
        gl_PrimitiveTriangleIndicesEXT[0u] = min(uvec3(0u, 1u, 2u), uvec3(_75 - 1u));
    }
}


////////////////////////////////////
// Entry point: "ms_lines" (mesh) //
////////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 64, max_primitives = 63, lines) out;

struct _5
{
    vec4 _m0;
    vec4 _m1;
};

struct _7
{
    bool _m0;
};

layout(location = 0) out vec4 _179[64];

uint _12(uint _13, uint _14)
{
    return _13 % ((_14 == 0u) ? 1u : _14);
}

void main()
{
    vec2 _196 = vec2(0.0);
    uint _190 = 0u;
    uint _194 = 0u;
    uint _189 = 0u;
    uint _198 = 0u;
    uvec2 _212 = uvec2(4294967295u);
    uvec2 _237 = uvec2(4294967295u);
    uvec2 _263 = uvec2(4294967295u);
    uvec2 _304 = uvec2(4294967295u);
    uint _201 = min(64u, 64u);
    uint _202 = min(63u, 63u);
    bool _205 = (_201 == 0u) || (_202 == 0u);
    uint _206 = _205 ? 0u : _201;
    uint _207 = _205 ? 0u : _202;
    SetMeshOutputsEXT(_206, _207);
    _198 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _212)))
        {
            break;
        }
        _212 -= uvec2(uint(_212.y == 0u), 1u);
        if (!(_198 < _206))
        {
            break;
        }
        gl_MeshVerticesEXT[_198].gl_Position = _5(vec4(0.0), vec4(0.0))._m0;
        _179[_198] = _5(vec4(0.0), vec4(0.0))._m1;
        _198++;
        continue;
    }
    _198 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _237)))
        {
            break;
        }
        _237 -= uvec2(uint(_237.y == 0u), 1u);
        if (!(_198 < _207))
        {
            break;
        }
        gl_PrimitiveLineIndicesEXT[_198] = uvec2(0u);
        _198++;
        continue;
    }
    barrier();
    uvec2 _257 = uvec2(_206 - 1u);
    _190 = 64u;
    _194 = 0u;
    _196 = vec2(0.0);
    uint _192 = 0u;
    for (;;)
    {
        if (all(equal(uvec2(0u), _263)))
        {
            break;
        }
        _263 -= uvec2(uint(_263.y == 0u), 1u);
        if (!(_192 < _190))
        {
            break;
        }
        _194 = _192;
        _196 = vec2(float(_192), float(_12(_192, 2u)));
        _5 _290 = _5(vec4(_196, 0.0, 1.0), vec4(1.0));
        if (_194 < _206)
        {
            gl_MeshVerticesEXT[_194].gl_Position = _290._m0;
            _179[_194] = _290._m1;
        }
        _192++;
        continue;
    }
    for (;;)
    {
        if (all(equal(uvec2(0u), _304)))
        {
            break;
        }
        _304 -= uvec2(uint(_304.y == 0u), 1u);
        if (!(_189 < 63u))
        {
            break;
        }
        if (_189 < _207)
        {
            gl_PrimitiveLineIndicesEXT[_189] = min(uvec2(_189, _189 + 1u), _257);
        }
        _189++;
        continue;
    }
}

