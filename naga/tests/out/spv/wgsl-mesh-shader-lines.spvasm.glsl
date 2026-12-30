#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 2, max_primitives = 1, lines) out;

struct _5
{
    vec4 _m0;
    vec4 _m1;
};

struct _6
{
    float _m0;
};

layout(location = 0) out vec4 _18[2];
layout(location = 1) perprimitiveEXT out float _29[1];

void main()
{
    uvec2 _69 = uvec2(4294967295u);
    uint _52 = min(2u, 2u);
    uint _53 = min(1u, 1u);
    bool _57 = (_52 == 0u) || (_53 == 0u);
    uint _58 = _57 ? 0u : _52;
    uint _59 = _57 ? 0u : _53;
    SetMeshOutputsEXT(_58, _59);
    uint _48 = gl_LocalInvocationIndex;
    for (;;)
    {
        if (all(equal(uvec2(0u), _69)))
        {
            break;
        }
        _69 -= uvec2(uint(_69.y == 0u), 1u);
        if (!(_48 < _58))
        {
            break;
        }
        gl_MeshVerticesEXT[_48].gl_Position = _5(vec4(0.0), vec4(0.0))._m0;
        _18[_48] = _5(vec4(0.0), vec4(0.0))._m1;
        _48++;
        continue;
    }
    if (gl_LocalInvocationIndex < _59)
    {
        gl_PrimitiveLineIndicesEXT[gl_LocalInvocationIndex] = uvec2(0u);
        _29[gl_LocalInvocationIndex] = _6(0.0)._m0;
    }
    barrier();
    if (0u < _58)
    {
        gl_MeshVerticesEXT[0u].gl_Position = _5(vec4(-1.0, 0.0, 0.0, 1.0), vec4(1.0))._m0;
        _18[0u] = _5(vec4(-1.0, 0.0, 0.0, 1.0), vec4(1.0))._m1;
    }
    if (1u < _58)
    {
        gl_MeshVerticesEXT[1u].gl_Position = _5(vec4(1.0, 0.0, 0.0, 1.0), vec4(0.5))._m0;
        _18[1u] = _5(vec4(1.0, 0.0, 0.0, 1.0), vec4(0.5))._m1;
    }
    if (0u < _59)
    {
        gl_PrimitiveLineIndicesEXT[0u] = min(uvec2(0u, 1u), uvec2(_58 - 1u));
    }
    if (0u < _59)
    {
        _29[0u] = _6(2.0)._m0;
    }
}

