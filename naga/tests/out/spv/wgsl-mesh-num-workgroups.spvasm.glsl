//////////////////////////////////
// Entry point: "ts_f16" (task) //
//////////////////////////////////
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

struct _6
{
    uint _m0;
    vec3 _m1;
};

struct _8
{
    vec4 _m0;
};

struct _40
{
    uint _m0;
    uint _m1;
};

struct _147
{
    uint _m0;
    uint _m1;
};

struct _243
{
    uint _m0;
    uint _m1;
};

struct _340
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT float16_t _12;

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        _12 = float16_t(0.0);
    }
    barrier();
    _12 = float16_t(1.0);
    _40 _41;
    umulExtended(1u, 1u, _41._m1, _41._m0);
    _40 _44;
    umulExtended(_41._m0, 1u, _44._m1, _44._m0);
    bool _57 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_41._m1 > 0u)) || (_44._m1 > 0u)) || (_44._m0 > 1024u);
    EmitMeshTasksEXT(_57 ? 0u : 1u, _57 ? 0u : 1u, _57 ? 0u : 1u);
}


//////////////////////////////////
// Entry point: "ms_f16" (mesh) //
//////////////////////////////////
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

struct _6
{
    uint _m0;
    vec3 _m1;
};

struct _8
{
    vec4 _m0;
};

struct _40
{
    uint _m0;
    uint _m1;
};

struct _147
{
    uint _m0;
    uint _m1;
};

struct _243
{
    uint _m0;
    uint _m1;
};

struct _340
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT float16_t _12;

void main()
{
    uvec2 _99 = uvec2(4294967295u);
    uint _82 = min(3u, 3u);
    uint _83 = min(1u, 1u);
    bool _86 = (_82 == 0u) || (_83 == 0u);
    uint _87 = _86 ? 0u : _82;
    uint _88 = _86 ? 0u : _83;
    SetMeshOutputsEXT(_87, _88);
    uint _78 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _99)))
        {
            break;
        }
        _99 -= uvec2(uint(_99.y == 0u), 1u);
        if (!(_78 < _87))
        {
            break;
        }
        gl_MeshVerticesEXT[_78].gl_Position = _8(vec4(0.0))._m0;
        _78++;
        continue;
    }
    if (gl_LocalInvocationIndex < _88)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    if (0u < _87)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _8(vec4(float(_12) + float(gl_NumWorkGroups.x)))._m0;
    }
}


//////////////////////////////////
// Entry point: "ts_u32" (task) //
//////////////////////////////////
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

struct _6
{
    uint _m0;
    vec3 _m1;
};

struct _8
{
    vec4 _m0;
};

struct _40
{
    uint _m0;
    uint _m1;
};

struct _147
{
    uint _m0;
    uint _m1;
};

struct _243
{
    uint _m0;
    uint _m1;
};

struct _340
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT uint _14;

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        _14 = 0u;
    }
    barrier();
    _14 = 7u;
    _147 _148;
    umulExtended(1u, 1u, _148._m1, _148._m0);
    _147 _151;
    umulExtended(_148._m0, 1u, _151._m1, _151._m0);
    bool _164 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_148._m1 > 0u)) || (_151._m1 > 0u)) || (_151._m0 > 1024u);
    EmitMeshTasksEXT(_164 ? 0u : 1u, _164 ? 0u : 1u, _164 ? 0u : 1u);
}


//////////////////////////////////
// Entry point: "ms_u32" (mesh) //
//////////////////////////////////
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

struct _6
{
    uint _m0;
    vec3 _m1;
};

struct _8
{
    vec4 _m0;
};

struct _40
{
    uint _m0;
    uint _m1;
};

struct _147
{
    uint _m0;
    uint _m1;
};

struct _243
{
    uint _m0;
    uint _m1;
};

struct _340
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT uint _14;

void main()
{
    uvec2 _195 = uvec2(4294967295u);
    uint _184 = min(3u, 3u);
    uint _185 = min(1u, 1u);
    bool _188 = (_184 == 0u) || (_185 == 0u);
    uint _189 = _188 ? 0u : _184;
    uint _190 = _188 ? 0u : _185;
    SetMeshOutputsEXT(_189, _190);
    uint _181 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _195)))
        {
            break;
        }
        _195 -= uvec2(uint(_195.y == 0u), 1u);
        if (!(_181 < _189))
        {
            break;
        }
        gl_MeshVerticesEXT[_181].gl_Position = _8(vec4(0.0))._m0;
        _181++;
        continue;
    }
    if (gl_LocalInvocationIndex < _190)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    if (0u < _189)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _8(vec4(float(_14) + float(gl_NumWorkGroups.x)))._m0;
    }
}


