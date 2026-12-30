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

struct _4
{
    float16_t _m0;
};

struct _7
{
    vec4 _m0;
};

struct _41
{
    uint _m0;
    uint _m1;
};

struct _144
{
    uint _m0;
    uint _m1;
};

struct _234
{
    uint _m0;
    uint _m1;
};

struct _323
{
    uint _m0;
    uint _m1;
};

struct _414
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
    _41 _42;
    umulExtended(1u, 1u, _42._m1, _42._m0);
    _41 _45;
    umulExtended(_42._m0, 1u, _45._m1, _45._m0);
    bool _58 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_42._m1 > 0u)) || (_45._m1 > 0u)) || (_45._m0 > 1024u);
    EmitMeshTasksEXT(_58 ? 0u : 1u, _58 ? 0u : 1u, _58 ? 0u : 1u);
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

struct _4
{
    float16_t _m0;
};

struct _7
{
    vec4 _m0;
};

struct _41
{
    uint _m0;
    uint _m1;
};

struct _144
{
    uint _m0;
    uint _m1;
};

struct _234
{
    uint _m0;
    uint _m1;
};

struct _323
{
    uint _m0;
    uint _m1;
};

struct _414
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT float16_t _12;

void main()
{
    uvec2 _97 = uvec2(4294967295u);
    uint _80 = min(3u, 3u);
    uint _81 = min(1u, 1u);
    bool _84 = (_80 == 0u) || (_81 == 0u);
    uint _85 = _84 ? 0u : _80;
    uint _86 = _84 ? 0u : _81;
    SetMeshOutputsEXT(_85, _86);
    uint _76 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _97)))
        {
            break;
        }
        _97 -= uvec2(uint(_97.y == 0u), 1u);
        if (!(_76 < _85))
        {
            break;
        }
        gl_MeshVerticesEXT[_76].gl_Position = _7(vec4(0.0))._m0;
        _76++;
        continue;
    }
    if (gl_LocalInvocationIndex < _86)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    if (0u < _85)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _7(vec4(float(_12)))._m0;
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

struct _4
{
    float16_t _m0;
};

struct _7
{
    vec4 _m0;
};

struct _41
{
    uint _m0;
    uint _m1;
};

struct _144
{
    uint _m0;
    uint _m1;
};

struct _234
{
    uint _m0;
    uint _m1;
};

struct _323
{
    uint _m0;
    uint _m1;
};

struct _414
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT f16vec3 _14;

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        _14 = f16vec3(float16_t(0.0));
    }
    barrier();
    _14 = f16vec3(float16_t(1.0), float16_t(2.0), float16_t(3.0));
    _144 _145;
    umulExtended(1u, 1u, _145._m1, _145._m0);
    _144 _148;
    umulExtended(_145._m0, 1u, _148._m1, _148._m0);
    bool _161 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_145._m1 > 0u)) || (_148._m1 > 0u)) || (_148._m0 > 1024u);
    EmitMeshTasksEXT(_161 ? 0u : 1u, _161 ? 0u : 1u, _161 ? 0u : 1u);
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

struct _4
{
    float16_t _m0;
};

struct _7
{
    vec4 _m0;
};

struct _41
{
    uint _m0;
    uint _m1;
};

struct _144
{
    uint _m0;
    uint _m1;
};

struct _234
{
    uint _m0;
    uint _m1;
};

struct _323
{
    uint _m0;
    uint _m1;
};

struct _414
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT f16vec3 _14;

void main()
{
    uvec2 _190 = uvec2(4294967295u);
    uint _179 = min(3u, 3u);
    uint _180 = min(1u, 1u);
    bool _183 = (_179 == 0u) || (_180 == 0u);
    uint _184 = _183 ? 0u : _179;
    uint _185 = _183 ? 0u : _180;
    SetMeshOutputsEXT(_184, _185);
    uint _176 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _190)))
        {
            break;
        }
        _190 -= uvec2(uint(_190.y == 0u), 1u);
        if (!(_176 < _184))
        {
            break;
        }
        gl_MeshVerticesEXT[_176].gl_Position = _7(vec4(0.0))._m0;
        _176++;
        continue;
    }
    if (gl_LocalInvocationIndex < _185)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    if (0u < _184)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _7(vec4(float(_14.y)))._m0;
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

struct _4
{
    float16_t _m0;
};

struct _7
{
    vec4 _m0;
};

struct _41
{
    uint _m0;
    uint _m1;
};

struct _144
{
    uint _m0;
    uint _m1;
};

struct _234
{
    uint _m0;
    uint _m1;
};

struct _323
{
    uint _m0;
    uint _m1;
};

struct _414
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT uint _16;

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        _16 = 0u;
    }
    barrier();
    _16 = 7u;
    _234 _235;
    umulExtended(1u, 1u, _235._m1, _235._m0);
    _234 _238;
    umulExtended(_235._m0, 1u, _238._m1, _238._m0);
    bool _251 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_235._m1 > 0u)) || (_238._m1 > 0u)) || (_238._m0 > 1024u);
    EmitMeshTasksEXT(_251 ? 0u : 1u, _251 ? 0u : 1u, _251 ? 0u : 1u);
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

struct _4
{
    float16_t _m0;
};

struct _7
{
    vec4 _m0;
};

struct _41
{
    uint _m0;
    uint _m1;
};

struct _144
{
    uint _m0;
    uint _m1;
};

