///////////////////////////////////
// Entry point: "ts_main" (task) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;

struct Payload
{
    vec4 color_mask;
};

struct VertexOutput
{
    vec4 position;
    vec4 color;
};

struct PrimitiveOutput
{
    bool cull;
    vec4 color_mask;
};

struct PrimitiveInput
{
    vec4 color_mask;
};

struct _40
{
    uint _m0;
    uint _m1;
};

taskPayloadSharedEXT Payload payload;

void main()
{
    if (gl_LocalInvocationIndex == 0u)
    {
        payload = Payload(vec4(0.0));
    }
    barrier();
    payload.color_mask = vec4(1.0, 1.0, 0.0, 1.0);
    _40 _41;
    umulExtended(1u, 1u, _41._m1, _41._m0);
    _40 _44;
    umulExtended(_41._m0, 1u, _44._m1, _44._m0);
    bool _57 = (((((1u > 256u) || (1u > 256u)) || (1u > 256u)) || (_41._m1 > 0u)) || (_44._m1 > 0u)) || (_44._m0 > 1024u);
    EmitMeshTasksEXT(_57 ? 0u : 1u, _57 ? 0u : 1u, _57 ? 0u : 1u);
}


///////////////////////////////////
// Entry point: "ms_main" (mesh) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

struct Payload
{
    vec4 color_mask;
};

struct VertexOutput
{
    vec4 position;
    vec4 color;
};

struct PrimitiveOutput
{
    bool cull;
    vec4 color_mask;
};

struct PrimitiveInput
{
    vec4 color_mask;
};

struct _40
{
    uint _m0;
    uint _m1;
};

const vec4 _86[3] = vec4[](vec4(0.0, 1.0, 0.0, 1.0), vec4(-1.0, -1.0, 0.0, 1.0), vec4(1.0, -1.0, 0.0, 1.0));
const vec4 _89[3] = vec4[](vec4(0.0, 1.0, 0.0, 1.0), vec4(0.0, 0.0, 1.0, 1.0), vec4(1.0, 0.0, 0.0, 1.0));

layout(location = 0) out vec4 color[3];
layout(location = 1) perprimitiveEXT out vec4 color_mask[1];
taskPayloadSharedEXT Payload payload;

void main()
{
    uint i = 0u;
    uvec2 loop_bound = uvec2(4294967295u);
    uvec2 loop_bound_1 = uvec2(4294967295u);
    uint _102 = min(3u, 3u);
    uint _103 = min(1u, 1u);
    bool _106 = (_102 == 0u) || (_103 == 0u);
    uint _107 = _106 ? 0u : _102;
    uint _108 = _106 ? 0u : _103;
    SetMeshOutputsEXT(_107, _108);
    uint zero_init_index = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), loop_bound)))
        {
            break;
        }
        loop_bound -= uvec2(uint(loop_bound.y == 0u), 1u);
        if (!(zero_init_index < _107))
        {
            break;
        }
        vec4 _134 = VertexOutput(vec4(0.0), vec4(0.0)).position;
        _134.y = -_134.y;
        gl_MeshVerticesEXT[zero_init_index].gl_Position = _134;
        color[zero_init_index] = VertexOutput(vec4(0.0), vec4(0.0)).color;
        zero_init_index++;
        continue;
    }
    if (gl_LocalInvocationIndex < _108)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
        gl_MeshPrimitivesEXT[gl_LocalInvocationIndex].gl_CullPrimitiveEXT = PrimitiveOutput(false, vec4(0.0)).cull;
        color_mask[gl_LocalInvocationIndex] = PrimitiveOutput(false, vec4(0.0)).color_mask;
    }
    barrier();
    for (;;)
    {
        if (all(equal(uvec2(0u), loop_bound_1)))
        {
            break;
        }
        loop_bound_1 -= uvec2(uint(loop_bound_1.y == 0u), 1u);
        if (!(i < 3u))
        {
            break;
        }
        VertexOutput _191 = VertexOutput(_86[i], _89[i] * payload.color_mask);
        if (i < _107)
        {
            vec4 _195 = _191.position;
            _195.y = -_195.y;
            gl_MeshVerticesEXT[i].gl_Position = _195;
            color[i] = _191.color;
        }
        i++;
        continue;
    }
    if (0u < _108)
    {
        gl_PrimitiveTriangleIndicesEXT[0u] = min(uvec3(0u, 1u, 2u), uvec3(_107 - 1u));
    }
    if (0u < _108)
    {
        gl_MeshPrimitivesEXT[0u].gl_CullPrimitiveEXT = PrimitiveOutput(false, vec4(1.0, 0.0, 1.0, 1.0)).cull;
        color_mask[0u] = PrimitiveOutput(false, vec4(1.0, 0.0, 1.0, 1.0)).color_mask;
    }
}


///////////////////////////////////
// Entry point: "fs_main" (frag) //
///////////////////////////////////
#version 460
#extension GL_EXT_mesh_shader : require

struct Payload
{
    vec4 color_mask;
};

struct VertexOutput
{
    vec4 position;
    vec4 color;
};

struct PrimitiveOutput
{
    bool cull;
    vec4 color_mask;
};

struct PrimitiveInput
{
    vec4 color_mask;
};

struct _40
{
    uint _m0;
    uint _m1;
};

layout(location = 0) in vec4 color;
layout(location = 1) perprimitiveEXT in vec4 color_mask;
layout(location = 0) out vec4 _226;

void main()
{
    _226 = VertexOutput(gl_FragCoord, color).color * PrimitiveInput(color_mask).color_mask;
}

