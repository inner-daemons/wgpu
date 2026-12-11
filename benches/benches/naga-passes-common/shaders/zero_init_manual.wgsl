// The same as zero_init_sparse.wgsl, but the shader first zeroes the whole workgroup array itself
// with a strided loop, so it does not depend on the backend's zero-initialization. The loop is
// the hand-written counterpart of the loop that backends emit to zero workgroup memory.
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

    for (var i = lid; i < WORDS; i += WG) {
        scratch[i] = 0u;
    }
    scratch[lid] = (lid * 2654435761u) ^ seed ^ wid.x;
    workgroupBarrier();

    let own = scratch[lid];
    let next = scratch[(lid + 1u) % WG];
    let far = scratch[WORDS - 1u - lid];
    let mid = scratch[(WORDS / 2u + lid) % WORDS];
    results[wid.x * WG + lid] = (((own * 31u + next) * 31u + far) * 31u) + mid;
}
