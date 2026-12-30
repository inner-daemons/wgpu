#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 1, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 64, max_primitives = 124, triangles) out;

struct _5
{
    vec4 _m0;
    vec4 _m1;
};

struct _7
{
    bool _m0;
};

layout(set = 0, binding = 0, std140) uniform _11_10
{
    uvec2 _m0;
} _10;

layout(location = 0) out vec4 _19[64];

void main()
{
    uint _43 = min(_10._m0.x, 64u);
    uint _44 = min(_10._m0.y, 124u);
    bool _47 = (_43 == 0u) || (_44 == 0u);
    SetMeshOutputsEXT(_47 ? 0u : _43, _47 ? 0u : _44);
}

