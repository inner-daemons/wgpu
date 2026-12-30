struct Inner {
    m: mat2x2<f32>,
    v: vec3<f32>,
    s: f32,
}
struct Outer {
    flag: bool,
    inner: Inner,
    big: mat3x3<f32>,
}
struct Payload {
    v: vec3<f32>,
    after: f32,
    flag: bool,
    m33: mat3x3<f32>,
    m43: mat4x3<f32>,
    m22: mat2x2<f32>,
    m33s: array<mat3x3<f32>, 2>,
    m43s: array<mat4x3<f32>, 2>,
    m22s: array<mat2x2<f32>, 2>,
    vectors: array<vec2<f32>, 3>,
    outer: Outer,
    outers: array<Outer, 2>,
}
struct V {
    @builtin(position) position: vec4<f32>,
}
struct P {
    @location(0) @interpolate(per_primitive) wrong: vec3<u32>,
}

var<task_payload> payload: Payload;

fn v2(x: f32) -> vec2<f32> { return vec2(x, x + 1.0); }
fn v3(x: f32) -> vec3<f32> { return vec3(x, x + 1.0, x + 2.0); }
fn m22(x: f32) -> mat2x2<f32> { return mat2x2(v2(x), v2(x + 10.0)); }
fn m33(x: f32) -> mat3x3<f32> { return mat3x3(v3(x), v3(x + 10.0), v3(x + 20.0)); }
fn m43(x: f32) -> mat4x3<f32> {
    return mat4x3(v3(x), v3(x + 10.0), v3(x + 20.0), v3(x + 30.0));
}
fn outer(x: f32) -> Outer {
    return Outer(true, Inner(m22(x), v3(x + 100.0), x + 200.0), m33(x + 300.0));
}
fn expected_with(narrow: mat2x2<f32>) -> Payload {
    let x = f32(params.x);
    return Payload(
        v3(x + 1000.0),
        x + 2000.0,
        true,
        m33(x + 3000.0),
        m43(x + 4000.0),
        narrow,
        array(m33(x + 6000.0), m33(x + 6100.0)),
        array(m43(x + 7000.0), m43(x + 7100.0)),
        array(m22(x + 8000.0), m22(x + 8100.0)),
        array(v2(x + 9000.0), v2(x + 9100.0), v2(x + 9200.0)),
        outer(x + 10000.0),
        array(outer(x + 11000.0), outer(x + 12000.0)),
    );
}
fn expected() -> Payload { return expected_with(m22(f32(params.x) + 5000.0)); }

fn wrong22(a: mat2x2<f32>, b: mat2x2<f32>) -> u32 {
    return u32(any(a[0] != b[0]) || any(a[1] != b[1]));
}
fn wrong33(a: mat3x3<f32>, b: mat3x3<f32>) -> u32 {
    return u32(any(a[0] != b[0]) || any(a[1] != b[1]) || any(a[2] != b[2]));
}
fn wrong43(a: mat4x3<f32>, b: mat4x3<f32>) -> u32 {
    let first = any(a[0] != b[0]) || any(a[1] != b[1]);
    return u32(first || any(a[2] != b[2]) || any(a[3] != b[3]));
}
fn wrong_outer(a: Outer, b: Outer) -> u32 {
    return u32(a.flag != b.flag) + wrong22(a.inner.m, b.inner.m) + u32(any(a.inner.v != b.inner.v))
        + u32(a.inner.s != b.inner.s) + wrong33(a.big, b.big);
}
fn wrong(a: Payload, b: Payload) -> u32 {
    var count = u32(any(a.v != b.v)) + u32(a.after != b.after) + u32(a.flag != b.flag);
    count += wrong33(a.m33, b.m33) + wrong43(a.m43, b.m43) + wrong22(a.m22, b.m22);
    for (var i = 0u; i < 2; i++) {
        count += wrong33(a.m33s[i], b.m33s[i]) + wrong43(a.m43s[i], b.m43s[i]);
        count += wrong22(a.m22s[i], b.m22s[i]) + wrong_outer(a.outers[i], b.outers[i]);
    }
    for (var i = 0u; i < 3; i++) {
        count += u32(any(a.vectors[i] != b.vectors[i]));
    }
    return count + wrong_outer(a.outer, b.outer);
}

