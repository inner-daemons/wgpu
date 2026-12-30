#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 4, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 4, max_primitives = 4, points) out;

struct VertexOutput
{
    vec4 position;
};

void main()
{
    uint zero_init_index = 0u;
    uint _33 = min(4u, 4u);
    uint _34 = min(4u, 4u);
    bool _38 = (_33 == 0u) || (_34 == 0u);
    uint _39 = _38 ? 0u : _33;
    uint _40 = _38 ? 0u : _34;
    SetMeshOutputsEXT(_39, _40);
    if (gl_LocalInvocationIndex < _39)
    {
        vec4 _44 = VertexOutput(vec4(0.0)).position;
        _44.y = -_44.y;
        gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_Position = _44;
        gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_PointSize = 1.0;
    }
    if (gl_LocalInvocationIndex < _40)
    {
        gl_PrimitivePointIndicesEXT[gl_LocalInvocationIndex] = 0u;
    }
    barrier();
    if (gl_LocalInvocationIndex < _39)
    {
        vec4 _67 = VertexOutput(vec4(float(gl_LocalInvocationIndex) / 4.0, 0.0, 0.0, 1.0)).position;
        _67.y = -_67.y;
        gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_Position = _67;
        gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_PointSize = 1.0;
    }
    if (gl_LocalInvocationIndex < _40)
    {
        gl_PrimitivePointIndicesEXT[gl_LocalInvocationIndex] = min(gl_LocalInvocationIndex, (_39 - 1u));
    }
}

