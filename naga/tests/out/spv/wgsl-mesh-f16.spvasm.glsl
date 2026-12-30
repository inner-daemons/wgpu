///////////////////////////////////
// Entry point: "ms_main" (mesh) //
///////////////////////////////////
#version 460
#if defined(GL_AMD_gpu_shader_half_float)
#extension GL_AMD_gpu_shader_half_float : require
#elif defined(GL_EXT_shader_explicit_arithmetic_types_float16)
#extension GL_EXT_shader_explicit_arithmetic_types_float16 : require
#else
#error No extension available for FP16.
#endif
#extension GL_EXT_shader_16bit_storage : require
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

struct _7
{
    vec4 _m0;
    float16_t _m1;
    f16vec3 _m2;
};

struct _8
{
    float16_t _m0;
    f16vec3 _m1;
};

layout(location = 0) out float _20[3];
layout(location = 1) out vec3 _24[3];
layout(location = 2) perprimitiveEXT out float _35[1];
layout(location = 3) perprimitiveEXT out vec3 _38[1];

void main()
{
    uvec2 _84 = uvec2(4294967295u);
    uint _66 = min(3u, 3u);
    uint _67 = min(1u, 1u);
    bool _71 = (_66 == 0u) || (_67 == 0u);
    uint _72 = _71 ? 0u : _66;
    uint _73 = _71 ? 0u : _67;
    SetMeshOutputsEXT(_72, _73);
    uint _62 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _84)))
        {
            break;
        }
        _84 -= uvec2(uint(_84.y == 0u), 1u);
        if (!(_62 < _72))
        {
            break;
        }
        gl_MeshVerticesEXT[_62].gl_Position = _7(vec4(0.0), float16_t(0.0), f16vec3(float16_t(0.0)))._m0;
        _20[_62] = float(_7(vec4(0.0), float16_t(0.0), f16vec3(float16_t(0.0)))._m1);
        _24[_62] = vec3(_7(vec4(0.0), float16_t(0.0), f16vec3(float16_t(0.0)))._m2);
        _62++;
        continue;
    }
    if (gl_LocalInvocationIndex < _73)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
        _35[gl_LocalInvocationIndex] = float(_8(float16_t(0.0), f16vec3(float16_t(0.0)))._m0);
        _38[gl_LocalInvocationIndex] = vec3(_8(float16_t(0.0), f16vec3(float16_t(0.0)))._m1);
    }
    barrier();
    if (0u < _72)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _7(vec4(0.0, 1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m0;
        _20[0u] = float(_7(vec4(0.0, 1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m1);
        _24[0u] = vec3(_7(vec4(0.0, 1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m2);
    }
    if (1u < _72)
    {
        gl_MeshVerticesEXT[1u].gl_Position = _7(vec4(-1.0, -1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m0;
        _20[1u] = float(_7(vec4(-1.0, -1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m1);
        _24[1u] = vec3(_7(vec4(-1.0, -1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m2);
    }
    if (2u < _72)
    {
        gl_MeshVerticesEXT[2u].gl_Position = _7(vec4(1.0, -1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m0;
        _20[2u] = float(_7(vec4(1.0, -1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m1);
        _24[2u] = vec3(_7(vec4(1.0, -1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m2);
    }
    if (0u < _73)
    {
        gl_PrimitiveTriangleIndicesEXT[0u] = min(uvec3(0u, 1u, 2u), uvec3(_72 - 1u));
    }
    if (0u < _73)
    {
        _35[0u] = float(_8(float16_t(0.25), f16vec3(float16_t(1.0)))._m0);
        _38[0u] = vec3(_8(float16_t(0.25), f16vec3(float16_t(1.0)))._m1);
    }
}


///////////////////////////////////
// Entry point: "fs_main" (frag) //
///////////////////////////////////
#version 460
#if defined(GL_AMD_gpu_shader_half_float)
#extension GL_AMD_gpu_shader_half_float : require
#elif defined(GL_EXT_shader_explicit_arithmetic_types_float16)
#extension GL_EXT_shader_explicit_arithmetic_types_float16 : require
#else
#error No extension available for FP16.
#endif
#extension GL_EXT_shader_16bit_storage : require
#extension GL_EXT_mesh_shader : require

struct _7
{
    vec4 _m0;
    float16_t _m1;
    f16vec3 _m2;
};

struct _8
{
    float16_t _m0;
    f16vec3 _m1;
};

layout(location = 0) in float _178;
layout(location = 1) in vec3 _182;
layout(location = 2) perprimitiveEXT in float _187;
layout(location = 3) perprimitiveEXT in vec3 _190;
layout(location = 0) out vec4 _193;

void main()
{
    _7 _174 = _7(gl_FragCoord, float16_t(_178), f16vec3(_182));
    _8 _186 = _8(float16_t(_187), f16vec3(_190));
    _193 = vec4(vec3(_174._m2 * _186._m1), float(_174._m1 * _186._m0));
}

