//! The uniform buffer the runtime benchmark binds, and the results each benchmark shader must
//! write for it.
//!
//! The shaders are deterministic, so a hang, a skipped dispatch or a miscompilation shows up as a
//! difference from these values. Each reference is a direct transcription of the shader, with the
//! same wrapping `u32` arithmetic.

pub const PARAMS_SIZE: u64 = 4096;

/// `ctl` of the uniform buffer: seed, then the trip counts the shaders read.
const CTL: [u32; 4] = [12345, 32, 32, 128];

const HASH: u32 = 2654435761;

/// The uniform buffer: `ctl` first, then small integers as floats for the matrix shaders.
pub fn params_bytes() -> Vec<u8> {
    let mut words = vec![0u32; PARAMS_SIZE as usize / 4];
    words[..4].copy_from_slice(&CTL);
    for (i, word) in words.iter_mut().enumerate().skip(4) {
        *word = float_word(i).to_bits();
    }
    bytemuck::cast_slice(&words).to_vec()
}

/// The float stored in word `i` of the uniform buffer, for `i >= 4`.
fn float_word(i: usize) -> f32 {
    ((i * 7 + 3) % 5) as f32
}

/// What a benchmark shader must write.
#[derive(Clone, Copy, Debug)]
pub enum Check {
    /// `zero_init_array.wgsl`
    Array { words: u32 },
    /// `zero_init_2d.wgsl`
    TwoD,
    /// `zero_init_atomic.wgsl`
    Atomic,
    /// `zero_init_sparse.wgsl` and `zero_init_manual.wgsl`
    Sparse { words: u32 },
    /// `loops.wgsl`
    Loops,
    /// `helpers.wgsl`
    Helpers,
    /// `matcx2.wgsl`
    Matcx2,
}

impl Check {
    /// Whether the results of a workgroup depend on its index.
    pub fn depends_on_group(self) -> bool {
        matches!(
            self,
            Check::Array { .. } | Check::TwoD | Check::Sparse { .. }
        )
    }

