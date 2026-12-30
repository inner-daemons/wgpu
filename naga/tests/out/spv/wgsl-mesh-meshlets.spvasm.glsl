///////////////////////////////////
// Entry point: "ts_main" (task) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
#extension GL_EXT_multiview : require
layout(local_size_x = 32, local_size_y = 1, local_size_z = 1) in;

struct _9
{
    mat4 _m0;
    vec4 _m1[6];
};

struct _11
{
    vec3 _m0;
    float _m1;
    uint _m2;
    uint _m3;
    uint _m4;
    uint _m5;
};

struct _14
{
    uint _m0[32];
};

struct _15
{
    vec4 _m0;
    vec3 _m1;
};

struct _16
{
    uint _m0;
    uint _m1;
};

struct _184
{
    uint _m0;
    uint _m1;
};

layout(set = 0, binding = 0, std140) uniform _25_24
{
    _9 _m0[2];
} _24;

layout(set = 0, binding = 1, std430) readonly buffer _28_27
{
    _11 _m0[];
} _27;

taskPayloadSharedEXT _14 _39;
shared uint _41;

bool _45(_11 _44)
{
    bool _55 = false;
    bool _60 = false;
    uint _53 = 0u;
    uvec2 _73 = uvec2(4294967295u);
    uvec2 _94 = uvec2(4294967295u);
    for (;;)
    {
        if (all(equal(uvec2(0u), _73)))
        {
            break;
        }
        _73 -= uvec2(uint(_73.y == 0u), 1u);
        if (!(_53 < 2u))
        {
            break;
        }
        _55 = true;
        uint _58 = 0u;
        for (;;)
        {
            if (all(equal(uvec2(0u), _94)))
            {
                break;
            }
            _94 -= uvec2(uint(_94.y == 0u), 1u);
            if (!(_58 < 6u))
            {
                break;
            }
            if (_55)
            {
                _60 = (dot(_24._m0[_53]._m1[_58].xyz, _44._m0) + _24._m0[_53]._m1[_58].w) > (-_44._m1);
            }
            else
            {
                _60 = false;
            }
            _55 = _60;
            _58++;
            continue;
        }
        if (_55)
        {
            return true;
        }
        _53++;
        continue;
    }
    return false;
}

void main()
{
    bool _150 = false;
    if (gl_LocalInvocationIndex == 0u)
    {
        _39 = _14(uint[](0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u));
        _41 = 0u;
    }
    barrier();
    uint _162 = (gl_WorkGroupID.x * 32u) + gl_LocalInvocationIndex;
    if (_162 < uint(_27._m0.length()))
    {
        _150 = _45(_27._m0[_162]);
    }
    else
    {
        _150 = false;
    }
    if (_150)
    {
        uint _176 = atomicAdd(_41, 1u);
        _39._m0[_176] = _162;
    }
    barrier();
    uint _181 = atomicAdd(_41, 0u);
    barrier();
    _184 _185;
    umulExtended(_181, 1u, _185._m1, _185._m0);
    _184 _188;
    umulExtended(_185._m0, 1u, _188._m1, _188._m0);
    bool _201 = (((((_181 > 256u) || (1u > 256u)) || (1u > 256u)) || (_185._m1 > 0u)) || (_188._m1 > 0u)) || (_188._m0 > 1024u);
    EmitMeshTasksEXT(_201 ? 0u : _181, _201 ? 0u : 1u, _201 ? 0u : 1u);
}


///////////////////////////////////
// Entry point: "ms_main" (mesh) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
#extension GL_EXT_multiview : require
layout(local_size_x = 64, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 64, max_primitives = 124, triangles) out;

struct _9
{
    mat4 _m0;
    vec4 _m1[6];
};

struct _11
{
    vec3 _m0;
    float _m1;
    uint _m2;
    uint _m3;
    uint _m4;
    uint _m5;
};

struct _14
{
    uint _m0[32];
};

struct _15
{
    vec4 _m0;
    vec3 _m1;
};

struct _16
{
    uint _m0;
    uint _m1;
};

struct _184
{
    uint _m0;
    uint _m1;
};

layout(set = 0, binding = 0, std140) uniform _25_24
{
    _9 _m0[2];
} _24;

layout(set = 0, binding = 1, std430) readonly buffer _28_27
{
    _11 _m0[];
} _27;

layout(set = 0, binding = 2, std430) readonly buffer _31_30
{
    vec4 _m0[];
} _30;

layout(set = 0, binding = 3, std430) readonly buffer _34_33
{
    vec4 _m0[];
} _33;

layout(set = 0, binding = 4, std430) readonly buffer _37_36
{
    uvec3 _m0[];
} _36;