////////////////////////////////////
// Entry point: "ts_vec3h" (task) //
////////////////////////////////////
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

struct _6
{
    uint _m0;
    vec3 _m1;
};

struct _8
{
    vec4 _m0;
};

struct _40
{
    uint _m0;
    uint _m1;
};

struct _147
{
    uint _m0;
    uint _m1;
};

struct _243
{
    uint _m0;
    uint _m1;
};

struct _340
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT f16vec3 _16;

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        _16 = f16vec3(float16_t(0.0));
    }
    barrier();
    _16 = f16vec3(float16_t(1.0), float16_t(2.0), float16_t(3.0));
    _243 _244;
    umulExtended(1u, 1u, _244._m1, _244._m0);
    _243 _247;
    umulExtended(_244._m0, 1u, _247._m1, _247._m0);
    bool _260 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_244._m1 > 0u)) || (_247._m1 > 0u)) || (_247._m0 > 1024u);
    EmitMeshTasksEXT(_260 ? 0u : 1u, _260 ? 0u : 1u, _260 ? 0u : 1u);
}


////////////////////////////////////
// Entry point: "ms_vec3h" (mesh) //
////////////////////////////////////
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

struct _6
{
    uint _m0;
    vec3 _m1;
};

struct _8
{
    vec4 _m0;
};

struct _40
{
    uint _m0;
    uint _m1;
};

struct _147
{
    uint _m0;
    uint _m1;
};

struct _243
{
    uint _m0;
    uint _m1;
};

struct _340
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT f16vec3 _16;

void main()
{
    uvec2 _291 = uvec2(4294967295u);
    uint _280 = min(3u, 3u);
    uint _281 = min(1u, 1u);
    bool _284 = (_280 == 0u) || (_281 == 0u);
    uint _285 = _284 ? 0u : _280;
    uint _286 = _284 ? 0u : _281;
    SetMeshOutputsEXT(_285, _286);
    uint _277 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _291)))
        {
            break;
        }
        _291 -= uvec2(uint(_291.y == 0u), 1u);
        if (!(_277 < _285))
        {
            break;
        }
        gl_MeshVerticesEXT[_277].gl_Position = _8(vec4(0.0))._m0;
        _277++;
        continue;
    }
    if (gl_LocalInvocationIndex < _286)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    if (0u < _285)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _8(vec4(float(_16.y) + float(gl_NumWorkGroups.x)))._m0;
    }
}


////////////////////////////////////////
// Entry point: "ts_structure" (task) //
////////////////////////////////////////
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

struct _6
{
    uint _m0;
    vec3 _m1;
};

struct _8
{
    vec4 _m0;
};

struct _40
{
    uint _m0;
    uint _m1;
};

struct _147
{
    uint _m0;
    uint _m1;
};

struct _243
{
    uint _m0;
    uint _m1;
};

struct _340
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT _6 _18;

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        _18 = _6(0u, vec3(0.0));
    }
    barrier();
    _18 = _6(1u, vec3(2.0));
    _340 _341;
    umulExtended(1u, 1u, _341._m1, _341._m0);
    _340 _344;
    umulExtended(_341._m0, 1u, _344._m1, _344._m0);
    bool _357 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_341._m1 > 0u)) || (_344._m1 > 0u)) || (_344._m0 > 1024u);
    EmitMeshTasksEXT(_357 ? 0u : 1u, _357 ? 0u : 1u, _357 ? 0u : 1u);
}


////////////////////////////////////////
// Entry point: "ms_structure" (mesh) //
////////////////////////////////////////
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

struct _6
{
    uint _m0;
    vec3 _m1;
};

struct _8
{
    vec4 _m0;
};

struct _40
{
    uint _m0;
    uint _m1;
};

struct _147
{
    uint _m0;
    uint _m1;
};

struct _243
{
    uint _m0;
    uint _m1;
};

struct _340
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT _6 _18;

void main()
{
    uvec2 _388 = uvec2(4294967295u);
    uint _377 = min(3u, 3u);
    uint _378 = min(1u, 1u);
    bool _381 = (_377 == 0u) || (_378 == 0u);
    uint _382 = _381 ? 0u : _377;
    uint _383 = _381 ? 0u : _378;
    SetMeshOutputsEXT(_382, _383);
    uint _374 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _388)))
        {
            break;
        }
        _388 -= uvec2(uint(_388.y == 0u), 1u);
        if (!(_374 < _382))
        {
            break;
        }
        gl_MeshVerticesEXT[_374].gl_Position = _8(vec4(0.0))._m0;
        _374++;
        continue;
    }
    if (gl_LocalInvocationIndex < _383)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    if (0u < _382)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _8(vec4(_18._m1.x + float(gl_NumWorkGroups.x)))._m0;
    }
}

