#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 16, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 64, max_primitives = 64, triangles) out;

struct _5
{
    vec4 _m0;
};

struct _7
{
    bool _m0;
};

layout(set = 0, binding = 0, std140) uniform _12_11
{
    uvec4 _m0;
} _11;

uint _14(uint _15, uint _16)
{
    return _15 % ((_16 == 0u) ? 1u : _16);
}

void main()
{
    uint _64 = 0u;
    uint _67 = 0u;
    uint _65 = 0u;
    uvec2 _92 = uvec2(4294967295u);
    uvec2 _116 = uvec2(4294967295u);
    uvec2 _145 = uvec2(4294967295u);
    uvec2 _227 = uvec2(4294967295u);
    uint _75 = min(_11._m0.x, 64u);
    uint _76 = min(_11._m0.y, 64u);
    bool _79 = (_75 == 0u) || (_76 == 0u);
    uint _80 = _79 ? 0u : _75;
    uint _81 = _79 ? 0u : _76;
    SetMeshOutputsEXT(_80, _81);
    _67 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _92)))
        {
            break;
        }
        _92 -= uvec2(uint(_92.y == 0u), 1u);
        if (!(_67 < _80))
        {
            break;
        }
        gl_MeshVerticesEXT[_67].gl_Position = _5(vec4(0.0))._m0;
        _67 += 16u;
        continue;
    }
    _67 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _116)))
        {
            break;
        }
        _116 -= uvec2(uint(_116.y == 0u), 1u);
        if (!(_67 < _81))
        {
            break;
        }
        gl_PrimitiveTriangleIndicesEXT[_67] = uvec3(0u);
        gl_MeshPrimitivesEXT[_67].gl_CullPrimitiveEXT = _7(false)._m0;
        _67 += 16u;
        continue;
    }
    barrier();
    uvec3 _140 = uvec3(_80 - 1u);
    uint _61 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _145)))
        {
            break;
        }
        _145 -= uvec2(uint(_145.y == 0u), 1u);
        if (!(_61 < _11._m0.x))
        {
            break;
        }
        if (_61 < _80)
        {
            gl_MeshVerticesEXT[_61].gl_Position = _5(vec4(float(_61)))._m0;
        }
        _61 += 16u;
        continue;
    }
    switch (_11._m0.z)
    {
        case 0u:
        {
            if (gl_LocalInvocationIndex < _81)
            {
                gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = min(uvec3(0u, 1u, 2u), _140);
            }
            break;
        }
        case 1u:
        case 2u:
        {
            if (gl_LocalInvocationIndex == 3u)
            {
                break;
            }
            if (gl_LocalInvocationIndex < _81)
            {
                gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = min(uvec3(2u, 1u, 0u), _140);
            }
            break;
        }
        default:
        {
            break;
        }
    }
    if (_11._m0.x > 3u)
    {
        if (gl_LocalInvocationIndex < _11._m0.y)
        {
            _65 = gl_LocalInvocationIndex;
            do
            {
                if (_14(_65, 2u) == 1u)
                {
                    break;
                }
                if (_65 < _81)
                {
                    gl_MeshPrimitivesEXT[_65].gl_CullPrimitiveEXT = _7(true)._m0;
                }
                break;
            } while(false);
        }
        else
        {
            if (0u < _80)
            {
                gl_MeshVerticesEXT[0u].gl_Position = _5(vec4(0.0))._m0;
            }
        }
    }
    uint _248;
    uvec3 _252;
    for (;;)
    {
        if (all(equal(uvec2(0u), _227)))
        {
            break;
        }
        _227 -= uvec2(uint(_227.y == 0u), 1u);
        if (_64 == gl_LocalInvocationIndex)
        {
            _248 = _64;
            uint _249 = _64;
            uint _250 = _64;
            uint _251 = _64;
            _252 = uvec3(_249, _250, _251);
            if (_248 < _81)
            {
                gl_PrimitiveTriangleIndicesEXT[_248] = min(_252, _140);
            }
            uint _258 = _64;
            _64 = _258 + 1u;
            uint _260 = _64;
            if (_260 >= _11._m0.y)
            {
                break;
            }
            else
            {
                continue;
            }
        }
        if (_64 < _81)
        {
            gl_MeshPrimitivesEXT[_64].gl_CullPrimitiveEXT = _7(false)._m0;
        }
        _248 = _64;
        uint _249 = _64;
        uint _250 = _64;
        uint _251 = _64;
        _252 = uvec3(_249, _250, _251);
        if (_248 < _81)
        {
            gl_PrimitiveTriangleIndicesEXT[_248] = min(_252, _140);
        }
        uint _258 = _64;
        _64 = _258 + 1u;
        uint _260 = _64;
        if (_260 >= _11._m0.y)
        {
            break;
        }
        else
        {
            continue;
        }
    }
    if (gl_LocalInvocationIndex != 0u)
    {
        return;
    }
    if (1u < _80)
    {
        gl_MeshVerticesEXT[1u].gl_Position = _5(vec4(1.0))._m0;
    }
}