layout(location = 0) out vec3 _216[64];
layout(location = 1) perprimitiveEXT out uint _227[124];
taskPayloadSharedEXT _14 _39;

void main()
{
    uvec2 _276 = uvec2(4294967295u);
    uvec2 _306 = uvec2(4294967295u);
    uvec2 _352 = uvec2(4294967295u);
    uint _251 = _39._m0[gl_WorkGroupID.x];
    _11 _253 = _27._m0[_251];
    uint _256 = min(_253._m3, 64u);
    uint _257 = min(_253._m5, 124u);
    bool _260 = (_256 == 0u) || (_257 == 0u);
    uint _261 = _260 ? 0u : _256;
    uint _262 = _260 ? 0u : _257;
    SetMeshOutputsEXT(_261, _262);
    if (gl_LocalInvocationIndex < _261)
    {
        gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_Position = _15(vec4(0.0), vec3(0.0))._m0;
        _216[gl_LocalInvocationIndex] = _15(vec4(0.0), vec3(0.0))._m1;
    }
    uint _246 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _276)))
        {
            break;
        }
        _276 -= uvec2(uint(_276.y == 0u), 1u);
        if (!(_246 < _262))
        {
            break;
        }
        gl_PrimitiveTriangleIndicesEXT[_246] = uvec3(0u);
        gl_MeshPrimitivesEXT[_246].gl_PrimitiveID = _16(0u, 0u)._m0;
        _227[_246] = _16(0u, 0u)._m1;
        _246 += 64u;
        continue;
    }
    barrier();
    uvec3 _301 = uvec3(_261 - 1u);
    uint _242 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _306)))
        {
            break;
        }
        _306 -= uvec2(uint(_306.y == 0u), 1u);
        if (!(_242 < _253._m3))
        {
            break;
        }
        uint _326 = _253._m2 + _242;
        _15 _338 = _15(_24._m0[gl_ViewIndex]._m0 * _30._m0[_326], _33._m0[_326].xyz);
        if (_242 < _261)
        {
            gl_MeshVerticesEXT[_242].gl_Position = _338._m0;
            _216[_242] = _338._m1;
        }
        _242 += 64u;
        continue;
    }
    uint _244 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _352)))
        {
            break;
        }
        _352 -= uvec2(uint(_352.y == 0u), 1u);
        if (!(_244 < _253._m5))
        {
            break;
        }
        if (_244 < _262)
        {
            gl_PrimitiveTriangleIndicesEXT[_244] = min(_36._m0[_253._m4 + _244], _301);
        }
        _16 _384 = _16(_244, _251);
        if (_244 < _262)
        {
            gl_MeshPrimitivesEXT[_244].gl_PrimitiveID = _384._m0;
            _227[_244] = _384._m1;
        }
        _244 += 64u;
        continue;
    }
}


///////////////////////////////////
// Entry point: "fs_main" (frag) //
///////////////////////////////////
#version 460
#extension GL_EXT_multiview : require

struct _9
{
    mat4 _m0;
    vec4 _m1[6];
};

struct _11
{
    vec3 _m0;
    float _m1;
    uint _m2;
    uint _m3;
    uint _m4;
    uint _m5;
};

struct _14
{
    uint _m0[32];
};

struct _15
{
    vec4 _m0;
    vec3 _m1;
};

struct _16
{
    uint _m0;
    uint _m1;
};

struct _184
{
    uint _m0;
    uint _m1;
};

layout(location = 0) in vec3 _399;
layout(location = 0) out vec4 _402;

void main()
{
    _402 = vec4((normalize(_15(gl_FragCoord, _399)._m1) * 0.5) + vec3(0.5), 1.0);
}


////////////////////////////////////
// Entry point: "fs_debug" (frag) //
////////////////////////////////////
#version 460
#extension GL_EXT_multiview : require
#extension GL_EXT_mesh_shader : require

struct _9
{
    mat4 _m0;
    vec4 _m1[6];
};

struct _11
{
    vec3 _m0;
    float _m1;
    uint _m2;
    uint _m3;
    uint _m4;
    uint _m5;
};

struct _14
{
    uint _m0[32];
};

struct _15
{
    vec4 _m0;
    vec3 _m1;
};

struct _16
{
    uint _m0;
    uint _m1;
};

struct _184
{
    uint _m0;
    uint _m1;
};

layout(location = 1) flat perprimitiveEXT in uint _417;
layout(location = 0) out vec4 _419;

void main()
{
    _16 _414 = _16(uint(gl_PrimitiveID), _417);
    _419 = unpackUnorm4x8((((_414._m1 * 124u) + _414._m0) * 2654435761u) | 4278190080u);
}

