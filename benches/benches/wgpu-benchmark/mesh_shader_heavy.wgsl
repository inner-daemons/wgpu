enable wgpu_mesh_shader;

struct Params {
    // Clip space units per half cell of the grid of meshlets.
    scale: vec2<f32>,
    grid_width_log2: u32,
    vertex_count: u32,
    triangle_count: u32,
    // Moves all triangles out of the clip volume, so that they are culled.
    offset: f32,
    data_mask: u32,
    one: u32,
    zero: u32,
}

@group(0) @binding(0) var<uniform> params: Params;

override workgroup_size: u32;
override extra_steps: u32;

const MANY_VERTICES = 256u;
const FEW_TRIANGLES = 16u;

struct ManyVerticesOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) a: vec4<f32>,
    @location(1) b: vec4<f32>,
    @location(2) c: vec4<f32>,
    @location(3) d: vec4<f32>,
    @location(4) e: vec4<f32>,
}
struct FewPrimitivesOutput {
    @location(5) @interpolate(per_primitive) tint: vec4<f32>,
}

const FEW_VERTICES = 64u;
const MANY_TRIANGLES = 256u;

struct FewVerticesOutput {
    @builtin(position) position: vec4<f32>,
}
struct ManyPrimitivesOutput {
    @location(0) @interpolate(per_primitive) a: vec4<f32>,
    @location(1) @interpolate(per_primitive) b: vec4<f32>,
    @location(2) @interpolate(per_primitive) c: vec4<f32>,
    @location(3) @interpolate(per_primitive) d: vec4<f32>,
    @location(4) @interpolate(per_primitive) e: vec4<f32>,
}

const TYPICAL_VERTICES = 64u;
const TYPICAL_TRIANGLES = 124u;

struct TypicalVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) a: vec4<f32>,
    @location(1) b: vec4<f32>,
}
struct TypicalPrimitiveOutput {
    @location(2) @interpolate(per_primitive) tint: vec4<f32>,
}

fn hash(meshlet: u32, i: u32) -> u32 {
    let x = (meshlet * 256u + i + 1u) * 2654435761u;
    return x ^ (x >> 15u);
}

// Returns `x`, which the compiler can't know. The steps only make the shader slower.
fn work(x: u32) -> u32 {
    var result = x;
    for (var i = 0u; i < extra_steps; i++) {
        result = (result * params.one) ^ params.zero;
    }
    return result;
}

fn vertex_position(meshlet: u32, hash: u32) -> vec4<f32> {
    let row = meshlet >> params.grid_width_log2;
    let cell = vec2(meshlet - (row << params.grid_width_log2), row);
    let local = unpack2x16snorm(hash) * 0.9;
    let xy = (vec2<f32>(cell * 2u + 1u) + local) * params.scale - 1.0;
    return vec4(xy.x + params.offset, xy.y, 0.5, 1.0);
}

fn typical_vertex_output(meshlet: u32, i: u32) -> TypicalVertexOutput {
    let hash = work(hash(meshlet, i));
    return TypicalVertexOutput(
        vertex_position(meshlet, hash),
        unpack4x8unorm(hash * 3u),
        unpack4x8unorm(hash * 5u),
    );
}

fn typical_triangle_indices(i: u32) -> vec3<u32> {
    let round = i / TYPICAL_VERTICES;
    return (vec3(i) + vec3(0u, 1u + round, 17u + 3u * round)) % TYPICAL_VERTICES;
}

fn typical_primitive_output(meshlet: u32, i: u32) -> TypicalPrimitiveOutput {
    return TypicalPrimitiveOutput(unpack4x8unorm(work(hash(meshlet, i)) * 13u));
}

fn many_vertices_output(meshlet: u32, i: u32) -> ManyVerticesOutput {
    let hash = work(hash(meshlet, i));
    return ManyVerticesOutput(
        vertex_position(meshlet, hash),
        unpack4x8unorm(hash * 3u),
        unpack4x8unorm(hash * 5u),
        unpack4x8unorm(hash * 7u),
        unpack4x8unorm(hash * 9u),
        unpack4x8unorm(hash * 11u),
    );
}

// Different meshlets use different vertices, so that the image shows all of them.
fn few_triangles_indices(meshlet: u32, i: u32) -> vec3<u32> {
    return (vec3((meshlet * FEW_TRIANGLES + i) * 3u) + vec3(0u, 1u, 2u)) % MANY_VERTICES;
}

