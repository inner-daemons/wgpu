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
    @location(0) @interpolate(per_primitive) wrong: vec2<u32>,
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
// The arrays of matrices are written one element at a time, because DXC transposes the
// matrices when it assigns a whole array to the member.
fn expected_with(narrow: mat2x2<f32>) -> Payload {
    let x = f32(params.x);
    var p = Payload(
        v3(x + 1000.0),
        x + 2000.0,
        true,
        m33(x + 3000.0),
        m43(x + 4000.0),
        narrow,
        array<mat3x3<f32>, 2>(),
        array<mat4x3<f32>, 2>(),
        array(m22(x + 8000.0), m22(x + 8100.0)),
        array(v2(x + 9000.0), v2(x + 9100.0), v2(x + 9200.0)),
        outer(x + 10000.0),
        array(outer(x + 11000.0), outer(x + 12000.0)),
    );
    p.m33s[0] = m33(x + 6000.0);
    p.m33s[1] = m33(x + 6100.0);
    p.m43s[0] = m43(x + 7000.0);
    p.m43s[1] = m43(x + 7100.0);
    return p;
}
fn expected() -> Payload { return expected_with(m22(f32(params.x) + 5000.0)); }

fn wrong22(a: mat2x2<f32>, b: mat2x2<f32>) -> bool {
    return any(a[0] != b[0]) || any(a[1] != b[1]);
}
fn wrong33(a: mat3x3<f32>, b: mat3x3<f32>) -> bool {
    return any(a[0] != b[0]) || any(a[1] != b[1]) || any(a[2] != b[2]);
}
fn wrong43(a: mat4x3<f32>, b: mat4x3<f32>) -> bool {
    let first = any(a[0] != b[0]) || any(a[1] != b[1]);
    return first || any(a[2] != b[2]) || any(a[3] != b[3]);
}
fn wrong_outer(a: Outer, b: Outer) -> bool {
    let inner = wrong22(a.inner.m, b.inner.m) || any(a.inner.v != b.inner.v) || a.inner.s != b.inner.s;
    return a.flag != b.flag || inner || wrong33(a.big, b.big);
}
// A bit for each member that differs, in the order of `MEMBERS` in `payloads.rs`
fn wrong(a: Payload, b: Payload) -> u32 {
    var bits = u32(any(a.v != b.v)) | u32(a.after != b.after) << 1 | u32(a.flag != b.flag) << 2;
    bits |= u32(wrong33(a.m33, b.m33)) << 3 | u32(wrong43(a.m43, b.m43)) << 4;
    bits |= u32(wrong22(a.m22, b.m22)) << 5;
    for (var i = 0u; i < 2; i++) {
        bits |= u32(wrong33(a.m33s[i], b.m33s[i])) << (6 + i);
        bits |= u32(wrong43(a.m43s[i], b.m43s[i])) << (8 + i);
        bits |= u32(wrong22(a.m22s[i], b.m22s[i])) << (10 + i);
        bits |= u32(wrong_outer(a.outers[i], b.outers[i])) << (16 + i);
    }
    for (var i = 0u; i < 3; i++) {
        bits |= u32(any(a.vectors[i] != b.vectors[i])) << (12 + i);
    }
    return bits | u32(wrong_outer(a.outer, b.outer)) << 15;
}