struct _234
{
    uint _m0;
    uint _m1;
};

struct _323
{
    uint _m0;
    uint _m1;
};

struct _414
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT uint _16;

void main()
{
    uvec2 _280 = uvec2(4294967295u);
    uint _269 = min(3u, 3u);
    uint _270 = min(1u, 1u);
    bool _273 = (_269 == 0u) || (_270 == 0u);
    uint _274 = _273 ? 0u : _269;
    uint _275 = _273 ? 0u : _270;
    SetMeshOutputsEXT(_274, _275);
    uint _266 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _280)))
        {
            break;
        }
        _280 -= uvec2(uint(_280.y == 0u), 1u);
        if (!(_266 < _274))
        {
            break;
        }
        gl_MeshVerticesEXT[_266].gl_Position = _7(vec4(0.0))._m0;
        _266++;
        continue;
    }
    if (gl_LocalInvocationIndex < _275)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    if (0u < _274)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _7(vec4(float(_16)))._m0;
    }
}


///////////////////////////////////
// Entry point: "ts_bool" (task) //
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

struct _4
{
    float16_t _m0;
};

struct _7
{
    vec4 _m0;
};

struct _41
{
    uint _m0;
    uint _m1;
};

struct _144
{
    uint _m0;
    uint _m1;
};

struct _234
{
    uint _m0;
    uint _m1;
};

struct _323
{
    uint _m0;
    uint _m1;
};

struct _414
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT bool _18;

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        _18 = false;
    }
    barrier();
    _18 = true;
    _323 _324;
    umulExtended(1u, 1u, _324._m1, _324._m0);
    _323 _327;
    umulExtended(_324._m0, 1u, _327._m1, _327._m0);
    bool _340 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_324._m1 > 0u)) || (_327._m1 > 0u)) || (_327._m0 > 1024u);
    EmitMeshTasksEXT(_340 ? 0u : 1u, _340 ? 0u : 1u, _340 ? 0u : 1u);
}


///////////////////////////////////
// Entry point: "ms_bool" (mesh) //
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

struct _4
{
    float16_t _m0;
};

struct _7
{
    vec4 _m0;
};

struct _41
{
    uint _m0;
    uint _m1;
};

struct _144
{
    uint _m0;
    uint _m1;
};

struct _234
{
    uint _m0;
    uint _m1;
};

struct _323
{
    uint _m0;
    uint _m1;
};

struct _414
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT bool _18;

void main()
{
    uvec2 _369 = uvec2(4294967295u);
    uint _358 = min(3u, 3u);
    uint _359 = min(1u, 1u);
    bool _362 = (_358 == 0u) || (_359 == 0u);
    uint _363 = _362 ? 0u : _358;
    uint _364 = _362 ? 0u : _359;
    SetMeshOutputsEXT(_363, _364);
    uint _355 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _369)))
        {
            break;
        }
        _369 -= uvec2(uint(_369.y == 0u), 1u);
        if (!(_355 < _363))
        {
            break;
        }
        gl_MeshVerticesEXT[_355].gl_Position = _7(vec4(0.0))._m0;
        _355++;
        continue;
    }
    if (gl_LocalInvocationIndex < _364)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    if (0u < _363)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _7(vec4(float(_18)))._m0;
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

struct _4
{
    float16_t _m0;
};

struct _7
{
    vec4 _m0;
};

struct _41
{
    uint _m0;
    uint _m1;
};

struct _144
{
    uint _m0;
    uint _m1;
};

struct _234
{
    uint _m0;
    uint _m1;
};

struct _323
{
    uint _m0;
    uint _m1;
};

struct _414
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT _4 _20;

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        _20 = _4(float16_t(0.0));
    }
    barrier();
    _20 = _4(float16_t(1.0));
    _414 _415;
    umulExtended(1u, 1u, _415._m1, _415._m0);
    _414 _418;
    umulExtended(_415._m0, 1u, _418._m1, _418._m0);
    bool _431 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_415._m1 > 0u)) || (_418._m1 > 0u)) || (_418._m0 > 1024u);
    EmitMeshTasksEXT(_431 ? 0u : 1u, _431 ? 0u : 1u, _431 ? 0u : 1u);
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

struct _4
{
    float16_t _m0;
};

struct _7
{
    vec4 _m0;
};

struct _41
{
    uint _m0;
    uint _m1;
};

struct _144
{
    uint _m0;
    uint _m1;
};

struct _234
{
    uint _m0;
    uint _m1;
};

struct _323
{
    uint _m0;
    uint _m1;
};

struct _414
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT _4 _20;

void main()
{
    uvec2 _460 = uvec2(4294967295u);
    uint _449 = min(3u, 3u);
    uint _450 = min(1u, 1u);
    bool _453 = (_449 == 0u) || (_450 == 0u);
    uint _454 = _453 ? 0u : _449;
    uint _455 = _453 ? 0u : _450;
    SetMeshOutputsEXT(_454, _455);
    uint _446 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _460)))
        {
            break;
        }
        _460 -= uvec2(uint(_460.y == 0u), 1u);
        if (!(_446 < _454))
        {
            break;
        }
        gl_MeshVerticesEXT[_446].gl_Position = _7(vec4(0.0))._m0;
        _446++;
        continue;
    }
    if (gl_LocalInvocationIndex < _455)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    if (0u < _454)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _7(vec4(float(_20._m0)))._m0;
    }
}