    /// The results of workgroup `wid`, one per invocation.
    pub fn group(self, workgroup_size: u32, wid: u32) -> Vec<u32> {
        let wg = workgroup_size;
        let seed = CTL[0];
        match self {
            Check::Array { words } => (0..wg)
                .map(|lid| {
                    let value = |i: u32| i.wrapping_mul(HASH) ^ seed ^ wid;
                    let mut acc = 0u32;
                    let mut i = lid;
                    while i < words {
                        let j = (i * 7 + lid) % words;
                        acc = acc.wrapping_mul(31).wrapping_add(value(j));
                        i += wg;
                    }
                    acc
                })
                .collect(),
            Check::TwoD => (0..wg)
                .map(|lid| {
                    let mut acc = 0u32;
                    for c in 0..64u32 {
                        let r = (lid + c * 5) % 32;
                        let idx = r * 64 + c;
                        acc = acc
                            .wrapping_mul(31)
                            .wrapping_add(idx.wrapping_mul(HASH) ^ seed ^ wid);
                    }
                    acc
                })
                .collect(),
            Check::Atomic => {
                const SLOTS: u32 = 1024;
                let mut counters = vec![0u32; SLOTS as usize];
                let mut total = 0u32;
                for lid in 0..wg {
                    for i in 0..16u32 {
                        let k = lid
                            .wrapping_mul(HASH)
                            .wrapping_add(i * 40503)
                            .wrapping_add(seed)
                            % SLOTS;
                        counters[k as usize] = counters[k as usize].wrapping_add(i + 1);
                    }
                    total = total.wrapping_add(lid);
                }
                (0..wg)
                    .map(|lid| {
                        let mut acc = total;
                        let mut i = lid;
                        while i < SLOTS {
                            acc = acc.wrapping_mul(31).wrapping_add(counters[i as usize]);
                            i += wg;
                        }
                        acc
                    })
                    .collect()
            }
            Check::Sparse { words } => {
                // Only the first `wg` words are ever written; the rest must read as zero.
                let value = |i: u32| {
                    if i < wg {
                        i.wrapping_mul(HASH) ^ seed ^ wid
                    } else {
                        0
                    }
                };
                (0..wg)
                    .map(|lid| {
                        let own = value(lid);
                        let next = value((lid + 1) % wg);
                        let far = value(words - 1 - lid);
                        let mid = value((words / 2 + lid) % words);
                        own.wrapping_mul(31)
                            .wrapping_add(next)
                            .wrapping_mul(31)
                            .wrapping_add(far)
                            .wrapping_mul(31)
                            .wrapping_add(mid)
                    })
                    .collect()
            }
            Check::Loops => {
                let (n0, n1, n2) = (CTL[1], CTL[2], CTL[3]);
                (0..wg)
                    .map(|lid| {
                        let mut acc = seed.wrapping_add(lid);
                        for i in 0..n0 {
                            for j in 0..n1 {
                                acc = acc
                                    .wrapping_mul(1664525)
                                    .wrapping_add(i ^ j)
                                    .wrapping_add(1013904223);
                                if acc & 15 == 3 {
                                    continue;
                                }
                                acc ^= acc >> 7;
                                if acc == 0xdeadbeef {
                                    break;
                                }
                            }
                        }
                        for k in 0..n2 {
                            acc = acc.wrapping_add(k.wrapping_mul(3).wrapping_add(acc >> 5));
                        }
                        let mut w = n2;
                        while w > 0 {
                            acc = acc.wrapping_mul(5).wrapping_add(w);
                            w -= 1;
                        }
                        acc
                    })
                    .collect()
            }
            Check::Helpers => (0..wg).map(|lid| helpers(seed, lid, CTL[1])).collect(),
            Check::Matcx2 => (0..wg).map(|lid| matcx2(lid, CTL[1])).collect(),
        }
    }
}

fn pure(n: u32, x: u32, y: u32) -> u32 {
    (x ^ (y << n)).wrapping_mul(2 * n + 3).wrapping_add(y)
}

fn leaf(n: u32, p: &mut u32, x: u32) {
    *p = pure(n, *p, x);
    if n > 0 {
        leaf(n - 1, p, x ^ n);
    }
}

fn arr(n: u32, a: &mut [u32; 8], idx: u32) {
    let i = (idx & 7) as usize;
    a[i] = pure(n, a[i], idx);
    if n > 0 {
        arr(n - 1, a, idx.wrapping_add(1));
    }
}

#[derive(Clone, Copy)]
struct State {
    a: u32,
    b: u32,
    c: u32,
    d: u32,
}

fn state(n: u32, s: &mut State, a: &mut [u32; 8], x: u32) {
    let mut t = s.a;
    leaf(n, &mut t, x);
    s.a = t;
    arr(n, a, x.wrapping_add(n));
    s.b = s.b.wrapping_add(pure(n, s.c, x));
    if n > 0 {
        state(n - 1, s, a, x.wrapping_add(1));
    }
}

fn helpers(seed: u32, lid: u32, trips: u32) -> u32 {
    let mut st = State {
        a: seed,
        b: lid,
        c: 3,
        d: 5,
    };
    let mut a = [0u32; 8];
    let mut d = 7u32;
    let mut acc = 0u32;
    for j in 0..trips {
        state(7, &mut st, &mut a, j ^ seed);
        leaf(4, &mut d, j);
        arr(2, &mut a, j.wrapping_add(lid));
        acc = acc.wrapping_add(pure(6, st.a, st.b) ^ a[(j & 7) as usize]);
    }
    acc.wrapping_add(st.a)
        .wrapping_add(st.b)
        .wrapping_add(st.c)
        .wrapping_add(st.d)
        .wrapping_add(d)
}