// `a` with component `row` of column `column` replaced, or the whole column if `row` is 3.
// This stores nothing through an index that isn't constant.
// Each component has a `select` of its own, because WARP 1.0.20 crashes on some `select`s with a
// vector condition. 1.0.16.1 and 1.0.23 don't.
fn is_row(row: u32, index: u32) -> bool { return (row == index) | (row == 3); }
fn with2(a: mat2x2<f32>, column: u32, row: u32, value: vec2<f32>) -> mat2x2<f32> {
    let x = is_row(row, 0);
    let y = is_row(row, 1);
    return mat2x2(
        select(a[0].x, value.x, (column == 0) & x),
        select(a[0].y, value.y, (column == 0) & y),
        select(a[1].x, value.x, (column == 1) & x),
        select(a[1].y, value.y, (column == 1) & y),
    );
}
fn with3(a: vec3<f32>, is_column: bool, row: u32, value: vec3<f32>) -> vec3<f32> {
    return vec3(
        select(a.x, value.x, is_column & is_row(row, 0)),
        select(a.y, value.y, is_column & is_row(row, 1)),
        select(a.z, value.z, is_column & is_row(row, 2)),
    );
}
fn with33(a: mat3x3<f32>, column: u32, row: u32, value: vec3<f32>) -> mat3x3<f32> {
    return mat3x3(
        with3(a[0], column == 0, row, value),
        with3(a[1], column == 1, row, value),
        with3(a[2], column == 2, row, value),
    );
}
fn with43(a: mat4x3<f32>, column: u32, row: u32, value: vec3<f32>) -> mat4x3<f32> {
    return mat4x3(
        with3(a[0], column == 0, row, value),
        with3(a[1], column == 1, row, value),
        with3(a[2], column == 2, row, value),
        with3(a[3], column == 3, row, value),
    );
}
fn outer_after(a: Outer, index: u32) -> Outer {
    if index == params.y { return outer(9.0); }
    let m = with2(a.inner.m, params.z, 3, v2(10.0));
    return Outer(a.flag, Inner(m, a.inner.v, a.inner.s), with33(a.big, params.z, params.w, vec3(12.0)));
}
fn m33_after(a: mat3x3<f32>, index: u32) -> mat3x3<f32> {
    if index == params.y { return with33(a, params.z, params.w, vec3(7.0)); }
    return with33(with33(a, 2, params.w, vec3(13.0)), params.z, 3, v3(14.0));
}
fn m43_after(a: mat4x3<f32>, index: u32) -> mat4x3<f32> {
    if index == params.y { return m43(4.0); }
    return with43(with43(a, params.z, params.w, vec3(15.0)), 3, 1, vec3(16.0));
}
fn m22_after(a: mat2x2<f32>, index: u32) -> mat2x2<f32> {
    if index == params.y { return with2(a, params.z, 3, v2(5.0)); }
    return with2(a, params.z, params.w, vec2(6.0));
}
fn vector_after(a: vec2<f32>, index: u32) -> vec2<f32> {
    let here = index == params.y;
    return vec2(select(a.x, 8.0, here & (params.w == 0)), select(a.y, 8.0, here & (params.w == 1)));
}
// The payload after the partial stores in `ts_main`
fn after_stores() -> Payload {
    let a = expected();
    let column = params.z;
    let row = params.w;
    var p = Payload(
        a.v,
        a.after,
        false,
        with33(a.m33, column, 3, v3(1.0)),
        with43(a.m43, column, row, vec3(2.0)),
        with2(a.m22, column, row, vec2(3.0)),
        array<mat3x3<f32>, 2>(),
        array<mat4x3<f32>, 2>(),
        array(m22_after(a.m22s[0], 0), m22_after(a.m22s[1], 1)),
        array(vector_after(a.vectors[0], 0), vector_after(a.vectors[1], 1), a.vectors[2]),
        Outer(a.outer.flag, a.outer.inner, with33(a.outer.big, column, 3, v3(11.0))),
        array(outer_after(a.outers[0], 0), outer_after(a.outers[1], 1)),
    );
    p.m33s[0] = m33_after(a.m33s[0], 0);
    p.m33s[1] = m33_after(a.m33s[1], 1);
    p.m43s[0] = m43_after(a.m43s[0], 0);
    p.m43s[1] = m43_after(a.m43s[1], 1);
    return p;
}

// The same with stores to local variables. Matrices are changed in variables of their own,
// because the HLSL backend loses stores to a `matCx2` member of a local structure.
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
    var k = other.big;
    k[column][row] = 12.0;
    p.outers[1 - i] = Outer(other.flag, Inner(g, other.inner.v, other.inner.s), k);
    var l = p.m33s[1 - i];
    l[2][row] = 13.0;
    l[column] = v3(14.0);
    p.m33s[1 - i] = l;
    var m = p.m43s[1 - i];
    m[column][row] = 15.0;
    m[3].y = 16.0;
    p.m43s[1 - i] = m;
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
    payload.outers[1 - i].big[column][row] = 12.0;
    payload.m33s[1 - i][2][row] = 13.0;
    payload.m33s[1 - i][column] = v3(14.0);
    payload.m43s[1 - i][column][row] = 15.0;
    payload.m43s[1 - i][3].y = 16.0;
    payload.flag = false;
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload) @workgroup_size(3)
fn ms_main(@builtin(local_invocation_index) index: u32) {
    setMeshOutputs(3, 1);
    setVertex(index, V(fullscreen(index)));
    setPrimitiveIndices(0, vec3(0, 1, 2));

    let e = after_stores();
    let i = params.y;
    let column = params.z;
    let row = params.w;
    // A bit for each access, in the order of `ACCESSES` in `payloads.rs`
    var parts = u32(any(payload.m33[column] != e.m33[column]));
    parts |= u32(payload.m43[column][row] != e.m43[column][row]) << 1;
    parts |= u32(any(payload.m43s[i][column] != e.m43s[i][column])) << 2;
    parts |= u32(any(payload.m22[column] != e.m22[column])) << 3;
    parts |= u32(payload.m22[column][row] != e.m22[column][row]) << 4;
    parts |= u32(payload.m22s[i][column][row] != e.m22s[i][column][row]) << 5;
    parts |= u32(payload.m33s[i][column][row] != e.m33s[i][column][row]) << 6;
    parts |= u32(any(payload.outers[i].inner.m[column] != e.outers[i].inner.m[column])) << 7;
    parts |= u32(payload.outers[i].big[0].x != e.outers[i].big[0].x) << 8;
    parts |= u32(payload.outers[1 - i].big[column][row] != e.outers[1 - i].big[column][row]) << 9;
    parts |= u32(payload.vectors[i][row] != e.vectors[i][row]) << 10;
    let element = payload.outers[i];
    parts |= u32(wrong_outer(element, e.outers[i])) << 11;

    let copy = payload;
    setPrimitive(0, P(vec2(wrong(copy, e), parts)));
}

@fragment
fn fs_main(p: P) -> @location(0) vec4<u32> {
    return vec4(p.wrong, wrong(changed(), after_stores()), 1);
}
