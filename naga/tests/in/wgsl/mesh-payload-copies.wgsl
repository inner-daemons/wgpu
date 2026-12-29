enable wgpu_mesh_shader;

struct Inner {
    a: vec3<f32>,
    b: vec2<f32>,
}
struct Nested {
    inner: Inner,
    transform: mat3x3<f32>,
}
struct Payload {
    vectors: array<vec3<f32>, 4>,
    structures: array<Inner, 2>,
    nested: Nested,
    matrices: array<mat4x4<f32>, 2>,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

var<task_payload> payload: Payload;

fn sum(p: Payload) -> f32 {
    return p.vectors[1].x + p.structures[1].b.y + p.nested.transform[2].z + p.matrices[1][2].w;
}

@task @payload(payload) @workgroup_size(1)
fn ts_main() {
    var copy = payload;
    copy.vectors[2] = vec3(1.0);
    payload = copy;
    payload = Payload(copy.vectors, copy.structures, copy.nested, copy.matrices);
    let before = payload;
    payload.structures[1] = before.structures[0];
    payload.nested.inner = payload.structures[1];
    payload.matrices[0] = before.matrices[1];
    payload.vectors[0].x = sum(payload) + sum(before);
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_main() {
    setMeshOutputs(3, 1);
    let p = payload;
    let structure = payload.structures[1];
    setVertex(0, VertexOutput(vec4(structure.a, sum(p))));
    setVertex(1, VertexOutput(vec4(sum(payload))));
}