/// The values of the Mats uniform block of `matcx2.wgsl` in the benchmark's uniform buffer. All
/// are small integers, so `f32` arithmetic is exact in any order.
fn matcx2(lid: u32, trips: u32) -> u32 {
    let w = |i: usize| float_word(i);
    // Byte offsets of the members divided by four: a 16, b 32, c 56, d 88, arr2 112, arr3 240,
    // arr4 496.
    let col = |word: usize| [w(word), w(word + 1)];
    let mat =
        |word: usize, columns: usize| (0..columns).map(|c| col(word + 2 * c)).collect::<Vec<_>>();
    let apply = |m: &[[f32; 2]], v: &[f32]| {
        let mut r = [0.0f32; 2];
        for (c, column) in m.iter().enumerate() {
            r[0] += column[0] * v[c];
            r[1] += column[1] * v[c];
        }
        r
    };
    let a = mat(4, 2);
    let b = mat(8, 3);
    let c = mat(14, 4);
    let d = mat(22, 2);
    let arr2: Vec<_> = (0..8).map(|k| mat(28 + 4 * k, 2)).collect();
    let arr3: Vec<_> = (0..8).map(|k| mat(60 + 8 * k, 3)).collect();
    let arr4: Vec<_> = (0..8).map(|k| mat(124 + 8 * k, 4)).collect();

    let seed = CTL[0];
    let mut sum = 0.0f32;
    for i in 0..trips {
        let k = (i + lid + seed) as usize & 7;
        let f = ((i + lid) & 3) as f32;
        let v2 = [f, 1.0];
        let v3 = [f, 1.0, 2.0];
        let v4 = [f, 1.0, 2.0, 3.0];

        let mut r = [0.0f32; 2];
        let mut add = |x: [f32; 2]| {
            r[0] += x[0];
            r[1] += x[1];
        };
        add(apply(&a, &v2));
        add(apply(&b, &v3));
        add(apply(&c, &v4));
        add(apply(&d, &v2));
        add(apply(&arr2[k], &v2));
        add(apply(&arr3[k], &v3));
        add(apply(&arr4[k], &v4));
        add([b[1][0] + c[2][0] + a[1][0], b[1][1] + c[2][1] + d[0][1]]);
        add(arr3[(k + 1) & 7][2]);
        sum += r[0] + 2.0 * r[1];
    }
    sum as u32
}

/// Compares `bytes`, the first `groups` workgroups of results, with what the shader must write.
/// Returns a description of the difference.
pub fn compare(check: Check, workgroup_size: u32, groups: u32, bytes: &[u8]) -> Result<(), String> {
    let wg = workgroup_size as usize;
    let got: &[u32] = bytemuck::cast_slice(bytes);
    if got.len() != groups as usize * wg {
        return Err(format!(
            "result buffer has {} words, expected {}",
            got.len(),
            groups as usize * wg
        ));
    }
    let shared = (!check.depends_on_group()).then(|| check.group(workgroup_size, 0));
    let mut wrong = 0usize;
    let mut first = None;
    for wid in 0..groups {
        let own;
        let expected = match &shared {
            Some(expected) => expected,
            None => {
                own = check.group(workgroup_size, wid);
                &own
            }
        };
        let slice = &got[wid as usize * wg..][..wg];
        for (lid, (&got, &want)) in slice.iter().zip(expected).enumerate() {
            if got != want {
                wrong += 1;
                first.get_or_insert((wid, lid, got, want));
            }
        }
    }
    let Some((wid, lid, got_word, want_word)) = first else {
        return Ok(());
    };
    let zeros = got.iter().filter(|&&word| word == 0).count();
    let mut message = format!(
        "wrong results: {wrong} of {} words differ from the expected values; first at workgroup \
         {wid}, invocation {lid}: got {got_word:#010x}, expected {want_word:#010x}",
        got.len()
    );
    if zeros == got.len() {
        message.push_str("; every word is zero, so the dispatch probably did not run");
    }
    Err(message)
}
