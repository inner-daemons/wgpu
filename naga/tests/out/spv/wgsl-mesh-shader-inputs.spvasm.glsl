/////////////////////////////////////////
// Entry point: "ts_parameters" (task) //
/////////////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
#extension GL_EXT_multiview : require
#extension GL_KHR_shader_subgroup_basic : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;

struct _4
{
    uint _m0;
};

struct _6
{
    uvec3 _m0;
    uvec3 _m1;
    uint _m2;
    uvec3 _m3;
    uvec3 _m4;
    uint _m5;
    uint _m6;
    uint _m7;
    uint _m8;
};

struct _7
{
    uint _m0;
    uvec3 _m1;
};

struct _8
{
    uint _m0;
    uint _m1;
};

struct _11
{
    vec4 _m0;
};

struct _93
{
    uint _m0;
    uint _m1;
};

struct _142
{
    uint _m0;
    uint _m1;
};

struct _182
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT _4 _12;

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        _12 = _4(0u);
    }
    barrier();
    _12._m0 = ((((((((gl_GlobalInvocationID.x + gl_LocalInvocationID.x) + gl_LocalInvocationIndex) + gl_WorkGroupID.x) + gl_NumWorkGroups.x) + gl_NumSubgroups) + gl_SubgroupID) + gl_SubgroupSize) + gl_SubgroupInvocationID) + uint(gl_DrawID);
    _93 _94;
    umulExtended(1u, 1u, _94._m1, _94._m0);
    _93 _97;
    umulExtended(_94._m0, 1u, _97._m1, _97._m0);
    bool _110 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_94._m1 > 0u)) || (_97._m1 > 0u)) || (_97._m0 > 1024u);
    EmitMeshTasksEXT(_110 ? 0u : 1u, _110 ? 0u : 1u, _110 ? 0u : 1u);
}


////////////////////////////////////////
// Entry point: "ts_structure" (task) //
////////////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
#extension GL_EXT_multiview : require
#extension GL_KHR_shader_subgroup_basic : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;

struct _4
{
    uint _m0;
};

struct _6
{
    uvec3 _m0;
    uvec3 _m1;
    uint _m2;
    uvec3 _m3;
    uvec3 _m4;
    uint _m5;
    uint _m6;
    uint _m7;
    uint _m8;
};

struct _7
{
    uint _m0;
    uvec3 _m1;
};

struct _8
{
    uint _m0;
    uint _m1;
};

struct _11
{
    vec4 _m0;
};

struct _93
{
    uint _m0;
    uint _m1;
};

struct _142
{
    uint _m0;
    uint _m1;
};

struct _182
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT _4 _12;

uint _16(_6 _15)
{
    return (((((((_15._m0.x + _15._m1.x) + _15._m2) + _15._m3.x) + _15._m4.x) + _15._m5) + _15._m6) + _15._m7) + _15._m8;
}

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        _12 = _4(0u);
    }
    barrier();
    _12._m0 = _16(_6(gl_GlobalInvocationID, gl_LocalInvocationID, gl_LocalInvocationIndex, gl_WorkGroupID, gl_NumWorkGroups, gl_NumSubgroups, gl_SubgroupID, gl_SubgroupSize, gl_SubgroupInvocationID));
    _142 _143;
    umulExtended(1u, 1u, _143._m1, _143._m0);
    _142 _146;
    umulExtended(_143._m0, 1u, _146._m1, _146._m0);
    bool _159 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_143._m1 > 0u)) || (_146._m1 > 0u)) || (_146._m0 > 1024u);
    EmitMeshTasksEXT(_159 ? 0u : 1u, _159 ? 0u : 1u, _159 ? 0u : 1u);
}


/////////////////////////////////////////
// Entry point: "ts_draw_index" (task) //
/////////////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
#extension GL_EXT_multiview : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;

struct _4
{
    uint _m0;
};

struct _6
{
    uvec3 _m0;
    uvec3 _m1;
    uint _m2;
    uvec3 _m3;
    uvec3 _m4;
    uint _m5;
    uint _m6;
    uint _m7;
    uint _m8;
};

