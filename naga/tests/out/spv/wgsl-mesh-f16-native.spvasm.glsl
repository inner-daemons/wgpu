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

layout(location = 0) out float16_t _20[3];
layout(location = 1) out f16vec3 _23[3];
layout(location = 2) perprimitiveEXT out float16_t _34[1];
layout(location = 3) perprimitiveEXT out f16vec3 _37[1];

void main()
{
    uvec2 _83 = uvec2(4294967295u);
    uint _65 = min(3u, 3u);
    uint _66 = min(1u, 1u);
    bool _70 = (_65 == 0u) || (_66 == 0u);
    uint _71 = _70 ? 0u : _65;
    uint _72 = _70 ? 0u : _66;
    SetMeshOutputsEXT(_71, _72);
    uint _61 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _83)))
        {
            break;
        }
        _83 -= uvec2(uint(_83.y == 0u), 1u);
        if (!(_61 < _71))
        {
            break;
        }
        gl_MeshVerticesEXT[_61].gl_Position = _7(vec4(0.0), float16_t(0.0), f16vec3(float16_t(0.0)))._m0;
        _20[_61] = _7(vec4(0.0), float16_t(0.0), f16vec3(float16_t(0.0)))._m1;
        _23[_61] = _7(vec4(0.0), float16_t(0.0), f16vec3(float16_t(0.0)))._m2;
        _61++;
        continue;
    }
    if (gl_LocalInvocationIndex < _72)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
        _34[gl_LocalInvocationIndex] = _8(float16_t(0.0), f16vec3(float16_t(0.0)))._m0;
        _37[gl_LocalInvocationIndex] = _8(float16_t(0.0), f16vec3(float16_t(0.0)))._m1;
    }
    barrier();
    if (0u < _71)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _7(vec4(0.0, 1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m0;
        _20[0u] = _7(vec4(0.0, 1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m1;
        _23[0u] = _7(vec4(0.0, 1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m2;
    }
    if (1u < _71)
    {
        gl_MeshVerticesEXT[1u].gl_Position = _7(vec4(-1.0, -1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m0;
        _20[1u] = _7(vec4(-1.0, -1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m1;
        _23[1u] = _7(vec4(-1.0, -1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m2;
    }
    if (2u < _71)
    {
        gl_MeshVerticesEXT[2u].gl_Position = _7(vec4(1.0, -1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m0;
        _20[2u] = _7(vec4(1.0, -1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m1;
        _23[2u] = _7(vec4(1.0, -1.0, 0.0, 1.0), float16_t(0.5), f16vec3(float16_t(1.0), float16_t(0.0), float16_t(0.0)))._m2;
    }
    if (0u < _72)
    {
        gl_PrimitiveTriangleIndicesEXT[0u] = min(uvec3(0u, 1u, 2u), uvec3(_71 - 1u));
    }
    if (0u < _72)
    {
        _34[0u] = _8(float16_t(0.25), f16vec3(float16_t(1.0)))._m0;
        _37[0u] = _8(float16_t(0.25), f16vec3(float16_t(1.0)))._m1;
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

layout(location = 0) in float16_t _165;
layout(location = 1) in f16vec3 _168;
layout(location = 2) perprimitiveEXT in float16_t _172;
layout(location = 3) perprimitiveEXT in f16vec3 _174;
layout(location = 0) out vec4 _176;

void main()
{
    _7 _161 = _7(gl_FragCoord, _165, _168);
    _8 _171 = _8(_172, _174);
    _176 = vec4(vec3(_161._m2 * _171._m1), float(_161._m1 * _171._m0));
}

