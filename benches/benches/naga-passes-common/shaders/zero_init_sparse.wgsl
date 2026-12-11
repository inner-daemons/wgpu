// Workgroup memory zero-initialization in isolation: the body has no loops. Every invocation
// writes one word of a large workgroup array and reads four, two of them from words nobody
// wrote, which must read as zero. Any loop in the compiled shader comes from the backend.
// The runtime instantiates it with different `WG` and `WORDS` values; `WORDS >= WG`.

struct Params {
    ctl: vec4<u32>, // x: seed
}

@group(0) @binding(0) var<storage, read_write> results: array<u32>;
@group(0) @binding(1) var<uniform> params: Params;

override BENCH_SALT: u32 = 0u;

const WG: u32 = 64u;
const WORDS: u32 = 256u;

var<workgroup> scratch: array<u32, WORDS>;

@compute @workgroup_size(WG)
fn main(
    @builtin(local_invocation_index) lid: u32,
    @builtin(workgroup_id) wid: vec3<u32>,
) {
    let seed = params.ctl.x ^ BENCH_SALT;

    scratch[lid] = (lid * 2654435761u) ^ seed ^ wid.x;
    workgroupBarrier();

    let own = scratch[lid];
    let next = scratch[(lid + 1u) % WG];
    let far = scratch[WORDS - 1u - lid];
    let mid = scratch[(WORDS / 2u + lid) % WORDS];
    results[wid.x * WG + lid] = (((own * 31u + next) * 31u + far) * 31u) + mid;
}
