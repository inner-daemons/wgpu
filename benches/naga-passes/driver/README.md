# Driver benchmarks for the naga passes

These two benchmarks compare two builds of wgpu, `trunk` and a branch of naga IR passes, on a
real GPU and driver: how long it takes to create pipelines, and how fast the compiled shaders
run. Results depend a lot on the driver, so we would like to see them on as many OS, GPU and
driver combinations as possible. Thank you for running them.

You do not need to know wgpu. You need a Rust toolchain ([rustup](https://rustup.rs)), git and
Python 3.9 or newer (standard library only). The Vulkan SDK is needed only for `--full-tests`.

- **Windows**: install Python from [python.org](https://www.python.org/downloads/) or with
  `winget install Python.Python.3.12`, [Git for Windows](https://gitforwindows.org) and rustup
  (with the MSVC build tools). Run the commands below as `py benches\naga-passes\driver\run.py`
  in PowerShell or `cmd`. The default backends are `dx12,vulkan`. If git complains about long
  paths, run `git config --global core.longpaths true`.
- **macOS**: Xcode command line tools (`xcode-select --install`), then `python3`. The default
  backend is `metal`.
- **Linux**: a C toolchain, `python3` and the GPU driver (Vulkan). The default backend is `vulkan`.

## Run it

```sh
git clone <the fork URL> wgpu && cd wgpu
git fetch origin trunk-bench naga-passes-bench
python3 benches/naga-passes/driver/run.py        # Windows: py benches\naga-passes\driver\run.py
```

That is the whole thing. It creates two git worktrees of the two branches, builds both (the
first build takes about 5 to 15 minutes), runs both benchmarks on each, and writes a comparison.
Expected run time after the build: roughly 5 to 20 minutes per backend (an estimate; it depends
on how slow the driver's shader compiler is). Do not use the machine for other work meanwhile,
and keep a laptop on mains power.

The default is 3 rounds per checkout, and the checkout that goes first alternates between rounds.
Do not compare fewer than 3 rounds, and never use `--quick` for a comparison: it takes 2 samples
per pipeline and small dispatches, so one spike decides a case. Its output, `comparison.md` and
`run-info.txt` say so. If you run the two checkouts by hand instead, alternate which one goes
first in every round and use at least 3 rounds.

Useful options:

```sh
python3 benches/naga-passes/driver/run.py --backends vulkan,gl   # which wgpu backends to run
python3 benches/naga-passes/driver/run.py --rounds 5             # more rounds (default 3), alternating order
python3 benches/naga-passes/driver/run.py --quick                # about a minute, to check the setup. INVALID for comparisons
python3 benches/naga-passes/driver/run.py --max-load 3 --load-wait 0   # load guard limit, and do not wait for it
python3 benches/naga-passes/driver/run.py --out DIR              # where the results go
python3 benches/naga-passes/driver/run.py --full-tests           # also run the test suite, see below
python3 benches/naga-passes/driver/run.py /path/to/trunk-bench /path/to/passes-bench   # existing checkouts
```

## Also run the full test suite (optional, long)

```sh
python3 benches/naga-passes/driver/run.py --full-tests           # benchmarks, then the tests
python3 benches/naga-passes/driver/run.py --full-tests --no-bench   # only the tests
```

This runs `cargo xtask test` in both checkouts, one after the other. It needs
[cargo-nextest](https://nexte.st) (`cargo install cargo-nextest --locked`) and, for most tests,
the [Vulkan SDK](https://vulkan.lunarg.com/sdk/home) on `PATH` (see `docs/testing.md`). It builds
the whole workspace twice and runs every GPU test on your default adapter, so expect roughly 20
to 60 minutes per checkout after the build, and more on slow machines (an estimate; it has not
been timed). The tests run on trunk as well so that failures that already exist there can be told
from new ones.

Please send back `tests/trunk.log` and `tests/combined.log` (or at least the two
`tests/*-failures.txt` lists), and `tests/failure-diff.txt`, which lists the tests that fail only
on the combined branch, only on trunk, and on both. A test that fails on both is probably a
problem of the device or the setup, not of the passes. The suite also runs the benchmarks once
each in test mode, so a benchmark that cannot run on your device can show up as a test failure;
say so if it does.

## Which backends run

The default is one backend per OS. Pass `--backends` to add more; each is a separate run and
exercises a different shader language and driver compiler.

| OS | default | also useful | shader language that reaches the driver |
|---|---|---|---|
| macOS | `metal` | `vulkan` if you have MoltenVK or KosmicKrisp | MSL (Metal compiler) |
| Linux | `vulkan` | `gl` | SPIR-V (Vulkan driver), GLSL (GL driver) |
| Windows | `dx12,vulkan` | `gl` | HLSL (DXC/FXC and the D3D driver), SPIR-V, GLSL |

To pick a specific GPU when there are several, set `WGPU_ADAPTER_NAME=<part of its name>`
(and `WGPU_POWER_PREF=high` or `low`). `wgpu-info.txt` in the results lists the adapters.

## What it measures

**Pipeline creation** (`pipeline_creation`): for each shader and each pipeline in it,
`Device::create_shader_module_trusted` and then `create_compute_pipeline` or `create_render_pipeline`,
timed separately, in milliseconds. This includes wgpu's parsing and validation, naga's backend
and the driver's compiler. Pipelines use automatic layouts, and render pipelines get vertex
buffers and color targets derived from the shader's inputs and outputs. The shaders are
`examples/features/src/**/*.wgsl` and the benchmark shaders below. No pipeline cache is used.

Drivers cache compiled shaders, which would make repeated creation of the same pipeline look
free, so every iteration compiles a differently salted shader. The salt depends on the process,
the iteration, the case name and the stage, so cases with identical sources (several examples use
the same `blit.wgsl`) differ too. Entry point names are not enough, because some drivers
(KosmicKrisp) rename every entry point, so the salt is a constant that reaches the compiled code:

- the benchmark shaders have an `override BENCH_SALT`, which is XORed into a live seed;
- a compute entry point writes the salt to a new storage buffer binding;
- a vertex or fragment entry point returns its output plus a tiny salted amount (or XORed with the
  salt, for integers), which adds a few instructions to each stage and no functions;
- if that is not possible, the first float literal of the entry point gets extra digits
  (`variation: literal`), and as a last resort only the entry points are renamed
  (`variation: rename`), which `comparison.md` lists, because a driver cache may serve those.

The `variation` field of a result is the weakest of these used for the case. To look at the
shaders that were compiled, set `NAGA_PASSES_DUMP_VARIED=<dir>`. The first iteration of every
pipeline is not part of the statistics, but is reported as `first_ms`. The runner also turns off
Mesa's and NVIDIA's on-disk shader caches.

**GPU runtime** (`gpu_runtime`): one dispatch of each benchmark shader (4096 workgroups of 64 or
256 invocations), 5 warm-up dispatches and then 40 timed ones, reporting the minimum, median and
p90. The time comes from timestamp queries on the compute pass where the device supports them
(`timing_source: timestamp`) and from wall time around submit and poll otherwise (`wall`, which
includes some overhead). The shaders:

- `zeroinit_{1k,8k,16k,max}_wg{64,256}`: a workgroup array of 1 KB, 8 KB, 16 KB, and the device's
  `max_compute_workgroup_storage_size` minus 1 KB. The shader writes the array, reads it back in
  a different order and writes a result, so the workgroup memory cannot be dropped;
- `zeroinit_noloop_*`: the same sizes, with no loop in the shader. Each invocation writes one
  word and reads four, two of them from words nobody wrote, which must read as zero. Any loop in
  the compiled shader is the backend's zero-initialization;
- `zeroinit_manual_*`: `zeroinit_noloop_*` plus a hand-written strided loop at the start that
  zeroes the whole array, with the backend's zero-initialization still on. The loop is the
  counterpart of the one backends emit. `zeroinit_manual_nozi_*` is the same shader created with
  `zero_initialize_workgroup_memory: false`, so the hand-written loop is the only zeroing and the
  backend emits none. If `noloop` hangs and `manual_nozi` does not (or the other way round), the
  difference is the backend's zero-initialization, not the size of the workgroup memory;
- `zeroinit_2d_*`: a nested 2D workgroup array; `zeroinit_atomic_*`: workgroup atomics;
- `loops_*`: nested loops with trip counts that are only known at run time;
- `helpers_*`: many small functions with pointer parameters, nested several calls deep;
- `matcx2_*`: reads of `mat2x2`, `mat3x2` and `mat4x2` in a uniform buffer.

**Zero-init, native or polyfilled (Vulkan only).** wgpu-hal's Vulkan backend zero-initializes
workgroup memory natively (`VK_KHR_zero_initialize_workgroup_memory`, core in Vulkan 1.3) when
the device reports support for it, and otherwise naga polyfills it with stores and a barrier. On
the combined branch the polyfill is the shared zero-init pass, and on trunk it is the SPIR-V
writer's own code. Most desktop drivers support the native mode, so the polyfill would not be
measured on them. On Vulkan the runner therefore runs `gpu_runtime` a second time into
`<checkout>/vulkan-polyfill/`, with the environment variable
`WGPU_BENCH_ONLY_FORCE_ZERO_INIT_POLYFILL=1`, which makes the Vulkan backend behave as if the
device lacked the native feature. That variable exists only on the two benchmark branches, in
`wgpu-hal/src/vulkan/adapter.rs`, and does nothing unless it is set. The comparison has a
section "Zero-init on Vulkan" with native and polyfilled times side by side for each checkout.
If the device has no native support, the two runs are the same. On other backends this variant is
reported as `skipped` with the reason "N/A".

**Runtime checks are off.** Every shader module of both benchmarks is created with
`Device::create_shader_module_trusted` and `ShaderRuntimeChecks { bounds_checks: false,
force_loop_bounding: false, .. }`, on both checkouts, and the CPU benchmark writes shaders with
`BoundsCheckPolicy::Unchecked` and no loop bounding to match. The other checks keep their
default. So the numbers compare the code the passes and the writers produce, without the cost of
the checks. The shaders that run never index out of range and always terminate (their loops have
fixed or uniform trip counts, their indices are masked or reduced modulo the array size). The
example shaders are only compiled.

**Results are checked.** The benchmark shaders are deterministic, and `expected.rs` computes
what each one must write for the uniform buffer the benchmark binds (the values were checked
against the checksums of earlier runs on a real GPU). The results of the first dispatch and of
one dispatch after the timed ones are compared with it. The first dispatch is also hashed
(`checksum`), and the comparison reports `MISMATCH` if the two builds compute different results.
A dispatch that does not finish within `NAGA_PASSES_GPU_TIMEOUT_MS` (default 60000) is a hang.
The device's lost and uncaptured-error callbacks are recorded as well. A failure is never turned
into a time: it is a result with one of these statuses (see below), it is printed to the log
as `FAILED <shader>: <status>: <message>`, and the benchmark ends with a line listing the failed
shaders (or `All shaders ran and wrote the expected results.`). After a hang or a lost device the
remaining shaders are `skipped`.

## Statistics and the load guard

Pipeline creation: each case's number is its **minimum** over all samples and rounds, because
noise on a busy machine only adds time; the median (of the per-round medians) is shown beside it
for reference. GPU runtime: each case's number is its **median** (of the per-round medians),
because timestamp queries, on Metal in particular, sometimes return implausibly small values that
make the raw minimum useless. The result files hold only min, median, mean, p90 and max of each
round, not the samples, so `comparison.md` flags a case whose minimum is below half its median
in some round (`!`, and `min_suspect_rounds` columns in `comparison.csv`), shows the raw minimum
for reference only, and reports how many shaders are affected. The summary rows of `comparison.md` are **geometric means of the per-case new/base ratios** over
the cases that succeeded in both checkouts, so a few long shaders cannot dominate them, as they
would in a ratio of sums.

Before and after every benchmark group (one benchmark process on one checkout) the runner reads
the system load, as busy cores: the 1 minute load average on Linux and macOS, and the CPU load
from PowerShell times the number of cores on Windows. The two readings and the times go into the
`meta` of the group's result file (`load_before`, `load_after`, `load_limit`, `started_utc`,
`finished_utc`) and into `load-guard.txt`. If either reading is above the limit, which is
`1 + 0.25 * cores` by default (the one is the benchmark itself; the rest means more than a quarter
of the cores are busy with other work), the runner prints a loud warning, the group gets
`high_load: true`, and `comparison.md` lists it under "Machine load". Before each group the runner
waits up to 30 seconds for a load left by a build or the previous group to settle (`--load-wait`).
Change the limit with `--max-load`. Rerun the flagged groups on a quiet machine.

## What to send back

Send the archive `naga-passes-results/<date>-<host>.tar.gz` that the script prints at the end,
or the directory it was made from. It contains:

- `comparison.md` and `comparison.csv`: the comparison tables;
- `load-guard.txt`: the machine load and the time before and after every benchmark group (see
  below);
- `<checkout>/<backend>/r<N>/*.json` and `*.log`: the raw results and the output of each run;
- `tests/` (only with `--full-tests`): the logs, failure lists and `failure-diff.txt` of the test
  runs;
- `wgpu-info.txt`: the adapters and their limits and features (from `cargo run -p wgpu-info`);
- `run-info.txt`: date, `uname`, OS version, CPU and GPU, Rust version, the two commits.

Please add, in your message, what the files cannot say:

- the GPU model and the **driver version** as the vendor shows it (Windows: the NVIDIA, AMD or
  Intel driver version; Linux: `vulkaninfo --summary` and the Mesa or proprietary driver version;
  macOS: the chip and the macOS version);
- whether it is a laptop, on mains or battery, and any other load on the machine;
- anything that looked wrong while it ran.

## Reading the results: slowdown, error or crash

Every measurement has a status in the JSON, in `comparison.md` (last section) and in
`comparison.csv`:

- `ok`: measured. A slowdown shows up as a larger `median` or `p90`, with `status: ok` in both
  checkouts.
- `error`: wgpu or the driver reported an error for that shader. The message is in the `error`
  field. This is a validation error or a driver compile error, not a timing; it often means
  the device lacks a feature the shader needs (ray queries, mesh shaders, cooperative matrices),
  which is expected and shows up in both checkouts. If a case is `error` in only one checkout,
  that is a real difference and is the interesting one.
- `mismatch`: the shader ran but wrote other results than it must. The message gives the first
  difference. If every word is zero the dispatch probably did not run.
- `hang`: a dispatch or readback did not finish within the timeout. The GPU is probably hung (the
  watchdog of the OS may reset it). Later shaders are `skipped`.
- `device_lost`: the device was lost, which is what a GPU reset or a driver watchdog kill looks
  like through wgpu. Later cases are not attempted. For pipeline creation the case that was
  running when the device was lost, and later ones, have this status.
- `panic`: a Rust panic, caught. Please send the log.
- `crash`: the process died while measuring that case, which is what a driver crash or a GPU reset
  looks like. The runner starts the benchmark again, marks that case as `crash` and carries on
  with the next one, so one bad shader does not lose the run. The log
  (`*.log` next to the JSON) has the last output before the crash; on Windows also check for
  "device lost" or TDR messages, and on Linux `dmesg` for GPU resets.
- `skipped`: not attempted: mesh pipelines are not benchmarked, or the shader needs a feature the
  device lacks (the reason says which). The device is created with only timestamp queries and the
  features the example shaders use, so a driver that mis-reports an unrelated feature still works.

A benchmark process that dies is started again and carries on after the case that killed it. If it
fails twice in a row with the same message and no new results (a startup panic, say), the runner
stops, writes the message to `<bench>.failed.json` next to the log, and `comparison.md` lists it
under "Benchmarks that produced no results". A missing file for one checkout is listed there too.

Also look at:

- `first_ms` against the median: a large first time with a normal median is a driver cache or
  lazy compilation, not a slowdown;
- `n` and the spread between `min`, `median` and `p90`: a large spread means a noisy machine, so
  run again with more `--rounds` on a quiet one;
- for `gpu_runtime`, `timing_source` should be the same in both checkouts; the comparison shows
  `ts` or `wall`.

## Settings

All optional environment variables: `NAGA_PASSES_PIPELINE_ITERS` (default 8),
`NAGA_PASSES_GPU_GROUPS` (4096), `NAGA_PASSES_GPU_RUNS` (40), `NAGA_PASSES_GPU_WARMUP` (5),
`NAGA_PASSES_GPU_CAP_MS` (8000, stop timing a shader after that long), `NAGA_PASSES_GPU_TIMEOUT_MS`
(60000, a dispatch that takes longer is reported as a hang), `NAGA_PASSES_GPU_WALL`
(set it to use wall time even when timestamps exist), `WGPU_BENCH_ONLY_FORCE_ZERO_INIT_POLYFILL` (see above), `NAGA_PASSES_FILTER` (comma separated
substrings of shader names), `NAGA_PASSES_SKIP` (substrings of cases to skip, for example one that
crashes the driver; both benchmarks honor it, and a skipped shader is a `skipped` result),
`NAGA_PASSES_WORKGROUP_MEMORY` (`small`, `large` or `all`, the default, see below), `NAGA_PASSES_OUT` (where the JSON goes). `NAGA_PASSES_SALT_BASE` (any `u32`; by default a random value is mixed into the salt per process, so that repeated runs and `--rounds` do not hit an on-disk shader cache), `NAGA_PASSES_DUMP_VARIED` (a directory to write the compiled WGSL of every iteration to). To run one benchmark by hand:

```sh
WGPU_BACKEND=vulkan cargo bench -p wgpu-benchmark --bench naga-passes-driver -- naga_passes::gpu_runtime
```

### Running the large workgroup memory shaders last

On some GPUs (an Apple A10X, for one) a dispatch with 16 KB of workgroup memory can hang for
seconds and leave the GPU slower for the rest of the process and the next launch. To keep that
out of the other measurements, `NAGA_PASSES_WORKGROUP_MEMORY=small` runs everything except the
`bench` shaders with 8 KB or more of workgroup memory, and `=large` runs only those. The large
group is `zeroinit_{8k,16k,max}_*`, `zeroinit_{noloop,manual,manual_nozi}_{8k,16k,max}_*` and
`zeroinit_2d_*` (8 KB). The setting applies to both benchmarks, and to the CPU benchmark. Run
`small` first, into its own output directory, and `large` last:

```sh
python3 benches/naga-passes/driver/run.py --out results-small          # with NAGA_PASSES_WORKGROUP_MEMORY=small set
python3 benches/naga-passes/driver/run.py --out results-large          # with NAGA_PASSES_WORKGROUP_MEMORY=large set, after a reboot if the GPU looks slow
```

On macOS and Linux: `NAGA_PASSES_WORKGROUP_MEMORY=small python3 benches/naga-passes/driver/run.py --out results-small`,
then the same with `large` and `--out results-large`. In PowerShell:
`$env:NAGA_PASSES_WORKGROUP_MEMORY="small"; py benches\naga-passes\driver\run.py --out results-small`.
By hand, per benchmark: `NAGA_PASSES_WORKGROUP_MEMORY=small NAGA_PASSES_OUT=out-small cargo bench -p
wgpu-benchmark --bench naga-passes-driver -- naga_passes::gpu_runtime`. To run all but a few shaders,
use `NAGA_PASSES_SKIP=zeroinit_16k,zeroinit_max` (substrings of the shader name).