struct _7
{
    uint _m0;
    uvec3 _m1;
};

struct _8
{
    uint _m0;
    uint _m1;
};

struct _11
{
    vec4 _m0;
};

struct _93
{
    uint _m0;
    uint _m1;
};

struct _142
{
    uint _m0;
    uint _m1;
};

struct _182
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT _4 _12;

void main()
{
    _7 _164 = _7(uint(gl_DrawID), gl_WorkGroupID);
    if (gl_LocalInvocationIndex == 0u)
    {
        _12 = _4(0u);
    }
    barrier();
    _12._m0 = _164._m0 + _164._m1.x;
    _182 _183;
    umulExtended(1u, 1u, _183._m1, _183._m0);
    _182 _186;
    umulExtended(_183._m0, 1u, _186._m1, _186._m0);
    bool _199 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_183._m1 > 0u)) || (_186._m1 > 0u)) || (_186._m0 > 1024u);
    EmitMeshTasksEXT(_199 ? 0u : 1u, _199 ? 0u : 1u, _199 ? 0u : 1u);
}


/////////////////////////////////////////
// Entry point: "ms_parameters" (mesh) //
/////////////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
#extension GL_EXT_multiview : require
#extension GL_KHR_shader_subgroup_basic : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

struct _4
{
    uint _m0;
};

struct _6
{
    uvec3 _m0;
    uvec3 _m1;
    uint _m2;
    uvec3 _m3;
    uvec3 _m4;
    uint _m5;
    uint _m6;
    uint _m7;
    uint _m8;
};

struct _7
{
    uint _m0;
    uvec3 _m1;
};

struct _8
{
    uint _m0;
    uint _m1;
};

struct _11
{
    vec4 _m0;
};

struct _93
{
    uint _m0;
    uint _m1;
};

struct _142
{
    uint _m0;
    uint _m1;
};

struct _182
{
    uint _m0;
    uint _m1;
};

void main()
{
    uvec2 _258 = uvec2(4294967295u);
    uint _241 = min(3u, 3u);
    uint _242 = min(1u, 1u);
    bool _245 = (_241 == 0u) || (_242 == 0u);
    uint _246 = _245 ? 0u : _241;
    uint _247 = _245 ? 0u : _242;
    SetMeshOutputsEXT(_246, _247);
    uint _237 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _258)))
        {
            break;
        }
        _258 -= uvec2(uint(_258.y == 0u), 1u);
        if (!(_237 < _246))
        {
            break;
        }
        gl_MeshVerticesEXT[_237].gl_Position = _11(vec4(0.0))._m0;
        _237++;
        continue;
    }
    if (gl_LocalInvocationIndex < _247)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
    }
    barrier();
    if (0u < _246)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _11(vec4(float((((((((((gl_GlobalInvocationID.x + gl_LocalInvocationID.x) + gl_LocalInvocationIndex) + gl_WorkGroupID.x) + gl_NumWorkGroups.x) + gl_NumSubgroups) + gl_SubgroupID) + gl_SubgroupSize) + gl_SubgroupInvocationID) + uint(gl_DrawID)) + gl_ViewIndex)))._m0;
    }
}


////////////////////////////////////////
// Entry point: "ms_structure" (mesh) //
////////////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
#extension GL_EXT_multiview : require
#extension GL_KHR_shader_subgroup_basic : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

struct _4
{
    uint _m0;
};

struct _6
{
    uvec3 _m0;
    uvec3 _m1;
    uint _m2;
    uvec3 _m3;
    uvec3 _m4;
    uint _m5;
    uint _m6;
    uint _m7;
    uint _m8;
};

struct _7
{
    uint _m0;
    uvec3 _m1;
};

struct _8
{
    uint _m0;
    uint _m1;
};

struct _11
{
    vec4 _m0;
};

struct _93
{
    uint _m0;
    uint _m1;
};

struct _142
{
    uint _m0;
    uint _m1;
};

struct _182
{
    uint _m0;
    uint _m1;
};

