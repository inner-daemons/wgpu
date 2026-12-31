# Mesh shader rework: test plan

Status: the tests of the steps that the [plan](mesh-shader-rework-plan.md) lists as done exist, and section 2.4 says where. The other tests, and the WGSL snippets below, are only planned.
"The spec" is [mesh-shader-rework.md](mesh-shader-rework.md), so "spec 5.2" is a section of it.

How to read this:

- Section 1 lists problems found in the spec, and how each was decided. A few are still open.
- Section 2 explains where tests run and what CI covers.
- Section 3 has the shared building blocks. Read it before writing a GPU test.
- Sections 4 to 13 are the tests, one table per group. Every test has an ID. Gaps in the numbers are tests that were dropped.
- Section 14 maps every spec rule to its tests. Section 15 has priorities, counts and gaps.

Priorities: **M** must pass before the prototype counts as working, **S** should exist before anyone
relies on it, **N** nice to have.

## 1. Problems found in the spec

The entries keep their numbers, because the plan and the tests refer to them. **Decided** ones only have the result and its
reason. The plan's section 1 has the details.

### Q1. `num_workgroups` has no source on D3D12

**Decided**: naga passes the emitted grid in a hidden payload member on D3D12, and the limits leave 16 bytes for it. The defaults are
15344 bytes for the payload, 28656 for mesh and 32752 for task workgroup memory. Vulkan and Metal have a built-in, which G14 must confirm.

### Q2. Payload types of equal size can expose uninitialized data

**Decided**: both sides must declare the same type, ignoring names. Padding is never written, a `bool` other than 0 or 1 has no
defined meaning, and Vulkan drivers lay out different types differently.

### Q3. The size of `bool` in payloads and workgroup memory

**Decided**: 4 bytes, as in WGSL and HLSL, for compute shaders too. The fix is separate from the prototype. C25 needs it.

### Q4. Active pipeline statistics queries

**Decided**: a mesh draw is an error while a query with `VERTEX_SHADER_INVOCATIONS`, `CLIPPER_INVOCATIONS` or `CLIPPER_PRIMITIVES_OUT` is active, because
Vulkan forbids it (VUID-vkCmdDrawMeshTasksEXT-pipelineStatistics-07076). Fragment and compute counters, and occlusion queries, work as
usual. The rule covers direct, indirect, multi and count draws, and render bundles with mesh draws.

### Q5. Values of `ShaderRuntimeChecks` and requested limits

Two related gaps:

- "Exceeds a limit" doesn't say which limit. Case: the adapter supports a mesh grid of 2^22, the device
  was requested with the default of 2^20 - 1, and a task shader emits 1024x1024x1. Recommendation: the
  device's limit counts, so the grid is empty. wgpu-hal's Metal and D3D12 code already uses it.
- #11056 adds `ShaderRuntimeChecks::uniformity_analysis`. With it off, `setMeshOutputs` can get different
  counts in each invocation, although spec 3.2 says that the error can't be turned off. Recommendation:
  the caller must guarantee uniform arguments, and the flag's documentation says so. `@diagnostic` still
  can't turn it off.

### Q6. `draw_index` is non-uniform in #11056

**Decided**: `draw_index` is uniform in task and mesh shaders. A structure parameter is still non-uniform as a whole when one member is,
so `in.workgroup_id` is non-uniform if `in` also contains `local_invocation_index`. That is documented.

### Q7. `clip_distances` and the default of 8 locations

Position plus `array<f32, 8>` counts as 9 locations, so a mesh shader with all 8 clip distances needs a
raised limit, even with 1 vertex. 7 are the maximum by default. Recommendation: accept and document this.

Also unclear is whether the deductions that vertex shaders have for `max_inter_stage_shader_variables`
(one variable for a point list, and one for every 4 clip distances, see
`wgpu-core/src/validation/shader_io_deductions.rs`) apply to mesh shaders. The current mesh code
checks nothing here, not even that a location is below the limit. Recommendation: use the vertex rules,
applied to `V` and `P` together.

wgpu doesn't expose `clip_distances` on D3D12, so nothing can test the D3D12 side.

### Q8. The location table for Vulkan has gaps

The first table missed cases: a granularity of 256 with 65536 bytes gives 16 locations, 128 with 131072 bytes or more gives 31, and Vulkan reports the vertex and
primitive granularity separately. It also claimed 31 for every granularity up to 32, but with 32768 bytes that is only true for powers of two.

The spec now computes the value from the driver's formula, with the granularity of each count. If not even 8 locations fit, the device gets no mesh shaders.

### Q9. What unwritten vertices draw

An unwritten vertex has the position `(0, 0, 0, 0)`. A triangle with one such corner has no area: the clipped triangle collapses to the
line between the other two corners. It should draw nothing, and its attributes shouldn't be seen. The same goes for a triangle whose indices were never
set, which uses vertex 0 three times. Points are different: a point at `(0, 0, 0, 0)` passes the clip
test with `w = 0`, and no API clearly says what it draws.

No API promises the empty image, though. D3D11's functional specification, which D3D12 builds on, only says that clipping leaves `w > 0` and that "zero area
geometry is considered back facing", which matters in wireframe mode. Vulkan calls zero-area triangles back-facing too, and with conservative rasterization they may
generate fragments. For Metal, nothing was looked up.

So the spec says that a primitive with a corner at exactly `(0, 0, 0, 0)` may draw something, but never accesses memory out of bounds. That a filled triangle
draws nothing is expected and tested. Other positions with `w = 0`, such as `(1, 0, 0, 0)`, need no rule, because clipping handles them. O04, O06, O07,
O16 and X01 use filled triangles without conservative rasterization. If a device draws a zero-area triangle anyway, that is a finding to report,
and only a failure if the pixels show leftover data.
lavapipe draws triangles with one such corner as if it were at the edge of the target, so `MESH_NOTHING_DRAWN` and `MESH_SETTERS_PER_VIEW` accept drawn pixels on all devices, unless they show leftovers. Both look for leftover positions, by their depth, and `MESH_NOTHING_DRAWN` also for leftover attributes. lavapipe draws nothing if all
corners are at `(0, 0, 0, 0)`, or if the indices were never set.

### Q10. Order of primitives

**Decided**: primitives are drawn in order within a workgroup, between workgroups without a task shader, between task workgroups, and between
draws. The order of mesh workgroups from the same task workgroup is undefined, because D3D12 allows any. Metal is tested on an M3, waiting for Apple. B12
tests it.

### Q11. How often a workgroup runs

**Decided**: once. With multiview, at least once and at most once per view, for task and mesh workgroups. D3D12 doesn't firmly promise a
single run: its view instancing specification says that the work before the rasterizer "may include redundant shader invocations". We assume that this is about vertex
caching. G15 and V18 test it. Other tests still record which workgroups ran with a bit for each, and use plain counters only where the count
is the point.

### Q12. `primitive_index` written but not read

**Decided**: this is allowed, so that one mesh shader works with normal and debug fragment shaders. Reading it requires writing it. D3D12's
specification allows it, and B14 passes on WARP. `enable primitive_index;` and its feature are
still required.

### Q13. Constant arguments that are out of range

**Decided**: no error. The rules for run time apply. Case: `setVertex(256, v)` with `@vertices(256, V)`, `setMeshOutputs(300, 1)`, or
`setPrimitiveIndices(0, vec3(0, 1, 999))`. HLSL needs care for `setPrimitiveIndices(300, ..)`, because DXC rejects a constant index outside the
indices array (S22).

### Q14. Helper functions that no entry point calls

Cases: an unused function calls `setVertex(0, 1u)`. Another calls `setVertex` with two different types. A
compute shader calls a helper that uses `setVertex`.

The spec now has the second one. Recommendation for all: the value of `setVertex` and `setPrimitive` must always be a structure. Two types or
topologies in one function are an error even if nothing calls it. A setter reached from any stage other
than mesh is an error at the call.

### Q15. Indirect draws over the limits

