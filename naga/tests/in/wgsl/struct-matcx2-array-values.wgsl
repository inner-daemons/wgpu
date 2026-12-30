// Values of `matCx2` in arrays in structures, which have a type of their own in HLSL.
struct Inner {
    m: mat2x2<f32>,
    ms: array<mat2x2<f32>, 2>,
    mss: array<array<mat3x2<f32>, 2>, 2>,
}
struct S {
    ms: array<mat2x2<f32>, 2>,
    inner: Inner,
}

@group(0) @binding(0) var<storage, read_write> out: array<f32>;
@group(0) @binding(1) var<storage, read_write> st: S;
var<private> pr: S;
var<workgroup> wg: S;
fn take(m: mat2x2<f32>) -> f32 {
    return m[1].x;
}

fn takes(m: array<mat2x2<f32>, 2>) -> f32 {
    return m[1][0].x;
}

fn ret(s: S, i: u32) -> mat2x2<f32> {
    return s.ms[i];
}

fn rets(s: S) -> array<mat2x2<f32>, 2> {
    return s.ms;
}

@compute @workgroup_size(1)
fn value_arg(@builtin(local_invocation_index) i: u32) {
    let s = st;
    out[0] = take(s.ms[i]);
}

@compute @workgroup_size(1)
fn value_let(@builtin(local_invocation_index) i: u32) {
    let s = st;
    let m = s.ms[i];
    out[0] = m[1].x;
}

@compute @workgroup_size(1)
fn value_mul(@builtin(local_invocation_index) i: u32) {
    let s = st;
    out[0] = (s.ms[i] * vec2(1.0)).x;
}

@compute @workgroup_size(1)
fn value_ret(@builtin(local_invocation_index) i: u32) {
    out[0] = ret(st, i)[0].x;
}

@compute @workgroup_size(1)
fn array_arg() {
    let s = st;
    out[0] = takes(s.ms);
}

@compute @workgroup_size(1)
fn array_let() {
    let s = st;
    let m = s.ms;
    out[0] = m[1][0].x;
}

@compute @workgroup_size(1)
fn array_ret() {
    out[0] = rets(st)[1][0].x;
}

@compute @workgroup_size(1)
fn construct(@builtin(local_invocation_index) i: u32) {
    let s = st;
    let t = Inner(s.ms[i], s.ms, s.inner.mss);
    out[0] = t.ms[i][1].x;
}

@compute @workgroup_size(1)
fn array_ctor(@builtin(local_invocation_index) i: u32) {
    let s = st;
    let t = array(s.ms[i], s.ms[0]);
    out[0] = t[i][1].x;
}

@compute @workgroup_size(1)
fn store_local(@builtin(local_invocation_index) i: u32) {
    let s = st;
    var m = s.ms[i];
    var n = s.ms;
    var q: S;
    q.ms = s.ms;
    q.ms[i] = s.ms[0];
    q.inner.mss[i] = s.inner.mss[0];
    out[0] = m[1].x + n[i][1].x + q.ms[i][i].x;
}

@compute @workgroup_size(1)
fn pointers(@builtin(local_invocation_index) i: u32) {
    pr = st;
    wg = pr;
    out[0] = take(pr.ms[i]) + takes(pr.ms) + take(wg.ms[i]) + takes(wg.inner.ms);
}