uint _16(_6 _15)
{
    return (((((((_15._m0.x + _15._m1.x) + _15._m2) + _15._m3.x) + _15._m4.x) + _15._m5) + _15._m6) + _15._m7) + _15._m8;
}

void main()
{
    uvec2 _348 = uvec2(4294967295u);
    _6 _306 = _6(gl_GlobalInvocationID, gl_LocalInvocationID, gl_LocalInvocationIndex, gl_WorkGroupID, gl_NumWorkGroups, gl_NumSubgroups, gl_SubgroupID, gl_SubgroupSize, gl_SubgroupInvocationID);
    uint _336 = min(3u, 3u);
    uint _337 = min(1u, 1u);
    bool _340 = (_336 == 0u) || (_337 == 0u);
    uint _341 = _340 ? 0u : _336;
    uint _342 = _340 ? 0u : _337;
    SetMeshOutputsEXT(_341, _342);
    uint _343 = _306._m2;
    uint _333 = _343;
    for (;;)
    {
        if (all(equal(uvec2(0u), _348)))
        {
            break;
        }
        _348 -= uvec2(uint(_348.y == 0u), 1u);
        if (!(_333 < _341))
        {
            break;
        }
        gl_MeshVerticesEXT[_333].gl_Position = _11(vec4(0.0))._m0;
        _333++;
        continue;
    }
    if (_343 < _342)
    {
        gl_PrimitiveTriangleIndicesEXT[_343] = uvec3(0u);
    }
    barrier();
    if (0u < _341)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _11(vec4(float(_16(_306))))._m0;
    }
}


/////////////////////////////////////////////
// Entry point: "ms_two_structures" (mesh) //
/////////////////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
#extension GL_EXT_multiview : require
#extension GL_KHR_shader_subgroup_basic : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

struct _4
{
    uint _m0;
};

struct _6
{
    uvec3 _m0;
    uvec3 _m1;
    uint _m2;
    uvec3 _m3;
    uvec3 _m4;
    uint _m5;
    uint _m6;
    uint _m7;
    uint _m8;
};

struct _7
{
    uint _m0;
    uvec3 _m1;
};

struct _8
{
    uint _m0;
    uint _m1;
};

struct _11
{
    vec4 _m0;
};

struct _93
{
    uint _m0;
    uint _m1;
};

struct _142
{
    uint _m0;
    uint _m1;
};

struct _182
{
    uint _m0;
    uint _m1;
};

uint _16(_6 _15)
{
    return (((((((_15._m0.x + _15._m1.x) + _15._m2) + _15._m3.x) + _15._m4.x) + _15._m5) + _15._m6) + _15._m7) + _15._m8;
}

void main()
{
    uvec2 _428 = uvec2(4294967295u);
    _6 _381 = _6(gl_GlobalInvocationID, gl_LocalInvocationID, gl_LocalInvocationIndex, gl_WorkGroupID, gl_NumWorkGroups, gl_NumSubgroups, gl_SubgroupID, gl_SubgroupSize, gl_SubgroupInvocationID);
    _8 _400 = _8(uint(gl_DrawID), gl_ViewIndex);
    uint _416 = min(3u, 3u);
    uint _417 = min(1u, 1u);
    bool _420 = (_416 == 0u) || (_417 == 0u);
    uint _421 = _420 ? 0u : _416;
    uint _422 = _420 ? 0u : _417;
    SetMeshOutputsEXT(_421, _422);
    uint _423 = _381._m2;
    uint _413 = _423;
    for (;;)
    {
        if (all(equal(uvec2(0u), _428)))
        {
            break;
        }
        _428 -= uvec2(uint(_428.y == 0u), 1u);
        if (!(_413 < _421))
        {
            break;
        }
        gl_MeshVerticesEXT[_413].gl_Position = _11(vec4(0.0))._m0;
        _413++;
        continue;
    }
    if (_423 < _422)
    {
        gl_PrimitiveTriangleIndicesEXT[_423] = uvec3(0u);
    }
    barrier();
    if (0u < _421)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _11(vec4(float((_16(_381) + _400._m0) + _400._m1)))._m0;
    }
}

