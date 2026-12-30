enable primitive_index;
enable wgpu_mesh_shader;

const MAX_VERTICES = 64u;
const MAX_TRIANGLES = 124u;

struct Params {
    // Clip space units per half cell of the grid of meshlets.
    scale: vec2<f32>,
    grid_width_log2: u32,
    vertex_count: u32,
    triangle_count: u32,
    // Moves all triangles out of the clip volume, so that they are culled.
    offset: f32,
    // 0 makes all meshlets read the same data, all ones gives each its own.
    data_mask: u32,
}
struct Vertex {
    position: vec4<f32>,
    normal: vec4<f32>,
    color: vec4<f32>,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec4<f32>,
    @location(1) color: vec4<f32>,
}
struct PrimitiveOutput {
    @location(2) @interpolate(per_primitive) tint: vec4<f32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> vertices: array<Vertex>;
@group(0) @binding(2) var<storage, read> triangles: array<u32>;

override workgroup_size: u32;

fn load_vertex(meshlet: u32, i: u32) -> VertexOutput {
    let vertex = vertices[(meshlet & params.data_mask) * MAX_VERTICES + i];
    let row = meshlet >> params.grid_width_log2;
    let cell = vec2(meshlet - (row << params.grid_width_log2), row);
    let xy = (vec2<f32>(cell * 2u + 1u) + vertex.position.xy) * params.scale - 1.0;
    return VertexOutput(
        vec4(xy.x + params.offset, xy.y, vertex.position.z, 1.0),
        vertex.normal,
        vertex.color,
    );
}

fn load_triangle(meshlet: u32, i: u32) -> vec3<u32> {
    let packed = triangles[(meshlet & params.data_mask) * MAX_TRIANGLES + i];
    return vec3(packed, packed >> 8u, packed >> 16u) & vec3(0xffu);
}

fn triangle_tint(meshlet: u32, i: u32) -> vec4<f32> {
    return unpack4x8unorm((meshlet * MAX_TRIANGLES + i + 1u) * 2654435761u);
}

@mesh(triangles)
@vertices(MAX_VERTICES, VertexOutput)
@primitives(MAX_TRIANGLES, PrimitiveOutput)
@workgroup_size(workgroup_size)
fn ms_main(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) invocation: u32,
) {
    let meshlet = (group.y << params.grid_width_log2) + group.x;
    setMeshOutputs(params.vertex_count, params.triangle_count);

    for (var i = invocation; i < params.vertex_count; i += workgroup_size) {
        setVertex(i, load_vertex(meshlet, i));
    }
    for (var i = invocation; i < params.triangle_count; i += workgroup_size) {
        setPrimitiveIndices(i, load_triangle(meshlet, i));
        setPrimitive(i, PrimitiveOutput(triangle_tint(meshlet, i)));
    }
}

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    return load_vertex(index / MAX_VERTICES, index % MAX_VERTICES);
}

fn shade(normal: vec4<f32>, color: vec4<f32>, tint: vec4<f32>) -> vec4<f32> {
    return color * tint + normal * 0.25;
}

@fragment
fn fs_mesh(vertex: VertexOutput, primitive: PrimitiveOutput) -> @location(0) vec4<f32> {
    return shade(vertex.normal, vertex.color, primitive.tint);
}

// Without the position, because naga's HLSL puts `primitive_index` before it, which D3D12 rejects.
@fragment
fn fs_vertex(
    @location(0) normal: vec4<f32>,
    @location(1) color: vec4<f32>,
    @builtin(primitive_index) index: u32,
) -> @location(0) vec4<f32> {
    let tint = triangle_tint(index / MAX_TRIANGLES, index % MAX_TRIANGLES);
    return shade(normal, color, tint);
}
