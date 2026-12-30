// Everything that can be indexed with `view_index`. D3D12 forbids temporary arrays for it.
enable wgpu_mesh_shader;

struct Uniforms {
    v: vec4<f32>,
    m: mat4x4<f32>,
    narrows: array<mat2x2<f32>, 2>,
    m3s: array<mat3x3<f32>, 2>,
    narrow: mat3x2<f32>,
}
struct Immediates {
    v: vec4<f32>,
    m: mat3x3<f32>,
    narrow: mat2x2<f32>,
}
struct Item {
    scale: f32,
    offset: vec3<f32>,
    narrow: mat2x2<f32>,
    m: mat3x3<f32>,
    values: array<f32, 2>,
    narrows: array<mat2x2<f32>, 2>,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

const ABSTRACT = array(-0.5, 0.5);
const TYPED: array<vec2<f32>, 2> = array(vec2(1.0, 2.0), vec2(3.0));
const NESTED = array(array(1.0, 2.0), array(3.0, 4.0));
const MATRICES = array(mat2x2(1.0, 2.0, 3.0, 4.0), mat2x2<f32>());
const ITEMS = array(
    Item(1.0, vec3(2.0), mat2x2(1.0, 2.0, 3.0, 4.0), mat3x3<f32>(), array(5.0, 6.0), array<mat2x2<f32>, 2>()),
    Item(),
);
const VECTOR = vec3(1u, 2u, 3u);
const MATRIX = mat4x3(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0);
const ZEROS = array<vec2<i32>, 3>();

@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var<uniform> narrow: mat2x2<f32>;
@group(0) @binding(2) var<storage, read> stored: Uniforms;
var<immediate> immediates: Immediates;

fn memory(view: u32) -> f32 {
    var next = view;
    if next == 0 { next = 1; }
    let last = next;

    var sum = uniforms.v[view] + uniforms.v[view + 1] + uniforms.v[last];
    sum += uniforms.m[view].x + uniforms.m[view][view] + uniforms.m[1][last];
    sum += uniforms.narrow[view].y + uniforms.narrow[view][last] + uniforms.narrow[1][view];
    sum += uniforms.narrows[view][view][view] + uniforms.narrows[1][view].x;
    sum += uniforms.m3s[view][view][view + 1];
    sum += narrow[view].x + narrow[view][view];
    sum += stored.v[view] + stored.m[view][last] + stored.narrow[last][view];
    sum += immediates.v[view] + immediates.v[view + 1] + immediates.v[last];
    sum += immediates.m[view].x + immediates.m[view][last] + immediates.m[2][view];
    sum += immediates.narrow[view].x + immediates.narrow[last][view];
    return sum;
}

fn constants(i: u32, view: u32) -> f32 {
    const LOCAL = array(vec2(5.0, 6.0), vec2(7.0, 8.0));
    const LOCAL_TYPED: array<f32, 3> = array(5.0, 6.0, 7.0);

    var sum = ABSTRACT[view] + ABSTRACT[view + 1] + TYPED[view].x + TYPED[i][view];
    sum += LOCAL[view].y + LOCAL[i][view] + LOCAL_TYPED[view];
    sum += array(1.0, 2.0, 3.0)[view] + vec2(1.0, 2.0)[view];
    sum += f32(VECTOR[view]) + f32(ZEROS[view].x);
    sum += MATRIX[view].x + MATRIX[view][view] + MATRIX[1][view];
    sum += NESTED[i][view] + NESTED[view][view];
    sum += MATRICES[i][view].x + MATRICES[i][view][view] + MATRICES[view][1][view];
    sum += ITEMS[view].scale + ITEMS[view].offset[view] + ITEMS[i].values[view];
    sum += ITEMS[view].narrow[view].x + ITEMS[i].narrow[view][view] + ITEMS[i].m[view][view];
    sum += ITEMS[i].narrows[view][view].x + ITEMS[view].narrows[i][view][view];

    let array_row = NESTED[i];
    let vector_row = TYPED[i];
    let matrix = MATRICES[i];
    let column = matrix[view];
    let item = ITEMS[i];
    let narrows = item.narrows;
    let whole = NESTED;
    sum += array_row[view] + vector_row[view] + matrix[view][view] + column[view];
    sum += item.values[view] + item.m[view][view] + whole[i][view] + narrows[view][1][view];
    return sum;
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(3)
fn ms_main(@builtin(local_invocation_index) index: u32, @builtin(view_index) view: u32) {
    setMeshOutputs(3, 1);
    let i = index % 2;
    setVertex(index, VertexOutput(vec4(memory(view), constants(i, view), ITEMS[view].m[i].xy)));
    if index == 0 {
        setPrimitiveIndices(0, vec3(0, 1, 2));
    }
}