**Decided**: they are validated on the GPU. In a multi-draw with grids of A, B (too big) and C, only B becomes empty, and `draw_index` for C
stays 2. More than 65535 draws in one mesh multi-draw is an error, and a mesh multi-draw is never split. The wgpu manager does this on trunk (the plan's section 9.4). Until
the base has it, a grid over the limit in an indirect buffer is undefined behavior, so the cases of G10 to G13, G20 and G22 with such grids must not
run before.

### Q16. Existing multiview API

**Chosen for now**: multiview is part of the prototype, with the rules in spec 3.6 and 5.2. Section 9a has the tests. The four existing ones in
`tests/tests/wgpu-validation/api/mesh_shader.rs` checked the draw. They became V11 in `mesh_pipeline.rs`, because the check moved to pipeline creation.

### Smaller points

- **Q17** The payload limit should compare `SizeOf(T)` without rounding. Only workgroup memory uses
  `roundUp(16, SizeOf(T))`. A payload named by `@payload` counts even if the shader never uses it.
- **Q18** `@interpolate(per_primitive)` on a member of `V`, or on a vertex shader's output, should be an
  error. The spec says so now.
- **Q19** The request mentioned payloads of 1 and 3 bytes. WGSL has no such types. The smallest are `f16`
  (2 bytes) and `vec3<f16>` (6 bytes).

## 2. Where tests run

### 2.1 Harnesses

| Group              | Location                                                                                  | Harness                                                                              | Runs on              |
| ------------------ | ----------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ | -------------------- |
| W: WGSL rules      | `naga/tests/naga/wgsl_errors.rs`                                                          | `check`, `check_error_matches`, `check_success`, `check_validation!`                 | CPU                  |
| U: uniformity      | `naga/tests/naga/uniformity.rs` (from #11056)                                             | `valid`, `invalid`                                                                   | CPU                  |
| I: IR and pass     | `naga/tests/naga/validation.rs`, and a new file like `inline.rs` (#10355)                 | `#[test]`                                                                            | CPU                  |
| S: snapshots       | `naga/tests/in/wgsl/mesh-*.wgsl` with a `.toml` each                                      | Snapshot test, then `cargo xtask validate` in `naga`                                 | CPU, then validators |
| C: core validation | `mesh_pipeline.rs`, `mesh_draw.rs`, `mesh_shader.rs` in `tests/tests/wgpu-validation/api` | `#[test]` with the noop backend, `wgpu_test::{valid, fail}`; unit tests in wgpu-core | CPU                  |
| H: adapter limits  | Unit tests in `wgpu-hal`                                                                  | `#[test]`                                                                            | CPU                  |
| V: multiview       | As W and C, and `tests/tests/wgpu-gpu/multiview/`                                         | As for those groups                                                                  | CPU and GPU          |
| B, L, G, O, X, R   | `tests/tests/wgpu-gpu/mesh_shader/`, one file per group                                   | `#[apply(gpu_test!)]`, listed in `all_tests`                                         | GPU                  |
| D: device pack     | A new small binary, suggested as `examples/bug-repro/03_mesh_shaders`                     | Run by hand                                                                          | GPU                  |
| P: benchmarks      | `benches/benches/wgpu-benchmark/`                                                         | `wgpu-benchmark`, plus a baseline checkout of `a0c9d51b7`                            | GPU                  |

Commands: `cargo nextest run --test naga <filter>`, `cargo nextest run --test wgpu-validation mesh`, and
`cargo xtask test mesh_shader` for GPU tests.

The noop backend accepts any features and limits. For tests at a limit, set `NoopBackendOptions::limits`
and request the exact values. Don't rely on its defaults, which are nearly unlimited.

Errors raised while recording commands only appear when the encoder is finished, so wrap `finish()` in
`fail`.

### 2.2 What checks the snapshots

| Backend | Command                                      | Checks                                                                                                                                                                                                                                    | Doesn't check                                                      |
| ------- | -------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| SPIR-V  | `cargo xtask validate spv` (Linux CI)        | `spirv-val` with general SPIR-V rules. With Vulkan 1.3 rules too for modules with the `MeshShadingEXT` capability                                                                                                                         | Vulkan rules for all other modules                                 |
| HLSL    | `cargo xtask validate hlsl dxc` (Windows CI) | DXC and its validator, profiles `as_6_5` / `ms_6_5`, with `-Od` and `-O3`. `mesh-payload-copies` also with shader model 6.9. The text must have no store that DXC drops (R02). No temporary arrays in mesh shaders with `SV_ViewID` (V22) | Optimized builds of all other stages                               |
| MSL     | `cargo xtask validate msl` (macOS CI)        | The Metal compiler                                                                                                                                                                                                                        | Pipeline creation, where Metal checks the output and memory limits |
| WGSL    | `cargo xtask validate wgsl` (Linux CI)       | naga reads its own output                                                                                                                                                                                                                 |                                                                    |

FXC doesn't support mesh shaders and is skipped for these profiles. Step 0 added two runs for
the mesh snapshots: `spirv-val --target-env vulkan1.3`, and a second DXC run with `-O3`. The first rejected all seven snapshots with mesh shaders, because naga
puts `Offset` and `ArrayStride` on types of workgroup variables (VUID-StandaloneSpirv-None-10684, #7696). #11173 fixes that for mesh shaders too, so don't write
another fix. Until it lands, the run ignores this VUID and no other. `spirv-val` reports only one error per module, so this one can hide another. When a module hits it, the command therefore validates a copy without these decorations on the types of workgroup variables.

From SPIR-V 1.5 on, `spirv-val` also reports this VUID for `Function` and `Private` variables. The snapshots use 1.4, so they don't show it, but wgpu-hal writes 1.6 on newer
drivers. It hides the VUID there for all storage classes, and another error in such a module with it. In step 6, all mesh snapshots were also validated once as 1.6, by hand, without the layouts of these types. They
were valid.

A `.toml` for these tests looks like this. Leave out HLSL for points and `clip_distances`:

```toml
capabilities = "MESH_SHADER"
targets = "WGSL | SPIRV | HLSL | METAL"

[spv]
version = [1, 4]
capabilities = ["MeshShadingEXT"]

[msl]
lang_version = [3, 0]

[hlsl]
shader_model = "V6_5"
```

### 2.3 GPU coverage in CI

| Runner  | Mesh shaders today                                                                                                                   | Plan                                                                                                                   |
| ------- | ------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------- |
| Linux   | lavapipe. Step 0 removed the skip for Mesa (R01). Those in `mesh_shader/` pass in CI with Mesa 26.2.6, the last time at ee3c1f10c    | lavapipe is the main CI device                                                                                         |
| Windows | WARP on D3D12, and lavapipe, without the skip as well. Those in `mesh_shader/` pass on WARP 1.0.20 in CI, the last time at ee3c1f10c | WARP is the only D3D12 device in CI                                                                                    |
| macOS   | None. wgpu-hal turns mesh shaders off on virtual devices                                                                             | Metal runs only by hand, in step 8 on an M3 with API and shader validation. In CI it is limited to compiling snapshots |

Mesa's source shows lavapipe with a granularity of 1, 32768 bytes of output and 128 components, which
gives it 31 locations. It can therefore test the whole location rule. It was read in a checkout from March
2026, not the version in CI.

Other facts for GPU tests:

- nextest stops a test after 90 seconds. `MESH_LARGEST_PAYLOAD` (G23) takes 30 on lavapipe, so it is skipped there.
  Compiling a task shader that zeroes a payload of 15344 bytes takes most of that. So L11, L21 to L23 and L30 to L32 use at most 500 words of payload and workgroup memory there. Only real drivers and WARP run them at the full sizes.
- lavapipe 26.2.6 has two bugs with mesh shaders, which also show up with SPIR-V from glslang. It only handles a `cull_primitive` that is a constant.
  It reads others as garbage on aarch64, and on x86_64 LLVM aborts the process with "Cannot emit physreg copy instruction". So `MESH_COMPUTED_CULL_PRIMITIVE`
  is skipped there, since an abort can't be an expected failure. And it draws lines wrongly if they need clipping. B04 only draws lines inside the viewport.
- lavapipe doesn't zero workgroup memory in task and mesh shaders: `llvmpipe_draw_mesh_tasks` never sets `zero_initialize_shared_memory`, unlike the code for compute shaders.
  So wgpu-hal sets `POLYFILL_MESH_TASK_WORKGROUP_ZERO_INIT` for it, as for AMD's driver, and the shader zeroes the memory. `MESH_WORKGROUP_MEMORY_STARTS_ZEROED` tests that.
- Metal only prints shader validation errors to the system's log. `MTL_SHADER_VALIDATION_REPORT_TO_STDERR=1` shows them in the tests' output. wgpu-hal doesn't look at failed command buffers, so the harness
  checks that something in the readback buffer still has its initial value.
- With multiview on Metal, fragment shaders that write to buffers or textures or output a depth read wrong per-primitive data and uninitialized memory, because of a bug in Apple's driver (plan 1.16). So wgpu rejects the pipeline of `MESH_LARGEST_MULTIVIEW` there,
  and the test checks that. The other tests of V19 avoid the bug, and draw. The unit test `mesh_multiview_driver_bug` in `wgpu-core/src/pipeline.rs` covers the combinations on the noop backend.
- `MESH_MOST_LOCATIONS` crashed WARP 1.0.20 in CI because of a bug in that version, which its fragment shader triggered (plan 1.9). WARP 1.0.16.1 and 1.0.23 ran it. The test now compares single components instead of vectors, and hasn't run on WARP since.
- lavapipe allocates task payloads zeroed and gives points a size of 1 without `PointSize`. wgpu-hal flips the y coordinate with the viewport. Only naga's unit tests notice
  if the SPIR-V code for these is missing.
- `LVP_POISON_MEMORY` doesn't cover mesh outputs, which llvmpipe keeps on the stack. Zero-initialization
  tests need the "dirty" draw from section 3.5.
- Metal's shader validation breaks multi-draw mesh commands from indirect command buffers. Keep
  `disable_mtl_shader_validation()` on those tests.
- Keep Vulkan validation layers and D3D12 GPU-based validation on. Any message fails the test.

### 2.4 Where the GPU tests are

All are in `tests/tests/wgpu-gpu/mesh_shader/`. The comment above each test names its IDs.

| File             | Tests                                                                                                             |
| ---------------- | ----------------------------------------------------------------------------------------------------------------- |
| `basic.rs`       | B02 to B14, L04                                                                                                   |
| `grids.rs`       | G01 to G04, G06, G07, G15, G16, O25                                                                               |
| `images.rs`      | O29, X08                                                                                                          |
| `limits.rs`      | G05, L01 to L04, L11 to L13, L20 to L23, L30 to L32, R13                                                          |
| `multiview.rs`   | V15, V17 to V19, V23, and unread per-primitive data on Metal, also with a depth output. V16 is in `../multiview/` |
| `odd_uses.rs`    | O01 to O04, O06 to O08, O10, O12, O13, O16 to O18, O20, O21, O23, O24, O27, O28, O32, O34, R06                    |
| `outputs.rs`     | O09, O11                                                                                                          |
| `passes.rs`      | O22, O26, O30, O33, O35                                                                                           |
| `payloads.rs`    | L10, O19, G14 for direct draws, G23, R02, R04                                                                     |
| `random.rs`      | X01                                                                                                               |
| `regressions.rs` | R01, R11                                                                                                          |
| `safety.rs`      | O05, O14, O15, X05 to X07                                                                                         |
| `mod.rs`         | Older tests in the new syntax, also R12. Those with indirect draws are skipped until step 12                      |

B01 waits for the example. These don't exist yet, and none has priority M: G08, X02 and X03.

- The second part of V19, `MESH_MOST_LOCATIONS_TWO_VIEWS`, needs 30 locations and multiview, which only D3D12 and some Vulkan drivers have.
- L02 is `MESH_LOCATIONS_RAISED`, `MESH_LOCATIONS_RAISED_FEW_VERTICES` and `MESH_LOCATIONS_RAISED_MOST`, `MESH_HIGHEST_LOCATION` for case 47, and part of
  `MESH_LOCATIONS_CLIP_DISTANCES` for case 42. With one vertex, as in case 32, nothing can be drawn, so that case only checks that the
  pipeline works and that nothing is drawn.
- L12 is `MESH_ADAPTER_PAYLOAD`. It runs on lavapipe with `zero_initialize_workgroup_memory` off, since the code that zeroes the payload
  takes over 30 seconds to compile there. That is also why L13 and G23 skip lavapipe.

## 3. Building blocks

Put these in `tests/tests/wgpu-gpu/mesh_shader/harness.rs`.

### 3.1 Test parameters

```rust
fn mesh_params() -> TestParameters {
    TestParameters::default()
        .features(wgpu::Features::EXPERIMENTAL_MESH_SHADER)
        .downlevel_flags(wgpu::DownlevelFlags::FRAGMENT_WRITABLE_STORAGE)
        .limits(wgpu::Limits::default().using_recommended_minimum_mesh_shader_values())
}
```

This assumes that the helper method returns the defaults from spec 5. Unless a table says otherwise, a GPU
test uses these parameters and runs on Vulkan, D3D12 and Metal. A test that raises a limit sets it in
`limits`, so that the harness skips devices without it. Points add `EXPERIMENTAL_MESH_SHADER_POINTS`.

### 3.2 Probes

Mesh outputs can't be read back. These four probes make them visible.

**Ring probe**: shows each primitive's attributes and corner. All vertices lie on a circle, and each
triangle connects three vertices about a third of the circle apart. Every triangle is then large, whatever
the counts are, so each one covers pixels even in a 16x16 target. The fragment shader writes what it
receives to a storage buffer, at the primitive's number. Overlap doesn't matter without a depth test.

```wgsl
enable wgpu_mesh_shader;

struct Params { vertices: u32, primitives: u32, rotation: u32, seed: u32 }
@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read_write> records: array<array<atomic<u32>, 8>, 256>;

struct V {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, first) data: vec2<u32>,
}
struct P {
    @location(1) @interpolate(per_primitive) data: vec2<u32>,
}

fn ring(i: u32, count: u32) -> vec4<f32> {
    let angle = 6.2831853 * f32(i) / f32(count);
    return vec4(cos(angle), sin(angle), 0.5, 1.0);
}
fn corner(primitive: u32, c: u32) -> u32 {
    return (primitive + c * params.vertices / 3) % params.vertices;
}

@mesh(triangles) @vertices(256, V) @primitives(256, P) @workgroup_size(64)
fn ms_main(@builtin(local_invocation_index) lid: u32) {
    setMeshOutputs(params.vertices, params.primitives);
    for (var i = lid; i < params.vertices; i += 64) {
        setVertex(i, V(ring(i, params.vertices), vec2(i, i ^ params.seed)));
    }
    for (var i = lid; i < params.primitives; i += 64) {
        let r = params.rotation;
        setPrimitiveIndices(i, vec3(corner(i, r % 3), corner(i, (r + 1) % 3), corner(i, (r + 2) % 3)));
        setPrimitive(i, P(vec2(i, ~i ^ params.seed)));
    }
}

@fragment
fn fs_main(v: V, p: P) {
    let r = p.data.x;
    atomicStore(&records[r][1], v.data.x);
    atomicStore(&records[r][2], v.data.y);
    atomicStore(&records[r][3], p.data.y);
    atomicAdd(&records[r][0], 1);
}
```

- The harness uses 16 words per record, because B08 stores two vectors.
- `flat, first` passes the attributes of the first corner. Running with a rotation of 0, 1 and 2 checks
  all three.
- Fill `records` with `0xDEADBEEF`, except for the hit counts, before the draw. The CPU computes the
  expected records with the same formulas. A primitive that shouldn't exist must have 0 hits.
- `cull_mode` must be `None`. Use at least 3 vertices. The pass needs a color target or depth target that
  the shader doesn't have to write.
- When no primitive attribute is available for the number, use the first vertex's number instead.

**Pixel probe**: shows positions and order. Primitive `i` covers only pixel `(i % 16, i / 16)`. Triangles
use three vertices of their own, 0.4 pixels around the pixel's center, so 256 vertices allow 85 triangles.
Points use one vertex each, so all 256 are visible. The target is `Rgba32Uint`, read with
`ReadbackBuffers`. To count overlapping primitives, use an additive `Rgba16Float` target instead.

**Log probe**: task and mesh shaders write to a storage buffer themselves. It shows built-ins, payloads
and which workgroups ran:

```wgsl
@group(0) @binding(2) var<storage, read_write> ran: array<atomic<u32>>; // one bit per workgroup
@group(0) @binding(3) var<storage, read_write> totals: array<atomic<u32>, 4>;

fn log_workgroup(index: u32) {
    let old = atomicOr(&ran[index / 32], 1u << (index % 32));
    if ((old >> (index % 32)) & 1) == 1 { atomicAdd(&totals[1], 1); } // ran twice
    atomicAdd(&totals[0], 1);
    atomicMax(&totals[2], index);
}
```

2^20 workgroups need 128 KiB, and 2^22 need 512 KiB.

**Generated code**: compile with naga and check the text or IR, without running it. Needed wherever a
failure would be undefined behavior.

### 3.3 Shader generator for the location rule

A Rust function builds a ring-probe shader from this description:

```rust
struct Outputs {
    topology: Topology,
    max_vertices: u32,
    max_primitives: u32,
    vertex_locations: u32,    // user-defined, not counting the position
    primitive_locations: u32, // user-defined
    clip_distances: u32,
    cull_primitive: bool,
    primitive_index: bool,
}
```

- Attributes cycle through `vec4<u32>`, `vec4<f32>`, `vec4<i32>`, `vec2<f32>` and `u32`, all `flat` for
  vertices. Values are small integers derived from the element, location and component, so floats are exact.
- The first user-defined primitive attribute carries the number, or the first vertex attribute if there is
  none.
- The fragment shader compares each attribute with the expected value and records a bit mask of the wrong
  ones, plus a hit count. This keeps the storage small.
- With only a position, there are no attributes to compare. Compare the image instead.

Groups C and L use the same case list.

### 3.4 Cheap workgroups

```wgsl
struct Position { @builtin(position) position: vec4<f32> }

@mesh(triangles) @vertices(3, Position) @primitives(1) @workgroup_size(1)
fn ms_empty(@builtin(workgroup_id) id: vec3<u32>, @builtin(num_workgroups) n: vec3<u32>) {
    log_workgroup(id.x + n.x * (id.y + n.y * id.z));
    setMeshOutputs(0, 0);
}
```

This also works with a task shader, but only G14 and G23 should depend on `num_workgroups` there. Other tests pass the grid size in the payload.

### 3.5 Dirty draw

Before a zero-initialization test, draw several workgroups with a pipeline of the same output layout and
256/256 outputs, and set every attribute to `0xDEADBEEF` or a large float and every index to 255. Do this
in the same pass. Leftover data is then likely to show up. This can only find a bug, not prove its absence,
so each such test also has a generated-code test in group I.

On an M3, tests without the zeroing of positions or of indices still pass, even with 1000 dirty workgroups. Only leftover attributes show up. lavapipe shows all of them.

### 3.6 Error keys

New errors don't exist yet, so the tables name them by a key. Whoever writes the test fixes the exact text
once the error exists. The message must contain what is listed here.

| Key              | Message must name                                             |
| ---------------- | ------------------------------------------------------------- |
| `Placement`      | The function, and the rule that was broken                    |
| `NonUniform`     | The function, the argument, and the source of non-uniformity  |
| `SetterMismatch` | The setter, both types or topologies, and the call            |
| `PayloadWrite`   | The payload variable, and that mesh shaders can't write it    |
| `Locations`      | `max_mesh_output_locations`, the count and the limit          |
| `OutputSize`     | Both rounded counts, both location counts, the total and 2048 |
| `WorkgroupMem`   | The limit, the bytes used, and the part taken by the payload  |
| `ViewDependent`  | The function or access, the rule of spec 3.6, and the source  |

Existing errors keep their text, for example `TaskPayloadMustMatch`, `TaskPayloadTooLarge`,
`MeshTopologyMismatch`, `StripIndexFormatForNonStripTopology`, `InvalidWorkgroupSize` and
`WrongPipelineType` in wgpu-core, and `WrongTaskPayloadUsed` and `ExpectedTaskPayload` in naga.

## 4. WGSL rules (W)

CPU only, with `Capabilities::MESH_SHADER` and what the row needs. All rows use this module, with the
bodies filled in. Each row is one test with at least one accepted and one rejected shader.

```wgsl
enable wgpu_mesh_shader;
struct Payload { n: u32, m: array<u32, 4> }
struct V { @builtin(position) pos: vec4<f32>, @location(0) color: vec4<f32> }
struct P { @builtin(cull_primitive) cull: bool, @location(1) @interpolate(per_primitive) tint: vec4<f32> }
var<task_payload> pl: Payload;
var<task_payload> other: Payload;
var<workgroup> wg: u32;
@group(0) @binding(0) var<storage, read_write> rw: array<u32>;
@group(0) @binding(1) var<uniform> un: vec4<u32>;

@task @payload(pl) @workgroup_size(4)
fn ts(@builtin(local_invocation_index) lid: u32, @builtin(workgroup_id) wid: vec3<u32>) { TASK_BODY }

@mesh(triangles) @vertices(4, V) @primitives(2, P) @workgroup_size(4)
fn ms(@builtin(local_invocation_index) lid: u32, @builtin(workgroup_id) wid: vec3<u32>) { MESH_BODY }
```

Short forms: `EMIT` is `emitMeshTasks(1, 1, 1);`, `SET` is `setMeshOutputs(3, 1);`, `VERT` is
`setVertex(0, V());`.

| ID  | Pri | Test                  | Accepted                                                                                                                                                                                             | Rejected                                                                                                                                                                                                                                                        |
| --- | --- | --------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| W01 | M   | Extension required    | The module above                                                                                                                                                                                     | Without `enable`: `@task`, `@mesh`, `task_payload`, `per_primitive`, `cull_primitive`, each alone. The error names `wgpu_mesh_shader`. With it, `primitive_index` in `P` or in a fragment shader, and `draw_index` in a task shader, without their own `enable` |
| W02 | S   | Names stay usable     | Without `enable`, a user function called `setVertex`                                                                                                                                                 | Without `enable`, a call to `setVertex` with no such function                                                                                                                                                                                                   |
| W03 | M   | Emit is last          | `wg = 1; EMIT`                                                                                                                                                                                       | Nothing calls it; `EMIT wg = 1;`; `if true { EMIT }`; `{ EMIT }`; `loop { EMIT break; }`. `Placement`                                                                                                                                                           |
| W04 | M   | Emit exactly once     | `EMIT`                                                                                                                                                                                               | `EMIT EMIT`. `Placement`                                                                                                                                                                                                                                        |
| W05 | M   | Emit in entry point   | A helper that returns a `u32` used as an argument                                                                                                                                                    | A helper that calls `EMIT`, called and not called; `EMIT` in a mesh, compute and fragment shader                                                                                                                                                                |
| W06 | M   | No return in task     | A helper with an early `return`, then `EMIT`                                                                                                                                                         | `if un.x == 0 { return; } EMIT`; `EMIT return;`                                                                                                                                                                                                                 |
| W07 | M   | Task attributes       | The module above                                                                                                                                                                                     | No `@workgroup_size`; no `@payload` (the frontend's error in the plan's section 5.3); any return type                                                                                                                                                           |
| W08 | M   | Emit argument types   | `emitMeshTasks(1, un.x, 2u)`                                                                                                                                                                         | An `i32`, an `f32`, a negative constant, a `vec3<u32>`, 2 or 4 arguments                                                                                                                                                                                        |
| W09 | M   | Payload type          | `f16`, `u32`, `bool`, a structure, an array of matrices                                                                                                                                              | A runtime-sized array, `atomic<u32>`, an empty structure, a structure containing a texture, a cooperative matrix                                                                                                                                                |
| W10 | M   | Payload access        | Read in both stages, write in a task shader, also through a helper                                                                                                                                   | Write in a mesh shader, directly, through a helper, and through a pointer parameter. `PayloadWrite`                                                                                                                                                             |
| W11 | M   | One payload           | `ts` uses only `pl`                                                                                                                                                                                  | `ts` uses `other` directly or in a helper (`WrongTaskPayloadUsed`); `@payload(wg)`; `@payload` on a compute shader; a mesh shader that reads `pl` without `@payload`                                                                                            |
| W12 | M   | Mesh attributes       | Attributes in every order                                                                                                                                                                            | Each of `@workgroup_size`, `@vertices`, `@primitives` missing or repeated; `@mesh` without or with an unknown topology; a return type                                                                                                                           |
| W13 | M   | Topology              | `triangles`, `lines`, and `points` with `MESH_SHADER_POINT_TOPOLOGY`                                                                                                                                 | `points` without that capability                                                                                                                                                                                                                                |
| W14 | M   | Maximum counts        | A `const` or `override`, `u32` or `i32`                                                                                                                                                              | 0, -1, 1.5, a `let`, a uniform. An override of 0 fails in `process_overrides` (I08)                                                                                                                                                                             |
| W15 | M   | Vertex type           | `V`; also shared with a vertex shader                                                                                                                                                                | No position; not a structure; a member without attributes; `cull_primitive`; two members with the same location; `per_primitive` on a member (Q18)                                                                                                              |
| W16 | M   | Primitive type        | No `P`; only `cull_primitive`; only `primitive_index`; only locations                                                                                                                                | A position; a location without `per_primitive`; `flat` instead; `cull_primitive` as `u32`; `primitive_index` as `i32`; a member without attributes; an empty structure                                                                                          |
| W17 | M   | Shared locations      | `V` has 0 and 2, `P` has 1 and 3                                                                                                                                                                     | Both have location 1                                                                                                                                                                                                                                            |
| W18 | M   | Set placement         | `wg = 1; SET VERT`                                                                                                                                                                                   | No `SET`; `SET SET`; inside `if`, `{ }`, `loop` or `switch`; in a helper; in a task or compute shader. `Placement`                                                                                                                                              |
| W19 | M   | Return before set     | `setMeshOutputs(0, 0); return;` and `SET if lid == 1 { return; } VERT`                                                                                                                               | `return; SET`; `if un.x == 0 { return; } SET`; a `return` inside a loop before `SET`. `Placement`                                                                                                                                                               |
| W20 | M   | Setter before set     | A helper with a setter called after `SET`                                                                                                                                                            | `VERT SET`; a helper, and a helper of a helper, called before `SET`; a call in the arguments of `SET`                                                                                                                                                           |
| W21 | M   | Set argument types    | `setMeshOutputs(3, un.x)`                                                                                                                                                                            | `i32`, `f32`, one or three arguments                                                                                                                                                                                                                            |
| W22 | M   | Setter index type     | `setVertex(0, ..)`, `setVertex(lid, ..)`                                                                                                                                                             | An `i32` variable, `0i`, -1, `f32`, for all three setters                                                                                                                                                                                                       |
| W23 | M   | Setter value types    | The declared types                                                                                                                                                                                   | Another structure with the same members; `setPrimitive` without `P`; `vec2<u32>` or `vec3<i32>` as triangle indices                                                                                                                                             |
| W24 | M   | Indices per topology  | `vec3(0, 1, 2)`, `vec2(0, 1)` and `0`, each with its own topology                                                                                                                                    | Every other combination (6). `SetterMismatch` or a type error                                                                                                                                                                                                   |
| W25 | M   | Shared helpers        | One helper for two entry points with the same `V` but other maximums, `P` and topology                                                                                                               | For each setter, a helper called from an entry point with another type or topology. The error points at the call, also through two levels of helpers. `SetterMismatch`                                                                                          |
| W26 | S   | Unusual helpers (Q14) | An unused helper with a correct setter                                                                                                                                                               | A helper using two vertex types; `setVertex(0, 1u)`; a compute shader calling a helper with a setter                                                                                                                                                            |
| W27 | S   | Setters as values     |                                                                                                                                                                                                      | `let x = setVertex(0, V());`, and the same for the other functions                                                                                                                                                                                              |
| W28 | M   | Outputs unreadable    | A workgroup array for the vertices that is then written with setters                                                                                                                                 | The old syntax: `@builtin(vertices)`, `mesh_task_size`, `vertex_count`, `triangle_indices`, `@per_primitive`, `@mesh(var)`. The error for each is clear and doesn't crash                                                                                       |
| W29 | M   | Built-in inputs       | Every compute and subgroup input in both stages; `draw_index` in a task shader, and in a mesh shader without `@payload`; `num_workgroups` with and without `@payload`; `view_index` in a mesh shader | `view_index` in a task shader; `draw_index` in a mesh shader with `@payload`; `vertex_index`. `draw_index`, `primitive_index` in `P` and `view_index`, each without its capability (`DRAW_INDEX`, `PRIMITIVE_INDEX`, `MULTIVIEW`)                               |
| W30 | M   | Fragment inputs       | `@interpolate(per_primitive)` on `f32`, `u32` and `vec4<i32>` without `flat`                                                                                                                         | `@interpolate(per_primitive, center)`; on a built-in; on a vertex shader's input or output                                                                                                                                                                      |
| W31 | S   | Constants (Q13)       | `setVertex(300, V())`, `setMeshOutputs(300, 300)`, `setPrimitiveIndices(300, vec3(0))`, `setPrimitiveIndices(0, vec3(999))`                                                                          |                                                                                                                                                                                                                                                                 |
| W32 | S   | Compute features      | Barriers, `workgroupUniformLoad`, atomics, storage writes and subgroup operations in both stages, except quad operations (W34)                                                                       | A derivative or `textureSample` in either stage                                                                                                                                                                                                                 |
| W33 | M   | Code that never ends  | `loop {} EMIT` and `loop {} SET`. Only compile it, never run it                                                                                                                                      |                                                                                                                                                                                                                                                                 |
| W34 | M   | Quad operations       | `quadBroadcast` and `quadSwapX` in a compute and a fragment shader. The other subgroup operations in both stages                                                                                     | `quadBroadcast`, `quadSwapX`, `quadSwapY` and `quadSwapDiagonal` in a task and in a mesh shader, directly and in a helper                                                                                                                                       |

## 5. Uniformity (U)

CPU only. The module from section 4, plus `var<storage, read> ro: array<u32, 4>`. "Both" means
`emitMeshTasks(ARG, 1, 1)`, each other argument position, and both arguments of `setMeshOutputs`.

| ID  | Pri | Test                       | Accepted                                                                                | Rejected with `NonUniform`                                                                                      |
| --- | --- | -------------------------- | --------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| U01 | M   | Simple sources, both       | A constant, `un.x`, `ro[0]`, `wid.x`, an override                                       | `lid`, `rw[0]`, `wg`, the result of an atomic, `ro[lid]`                                                        |
| U02 | M   | Workgroup memory, both     | `workgroupUniformLoad(&wg)`                                                             | `workgroupBarrier(); let n = wg;`                                                                               |
| U03 | M   | Payload in task shaders    |                                                                                         | `emitMeshTasks(pl.n, 1, 1)`                                                                                     |
| U04 | M   | Payload in mesh shaders    | `setMeshOutputs(pl.n, pl.m[1])`, `pl.m[wid.x % 4]`                                      | `pl.m[lid]`                                                                                                     |
| U05 | M   | Same helper, both stages   | A helper `fn load() -> u32 { return pl.n; }` used for `setMeshOutputs`                  | The same helper used for `emitMeshTasks`, in the same module. The accepted use must stay accepted               |
| U06 | M   | Payload pointers           | The helper takes `ptr<task_payload, u32>`, in a mesh shader, with a uniform pointer     | The same in a task shader; in a mesh shader with `&pl.m[lid]`                                                   |
| U07 | M   | Barriers in mesh shaders   | `if pl.n == 0 { workgroupBarrier(); }`                                                  | The same in a task shader                                                                                       |
| U08 | M   | Divergence before the call | `if lid == 0 { wg = 1; }` then the call                                                 | `var n = 1u; if lid == 0 { n = 2; }` then `n` as argument                                                       |
| U09 | M   | Not filterable             |                                                                                         | `diagnostic(off, derivative_uniformity)` and `subgroup_uniformity`, module-wide and on the function, don't help |
| U10 | S   | Subgroup results           |                                                                                         | `subgroupBroadcastFirst(wid.x)`, `subgroupAdd(1)`: a subgroup can be smaller than a workgroup                   |
| U11 | S   | Structure inputs (Q6)      | A structure with only `workgroup_id`                                                    | `in.wid.x` when `in` also has `local_invocation_index`                                                          |
| U12 | S   | `draw_index` (Q6)          | `setMeshOutputs(ro[draw], 1)`                                                           | `setMeshOutputs(ro[in.draw], 1)` when `in` also has `local_invocation_index`                                    |
| U13 | S   | Analysis turned off (Q5)   | `uniformity_analysis: false` accepts `lid`. Checked with `create_shader_module_trusted` | The placement rules still apply                                                                                 |
| U14 | S   | Error text                 |                                                                                         | The span covers the argument, and a note points at `lid`                                                        |

## 6. IR, validator and the shared pass (I)

CPU only. I15 to I18 and I20 are unit tests and noop tests in wgpu-core. They belong to the handed-over work (section 10.4). The pass tests compile WGSL, run the pass, and check the resulting IR. Count statements in the
module instead of comparing text.

| ID  | Pri | Test                          | What it does                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | Expected                                                                                                                                                                                                                                                                                                                                 |
| --- | --- | ----------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| I01 | M   | Invalid handles               | Build each of the five statements by hand with a wrong type, a missing expression, or an expression that isn't in scope                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | A validation error, no panic                                                                                                                                                                                                                                                                                                             |
| I02 | M   | Placement in IR               | IR that WGSL can't express: `EmitMeshTasks` followed by `Return { value: None }`; a second `SetMeshOutputs` in dead code; a `Kill` before it; a task entry point without a payload (`ExpectedTaskPayload`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | All are rejected                                                                                                                                                                                                                                                                                                                         |
| I03 | M   | Setter requirements           | Validate functions with one setter, all setters, and through calls                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | `FunctionInfo` has exactly the types and topology that each function needs                                                                                                                                                                                                                                                               |
| I04 | M   | Inlining                      | Setters in helpers three levels deep, called several times, in loops, with early returns, and shared by two entry points with other maximums                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | No setter left outside an entry point. Each entry point uses its own maximums. The result validates again                                                                                                                                                                                                                                |
| I05 | M   | Checks are inserted           | The shader from section 3.2                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | One `min` per count, one comparison per setter call, one clamp per `setPrimitiveIndices`                                                                                                                                                                                                                                                 |
| I06 | M   | One flag off                  | Compile it with each of `mesh_shader_output_checks`, `mesh_shader_output_zero_init`, `task_shader_dispatch_tracking` off, one at a time, then all                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | Only that flag's code disappears. With all off, the bodies contain only the user's statements                                                                                                                                                                                                                                            |
| I07 | M   | Zero-init code                | With and without `P`, for workgroup sizes 1, 64 and 128 and maximums 1, 100 and 256                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | Each element below the count is zeroed by exactly one invocation, then there is one barrier, before any user statement after the call                                                                                                                                                                                                    |
| I08 | M   | Overrides                     | `@vertices(N, V)` with `N` overridden to 1, 256, 0 and -1                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | The first two give an entry point with that maximum. The others are errors                                                                                                                                                                                                                                                               |
| I09 | M   | Workgroup zero-init separate  | `zero_initialize_workgroup_memory` off                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | Mesh outputs are still zeroed. Workgroup variables aren't                                                                                                                                                                                                                                                                                |
| I10 | M   | Backend refuses setters       | Call each backend with a setter in a function other than an entry point, bypassing the pass                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | An error, not broken code                                                                                                                                                                                                                                                                                                                |
| I11 | S   | Check removal                 | The loop in spec 6.3 with constant counts equal to the maximums; the same loop up to 64 after `setMeshOutputs(64, 0)`, and with a primitive count from a buffer; only the `setVertex` loop is proven, or only the one for the indices with a `P`; the setter's index is `i + 1`, or a `let k = i;` from before the loop; an increment followed by the setter in `continuing`; `if i == 100 { return; }` in a loop up to `n` = 128 with a maximum of 64, and a storage write after the loop; a barrier or `return` between the call and the loop; one above the maximum; an unknown count; the index changed in the loop; a `break` in the loop; a setter in a `switch` in the loop that a `break` can skip, also from an inlined helper | The checks disappear only in the first case, and where only one loop is proven, for that loop. With a primitive count that may be 0, the loop's end is `nv`, or the check stays. With the `return`, the loop's end stays `n` and the storage write doesn't run. Zeroing stays for every array that isn't proven, and with it the barrier |
| I12 | S   | Compaction                    | A module with unused payloads, helpers and mesh types                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | `compact` keeps what the entry points need, including types that only the attributes mention                                                                                                                                                                                                                                             |
| I13 | S   | Limits of the task check      | `task_dispatch_limits` of 65535 per dimension and 2^20 - 1 total                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | Generated code compares the total without 32-bit overflow. For (2048, 2048, 1024) the product is 2^32, which wraps to 0                                                                                                                                                                                                                  |
| I14 | S   | WGSL round trip               | Write each valid module from section 4 as WGSL and read it again                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | The same IR                                                                                                                                                                                                                                                                                                                              |
| I15 | M   | Indirect: offsets             | `calculate_src_offsets` with 12 bytes: a buffer of exactly 12 bytes, the end of a buffer, and around a binding limit                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | The existing invariants hold                                                                                                                                                                                                                                                                                                             |
| I16 | M   | Indirect: metadata size       | For each backend and kind of draw, the largest batch                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | It fits in one metadata buffer                                                                                                                                                                                                                                                                                                           |
| I17 | S   | Indirect: limits              | `mesh_grid_limits` with and without a task shader, with four different values                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | The right pair                                                                                                                                                                                                                                                                                                                           |
| I18 | S   | Indirect: recording           | Noop: mesh pipelines with and without a task shader and a vertex pipeline in turn, all reading one indirect buffer. Single, multi and count draws                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | No error or panic                                                                                                                                                                                                                                                                                                                        |
| I19 | S   | Built-ins without a WGSL name | A `V` with `PointSize`, and one with `CullDistance`, built in code                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | The first is rejected. The second is accepted, and counts one location per element                                                                                                                                                                                                                                                       |
| I20 | M   | Indirect: number of draws     | Noop: mesh multi-draws and count draws of 65535 and 65536 draws. For the count draw, that is `max_count`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | 65535 is accepted, 65536 is a validation error in both                                                                                                                                                                                                                                                                                   |

## 7. Snapshots (S)

Targets are WGSL, SPIR-V, HLSL and MSL unless the row says otherwise. Each output must pass the validators
in section 2.2. They replace the seven existing `*mesh-shader*` inputs, which use the old syntax.

| ID  | Pri | File                    | Contents                                                                                                                                                                                                                                                                                           | Look for in review                                                                                                                                                                                                |
| --- | --- | ----------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| S01 | M   | `mesh-shader`           | The example from spec 2                                                                                                                                                                                                                                                                            | No wrapper function and no workgroup variable for outputs                                                                                                                                                         |
| S02 | M   | `mesh-shader-empty`     | `setMeshOutputs(0, 0)` and nothing else, without `P`                                                                                                                                                                                                                                               | MSL uses `void` for `P`. HLSL has the vertex store that never runs, without which DXC rejects it                                                                                                                  |
| S03 | M   | `mesh-shader-lines`     | Lines with an attribute in `V` and `P`                                                                                                                                                                                                                                                             |                                                                                                                                                                                                                   |
| S04 | M   | `mesh-shader-points`    | Points. SPIR-V, MSL and WGSL                                                                                                                                                                                                                                                                       | A `PointSize` output of 1.0, written for each vertex and by zero-init                                                                                                                                             |
| S05 | M   | `mesh-shader-builtins`  | `P` with only `cull_primitive`, only `primitive_index`, and both, each in its own entry point                                                                                                                                                                                                      | SPIR-V layout from spec 7.4: `CullPrimitiveEXT` in the block with the other primitive built-ins                                                                                                                   |
| S06 | M   | `mesh-shader-locations` | 4 locations of mixed types in `V` and 3 in `P`                                                                                                                                                                                                                                                     | One array per location in SPIR-V                                                                                                                                                                                  |
| S07 | M   | `mesh-shader-clip`      | 1 and 7 `clip_distances`. SPIR-V, MSL and WGSL                                                                                                                                                                                                                                                     |                                                                                                                                                                                                                   |
| S08 | M   | `mesh-shader-helpers`   | Nested helpers with setters, shared by two mesh entry points with other maximums and topologies                                                                                                                                                                                                    | HLSL never passes an output array twice in one call                                                                                                                                                               |
| S09 | M   | `mesh-shader-inputs`    | Every built-in input, as parameters and in a structure, in both stages                                                                                                                                                                                                                             | SPIR-V declares each input built-in once (see R03). No MSL output, because `draw_index` isn't supported there: `mesh-metal` has the other inputs                                                                  |
| S10 | M   | `mesh-payload-small`    | Payloads of `f16`, `vec3<f16>`, `u32`, `bool`, and a structure of one `f16`                                                                                                                                                                                                                        | HLSL pads to 4 bytes in both stages                                                                                                                                                                               |
| S11 | M   | `mesh-payload-types`    | A payload with matrices (including `mat3x3`), `vec3` followed by `f32`, nested structures and arrays of structures                                                                                                                                                                                 | Padding members on both sides match. DXC compiles it (see R02)                                                                                                                                                    |
| S12 | M   | `mesh-control-flow`     | Setters in `for`, `switch`, nested `if`, after an early `return`, and in a `continuing` block                                                                                                                                                                                                      |                                                                                                                                                                                                                   |
| S13 | M   | `mesh-checks-off`       | S01 with every mesh flag off                                                                                                                                                                                                                                                                       | No checks and no zeroing                                                                                                                                                                                          |
| S14 | S   | `mesh-overrides`        | Maximum counts and the workgroup size as overrides                                                                                                                                                                                                                                                 |                                                                                                                                                                                                                   |
| S15 | S   | `mesh-compute-features` | Barriers, atomics, `workgroupUniformLoad`, subgroup operations and storage writes in both stages                                                                                                                                                                                                   | Workgroup variables follow #10800 in MSL                                                                                                                                                                          |
| S16 | S   | `mesh-fragment`         | A fragment shader with `per_primitive` floats and integers, and `primitive_index`                                                                                                                                                                                                                  | `PerPrimitiveEXT`, `nointerpolation` and `flat` in HLSL and MSL on both sides, and no `: primitive` in HLSL. At least two such inputs, since DXC rejects today's output for two. SPIR-V integers also have `Flat` |
| S17 | S   | `mesh-max`              | 256/256 with 8 locations, a payload of 15344 bytes, and 13312 bytes of workgroup memory                                                                                                                                                                                                            | DXC accepts it. With `num_workgroups` in a second version, payload and output take 48124 of 48128 bytes                                                                                                           |
| S18 | M   | `mesh-no-setters`       | Counts from a uniform buffer, no setter calls, and zero-initialization off                                                                                                                                                                                                                         | DXC accepts it, thanks to the store that never runs                                                                                                                                                               |
| S19 | M   | `mesh-payload-copies`   | `let p = payload;`, `payload = Payload(..)`, one structure of an array, and a helper that takes the payload by value, in both stages. Payloads with arrays of vectors, arrays of structures with vectors, nested structures of 2 or more members with a vector or a matrix, and arrays of matrices | HLSL copies down to each scalar, vector or matrix, and no function gets the payload. DXC accepts it with `-Od` and `-O3`, and with shader model 6.9 (R02)                                                         |
| S20 | S   | `mesh-endless-loop`     | `loop {}` before `emitMeshTasks` and `setMeshOutputs`, with loop bounding                                                                                                                                                                                                                          | Every validator accepts it. Never run it                                                                                                                                                                          |
| S21 | M   | `mesh-num-workgroups`   | `num_workgroups` in a mesh shader behind a task shader, for payloads of `f16`, `u32`, `vec3<f16>` and a structure. HLSL with `mesh_grid_in_payload`                                                                                                                                                | The hidden member is in both stages, and is written once, after the grid check. With the option off, HLSL gives an error                                                                                          |
| S22 | M   | `mesh-constant-indices` | The calls of W31                                                                                                                                                                                                                                                                                   | HLSL writes the index through a local variable, and DXC accepts it                                                                                                                                                |
| S23 | M   | `mesh-f16`              | `f16` and `vec3<f16>` in `V` and `P`, and in the fragment inputs. SPIR-V with `use_storage_input_output_16` off, and a second configuration with it on. HLSL and MSL                                                                                                                               | Off: the output variables are 32-bit, every store converts, also in zero-init, and the capability `StorageInputOutput16` is missing. On: 16-bit variables and the capability                                      |
| S24 | M   | `mesh-meshlets`         | The complete example below: meshlet culling for two eyes, stereo rendering, and a debug view                                                                                                                                                                                                       | Everything together in one module that a user might write. Accepted by the uniformity analysis and the check of `view_index`                                                                                      |

S24 is this shader. It is also a good first input for the frontend. Point and line shaders are in S03 and S04.

```wgsl
enable wgpu_mesh_shader;
enable primitive_index;

struct Camera { view_proj: mat4x4<f32>, planes: array<vec4<f32>, 6> }
struct Meshlet {
    center: vec3<f32>,
    radius: f32,
    first_vertex: u32,
    vertex_count: u32,
    first_triangle: u32,
    triangle_count: u32,
}
struct Payload { ids: array<u32, 32> }
struct V { @builtin(position) position: vec4<f32>, @location(0) normal: vec3<f32> }
struct P { @builtin(primitive_index) index: u32, @location(1) @interpolate(per_primitive) meshlet: u32 }

@group(0) @binding(0) var<uniform> cameras: array<Camera, 2>;
@group(0) @binding(1) var<storage, read> meshlets: array<Meshlet>;
@group(0) @binding(2) var<storage, read> positions: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read> normals: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read> triangles: array<vec3<u32>>;

var<task_payload> payload: Payload;
var<workgroup> visible: atomic<u32>;

fn is_visible(m: Meshlet) -> bool {
    for (var eye = 0u; eye < 2; eye++) {
        var inside = true;
        for (var p = 0u; p < 6; p++) {
            let plane = cameras[eye].planes[p];
            inside = inside && dot(plane.xyz, m.center) + plane.w > -m.radius;
        }
        if inside { return true; }
    }
    return false;
}

@task @payload(payload) @workgroup_size(32)
fn ts_main(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) i: u32) {
    let id = group.x * 32 + i;
    if id < arrayLength(&meshlets) && is_visible(meshlets[id]) {
        payload.ids[atomicAdd(&visible, 1u)] = id;
    }
    let count = workgroupUniformLoad(&visible);
    emitMeshTasks(count, 1, 1);
}

@mesh(triangles) @payload(payload) @vertices(64, V) @primitives(124, P) @workgroup_size(64)
fn ms_main(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) i: u32,
    @builtin(view_index) view: u32,
) {
    let id = payload.ids[group.x];
    let m = meshlets[id];
    setMeshOutputs(m.vertex_count, m.triangle_count);
    for (var v = i; v < m.vertex_count; v += 64) {
        let n = m.first_vertex + v;
        setVertex(v, V(cameras[view].view_proj * positions[n], normals[n].xyz));
    }
    for (var t = i; t < m.triangle_count; t += 64) {
        setPrimitiveIndices(t, triangles[m.first_triangle + t]);
        setPrimitive(t, P(t, id));
    }
}

@fragment
fn fs_main(v: V) -> @location(0) vec4<f32> {
    return vec4(normalize(v.normal) * 0.5 + 0.5, 1.0);
}

@fragment
fn fs_debug(p: P) -> @location(0) vec4<f32> {
    let hash = (p.meshlet * 124 + p.index) * 2654435761u;
    return unpack4x8unorm(hash | 0xff000000u);
}
```

It has `LV = 2` and `LP = 2`, which is the most that fits with 2 views and the default limits. The task shader keeps a meshlet that either eye sees, because it
has no `view_index`.

S17 also needs pipeline creation on Metal, because the Metal compiler alone doesn't check these limits. L30
does that.

## 8. Validation in wgpu-core (C)

Noop backend. Pipelines use the shader generator from section 3.3. "Raised" means that the adapter and the
device use a higher limit.

### 8.1 Pipelines

| ID  | Pri | Test                    | Accepted                                                                                    | Rejected                                                                                                                                                           |
| --- | --- | ----------------------- | ------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| C01 | M   | Payload on both sides   | Task and mesh with `Payload`; neither                                                       | A mesh shader with a payload but no task stage; a task stage with a mesh shader that has none. `TaskPayloadMustMatch`                                              |
| C02 | M   | Payload types (Q2)      | The same type under another name                                                            | 16 against 20 bytes; `vec3<f32>` against `vec4<f32>`; `u32` against `bool`; `struct { f32, vec4<f32> }` against `array<u32, 8>`; the same members in another order |
| C03 | M   | Topology                | Each topology with its list type                                                            | All other pairs, including `TriangleStrip` with triangles and `LineStrip` with lines. `MeshTopologyMismatch`                                                       |
| C04 | M   | Strip index format      | `None`                                                                                      | `Some(Uint16)` with a list topology. `StripIndexFormatForNonStripTopology`                                                                                         |
| C05 | M   | Fragment inputs         | A fragment shader that reads some of `V` and `P`                                            | A missing location; another type; `flat` against `per_primitive` in both directions                                                                                |
| C06 | M   | `primitive_index` (Q12) | In both; in neither; in `P` without a fragment stage; in `P` but not read                   | Read but not in `P` (`InvalidPrimitiveIndex`)                                                                                                                      |
| C07 | M   | `draw_index`            | In the task shader; in the mesh shader without a task stage                                 | In the mesh shader with a task stage. If W29 already rejects it in naga, this checks a shader without `@payload`                                                   |
| C08 | M   | Features                | Mesh pipelines and points with their features                                               | `create_mesh_pipeline` and binding visibility without the feature; points without the points feature                                                               |
| C09 | M   | Resolved overrides      | `@vertices(N, V)`, 9 locations, with `N = 224`                                              | The same module with `N = 225`; `N = 257`; `N = 0`. Raised to 9 locations                                                                                          |
| C10 | S   | No fragment stage       | Depth only, with attributes that nothing reads                                              | The location rule still applies                                                                                                                                    |
| C12 | S   | Depth bias              | With triangles                                                                              | With lines or points: `DepthBiasWithIncompatibleTopology`                                                                                                          |
| C13 | S   | Automatic layout        | `layout: None` with bindings used in task, mesh and fragment shaders and in inlined helpers | A given layout without `TASK` or `MESH` visibility                                                                                                                 |

C09: 224 vertices give `224 * 9 = 2016`, and 225 give `256 * 9 = 2304`, without primitive outputs.

### 8.2 Limits

| ID  | Pri | Test                       | Accepted                                                                            | Rejected                                                                               |
| --- | --- | -------------------------- | ----------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| C20 | M   | Output counts              | 1, 255 and 256, for vertices and for primitives                                     | 257, for each                                                                          |
| C21 | M   | Workgroup size             | 128x1x1, 1x128x1, 1x1x128, 2x4x16, 8x4x4, 5x5x5 (125), 1x1x127, in both stages      | 129x1x1, 1x129x1, 1x1x129, 43x3x1 (129), 2x65x1 (130), 128x2x1, 0x1x1                  |
| C22 | M   | Payload size               | 2, 4, 6, 15340 and 15344 bytes; raised to 16384: 15348, 16380 and 16384             | 15348; raised: 16388. `TaskPayloadTooLarge`                                            |
| C23 | M   | Task workgroup memory      | See section 8.3                                                                     | `WorkgroupMem`                                                                         |
| C24 | M   | Mesh workgroup memory      | See section 8.3                                                                     | `WorkgroupMem`                                                                         |
| C25 | M   | `bool` sizes (Q3)          | A payload of `array<bool, 3836>`, which is 15344 bytes                              | `array<bool, 3837>`                                                                    |
| C26 | M   | Location rule              | See section 8.4                                                                     | `Locations` or `OutputSize`                                                            |
| C27 | M   | Inter-stage variables      | 16 user-defined locations by default, with `max_mesh_output_locations` raised to 31 | 17 of them; a single one with `@location(16)` in `V` or in `P`                         |
| C28 | M   | Requesting limits          | Exactly what the adapter has, for each adjustable limit; lower than the default     | One more than the adapter has. `max_mesh_output_locations` of 32 on any adapter        |
| C29 | M   | Device without the feature | A device with default limits. All mesh limits in it are 0                           | `draw_mesh_tasks`, a mesh pipeline, and `MESH` or `TASK` visibility                    |
| C30 | M   | Direct draws, task grid    | See section 10                                                                      | `InvalidWorkgroupSize` through `DrawError`                                             |
| C31 | M   | Direct draws, mesh grid    | See section 10                                                                      | The same. A grid of 1024x1024x1 is accepted with a task stage and rejected without one |

### 8.3 Workgroup memory cases

One variable, `var<workgroup> a: array<u32, N>`, plus the payload. All sizes are in bytes.

| Stage | Limit | Payload | Exactly full: `N` (bytes) | One below   | One over                                       |
| ----- | ----- | ------- | ------------------------- | ----------- | ---------------------------------------------- |
| Task  | 32752 | 15344   | 4352 (17408)              | `N` of 4348 | `N` of 4353, counted as 17424, for 32768 total |
| Task  | 32752 | 4       | 8184 (32736)              | 8180        | 8185                                           |
| Task  | 32752 | 20      | 8180 (32720)              | 8176        | 8181                                           |
| Task  | 32752 | 16384   | 4092 (16368)              | 4088        | 4093. Payload limit raised                     |
| Mesh  | 28656 | 15344   | 3328 (13312)              | 3324        | 3329, counted as 13328, for 28672 total        |
| Mesh  | 28656 | 4       | 7160 (28640)              | 7156        | 7161                                           |
| Mesh  | 28656 | 16384   | 3068 (12272)              | 3064        | 3069. Payload limit raised                     |
| Mesh  | 28656 | none    | 7164 (28656)              | 7160        | 7165                                           |

D3D12 can't raise the payload limit, so the rows with 16384 don't apply there.

Extra cases for both stages:

- An exactly full shader plus `var<workgroup> b: u32`, which counts as 16 bytes: rejected. If no function
  uses `b`: accepted.
- The payload is named in `@payload` but never used: it still counts (Q17).
- Raise the workgroup memory limit by 16: the "one over" row is accepted.

### 8.4 Location cases

`LV` and `LP` are the counted locations, so `LV` includes the position. The size is
`roundUp(32, NV) * LV + roundUp(32, NP) * LP`, and at most 2048. Unless noted, the limit is raised to 31.

| #   | NV / NP   | LV + LP | Size | Result                       | Why it's here                               |
| --- | --------- | ------- | ---- | ---------------------------- | ------------------------------------------- |
| 1   | 256 / 256 | 8 + 0   | 2048 | Accepted at the default of 8 | Exactly at both limits                      |
| 2   | 256 / 256 | 1 + 7   | 2048 | Accepted at the default of 8 | Position only in `V`                        |
| 3   | 256 / 256 | 4 + 4   | 2048 | Accepted at the default of 8 |                                             |
| 4   | 256 / 256 | 7 + 0   | 1792 | Accepted at the default of 8 | One below                                   |
| 5   | 256 / 256 | 9 + 0   | 2304 | `OutputSize`                 | One above                                   |
| 6   | 256 / 256 | 8 + 1   | 2304 | `OutputSize`                 | `cull_primitive` alone is one too many      |
| 7   | 1 / 1     | 9 + 0   | 288  | `Locations` at the default   | Only the count is wrong                     |
| 8   | 1 / 1     | 8 + 0   | 256  | Accepted at the default of 8 |                                             |
| 9   | 255 / 255 | 8 + 0   | 2048 | Accepted                     | Rounds up to 256                            |
| 10  | 128 / 128 | 8 + 8   | 2048 | Accepted at a limit of 16    | Both conditions exactly met                 |
| 11  | 128 / 128 | 15 + 1  | 2048 | Accepted at a limit of 16    | The same, split differently                 |
| 12  | 128 / 128 | 15 + 0  | 1920 | Accepted at a limit of 16    | One below                                   |
| 13  | 128 / 128 | 16 + 1  | 2176 | `OutputSize`                 | One above. At a limit of 16, both are wrong |
| 14  | 129 / 128 | 8 + 8   | 2304 | `OutputSize`                 | Rounding of vertices                        |
| 15  | 128 / 129 | 8 + 8   | 2304 | `OutputSize`                 | Rounding of primitives                      |
| 16  | 64 / 124  | 28 + 2  | 2048 | Accepted at a limit of 30    | The spec's example                          |
| 17  | 64 / 128  | 28 + 2  | 2048 | Accepted                     | The same after rounding                     |
| 18  | 64 / 129  | 28 + 2  | 2112 | `OutputSize`                 |                                             |
| 19  | 65 / 124  | 28 + 2  | 2944 | `OutputSize`                 |                                             |
| 20  | 64 / 124  | 29 + 2  | 2112 | `OutputSize`                 | 31 locations, so only the size is wrong     |
| 21  | 64 / 124  | 28 + 3  | 2176 | `OutputSize`                 | The same for `P`                            |
| 22  | 64 / 64   | 31 + 0  | 1984 | Accepted                     | Highest count, only `V`                     |
| 23  | 64 / 64   | 1 + 30  | 1984 | Accepted                     | Highest count, mostly `P`                   |
| 24  | 33 / 33   | 31 + 0  | 1984 | Accepted                     | 32/33 rounding, still fits                  |
| 25  | 32 / 32   | 31 + 0  | 992  | Accepted                     |                                             |
| 26  | 32 / 32   | 31 + 1  | 1024 | `Locations`                  | 32 locations. Only the count is wrong       |
| 27  | 96 / 32   | 20 + 4  | 2048 | Accepted                     |                                             |
| 28  | 97 / 32   | 20 + 4  | 2688 | `OutputSize`                 |                                             |
| 29  | 96 / 32   | 20 + 5  | 2080 | `OutputSize`                 | The smallest possible step over the limit   |
| 30  | 224 / 32  | 8 + 8   | 2048 | Accepted                     |                                             |
| 31  | 225 / 32  | 8 + 8   | 2304 | `OutputSize`                 |                                             |
| 32  | 1 / 256   | 8 + 7   | 2048 | Accepted                     | One vertex still counts as 32               |
| 33  | 1 / 256   | 1 + 8   | 2080 | `OutputSize`                 |                                             |
| 34  | 160 / 1   | 12 + 4  | 2048 | Accepted                     |                                             |
| 35  | 161 / 1   | 12 + 4  | 2432 | `OutputSize`                 |                                             |

Counting, at the default limit of 8 with 256/256 unless noted:

| #   | Outputs                                                          | Counted | Result                                  |
| --- | ---------------------------------------------------------------- | ------- | --------------------------------------- |
| 36  | Position, no `P`                                                 | 1 + 0   | Accepted                                |
| 37  | Position; `cull_primitive` and `primitive_index`                 | 1 + 2   | Accepted                                |
| 38  | Position, 5 user-defined; `cull_primitive` and `primitive_index` | 6 + 2   | Accepted                                |
| 39  | Position, 6 user-defined; `cull_primitive` and `primitive_index` | 7 + 2   | `Locations`                             |
| 40  | Position, 7 clip distances                                       | 8 + 0   | Accepted                                |
| 41  | Position, 8 clip distances                                       | 9 + 0   | `Locations`, even with 1/1 (Q7)         |
| 42  | Position, 8 clip distances, 128/128, limit 9                     | 9 + 0   | Accepted, size 1152                     |
| 43  | Points: position, 6 user-defined                                 | 8 + 0   | Accepted                                |
| 44  | Points: position, 7 user-defined                                 | 9 + 0   | `Locations`. With triangles: accepted   |
| 45  | Points: position, 7 clip distances                               | 9 + 0   | `Locations`                             |
| 46  | Eight `u32` instead of `vec4`, plus the position                 | 9 + 0   | `Locations`. Small types aren't cheaper |

Location numbers, with 1/1, a position and one user-defined member, so that only the number can be wrong. `max_inter_stage_shader_variables` is raised to 32:

| #   | Outputs                                 | Counted | Result                                             |
| --- | --------------------------------------- | ------- | -------------------------------------------------- |
| 47  | `@location(30)` in `V`; the same in `P` | 2       | Accepted, also at the default limit of 8           |
| 48  | `@location(31)` in `V`; the same in `P` | 2       | Rejected because of the number, also with limit 31 |

Cases with more than 16 user-defined locations also raise `max_inter_stage_shader_variables`.

## 9. Adapter limits (H)

Unit tests of the function that turns driver values into wgpu limits. It should take plain numbers so that
it can be tested without a driver.

| ID  | Pri | Test                       | What it does                                                                                                                                                                                                                                                             | Expected                                                                                                                               |
| --- | --- | -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------- |
| H01 | M   | Location limit table       | Granularity and output memory: (1, 32768), (8, 32768), (32, 32768), (128, 65536), (128, 32768), (256, 32768), (64, 32768), (256, 65536), (128, 131072), (1024, 65536). Not powers of two: (24, 32768), (48, 32768), (192, 32768), (24, 65536), (48, 65536), (192, 65536) | 31, 31, 31, 22, 8, 8, 8, 16, 31, no mesh shaders. Then three times no mesh shaders, 31, 31, 13                                         |
| H02 | M   | The rule is safe           | For each row of H01 with mesh shaders, try all `LV`, `LP` and counts that pass wgpu's rule, and compute the driver's formula                                                                                                                                             | Never over the driver's memory. Counts that are multiples of 32 are enough. For some odd granularities, compare with every count       |
| H03 | S   | The table isn't too strict | The same with one more location                                                                                                                                                                                                                                          | A counterexample exists: for 22 it is 10 + 13 with 160/32. For 8 at 128 it is 1 + 8 with 32/160                                        |
| H04 | M   | Payload limit              | `min(payload, combined - output)`: (16384, 48128, 32768), (16384, 49152, 32768), (65536, 81920, 32768). Also D3D12's fixed values                                                                                                                                        | 15360, 16384, 49152. D3D12: 15344 for the payload, 28656 for mesh and 32752 for task workgroup memory                                  |
| H05 | M   | Broken drivers             | All limits 0; a grid total of 65535; output memory 0 with a granularity of 0; output memory 12284; combined memory below output memory                                                                                                                                   | No mesh shaders. No division by zero or wrapping subtraction                                                                           |
| H06 | M   | Exactly the baseline       | All values at the baseline; then each value lowered by one                                                                                                                                                                                                               | Mesh shaders, then none for each lowered value                                                                                         |
| H07 | S   | Metal grid total           | Apple9 and Apple10                                                                                                                                                                                                                                                       | 1048575 and 4194303. wgpu-hal currently reports 2^20 and 2^22                                                                          |
| H08 | S   | Unusual granularity (Q8)   | 32 for vertices with 128 for primitives, and the other way around, with 32768 and 65536 bytes; (256, 65536); 48 with 64, 32768 bytes                                                                                                                                     | 8 and 27 for the first, in both orders. 16 for the second. No mesh shaders for the third                                               |
| H09 | M   | Subgroups on Vulkan        | The function that picks the features, with `supportedStages` of compute and fragment, plus none, one or both of the task and mesh bits. Also without subgroups at all                                                                                                    | With subgroups, mesh shaders only if both bits are set. `SUBGROUP` itself doesn't change. Without `SUBGROUP`, mesh shaders are offered |
| H10 | M   | View count                 | Properties of 0, 1, 4, 8 and 64 views, each with and without `multiviewMeshShader`                                                                                                                                                                                       | 0 without the feature, whatever the property says. With it, the property, but at most 32                                               |

## 9a. Multiview (V)

**Chosen for now**, like the rules it tests (spec 3.6 and 5.2). "CPU" means naga tests or the noop backend. Rejected shaders give
`ViewDependent` unless noted.

| ID  | Pri | Test                                    | Accepted, or what it does                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | Rejected                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| --- | --- | --------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| V01 | M   | Stage (CPU)                             | `view_index` in a mesh and a fragment shader                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | In a task shader                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| V02 | M   | Rule 1 (CPU)                            | `workgroupUniformLoad` of a variable that never holds a dependent value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | The same after `wg = view`, and after `if view == 0 { wg = 1; }`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| V03 | M   | Rule 2 (CPU)                            | `setVertex(i, ..)` with a dependent value                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | `i + view` in each of the three setters                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| V04 | M   | Rule 3 (CPU)                            | Indices from `local_invocation_index`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | A dependent value; the call inside `if view == 0`; the call after a dependent `return`; the call after a dependent `break` in the same `switch` case (the example in spec 3.6); the call anywhere in a loop with a `switch` that contains a dependent `continue` or `return`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| V05 | M   | Rule 4 (CPU)                            | A uniform buffer, a read-only and a read-write storage buffer, immediates, a binding array, and a `const` array indexed by `view`, also through a `let`. `OFFSETS[i][view]` and `OFFSETS[view][i]` on a `const` array of vectors, with an `i` that isn't constant, and the first through `let row = OFFSETS[i]`. The loop on the right without the `break`, with the corners in a `const` array, and in a uniform buffer                                                                                                                                                                                            | `workgroup`, `private` and `function` arrays, an array and a vector in the payload, and a `let` array of values that aren't constant. `OFFSETS[i][view]` as an index for `setVertex` (rule 2). A loop over a local array of 8 corners with a `break` that depends on `cameras[view]`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| V06 | M   | Through control flow (CPU)              | A variable written before and after, but not in, a dependent `if`. A variable written, and indices set, after a `switch` that contains a dependent `break`. An index from a ray query with a fixed ray                                                                                                                                                                                                                                                                                                                                                                                                              | `var j = 0; if view == 1 { j = 1; } setVertex(j, ..)`; a loop with a dependent `break` that counts `j`; `switch un.x { case 0: { if view == 1 { break; } j = 1; } default: {} }`, then `j` as an index; the same with a workgroup variable that `workgroupUniformLoad` passes to `setMeshOutputs`; the same with a dependent `continue` or `return` in a `switch` in a loop; an index from `atomicLoad(&a)` after `atomicCompareExchangeWeak(&a, view, 1u)`, and after the same with `view` as the new value; an index from `rayQueryGetCommittedIntersection` or from the result of `rayQueryProceed` after `rayQueryInitialize` with a ray that depends on `view`; the same after a fixed ray inside `if view == 1`. The ray query cases need `Capabilities::RAY_QUERY` |
| V07 | M   | Through functions (CPU)                 | A helper that returns a dependent position                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | A dependent index through a parameter, a result, a pointer parameter and a global; a helper that writes a dependent value, or runs a dependent `atomicCompareExchangeWeak`, through a pointer parameter, after which the caller reads the variable; a helper that reads a ray query with a dependent ray through a pointer parameter                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| V08 | M   | Structure input (CPU)                   | `setVertex(in.index, ..)` where `in` also holds `view_index`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | `setVertex(in.view, ..)`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| V09 | S   | Setters in dependent control flow (CPU) | `if view == 1 { setVertex(i, ..); }`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| V10 | S   | No false alarm (CPU)                    | Every other valid mesh shader in this plan, with an unused `view_index` input                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| V11 | M   | Pipeline checks (CPU)                   | Mask 0b11 with a limit of 2                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | No feature; no `MULTIVIEW`; 0b111 and 0b100 with a limit of 2; 0b10 and 0b101 without `SELECTIVE_MULTIVIEW`, with a high enough limit; 0b11 with a `max_multiview_view_count` of 1. All at pipeline creation                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| V12 | M   | Location rule (CPU)                     | Each row of the table in spec 5.2. With a mask but no `view_index`, 7 locations at 256/256                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | One more location (`Locations` or `OutputSize`). The same shaders pass without a mask                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| V13 | M   | The rule is safe (CPU)                  | H02 with 1 to 8 views, with every output counted per view                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| V14 | S   | Workgroup memory (CPU)                  | `payload + 2 * memory` at the limit: a payload of 4 bytes and 14320 bytes of workgroup memory                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | 4 bytes more. `WorkgroupMem`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| V15 | M   | Views differ (GPU)                      | Two views, with the position from `array<mat4x4>[view]` and a color per view. Both layers match two draws without multiview                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| V16 | M   | #10804's mesh tests (GPU)               | `draw_multiview_mesh`, `_noncontiguous` and `_skip_first_layer`, in the new syntax                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| V17 | S   | Setters per view (GPU)                  | `cull_primitive` in one view only; `setVertex` in one view only, where the other stays zero. Its triangle may be drawn (Q9), but not with the position from the other view or an earlier draw                                                                                                                                                                                                                                                                                                                                                                                                                       |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| V18 | S   | With a task shader (GPU)                | A payload read in both views, and how often each task and mesh workgroup ran (Q11): at least once, and at most once per view                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| V19 | S   | Largest allowed (GPU)                   | 256/256 with 3 locations and 2 views; 64/64 with 15 if the limit allows it. On Metal, this also measures the output size. The first part is `MESH_LARGEST_MULTIVIEW`, which must be rejected on Metal because its fragment shader writes to a buffer (plan 9.1). `MESH_LARGEST_MULTIVIEW_EARLY_TESTS` is the same with `@early_depth_test(force)`, and `MESH_LARGEST_MULTIVIEW_COLOR` only writes colors and shows 85 primitives at a time, also with `primitive_index` and then with 160 primitives, because it takes a location. Both must draw there. The second part is `MESH_MOST_LOCATIONS_TWO_VIEWS`         |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| V20 | S   | HLSL and SPIR-V (CPU)                   | A snapshot with `view_index`, through DXC and spirv-val. Neither finds a broken rule, so V02 to V08 can't be replaced                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| V21 | M   | D3D12's size with views (CPU)           | For 1 to 4 views, every `LV`, `LP` and count that passes the rule with a mask, put into D3D12's formula: scalars, a rounding of 32, and one more scalar per primitive, all per view                                                                                                                                                                                                                                                                                                                                                                                                                                 | Never over 32768 bytes or 128 scalars. Without the extra location in the rule, 256/256 with 8 locations and 1 view is over                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| V22 | M   | Arrays and vectors in HLSL (CPU)        | Snapshots of a mesh shader that indexes with `view_index`: a `const` array with and without an explicit type, at module scope and in a function, an array literal, and arrays of structures and matrices. Also a vector, a column and a component of a matrix, each in a uniform buffer, in immediates and as a constant, with `view`, `view + 1` and an index from a variable. Also `[i][view]` on constant arrays of vectors, arrays and matrices, directly and through `let row = K[i]`, and `[i][view][view]` on the matrices. `mesh-view-index` and `mesh-view-index-constants`. Compiled with `-Od` and `-O3` | Each constant array is a `static const` with a brace initializer, and each component is selected. The DXIL has no `alloca` of an array and no writable global                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| V23 | M   | More than two views (GPU)               | 3 and 8 views, each with a task shader and without. The position depends on the view, and the fragment shader writes a color for its own `view_index`, because 8 views leave only the position at a limit of 8 locations                                                                                                                                                                                                                                                                                                                                                                                            | Every layer has its own position and color, compared with one draw per layer without multiview. Skipped above the device's limit. Decides Metal's limit (plan 9.1). `MESH_TWO_VIEWS`, `MESH_THREE_VIEWS` and `MESH_EIGHT_VIEWS`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |

WARP can run the GPU tests in CI, with up to 4 views. lavapipe doesn't support multiview in mesh shaders. Metal runs them by hand, with 2 views, and
Vulkan needs a real device. NVIDIA matters most there.

## 10. Grids and indirect draws (G)

### 10.1 Cases

| Grid                            | Product          | Task grid (max 65535, 2^22) | Mesh grid at 2^20 - 1 | Mesh grid at 2^22 |
| ------------------------------- | ---------------- | --------------------------- | --------------------- | ----------------- |
| 0x0x0                           | 0                | Empty                       | Empty                 | Empty             |
| 0x5x5, 5x0x5, 5x5x0             | 0                | Empty                       | Empty                 | Empty             |
| 0x65536x1                       | 0                | Over (dimension)            | Over                  | Over              |
| 65535x1x1, 1x65535x1, 1x1x65535 | 65535            | OK                          | OK                    | OK                |
| 65536x1x1, 1x65536x1, 1x1x65536 | 65536            | Over (dimension)            | Over                  | Over              |
| 65535x16x1                      | 1048560          | OK                          | OK                    | OK                |
| 1025x1023x1                     | 1048575          | OK                          | OK, exactly full      | OK                |
| 1024x1024x1                     | 1048576          | OK                          | Over by 1             | OK                |
| 65535x17x1                      | 1114095          | OK                          | Over                  | OK                |
| 2049x2047x1                     | 4194303          | OK                          | Over                  | OK                |
| 65535x64x1                      | 4194240          | OK                          | Over                  | OK                |
| 2048x2048x1                     | 4194304          | OK, exactly full            | Over                  | OK, exactly full  |
| 65535x65x1                      | 4259775          | Over                        | Over                  | Over              |
| 2048x2048x1024                  | 2^32, wraps to 0 | Over                        | Over                  | Over              |
| 32768x32768x4                   | 2^32, wraps to 0 | Over                        | Over                  | Over              |
| 65535x65535x65535               | wraps to 196607  | Over                        | Over                  | Over              |

The last three catch a 32-bit product, because every dimension is legal and the wrapped total looks small.
On Apple10 the highest mesh total is 4194303, so 2048x2048x1 is over it.

A grid over the limits is an error for a direct draw, and empty from `emitMeshTasks` or an indirect
buffer. C30 and C31 check all direct cases without a GPU.

### 10.2 Cost

Wrongly accepting a bad grid can start billions of workgroups, which may hang the machine. For that
reason, a grid over the limits is only used with `ms_empty` and never before the generated check was seen
in a snapshot (S01, I13).

Run times aren't known. Before a grid with more than 65536 workgroups, time a draw of 65536 of them with
timestamp queries or `poll`, and scale it up. If the estimate is over 0.5 seconds, skip the test and print
the estimate. Windows resets a GPU that is busy for about 2 seconds, and nextest stops the test after 90.
Expect lavapipe and WARP to skip the largest ones.

### 10.3 Tests

All use the log probe with `ms_empty`, and expect that exactly the workgroups of the grid ran. A visible
result (one triangle per draw in the pixel probe) confirms that later draws still work.

| ID  | Pri | Test                                    | What it does                                                                                                                                                                                                                                              | Expected                                                                                                                       |
| --- | --- | --------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| G01 | M   | Small grids                             | 2x3x4 as a direct mesh grid, a direct task grid, and from `emitMeshTasks`                                                                                                                                                                                 | 24 workgroups with the right `workgroup_id` and `global_invocation_id`                                                         |
| G02 | M   | Zero grids                              | Each zero case, direct and from `emitMeshTasks`                                                                                                                                                                                                           | Nothing runs. A normal draw after it works                                                                                     |
| G03 | M   | Long dimensions                         | 65535 in x, y and z, as a direct mesh grid, a task grid whose task shaders emit nothing, and from `emitMeshTasks`                                                                                                                                         | All 65535 run                                                                                                                  |
| G04 | M   | Emitted, over the limit                 | `emitMeshTasks` with each "over" case at 2^20 - 1, and a few with a device limit of 24. Arguments come from a uniform buffer                                                                                                                              | No mesh shader runs, but the task shader's own storage writes happen                                                           |
| G05 | S   | Mesh total, exactly full                | 1025x1023x1, direct and emitted                                                                                                                                                                                                                           | All 1048575 run. Also 1024x1024x1 emitted, which draws nothing. `MESH_MOST_WORKGROUPS`                                         |
| G06 | S   | Raised mesh total                       | A limit of 2^20, which is above the default: 1024x1024x1, and 1025x1024x1 is empty. The adapter's own limit isn't tested, to save time                                                                                                                    | As in the table                                                                                                                |
| G07 | S   | Default on a big device                 | The adapter supports 2^22, the device uses the default. The shader emits 1024x1024x1 (Q5)                                                                                                                                                                 | Nothing runs                                                                                                                   |
| G08 | N   | Task total                              | 65535x64x1 and 2048x2048x1 task workgroups that emit nothing                                                                                                                                                                                              | All run                                                                                                                        |
| G09 | M   | Indirect, valid                         | `draw_mesh_tasks_indirect` with offset 0 and 16; multi-draw with 1, 3 and 512 draws of different sizes; the count variant with counts 0, 2, and more than the maximum. Each with and without a task shader                                                | The right workgroups for each draw. 512 draws reach Metal's indirect command buffers, which start at a minimum draw count      |
| G10 | M   | Indirect, zero and over                 | Each zero case. Each "over" case with a task and with a mesh grid, only after G19 passed on that device (Q15)                                                                                                                                             | Nothing runs                                                                                                                   |
| G11 | S   | One bad draw of three                   | Multi-draw of 2x1x1, 65536x1x1, 3x1x1 (Q15)                                                                                                                                                                                                               | The first and third run. The third draw reads a `draw_index` of 2, where the feature exists                                    |
| G12 | S   | Which limit applies                     | Indirect 1024x1024x1 with the default limits, with and without a task stage. Also switch between the two pipelines within one pass, with the same buffer                                                                                                  | Runs with a task stage whose shaders emit nothing. Empty without                                                               |
| G13 | S   | GPU-written arguments                   | A compute shader writes a valid and an invalid grid, in the same submission. Also write them in a compute pass between two render passes of one encoder                                                                                                   | The same as from the CPU                                                                                                       |
| G14 | M   | `num_workgroups` (Q1)                   | Direct and indirect draws of 2x3x4 without a task shader. A task shader that is drawn with 1x2x1 and emits 2x3x4. An indirect multi-draw of 2x3x4 and 5x1x1                                                                                               | (2, 3, 4) in the mesh shader on every backend, and (1, 2, 1) in the task shader. Each draw of the multi-draw sees its own size |
| G15 | S   | Each workgroup runs once (Q11)          | 10000 task workgroups that each emit 2x1x1, with visible triangles in half of them                                                                                                                                                                        | 10000 and 20000 runs, none twice. Report a difference as a finding, on D3D12 in particular                                     |
| G16 | M   | Different grid per task                 | Task workgroup `i` of 64 emits `(i % 4, 1, 1)` and passes `i` in the payload                                                                                                                                                                              | Each mesh workgroup sees its own `i` and an ID below `i % 4`                                                                   |
| G17 | S   | `draw_index`                            | A multi-draw of 4 with `draw_index` in the task shader, and in the mesh shader. Then a multi-draw of 3 in a pass whose earlier indirect draws have nearly filled the validation buffer. Needs `SHADER_DRAW_INDEX`: Vulkan, and D3D12 once the base has it | 0 to 3, and 0 to 2 without starting again                                                                                      |
| G18 | S   | Indirect buffer checks                  | Noop: an offset that isn't a multiple of 4; a buffer that is 1 byte too small for the count; no `INDIRECT` usage                                                                                                                                          | The same errors as for other indirect draws                                                                                    |
| G19 | M   | Indirect: the check alone               | Runs `validate_mesh` as a normal compute shader over a large table, and reads the result back: every case of section 10.1, each value around each limit in all positions, and random grids. No draws                                                      | The same as `u128` arithmetic in Rust, for several limits                                                                      |
| G20 | M   | Indirect: exact limits, cheap           | A device with a mesh total of 24. Indirect 2x3x4, then 5x5x1 and 1x1x25                                                                                                                                                                                   | 24 workgroups, then none                                                                                                       |
| G21 | M   | Constants after draws                   | The two D3D12 bugs with root constants: a direct draw, an indirect one with other values, and the first again. Once with `num_workgroups`, once with `vertex_index`                                                                                       | The third draw reads the same values as the first                                                                              |
| G22 | S   | Many indirect draws                     | A multi-draw of 65535, valid only at 0, 43689, 43690 and 65534, with `draw_index` where it exists. The same as a count draw, with a count of 100000 and of 43690                                                                                          | 4 draws run, each with its own `draw_index`. As a count draw, 4 and then 2                                                     |
| G23 | M   | `num_workgroups` and payload sizes (Q1) | G14's emitted grid with a payload of `f16`, `u32`, and exactly 15344 bytes, all filled and checked                                                                                                                                                        | (2, 3, 4), and no wrong payload word                                                                                           |
| G24 | M   | Indirect: the clamp alone               | Runs the shader that clamps the draw count as a normal compute shader, with counts and `max_count` of 0, 1, 65535, 65536 and `0xFFFFFFFF`, and device limits of 1, 65535 and `0xFFFFFFFF`. No draws                                                       | The smallest of the three                                                                                                      |
| G25 | M   | Indirect: validation off                | An instance without `VALIDATION_INDIRECT_CALL`: single, multi and count draws, only with grids within the limits and counts of at most 65535, some of them above `max_count`. Each with and without a task shader                                         | The same workgroups as in G09. `num_workgroups` is only checked behind a task shader, or on Vulkan and Metal                   |

Notes:

- G19 can't start a bad grid, so it covers every overflow safely. It includes the shader's file from wgpu-core.
- A task grid of exactly 2^22 stays in G08, with the rule about estimating the time first. G19 covers the same edge without its cost.
- A real draw can't test the clamp where the device's limit is below `max_count`. `max_count` is at most 65535, and with `multiDrawIndirect` Vulkan
  requires a limit of at least that. So G24 tests the arithmetic.
- `wgpu` has no mesh draws in `RenderBundleEncoder`, so bundles can only be tested through wgpu-core (I18, O31). wgpu-core has no public function for them either, so the unit tests in
  `command/bundle.rs` add the commands themselves.

### 10.4 Tests of the handed-over work

The wgpu manager writes these for trunk, with the current syntax. The prototype then ports them to the new one, and they must still pass:

| Tests                                                    | Belong to                                                 |
| -------------------------------------------------------- | --------------------------------------------------------- |
| I15 to I18, I20, G09 to G13, G18 to G20, G22, G24, G25   | Validation of indirect mesh draws                         |
| G21, and the indirect draws of G14 without a task shader | The two D3D12 bugs, and the validation                    |
| G17                                                      | Multi-draws that keep together, and `draw_index` on D3D12 |

G14 behind a task shader and G23 need the hidden payload member, so they are the prototype's own. So are all others.

## 11. GPU behavior (B, L, O)

### 11.1 Basic outputs (B)

| ID  | Pri | Test                  | What it does                                                                                                                                                                              | Expected                                                                                                    |
| --- | --- | --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| B01 | M   | Example               | The shader from spec 2, with and without the task stage                                                                                                                                   | The example's reference image                                                                               |
| B02 | M   | Ring                  | The ring probe with 3/1, 4/2, 64/124 and 256/256, and all three rotations                                                                                                                 | All records as computed                                                                                     |
| B03 | M   | Pixels                | The pixel probe with 85 triangles                                                                                                                                                         | Every pixel has the right primitive                                                                         |
| B04 | M   | Lines                 | The ring probe with lines, connecting vertex `i` with its opposite                                                                                                                        | All records. The pixels between the ends are covered                                                        |
| B05 | M   | Points                | The pixel probe with 256 points                                                                                                                                                           | One pixel each                                                                                              |
| B06 | M   | No primitive type     | `@primitives(256)`, records by first vertex                                                                                                                                               | All records                                                                                                 |
| B07 | M   | Only built-ins in `P` | `cull_primitive` true for odd primitives, and `primitive_index` set to `1000 - i`                                                                                                         | Odd primitives are missing. The fragment shader reads `1000 - i`. Needs `PRIMITIVE_INDEX`                   |
| B08 | M   | Attribute types       | `f32`, `i32`, `u32`, their vectors, and `f16` where available, in `V` (flat) and `P`                                                                                                      | Exact values                                                                                                |
| B09 | S   | Interpolation         | A `V` attribute with perspective interpolation and one with linear, on a triangle with different `w`                                                                                      | The same image as an equal vertex pipeline, within rounding                                                 |
| B10 | M   | Payload               | 64 task workgroups fill a payload from all invocations. The mesh shader checks every word                                                                                                 | No wrong words. Writes just before `emitMeshTasks` arrive, which also answers spec 7.4's question for Metal |
| B11 | M   | Payload starts zeroed | A task shader that writes only element 3, after a draw that filled the payload with `0xDEADBEEF`                                                                                          | The other elements are 0                                                                                    |
| B12 | S   | Order (Q10)           | 85 opaque triangles on the same pixel, without a depth test: in one workgroup; from 1000 workgroups without a task shader; from 1000 task workgroups that emit one each; from two draws   | The highest index, workgroup, task workgroup and draw wins                                                  |
| B13 | S   | Clip distances        | One distance that cuts the triangle in half. Vulkan and Metal                                                                                                                             | Half the pixels                                                                                             |
| B14 | M   | Unread outputs (Q12)  | `V` and `P` with several locations and `primitive_index`, and a fragment shader that reads only location 1. Then the same mesh shader with a fragment shader that reads `primitive_index` | Both pipelines are created and draw correctly, on WARP, Vulkan and Metal                                    |

### 11.2 Limits (L)

Group C checks what is accepted. These tests check that what is accepted works.

| ID  | Pri | Test                            | What it does                                                                                                                                                                                                                                                                                                           | Expected                                                                                                                                                                                                                                     |
| --- | --- | ------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| L01 | M   | Locations, default              | Run cases 1 to 4, 8, 36 to 38, 40 and 43 of section 8.4 with all vertices and primitives written                                                                                                                                                                                                                       | No wrong attributes, all primitives hit. Clip distances skip D3D12, points need their feature                                                                                                                                                |
| L02 | S   | Locations, raised               | Run every other accepted case                                                                                                                                                                                                                                                                                          | The same. Skipped where the adapter reports less                                                                                                                                                                                             |
| L03 | S   | The adapter's own maximum       | Request exactly what the adapter reports, up to 31, and generate every split that is exactly at 2048 or closest to it                                                                                                                                                                                                  | Pipelines are created without validation messages, and the attributes are right. This tests the reported limit. `MESH_MOST_LOCATIONS`, with at most 3 or 4 splits per pair of counts if the limit is above 8                                 |
| L04 | S   | Vertex counts                   | 1/1 as points, 3/1, 31, 32, 33, 63, 64, 65, 127, 128, 129, 255 and 256 vertices and primitives, with 2 locations                                                                                                                                                                                                       | All records                                                                                                                                                                                                                                  |
| L10 | M   | Small payloads                  | `f16`, `vec3<f16>`, `u32`, `bool`, and structures of them. `f16` needs `SHADER_F16`                                                                                                                                                                                                                                    | The mesh shader reads what was written. Metal and Vulkan too, not only D3D12                                                                                                                                                                 |
| L11 | M   | Large payload                   | 15344 bytes: `array<u32, 3836>`, filled by all invocations of 128                                                                                                                                                                                                                                                      | Every word arrives                                                                                                                                                                                                                           |
| L12 | S   | Raised payload                  | The adapter's limit: 15360 or 16384 on Vulkan, 16352 on Metal                                                                                                                                                                                                                                                          | The same. Skipped if the adapter reports 15344, as D3D12 does                                                                                                                                                                                |
| L13 | M   | Largest payload, many in flight | 4096 task workgroups that each fill a payload of exactly the adapter's limit with their own pattern, and emit 4 mesh workgroups that check every word and draw a triangle. Once with `num_workgroups` in the mesh shader                                                                                               | No wrong words. Metal corrupts payloads silently above its limit, but only with many in flight. Vulkan gets no reduction, so this checks that none is needed. `MESH_LARGEST_PAYLOAD_IN_FLIGHT`. Skipped on lavapipe, where it takes too long |
| L20 | M   | Workgroup shapes                | Each accepted size of C21, in both stages                                                                                                                                                                                                                                                                              | Each `local_invocation_index` appears once, and `local_invocation_id` matches it                                                                                                                                                             |
| L21 | M   | Task memory full                | The exactly full rows of section 8.3 that need no raised limit. All invocations write, then a barrier, then all check                                                                                                                                                                                                  | No wrong words in workgroup memory or payload                                                                                                                                                                                                |
| L22 | M   | Mesh memory full                | The same for mesh shaders, with outputs of 3/1                                                                                                                                                                                                                                                                         | The same                                                                                                                                                                                                                                     |
| L23 | S   | Memory starts zeroed            | L21 and L22, but read before writing, after a draw that fills the memory                                                                                                                                                                                                                                               | All 0                                                                                                                                                                                                                                        |
| L30 | M   | Everything full                 | One pipeline with 128 invocations in both stages, a payload of 15344 bytes, 17408 and 13312 bytes of workgroup memory, and 256/256 outputs with 8 locations. Once with `num_workgroups` in the mesh shader. For Metal, also a mesh shader without a payload, with 28656 bytes of workgroup memory and the same outputs | It is created and all records are right. With the hidden member, this is 48124 of 48128 bytes on D3D12. Metal doesn't count the payload, so its largest case is the second one, 61424 of 61440 bytes                                         |
| L31 | S   | Everything full, repeated       | 1000 mesh workgroups of L30, spread over 10 task workgroups                                                                                                                                                                                                                                                            | The same. Finds drivers that run out of internal memory                                                                                                                                                                                      |
| L32 | S   | Full with 28 + 2                | L30 with 64/124 and 30 locations                                                                                                                                                                                                                                                                                       | The same. Skipped where not available                                                                                                                                                                                                        |

### 11.3 Odd but valid uses (O)

| ID  | Pri | Test                        | What it does                                                                                                                                                                                                                                                                                                     | Expected                                                                                                                                                                                                                                                                           |
| --- | --- | --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| O01 | M   | Zero counts                 | (0, 0), (0, 1), (3, 0) and (0, 256), with all setters called anyway, then a normal workgroup                                                                                                                                                                                                                     | Nothing is drawn for any of the four. The normal workgroup is complete each time                                                                                                                                                                                                   |
| O02 | M   | Side effects after zero     | `setMeshOutputs(0, 0)`, then a storage write by every invocation. Again with `return` right after                                                                                                                                                                                                                | All writes happen in the first case, none in the second                                                                                                                                                                                                                            |
| O03 | M   | Counts above the maximum    | `setMeshOutputs(257, 257)`, `(1000, 1000)` and `(0xFFFFFFFF, 0xFFFFFFFF)` with 256/256, from a uniform buffer                                                                                                                                                                                                    | The same as 256/256                                                                                                                                                                                                                                                                |
| O04 | M   | Nothing written             | 256/256 with no setter calls, after a dirty draw                                                                                                                                                                                                                                                                 | Expected: nothing drawn for triangles (Q9). Any pixel that is drawn must have only zeros. No validation messages                                                                                                                                                                   |
| O05 | M   | Unwritten attributes        | Vertices and indices are set, `setPrimitive` only for even primitives, after a dirty draw                                                                                                                                                                                                                        | Odd primitives have only zeros. `cull_primitive` is false, so they are visible                                                                                                                                                                                                     |
| O06 | M   | Unwritten indices           | Points: all vertices are set, but no indices, after a dirty draw. Additive target                                                                                                                                                                                                                                | All primitives land on vertex 0's pixel, and no other pixel is touched. For triangles, nothing is expected (Q9)                                                                                                                                                                    |
| O07 | M   | Unwritten vertex            | A triangle whose third vertex was never set, after a dirty draw                                                                                                                                                                                                                                                  | Expected: nothing drawn (Q9). Pixels that show leftover positions or attributes are a failure                                                                                                                                                                                      |
| O08 | M   | One writer                  | Only invocation 127 of 128 writes, and it writes everything                                                                                                                                                                                                                                                      | All records                                                                                                                                                                                                                                                                        |
| O09 | M   | Zero-init order             | Invocation `(i + 1) % size` writes element `i`, with no barrier of its own, for sizes 2, 64 and 128. 1000 workgroups                                                                                                                                                                                             | No zeros. The element's zero comes from another invocation, so this tests the barrier. Low priority as a device check, but it runs with the other tests. Also with zero-initialization off and a delayed first invocation, for `set_primitive_count` on Metal. `MESH_OUTPUT_ORDER` |
| O10 | M   | Overwriting                 | One invocation writes an element twice. Then two invocations, with a `workgroupBarrier` between them                                                                                                                                                                                                             | The last value                                                                                                                                                                                                                                                                     |
| O11 | S   | Racing writes               | All 128 invocations write the same primitive, each with a consistent value                                                                                                                                                                                                                                       | Each component is one of the written values. Values may be mixed. Never zero or garbage. `MESH_RACING_OUTPUTS`                                                                                                                                                                     |
| O12 | M   | Control flow                | Setters in nested loops, `switch` with fallthrough by shared cases, a `continuing` block, and after half the invocations returned                                                                                                                                                                                | All records that were written                                                                                                                                                                                                                                                      |
| O13 | M   | Helpers                     | Three levels of helpers with an early `return`, called in a loop, used by three entry points with maximums of 64/124, 256/256 and 3/1                                                                                                                                                                            | All records for each of the three pipelines                                                                                                                                                                                                                                        |
| O14 | M   | Out-of-range elements       | Write elements `count`, 255, 256, 1000 and `0xFFFFFFFF` with a marker value. Indices come from a buffer                                                                                                                                                                                                          | The marker never appears, as wgpu drops the write. The spec would also allow another element to change                                                                                                                                                                             |
| O15 | M   | Out-of-range vertex indices | 3 vertices with the indices (0, 1, 200), (0, 1, 3) and (0, 1, `0xFFFFFFFF`)                                                                                                                                                                                                                                      | wgpu replaces the last with 2, so the same triangle appears each time                                                                                                                                                                                                              |
| O16 | S   | Degenerate and repeated     | (0, 0, 0), (0, 0, 1), and the same triangle 256 times                                                                                                                                                                                                                                                            | Nothing is expected for the first two (Q9). 256 hits per pixel for the last                                                                                                                                                                                                        |
| O17 | S   | Unused vertices             | 256 vertices of which 3 are used, the others far outside, with `NaN` or infinite positions                                                                                                                                                                                                                       | One triangle                                                                                                                                                                                                                                                                       |
| O18 | S   | Everything culled           | `cull_primitive` true for all 256; then back-face culling for all                                                                                                                                                                                                                                                | Nothing drawn. The next draw works                                                                                                                                                                                                                                                 |
| O19 | M   | Payload layouts             | Matrices (`mat3x3`, `mat4x3`, `mat2x2`), arrays of them, nested structures, `vec3` followed by `f32`, `bool`, and the payload types of S19, copied as a whole in both stages. Stores to columns and components with indices that aren't constant leave new values                                                | Each member arrives with its own value. A failure names the members and the kinds of access that are wrong. The expected values use no `select` with a vector condition, which can crash WARP 1.0.20 (plan 1.9)                                                                    |
| O20 | S   | Atomics and subgroups       | An atomic counter in workgroup memory assigns elements; subgroups do the same: the first invocation of each takes an offset from the atomic counter with the result of `subgroupAdd(1)` and passes it on with `subgroupBroadcastFirst`, then each adds its `subgroupExclusiveAdd(1)`. Results go through setters | Each element is written once. Needs `SUBGROUP`                                                                                                                                                                                                                                     |
| O21 | S   | Computed count              | Invocations count surviving triangles atomically, `workgroupUniformLoad`, `setMeshOutputs`, then write compactly                                                                                                                                                                                                 | The same set of triangles as the CPU. This is the usual culling pattern                                                                                                                                                                                                            |
| O22 | S   | Storage writes              | Both stages write to the same buffer, and a compute pass reads it in the same submission                                                                                                                                                                                                                         | All writes are visible. A missing barrier only shows with `VK_LAYER_SYNCVAL_SHADER_ACCESSES_HEURISTIC=1`                                                                                                                                                                           |
| O23 | S   | Reading vertices back       | Vertices kept in a workgroup array to compute normals, then written with setters                                                                                                                                                                                                                                 | The right normals                                                                                                                                                                                                                                                                  |
| O24 | S   | Overrides                   | One module with the maximums set to 64/124 and 256/256                                                                                                                                                                                                                                                           | Both pipelines work                                                                                                                                                                                                                                                                |
| O25 | S   | Tasks that emit nothing     | 1000 task workgroups of which only the last emits                                                                                                                                                                                                                                                                | One triangle                                                                                                                                                                                                                                                                       |
| O26 | S   | Many draws                  | 1000 draws in one pass, alternating between 10 pipelines, with different bind groups for each                                                                                                                                                                                                                    | All pixels right                                                                                                                                                                                                                                                                   |
| O27 | M   | Mixed pipelines             | Vertex draws, mesh draws, indexed draws and mesh draws with a task stage follow each other in all orders of two. Two bind groups are only set once, before the first draw, and every stage reads both                                                                                                            | All four visible. Using the wrong kind of draw gives `WrongPipelineType` (noop)                                                                                                                                                                                                    |
| O28 | M   | Depth only                  | No fragment stage, 256 triangles at different depths                                                                                                                                                                                                                                                             | The depth buffer has the lowest depth                                                                                                                                                                                                                                              |
| O29 | S   | MSAA                        | 4 samples, a triangle covering half of each pixel, resolved; also with `sample_index`                                                                                                                                                                                                                            | Within tolerance of the same vertex pipeline                                                                                                                                                                                                                                       |
| O30 | S   | Occlusion query             | Visible and culled mesh draws                                                                                                                                                                                                                                                                                    | Nonzero and zero                                                                                                                                                                                                                                                                   |
| O31 | S   | Pipeline statistics (Q4)    | Noop: a mesh draw while a query is active, with each statistics type alone. As a direct, indirect, multi and count draw, and in a render bundle, built through wgpu-core. Also a bundle with only vertex draws, and a bundle that runs after the query ended                                                     | An error for the vertex and both clipper counters. Fragment and compute counters are accepted, and so are the last two bundles                                                                                                                                                     |
| O32 | N   | Face and sample inputs      | `front_facing` for both windings, `sample_mask`, `position` in the fragment shader                                                                                                                                                                                                                               | As with a vertex pipeline                                                                                                                                                                                                                                                          |
| O33 | N   | Large bindings              | `arrayLength` of runtime-sized buffers in both stages, and immediates in both                                                                                                                                                                                                                                    | The right values. Metal passes buffer sizes separately for each stage                                                                                                                                                                                                              |
| O34 | M   | Payload after a barrier     | In a task shader, invocation 0 writes the whole payload, then a `workgroupBarrier`, then all 128 invocations read it and write what they saw to a storage buffer. 1000 workgroups, also with the read in a helper                                                                                                | No old values. The barrier's effect on the payload isn't clear in Vulkan's text, and in HLSL a helper could get an old copy                                                                                                                                                        |
| O35 | S   | Storage reads after compute | A compute pass writes a storage buffer and a storage texture, and in the same submission a task shader reads the buffer and a mesh shader both                                                                                                                                                                   | The new values. A missing barrier only shows with `VK_LAYER_SYNCVAL_SHADER_ACCESSES_HEURISTIC=1`                                                                                                                                                                                   |

## 12. Untrusted shaders (X) and regressions (R)

### 12.1 Safety

An unsafe result can't be tested by causing it. Each hole is closed twice: a generated-code test shows
that the check exists, and a GPU test shows that it works where the result is defined.

| What could go wrong                      | Generated code | GPU               |
| ---------------------------------------- | -------------- | ----------------- |
| Uninitialized outputs visible            | I07, I09       | O04 to O07        |
| Uninitialized payload or padding visible | S11, C02       | B11, L23          |
| Element index reaches the driver         | I05            | O14               |
| Vertex index reaches the driver          | I05            | O15               |
| Counts above the maximum                 | I05            | O03               |
| Counts differ between invocations        | U01 to U09     | None. Static only |
| Grid over the limits                     | I13            | G04, G10          |
| Races on outputs                         |                | O11               |
| Checks removed wrongly                   | I11            | X02               |

| ID  | Pri | Test                    | What it does                                                                                                                                                         | Expected                                                                              |
| --- | --- | ----------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| X01 | S   | Random operations       | One fixed shader reads a list of operations from a storage buffer. See section 12.2                                                                                  | The records match a CPU model. A fixed seed and 200 cases in CI, more by hand         |
| X02 | S   | Random shaders          | A generator writes shaders with loops, constant counts and indices, and helpers. Each is compiled with and without check removal                                     | Both give the same records as the CPU model. Only needed once spec 6.3 is implemented |
| X03 | N   | naga fuzzing            | Add mesh inputs to the corpus of `naga/fuzz` (`wgsl_parser` and `ir`), and run the shared pass and backends on modules that validate                                 | No panics, and the module validates again after the pass                              |
| X05 | M   | Flags, one at a time    | GPU: a well-behaved shader (the ring probe) with each flag off, then all off                                                                                         | The same records. The shader never depends on the checks, so nothing is undefined     |
| X06 | M   | Flag isolation          | GPU: `mesh_shader_output_zero_init` off with out-of-range writes (all elements written); `mesh_shader_output_checks` off with unwritten elements (all indices valid) | The flag that is still on works: O14 and O05 pass                                     |
| X07 | M   | Workgroup zero-init off | O05 and O06 with `zero_initialize_workgroup_memory: false`                                                                                                           | Outputs are still zeroed                                                              |
| X08 | S   | Same image as vertices  | Draw a grid of about 10000 triangles as meshlets, and with a vertex pipeline                                                                                         | The same image, within a small tolerance                                              |

### 12.2 Random operations

This is worth the effort. One pipeline covers thousands of cases without recompiling, and because all
values come from buffers, no compiler can remove the checks.

```wgsl
struct Op { phase: u32, invocation: u32, kind: u32, element: u32, corners: vec3<u32>, value: u32 }
struct Case { vertices: u32, primitives: u32, phases: u32, op_count: u32 }
@group(0) @binding(4) var<storage, read> test_case: Case;
@group(0) @binding(5) var<storage, read> ops: array<Op>;

// In the mesh shader, with the ring probe's V, P and fragment shader:
setMeshOutputs(test_case.vertices, test_case.primitives);
for (var phase = 0u; phase < test_case.phases; phase++) {
    for (var o = 0u; o < test_case.op_count; o++) {
        let op = ops[o];
        if op.phase != phase || op.invocation != lid { continue; }
        switch op.kind {
            case 0: { setVertex(op.element, V(ring(op.element % 256, 256), vec2(op.element, op.value))); }
            case 1: { setPrimitiveIndices(op.element, op.corners); }
            default: { setPrimitive(op.element, P(vec2(op.element, op.value))); }
        }
    }
    workgroupBarrier();
}
```

- The generator picks counts from 0, 1, 3, 32, 33, 255, 256, 257 and random values, and elements and corners
  from the same list plus `0xFFFFFFFF`. It never lets two invocations write one element in the same phase.
- The CPU model keeps three arrays: zeroed, writes dropped at or above the count, corners clamped to
  `vertices - 1`.
- A record needs the primitive's number, and an unwritten `P` has none. The generator therefore writes each
  primitive's `P` in phase 0, and the first vertex decides visibility. Cases without `P` writes compare the
  additive image instead.
- A triangle with an unwritten corner or two equal corners should have no hits (Q9). If it has any, they must show the right values. For all others, the CPU
  computes whether the triangle clearly covers a pixel's center. If so, it must have hits and the right
  values. If not (three neighbors on the circle can miss every pixel), only the values of any hits are
  checked. About half of the generated triangles should use corners that are far apart.

### 12.3 Regressions

From the research file, earlier debugging and the existing code.

| ID  | Pri | Test                         | Background                                                                                                                                                                                                                                                              | Test and expected result                                                                                                                                |
| --- | --- | ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| R01 | M   | lavapipe                     | Mesa 25.2 drew nothing when `LocalInvocationIndex` was read before a barrier. The tests skipped Mesa until step 0                                                                                                                                                       | Remove the skip for vendor `0x10005`. If it fails, limit the skip to old versions. Run a shader that reads the index, then a barrier, then sets outputs |
| R02 | M   | Payload copies in DXC        | DXC crashes when a payload with certain types is copied as a whole, even for `let p = payload;`, or passed to a function. It also drops some stores to matrices in arrays without an error (plan 1.9). The triggers are in `/Volumes/ExternalSSD/tmp/dxc-payload-crash` | S11, S19 and `mesh-payload-matrices` under DXC with `-Od` and `-O3`, and with shader model 6.9. O19 with the same payloads on WARP                      |
| R03 | M   | Duplicate built-in in SPIR-V | With polyfilled zero-initialization, `LocalInvocationIndex` was declared twice. AMD's Windows driver uses the polyfill                                                                                                                                                  | A snapshot with the polyfill mode, workgroup variables, and a shader that also reads the index. `spirv-val --target-env vulkan1.3` passes               |
| R04 | M   | Small payloads in DXC        | DXC's validator rejects task payloads under 4 bytes                                                                                                                                                                                                                     | S10 and L10                                                                                                                                             |
| R05 | M   | Output layout in SPIR-V      | Some drivers mishandle other valid layouts                                                                                                                                                                                                                              | S05 and S06 pin the layout. B08 and L01 on many devices                                                                                                 |
| R06 | M   | Divergent return             | `MESH_DRAW_DIVERGENT` has `use_task: false`, but picks `ms_divergent` only with a task stage. It never tested that shader                                                                                                                                               | Replace it with O12, which checks pixels                                                                                                                |
| R07 | S   | HLSL output arrays           | Passing the same output array twice in a call makes DXC copy it, which overwrites other invocations' data                                                                                                                                                               | After inlining no such call exists. I04 and S08 check it                                                                                                |
| R08 | S   | Payload uniformity           | naga treated the payload as uniform in task shaders                                                                                                                                                                                                                     | U03 to U07                                                                                                                                              |
| R09 | S   | Metal grid totals            | wgpu-hal reports one more than Metal allows                                                                                                                                                                                                                             | H07, and G05 and G06 on a Mac                                                                                                                           |
| R10 | S   | Granularity of 128 or 256    | Such drivers count 64/124 with 8 + 2 as 40960 bytes                                                                                                                                                                                                                     | L03 on an old AMD or Qualcomm driver, with validation layers                                                                                            |
| R11 | M   | Binding arrays on Metal      | wgpu-hal didn't declare the resources of binding arrays for the object and mesh stages. They read as zero, or Metal aborted                                                                                                                                             | `MESH_BINDING_ARRAYS`: textures and storage buffers in both stages, visible to all stages or only these two                                             |
| R11 | S   | Metal multi-draw             | Mesh commands in indirect command buffers are only verified on macOS 26 with Apple9                                                                                                                                                                                     | G09 with 512 draws, comparing pixels                                                                                                                    |
| R12 | S   | Task payload pointers        | #10355 tests payloads through pointer parameters                                                                                                                                                                                                                        | Port `MESH_TASK_PAYLOAD_POINTER_PARAMETERS` to the new syntax                                                                                           |
| R13 | S   | Task invocations on D3D12    | wgpu-hal reports the compute limits for task shaders: 1024 and 64 per dimension. The spec uses 128                                                                                                                                                                      | L20 with 1x1x128 in a task shader                                                                                                                       |
| R14 | S   | Skipped backends             | `primitive_index.rs` and `draw_index.rs` skip D3D12 and Metal for mesh shaders, as naga didn't support them                                                                                                                                                             | Remove the skips for `primitive_index`, and for `draw_index` on D3D12 once the base has it. Metal is being researched                                   |

The remaining tests in `mesh_shader/mod.rs` only check that nothing fails. B, G and O replace them.

## 13. Device pack (D) and benchmarks (P)

### 13.1 Device pack

A single program without arguments, for testers. It must finish in about a minute, never use a grid over
the limits or turn a check off, and keep going after a failure. It runs each step in its own process or
device, so that a crash or lost device is reported as such.

| ID  | Pri | Step               | Contents                                                                                                                                                              |
| --- | --- | ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| D01 | S   | Device information | Adapter, driver, backend and OS; mesh limits; on Vulkan the raw driver properties, including both granularities and the three output and payload sizes                |
| D02 | S   | Basics             | B02, B04, B05, B07, B10                                                                                                                                               |
| D03 | S   | Limits             | L01, L03, L10, L11, L13, L30                                                                                                                                          |
| D04 | S   | Checks             | O03 to O07, O14, O15                                                                                                                                                  |
| D05 | N   | Zero-init order    | O09 with 100000 workgroups, on Vulkan and Metal in particular. A failure prints how many elements stayed zero, for each workgroup size. It doesn't fail the whole run |
| D06 | S   | Grids              | G03, G05, G15 and B12, with the time estimate from section 10.2                                                                                                       |
| D07 | N   | Preferences        | The time for D02 with workgroup sizes 32, 64 and 128                                                                                                                  |
| D08 | S   | Multiview          | V15 to V17, V19, V23                                                                                                                                                  |

The report is plain text that fits in a message:

```text
wgpu mesh pack 1, commit 5442e61ec
Example GPU, Vulkan, driver 1.2.3, Windows 11
limits: locations 31, payload 15360, mesh grid 4194304, task memory 32768, mesh memory 28672, views 4
driver: granularity 32/32, output 32768, payload+output 48128
basics   PASS 5/5
limits   FAIL 4/5   L03: 28+2 at 64/124, 3 of 30 attributes wrong (first: vertex location 17)
checks   PASS 7/7
order    PASS 0 of 12800000 elements lost
grids    PASS 2/3, 1 skipped (estimate 1.4 s)
RESULT: FAIL (1)
```

Devices worth asking for: NVIDIA, AMD with drivers before and after 2.0.406, Intel Arc, Qualcomm with
drivers before and after 512.886, Samsung Xclipse, Apple9 other than an M3, and Apple10.

### 13.2 Benchmarks

Compare a build of the prototype with one of `a0c9d51b7`, using the same scenes written in both syntaxes.
Alternate between the two builds, and report the median and spread of at least 20 runs. Measure GPU time
with timestamp queries around the pass. Set `cull_primitive` or use a tiny viewport where only the mesh
stage matters, so that rasterization doesn't hide the difference. These need the machine to itself.

| ID  | Pri | Question                           | Scene and variants                                                                                                                                                                                                                     |
| --- | --- | ---------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| P01 | S   | New design against the current one | About 1 million triangles as meshlets of 64/124 with 3 locations; 256/256 with 8 locations; workgroup sizes 32, 64 and 128. Also a vertex pipeline for reference. A small version with P03 and P04 runs on an M3 in the plan's step 8b |
| P02 | S   | Small and empty meshlets           | 64/124 declared, but 0, 8 and 64 vertices output                                                                                                                                                                                       |
| P03 | S   | Cost of zero-initialization        | P01 and P02 with `mesh_shader_output_zero_init` on and off                                                                                                                                                                             |
| P04 | S   | Cost of the checks                 | P01 with `mesh_shader_output_checks` on and off. The index clamp and the element checks separately, with a temporary build                                                                                                             |
| P05 | S   | `min` against a branch in setters  | A temporary build where setters use `min(i, count - 1)`, only with nonzero counts                                                                                                                                                      |
| P06 | N   | Removing checks                    | P01 with the pass from spec 6.3, against both flags off. The difference is what is left to gain                                                                                                                                        |
| P07 | N   | Task shaders and payloads          | A culling task shader with payloads of 64 bytes and 15344 bytes                                                                                                                                                                        |
| P08 | N   | Compile time                       | naga alone, and pipeline creation, for P01 and for a shader with many calls to large helpers, since inlining copies them                                                                                                               |

## 14. Rules and their tests

"Static" tests are the accepted and rejected shaders, "GPU" shows the behavior.

| Spec     | Rule                                                        | Static                    | GPU                              |
| -------- | ----------------------------------------------------------- | ------------------------- | -------------------------------- |
| 3        | The extension must be enabled                               | W01, W02                  |                                  |
| 3        | Compute features in both stages                             | W32, W34, S15             | O20 to O22, O33                  |
| 3.1      | Payload type, no minimum size                               | W09, S10, S21             | L10, G23                         |
| 3.1      | Payload counts towards workgroup memory, rounded to 16      | C23, C24                  | L21, L22, L30, L31               |
| 3.1      | Read-only in mesh shaders                                   | W10                       |                                  |
| 3.1      | One instance per workgroup, starts zeroed                   | S11                       | B11, G16, L23                    |
| 3.1      | One `@payload` per entry point                              | W11                       |                                  |
| 3.1      | Uniformity by stage                                         | U03 to U07                |                                  |
| 3.2      | Task attributes                                             | W07                       |                                  |
| 3.2      | `emitMeshTasks` placement                                   | W03 to W06, W33, S20      |                                  |
| 3.2      | Uniform arguments                                           | W08, U01, U02             |                                  |
| 3.2      | Payload writes are visible                                  |                           | B10, O34, L13                    |
| 3.2      | A grid over the limits is empty                             | I13                       | G04                              |
| 3.2      | Empty grids are valid                                       |                           | G02, O25                         |
| 3.3      | Mesh attributes                                             | W12                       | B01                              |
| 3.3      | Payload exactly with a task shader, matching                | C01, C02                  |                                  |
| 3.3      | Topologies                                                  | W13, C08                  | B02, B04, B05, O16, O17          |
| 3.3      | Maximum counts                                              | W14, I08, C20             | L04, O24                         |
| 3.3      | `V`                                                         | W15                       | B08, B09, B13                    |
| 3.3      | `P`, optional, with its attributes                          | W16                       | B06, B07, O18                    |
| 3.3      | Shared locations                                            | W17                       | L01                              |
| 3.3      | `setMeshOutputs` placement                                  | W18 to W20, W33, S20      |                                  |
| 3.3      | Uniform arguments                                           | W21, U01, U02             |                                  |
| 3.3      | Counts are clamped                                          | W31, I05                  | O03                              |
| 3.3      | Zero vertices means no primitives                           |                           | O01                              |
| 3.3      | Invocations continue with a zero count                      | W19                       | O02                              |
| 3.3      | Outputs start zeroed                                        | I07, I09                  | O04 to O07, X07                  |
| 3.3      | Writes come after the zeroing                               | I07                       | O09                              |
| 3.3      | Setters anywhere after the call                             | W20, S12                  | B03, O08, O12                    |
| 3.3      | `u32` index                                                 | W22                       |                                  |
| 3.3      | Setter values, helper types                                 | W23 to W26                | O13                              |
| 3.3      | Out-of-range element                                        | I05, W31, S22             | O14                              |
| 3.3      | Out-of-range vertex index                                   | I05, W31, S22             | O15                              |
| 3.3      | Racing writes mix, but stay initialized                     |                           | O10, O11                         |
| 3.3      | Outputs can't be read                                       | W28                       | O23                              |
| 3.4      | `per_primitive` inputs                                      | W30, C05                  | B08, O32                         |
| 3.4      | `primitive_index`                                           | C06                       | B07, B14                         |
| 3.5      | Built-in inputs                                             | W29, C07                  | G01, G14, G17, G23, L20          |
| 3.3      | Order of primitives                                         |                           | B12                              |
| 3.3      | Each workgroup runs once, or up to once per view            |                           | G15, V18                         |
| 3.6      | `view_index` rules                                          | V01 to V10, V20, V22      | V15 to V18                       |
| 4        | Multiview at pipeline creation                              | V11                       | V16                              |
| 4        | Pipeline statistics queries                                 | O31                       |                                  |
| 5.2      | Rule with multiview                                         | V12 to V14, V21, V23, H10 | V19                              |
| 7.4      | HLSL payload copies and the hidden grid                     | S19, S21                  | G23, O19, R02                    |
| 4        | Topology and strip index format                             | C03, C04                  |                                  |
| 4        | Points are a separate feature                               | W13, C08                  | B05                              |
| 4        | Indirect draws                                              | G18, I15 to I18, I20      | G09 to G14, G19 to G22, G24, G25 |
| 5        | Fixed limits                                                | C20, C21, C30             | L04, L20, G03, G08               |
| 5        | Adjustable limits                                           | C22 to C31                | L11, L12, G05 to G07             |
| 5        | Baseline or no mesh shaders                                 | H01, H05 to H07, H09, C29 |                                  |
| 5.2      | Location rule                                               | C09, C26, C27             | L01 to L03, L32                  |
| 5.2      | Reported location and payload limits                        | H01 to H04, H08           | L03, L12, L13                    |
| 6.2      | Three separate flags                                        | I06, S13                  | X05, X06                         |
| 6.3      | Removing checks                                             | I11                       | X02                              |
| 6.4      | `zero_initialize_workgroup_memory` doesn't matter           | I09                       | X07                              |
| 7.3      | No setter left in a function, or an error                   | I04, I10                  | O13                              |
| 3.2, 3.3 | Uniform arguments, less common sources and the error's text | U08 to U14                |                                  |
| 3.2, 3.3 | Built-in functions return nothing                           | W27                       |                                  |
| 4        | Fragment stage, depth bias and layouts                      | C10, C12, C13             | O28                              |
| 4        | Mesh pipelines next to other render state                   | O27                       | O26, O27, O29, O30               |
| 7.1, 7.2 | IR statements and validation                                | I01 to I03, I12, I14, I19 |                                  |
| 7.4      | Backend output                                              | S01 to S24                | B08, L01, L30                    |

## 15. Priorities and gaps

### Order of work

The steps in section 10 of [the plan](mesh-shader-rework-plan.md) decide the order, and name the tests that finish each one. Two rules only concern the tests:

- Grids over the limits (G) only run after the generated checks were reviewed and G19 passed.
- X01 needs B and O. The device pack D waits until the design has settled.

### Number of tests

| Group                               | M   | S   | N   | Total |
| ----------------------------------- | --- | --- | --- | ----- |
| W: WGSL rules                       | 29  | 5   | 0   | 34    |
| U: Uniformity                       | 9   | 5   | 0   | 14    |
| I: IR, validator and pass, indirect | 13  | 7   | 0   | 20    |
| S: Snapshots                        | 19  | 5   | 0   | 24    |
| C: Validation in wgpu-core          | 21  | 3   | 0   | 24    |
| H: Adapter limits                   | 7   | 3   | 0   | 10    |
| V: Multiview                        | 15  | 7   | 0   | 22    |
| G: Grids and indirect draws         | 14  | 10  | 1   | 25    |
| B: Basic outputs                    | 11  | 3   | 0   | 14    |
| L: Limits on the GPU                | 8   | 7   | 0   | 15    |
| O: Odd but valid uses               | 18  | 15  | 2   | 35    |
| X: Untrusted shaders                | 3   | 3   | 1   | 7     |
| R: Regressions                      | 6   | 8   | 0   | 14    |
| D: Device pack                      | 0   | 6   | 2   | 8     |
| P: Benchmarks                       | 0   | 5   | 3   | 8     |
| **Total**                           | 173 | 92  | 9   | 274   |

A row counts as one test, although many rows have several cases.

### What CI can't cover

- **Metal at run time.** No mesh shader runs on Metal in CI. B, L, O, G and X must be run on an Apple9 or
  newer Mac before each milestone.
- **Real drivers.** lavapipe and WARP are software. Output layouts, granularities, memory limits and the
  order of zero-initialization matter mostly on hardware. The device pack covers this.
- **Granularities of 128 and 256.** Unit tests cover the calculation, not the drivers.
- **The largest grids**, if the estimate skips them.
- **Multiview on Vulkan**, because lavapipe doesn't support it in mesh shaders.
- **Uninitialized data.** A passing test doesn't prove that no leftover data can appear.

### Not verified for this plan

- That CI's WARP version supports mesh shaders, and that lavapipe 26.2.6 passes on CI's x86-64 Linux.
- Run times of any grid, on any device.
- That Metal promises the order of primitives (Q10). It is tested on an M3 only.
- Whether any device other than the M3 runs a workgroup twice without multiview (Q11).
- That D3D12 accepts outputs that nobody reads (Q12). Its specification does.
- Which views and output sizes real Vulkan devices and Metal support with multiview.
- How many locations to report on Metal. Spec 5.3 lists it as open, and L03 on a Mac can help answer it.
- The WGSL in section 12.2, and the log probe in section 3.2.