fn few_primitives_output(meshlet: u32, i: u32) -> FewPrimitivesOutput {
    return FewPrimitivesOutput(unpack4x8unorm(hash(meshlet, i) * 13u));
}

fn few_vertices_output(meshlet: u32, i: u32) -> FewVerticesOutput {
    return FewVerticesOutput(vertex_position(meshlet, hash(meshlet, i)));
}

fn many_triangles_indices(i: u32) -> vec3<u32> {
    let round = i / FEW_VERTICES;
    return (vec3(i) + vec3(0u, 1u + round, 17u + 3u * round)) % FEW_VERTICES;
}

fn many_primitives_output(meshlet: u32, i: u32) -> ManyPrimitivesOutput {
    let hash = work(hash(meshlet, i));
    return ManyPrimitivesOutput(
        unpack4x8unorm(hash * 3u),
        unpack4x8unorm(hash * 5u),
        unpack4x8unorm(hash * 7u),
        unpack4x8unorm(hash * 9u),
        unpack4x8unorm(hash * 11u),
    );
}

@mesh(triangles)
@vertices(TYPICAL_VERTICES, TypicalVertexOutput)
@primitives(TYPICAL_TRIANGLES, TypicalPrimitiveOutput)
@workgroup_size(workgroup_size)
fn ms_typical(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) invocation: u32,
) {
    let meshlet = (group.y << params.grid_width_log2) + group.x;
    setMeshOutputs(params.vertex_count, params.triangle_count);

    for (var i = invocation; i < params.vertex_count; i += workgroup_size) {
        setVertex(i, typical_vertex_output(meshlet, i));
    }
    for (var i = invocation; i < params.triangle_count; i += workgroup_size) {
        setPrimitiveIndices(i, typical_triangle_indices(i));
        setPrimitive(i, typical_primitive_output(meshlet, i));
    }
}

@mesh(triangles)
@vertices(MANY_VERTICES, ManyVerticesOutput)
@primitives(FEW_TRIANGLES, FewPrimitivesOutput)
@workgroup_size(workgroup_size)
fn ms_vertices(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) invocation: u32,
) {
    let meshlet = (group.y << params.grid_width_log2) + group.x;
    setMeshOutputs(params.vertex_count, params.triangle_count);

    for (var i = invocation; i < params.vertex_count; i += workgroup_size) {
        setVertex(i, many_vertices_output(meshlet, i));
    }
    for (var i = invocation; i < params.triangle_count; i += workgroup_size) {
        setPrimitiveIndices(i, few_triangles_indices(meshlet, i));
        setPrimitive(i, few_primitives_output(meshlet, i));
    }
}

@mesh(triangles)
@vertices(FEW_VERTICES, FewVerticesOutput)
@primitives(MANY_TRIANGLES, ManyPrimitivesOutput)
@workgroup_size(workgroup_size)
fn ms_primitives(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) invocation: u32,
) {
    let meshlet = (group.y << params.grid_width_log2) + group.x;
    setMeshOutputs(params.vertex_count, params.triangle_count);

    for (var i = invocation; i < params.vertex_count; i += workgroup_size) {
        setVertex(i, few_vertices_output(meshlet, i));
    }
    for (var i = invocation; i < params.triangle_count; i += workgroup_size) {
        setPrimitiveIndices(i, many_triangles_indices(i));
        setPrimitive(i, many_primitives_output(meshlet, i));
    }
}

@fragment
fn fs_typical(
    vertex: TypicalVertexOutput,
    primitive: TypicalPrimitiveOutput,
) -> @location(0) vec4<f32> {
    return vertex.a + vertex.b * 0.9 + primitive.tint;
}

@fragment
fn fs_vertices(
    vertex: ManyVerticesOutput,
    primitive: FewPrimitivesOutput,
) -> @location(0) vec4<f32> {
    return vertex.a + vertex.b * 0.9 + vertex.c * 0.8 + vertex.d * 0.7 + vertex.e * 0.6
        + primitive.tint;
}

@fragment
fn fs_primitives(primitive: ManyPrimitivesOutput) -> @location(0) vec4<f32> {
    return primitive.a + primitive.b * 0.9 + primitive.c * 0.8 + primitive.d * 0.7
        + primitive.e * 0.6;
}
