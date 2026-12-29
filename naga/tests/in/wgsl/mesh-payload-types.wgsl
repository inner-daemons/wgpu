enable wgpu_mesh_shader;

struct Inner {
    direction: vec3<f32>,
    length: f32,
    flags: vec2<u32>,
}
struct Nested {
    inner: Inner,
    scale: f32,
}
struct Payload {
    transform: mat4x4<f32>,
    normal_matrix: mat3x3<f32>,
    small: mat2x2<f32>,
    tall: mat2x3<f32>,
    direction: vec3<f32>,
    length: f32,
    nested: Nested,
    items: array<Inner, 3>,
    offsets: array<vec3<f32>, 2>,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec3<f32>,
}

var<task_payload> payload: Payload;

@task @payload(payload) @workgroup_size(1)
fn ts_main() {
    payload.transform = mat4x4(vec4(1.0), vec4(2.0), vec4(3.0), vec4(4.0));
    payload.normal_matrix[1] = vec3(1.0, 2.0, 3.0);
    payload.small[0][1] = 5.0;
    payload.tall = mat2x3(vec3(1.0), vec3(2.0));
    payload.direction = vec3(0.0, 1.0, 0.0);
    payload.length = 2.0;
    payload.nested = Nested(Inner(vec3(1.0), 3.0, vec2(1, 2)), 4.0);
    for (var i = 0u; i < 3; i++) {
        payload.items[i] = Inner(vec3(f32(i)), 1.0, vec2(i, i));
    }
    payload.offsets[1] = vec3(0.5);
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload) @vertices(3, VertexOutput) @primitives(1) @workgroup_size(1)
fn ms_main() {
    setMeshOutputs(3, 1);
    for (var i = 0u; i < 3; i++) {
        let item = payload.items[i];
        let position = item.direction * item.length + payload.offsets[i & 1]
            + payload.direction * payload.length + payload.nested.inner.direction * payload.nested.scale;
        setVertex(i, VertexOutput(
            payload.transform * vec4(position, payload.small[0][1]),
            payload.normal_matrix * payload.tall[0],
        ));
    }
    setPrimitiveIndices(0, vec3(0, 1, 2));
}