// The payload after the partial stores in `ts_main`. Matrices are changed in variables of
// their own: the HLSL backend loses stores to a `matCx2` member of a local structure.
fn changed() -> Payload {
    let i = params.y;
    let column = params.z;
    let row = params.w;
    var c = m22(f32(params.x) + 5000.0);
    c[column][row] = 3.0;
    var p = expected_with(c);
    var a = p.m33;
    a[column] = v3(1.0);
    p.m33 = a;
    var b = p.m43;
    b[column][row] = 2.0;
    p.m43 = b;
    p.m43s[i] = m43(4.0);
    var d = p.m22s[i];
    d[column] = v2(5.0);
    p.m22s[i] = d;
    var e = p.m22s[1 - i];
    e[column][row] = 6.0;
    p.m22s[1 - i] = e;
    var f = p.m33s[i];
    f[column][row] = 7.0;
    p.m33s[i] = f;
    p.vectors[i][row] = 8.0;
    p.outers[i] = outer(9.0);
    let other = p.outers[1 - i];
    var g = other.inner.m;
    g[column] = v2(10.0);
    p.outers[1 - i] = Outer(other.flag, Inner(g, other.inner.v, other.inner.s), other.big);
    var h = p.outer.big;
    h[column] = v3(11.0);
    p.outer.big = h;
    p.flag = false;
    return p;
}

@task @payload(payload) @workgroup_size(1)
fn ts_main() {
    payload = expected();
    let copy = payload;
    payload = Payload();
    payload = copy;

    let i = params.y;
    let column = params.z;
    let row = params.w;
    payload.m33[column] = v3(1.0);
    payload.m43[column][row] = 2.0;
    payload.m22[column][row] = 3.0;
    payload.m43s[i] = m43(4.0);
    payload.m22s[i][column] = v2(5.0);
    payload.m22s[1 - i][column][row] = 6.0;
    payload.m33s[i][column][row] = 7.0;
    payload.vectors[i][row] = 8.0;
    payload.outers[i] = outer(9.0);
    payload.outers[1 - i].inner.m[column] = v2(10.0);
    payload.outer.big[column] = v3(11.0);
    payload.flag = false;
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload) @workgroup_size(3)
fn ms_main(@builtin(local_invocation_index) index: u32) {
    setMeshOutputs(3, 1);
    setVertex(index, V(fullscreen(index)));
    setPrimitiveIndices(0, vec3(0, 1, 2));

    let e = changed();
    let i = params.y;
    let column = params.z;
    let row = params.w;
    var parts = u32(any(payload.m33[column] != e.m33[column]));
    parts += u32(any(payload.m43s[i][column] != e.m43s[i][column]));
    parts += u32(any(payload.m22[column] != e.m22[column]));
    parts += u32(payload.m22[column][row] != e.m22[column][row]);
    parts += u32(payload.m22s[i][column][row] != e.m22s[i][column][row]);
    parts += u32(payload.m33s[i][column][row] != e.m33s[i][column][row]);
    parts += u32(any(payload.outers[i].inner.m[column] != e.outers[i].inner.m[column]));
    parts += u32(payload.outers[i].big[0].x != e.outers[i].big[0].x);
    parts += u32(payload.vectors[i][row] != e.vectors[i][row]);

    let copy = payload;
    let element = payload.outers[i];
    setPrimitive(0, P(vec3(wrong(copy, e), wrong(payload, e) + wrong_outer(element, e.outers[i]), parts)));
}

@fragment
fn fs_main(p: P) -> @location(0) vec4<u32> {
    return vec4(p.wrong, 1);
}
