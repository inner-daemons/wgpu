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
    return (((p.vectors[1].x + p.structures[1].b.y) + p.nested.transform[2].z) + p.matrices[1][2].w);
}

@task @payload(payload) @workgroup_size(1, 1, 1)
fn ts_main() {
    var copy: Payload;

    let _e1 = payload;
    copy = _e1;
    copy.vectors[2] = vec3(1f);
    let _e8 = copy;
    payload = _e8;
    let _e11 = copy.vectors;
    let _e13 = copy.structures;
    let _e15 = copy.nested;
    let _e17 = copy.matrices;
    payload = Payload(_e11, _e13, _e15, _e17);
    let before = payload;
    payload.structures[1] = before.structures[0];
    let _e32 = payload.structures[1];
    payload.nested.inner = _e32;
    payload.matrices[0] = before.matrices[1];
    let _e43 = payload;
    let _e44 = sum(_e43);
    let _e45 = sum(before);
    payload.vectors[0].x = (_e44 + _e45);
    emitMeshTasks(1u, 1u, 1u);
}

@mesh(triangles) @vertices(3, VertexOutput) @primitives(1) @payload(payload) @workgroup_size(1, 1, 1)
fn ms_main() {
    setMeshOutputs(3u, 1u);
    let p_1 = payload;
    let structure = payload.structures[1];
    let _e10 = sum(p_1);
    setVertex(0u, VertexOutput(vec4<f32>(structure.a, _e10)));
    let _e15 = payload;
    let _e16 = sum(_e15);
    setVertex(1u, VertexOutput(vec4(_e16)));
    return;
}
