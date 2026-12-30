#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x = 3, local_size_y = 1, local_size_z = 1) in;
layout(max_vertices = 3, max_primitives = 1, triangles) out;

out gl_MeshPerVertexEXT
{
    invariant vec4 gl_Position;
} gl_MeshVerticesEXT[];

struct VertexOutput
{
    vec4 position;
    vec3 normal;
    uint material;
    vec2 uv;
    ivec4 id;
};

struct PrimitiveOutput
{
    float weight;
    uvec2 cluster;
    ivec3 offset;
};

layout(location = 0) out vec3 normal[3];
layout(location = 2) flat out uint material[3];
layout(location = 3) noperspective centroid out vec2 uv[3];
layout(location = 5) flat out ivec4 id[3];
layout(location = 1) perprimitiveEXT out float weight[1];
layout(location = 4) perprimitiveEXT out uvec2 cluster[1];
layout(location = 6) perprimitiveEXT out ivec3 offset[1];

void main()
{
    VertexOutput vertex = VertexOutput(vec4(0.0), vec3(0.0), 0u, vec2(0.0), ivec4(0));
    uint zero_init_index = 0u;
    uint _76 = min(3u, 3u);
    uint _77 = min(1u, 1u);
    bool _81 = (_76 == 0u) || (_77 == 0u);
    uint _82 = _81 ? 0u : _76;
    uint _83 = _81 ? 0u : _77;
    SetMeshOutputsEXT(_82, _83);
    if (gl_LocalInvocationIndex < _82)
    {
        gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_Position = VertexOutput(vec4(0.0), vec3(0.0), 0u, vec2(0.0), ivec4(0)).position;
        normal[gl_LocalInvocationIndex] = VertexOutput(vec4(0.0), vec3(0.0), 0u, vec2(0.0), ivec4(0)).normal;
        material[gl_LocalInvocationIndex] = VertexOutput(vec4(0.0), vec3(0.0), 0u, vec2(0.0), ivec4(0)).material;
        uv[gl_LocalInvocationIndex] = VertexOutput(vec4(0.0), vec3(0.0), 0u, vec2(0.0), ivec4(0)).uv;
        id[gl_LocalInvocationIndex] = VertexOutput(vec4(0.0), vec3(0.0), 0u, vec2(0.0), ivec4(0)).id;
    }
    if (gl_LocalInvocationIndex < _83)
    {
        gl_PrimitiveTriangleIndicesEXT[gl_LocalInvocationIndex] = uvec3(0u);
        weight[gl_LocalInvocationIndex] = PrimitiveOutput(0.0, uvec2(0u), ivec3(0)).weight;
        cluster[gl_LocalInvocationIndex] = PrimitiveOutput(0.0, uvec2(0u), ivec3(0)).cluster;
        offset[gl_LocalInvocationIndex] = PrimitiveOutput(0.0, uvec2(0u), ivec3(0)).offset;
    }
    barrier();
    vertex.position = vec4(float(gl_LocalInvocationIndex), float(gl_LocalInvocationIndex & 1u), 0.0, 1.0);
    vertex.normal = vec3(0.0, 0.0, 1.0);
    vertex.material = gl_LocalInvocationIndex;
    vertex.uv = vec2(float(gl_LocalInvocationIndex));
    vertex.id = ivec4(int(gl_LocalInvocationIndex));
    if (gl_LocalInvocationIndex < _82)
    {
        gl_MeshVerticesEXT[gl_LocalInvocationIndex].gl_Position = vertex.position;
        normal[gl_LocalInvocationIndex] = vertex.normal;
        material[gl_LocalInvocationIndex] = vertex.material;
        uv[gl_LocalInvocationIndex] = vertex.uv;
        id[gl_LocalInvocationIndex] = vertex.id;
    }
    if (gl_LocalInvocationIndex == 0u)
    {
        if (0u < _83)
        {
            gl_PrimitiveTriangleIndicesEXT[0u] = min(uvec3(0u, 1u, 2u), uvec3(_82 - 1u));
        }
        if (0u < _83)
        {
            weight[0u] = PrimitiveOutput(0.5, uvec2(1u, 2u), ivec3(-1, 0, 1)).weight;
            cluster[0u] = PrimitiveOutput(0.5, uvec2(1u, 2u), ivec3(-1, 0, 1)).cluster;
            offset[0u] = PrimitiveOutput(0.5, uvec2(1u, 2u), ivec3(-1, 0, 1)).offset;
        }
        return;
    }
    else
    {
        return;
    }
}

