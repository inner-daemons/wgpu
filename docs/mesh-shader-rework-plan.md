# Mesh shader rework: implementation plan

Status: plan for the prototype. The table below says which steps are done. Nothing else here is implemented, built or run. The design is in
[mesh-shader-rework.md](mesh-shader-rework.md), called "the spec" here, and "spec 5.2" means its section 5.2. Tests are designed in
[mesh-shader-rework-tests.md](mesh-shader-rework-tests.md), called "the test plan". IDs such as W03 or O14 are its
tests, and Q1 to Q19 are the spec problems in its section 1. This plan only says what has to pass.

File and line numbers refer to trunk at a0c9d51b7. Lines in the base pull requests (section 2) are named with their branch, at the
commits in section 2.1. They move once everything is merged, so search for the function name first.

Labels:

- **Hole**: the spec was open, contradictory or wrong. Section 1 has the decision or a recommendation for each. A
  recommendation is not a decision.
- **Decided**: the user chose it.
- **Chosen for now**: used in the prototype. The user will check it later.
- **Handed over**: can land on trunk without the rework, so the wgpu manager does it. The prototype only builds on the result (section 9.4).
- **Unverified**: not confirmed in code, documentation or a tool. Section 12 lists all of them.

## Progress

All work happens on `mesh-shader-rework-master` (section 2). Update the row when a step starts, and when it is done. "Commit" is the last commit of
the step.

| Step                             | State       | Commit    | What works                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | Test results                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| -------------------------------- | ----------- | --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0: lavapipe                      | Done        | 1823efe8f | lavapipe 26.2.6 needs no skip, also for a shader that reads the index before a barrier. The validators check mesh snapshots with Vulkan 1.3 rules and with DXC `-O3`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | Mesh shader GPU tests pass on lavapipe and an M3. On a Mac, `spirv-as` rejects a literal in six f16 snapshots without mesh shaders                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| 1: base pull requests            | Done        | eedd5d59c | All six pull requests are merged, with the fix for section 1.8. On Metal, count draws read the validated copies through indirect command buffers. Mesh count draws work too, without validation                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | Clippy, 496 naga and 69 wgpu-core tests, and the validators for DXC and MSL pass. Mesh, multiview and multi-draw GPU tests pass on an M3 and lavapipe. On KosmicKrisp, 12 new indirect draw tests fail (#9187) and are marked as expected failures                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| 2: IR, flags, old design removed | Done        | a20c068ae | The five statements, `PerPrimitive` as an interpolation, and the two runtime checks. The old syntax, output variable and backend code are gone. Every backend returns an error for the new statements                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | Clippy, 512 naga tests (with I08 and I12) and 69 wgpu-core tests pass. The multiview, indirect draw and primitive index GPU tests pass on an M3 (Metal, KosmicKrisp) and lavapipe. Tests with the old syntax are skipped                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| 3: WGSL frontend and backend     | Done        | 5f27222d3 | The new syntax, with an error for each case of section 5.3. The WGSL backend writes it, also overrides in `@workgroup_size` and the maximums. S01 to S24 have IR and WGSL output, which parses again                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | Clippy, 531 naga tests (with W01, W02, W07, W08, W12, W22, W27, W31, and I14 for S01 to S24) and 69 wgpu-core tests pass. No GPU tests ran, because nothing outside naga changed                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| 4: validator                     | Done        | a6d32eb40 | The rules of sections 6.1, 6.2 and 6.4 in `valid/mesh.rs` and `valid/interface.rs`, with a span on the statement at fault. Maximums from expressions are always checked. Quad operations only in fragment and compute shaders, so vertex and ray tracing shaders lose them too, as the WGSL spec says                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | Clippy, 565 naga tests (with the rest of W, I01, I02, I03, I19 and V01) and 69 wgpu-core tests pass. Six analysis snapshots changed, only by the new `mesh_setters` field. No GPU tests ran, because nothing outside naga changed                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| 4b: check of `view_index`        | Done        | e2ff99f0c | The check of section 6.5 in `valid/view_dependence.rs`, for mesh shaders with a `view_index` input. It takes linear time. The errors show the operand, the write or condition that it depends on, and `view_index`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | Clippy, 595 naga tests (with V02 to V10) and 234 tests of wgpu-core and wgpu-validation pass. No snapshot changed. No GPU tests ran, because no backend writes the new statements yet                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| 5: uniformity                    | Done        | e2ff99f0c | Uniform arguments for `emitMeshTasks` and `setMeshOutputs`, also through helpers and pointers. The payload is uniform in mesh shaders and non-uniform in task shaders. Modules with these stages are analyzed more strictly in four cases (section 6.3)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | The same run as step 4b, with all of U. No snapshot changed                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| 6: shared pass and SPIR-V        | Done        | ad385b28e | The shared pass of section 7, and the SPIR-V backend of section 8.1. SPIR-V writes S01 to S24 and V20. The task payload is also zeroed in `Native` mode, which nothing did before. HLSL and MSL still return an error for the new statements. The GPU tests have a harness, and are skipped on D3D12, Metal and KosmicKrisp until steps 7 and 8                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | Clippy, 787 tests of naga, wgpu-types, wgpu-hal, wgpu-naga-bridge and wgpu-core, and 167 of wgpu-validation pass, with I04 to I07, I09, I10, I13 and R03. All mesh modules pass both spirv-val runs. For the four with `f16` constants, that was checked by hand, because `spirv-as` rejects the literals on a Mac. R01, X05, X06, O14, O15, and B02 to B14 pass on lavapipe 26.2.6 with validation layers, apart from a computed `cull_primitive` in B07, which is skipped there because of a bug in lavapipe that aborts the process on x86_64. No existing snapshot changed                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| 7: HLSL                          | Done        | ee3c1f10c | The HLSL backend of section 8.2, with S01 to S24 (without points, `clip_distances` and native `f16`) and V20. Payloads are copied piece by piece, `num_workgroups` behind a task shader comes from the hidden member, and wgpu-hal turns it on. Shaders with `view_index` have no temporary arrays. The fixes for root constants, split multi-draws and `draw_index` on D3D12 are in. The harness no longer skips D3D12                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | Clippy, 797 tests of naga, wgpu-types, wgpu-hal, wgpu-naga-bridge and wgpu-core, and 167 of wgpu-validation pass, with I06, I09, I10 and I13 for HLSL. DXC 1.9.0.5512 accepts all HLSL snapshots with `-Od` and `-O3`, S19 also with shader model 6.9, and V22 passes. The mesh shader, indirect and draw index GPU tests pass on lavapipe 26.2.6. CI at 06ad145bb: Windows 1607 of 1608, Linux 2160 of 2160. On WARP, B14 passes, and only O19 failed, because DXC rejected an element of a `matCx2` array. CI at c24d059f3: Windows 1608 of 1609, Linux 2162 of 2162. Direct draws after count draws work on D3D12. O19 compiled, but showed that DXC drops some stores to payload matrices (section 1.9). CI at 8e1bb492b, with that fix: Windows 1609 of 1610, Linux 2163 of 2163. O19 crashed WARP 1.0.20, the version in CI, because of vector `select`s in the test (section 1.9). In runs of O19 alone, it passes on WARP 1.0.16.1 and 1.0.23 as it was, and on 1.0.20 with those written by component. CI at ee3c1f10c, with the changed test: Windows 1610 of 1610, Linux 2163 of 2163                                    |
| 8: MSL                           | Done        | 5b9d23ae7 | The MSL backend of section 8.3, for S01 to S24 and V20 without S09 (`draw_index` isn't supported in MSL) and native `f16` (SPIR-V only). wgpu-hal set the mutability of a task shader's buffers on the mesh stage. The harness no longer skips Metal. It still skips KosmicKrisp, whose driver (Vulkan SDK 1.4.363) doesn't have `VK_EXT_mesh_shader`. The questions of section 1.16 are answered on an M3. The review found that wgpu-hal didn't make the resources of binding arrays resident for task and mesh shaders, which is fixed. With multiview, a bug in Apple's driver makes fragment shaders that write to buffers or textures or output a depth read wrong per-primitive data and uninitialized memory (section 1.16). Step 10 rejects such pipelines                                                                                                                                                                                                                                                                                                                                                                                                                      | Clippy, 803 tests of naga, wgpu-types, wgpu-hal, wgpu-naga-bridge and wgpu-core, and 167 of wgpu-validation pass, with I06, I09, I10 and I13 for MSL. `cargo xtask validate msl` accepts all snapshots, and no existing one changed. On an M3 with macOS 26.5.1 and Metal's API and shader validation, the mesh shader, indirect, draw index, multiview and primitive index tests pass: of 137, 105 ran (one of them an expected failure), 23 are skipped and 9 unsupported, without validation errors or failed command buffers. That covers B02 to B14, O09, O11, O19, G05, L03, L13 and V23. V19 is an expected failure. The same 137 pass on lavapipe 26.2.6, with an expected failure for zeroed workgroup memory and a skipped L13. Eight deliberate mistakes in the backend were each noticed by a GPU test on the M3. Leaving out the zeroing of workgroup memory wasn't, and I09 covers that. Final CI (run 52740109646): Windows 1632 of 1632, Linux 2201 of 2201, and formatting passes. The Mac jobs never got a runner. Before the review's fixes, L03 failed on Windows because of a bug in WARP 1.0.20 (section 1.9) |
| 8b: early benchmark              | Done        | 96de0648c | The benchmark `Mesh Shader` in `benches`, and a version for trunk in the old syntax. It covers P01, P03 and P04 with 64/124, and shaders with more work or larger outputs. **On one M3**, checks and zeroing together cost at most 0.5 % of the GPU time for real meshlets of 64/124, whose shader isn't the limit. Where it is, they cost 3 to 5 ns per meshlet in `typical` (2.6 to 4.3 %) and 32 ns in `many primitives` (5.1 to 7.6 %). Without extra work, `many primitives` pays up to 17 %, nearly all of it for zeroing. Both are above "a few percent". **Compared with trunk**, with all checks and zeroing off in both, the new design takes 12 to 28 % less time with real meshlets that are culled and read their own data, 14 to 25 % less in `typical`, 4 to 13 % less in `many primitives` and 56 to 68 % less in `many vertices`. With everything on, and #11046 in trunk, it is 12 to 31, 2 to 18, 4 to 13 and 59 to 66 %. The other scenes with real meshlets show no clear difference, except 4 % less in one case. Loop bounding is probably expensive on Metal, also outside of mesh shaders. All numbers and two results that aren't explained are in section 7.7 | Three measurements with 300, 240 and 228 samples per variant, from 12 pairs or groups of processes each, without invalid samples. The same vertex shader in all builds differs by at most 0.2 % in the median. All variants draw the same image except for rounding, on lavapipe and on Metal with validation. Since the second measurement, the benchmark has a new image check, limits, orders and variants, and the fragment shader of the vertex reference no longer reads `position` (section 1.12). The scenes and the mesh shaders are the same. CI at f5cad519f: Linux 2202 of 2202, Windows 1632 of 1633, and formatting passes. The failure was the benchmark, because of that fragment shader (section 1.12)                                                                                                                                                                                                                                                                                                                                                                                                             |
| 9: limits and features           | Done        | b6df4e208 | The constants and the baseline, below which an adapter offers no mesh shaders. New limits for workgroup memory and output locations, which Vulkan computes from its exact formula. `AdapterInfo` has the preferences. Metal needs Apple9. The Vulkan properties are in spec 5.3                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | Clippy, 690 tests of naga, wgpu-types, wgpu-hal and wgpu-naga-bridge (with all of H) and 237 of wgpu-core and wgpu-validation (with C28 and C29) pass. D3D12 is only checked with clippy, so its part of H04 hasn't run. `wgpu-info` shows the expected limits on an M3 and lavapipe                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| 10: wgpu-core validation         | Done        | a88cf8534 | All checks of sections 9.2 and 9.3: the limits and rules for mesh and task pipelines, also with multiview, and for draws in passes and render bundles. Payload types are compared without recursion. Pipelines that would hit the bug in Apple's driver are rejected on Metal (section 9.1). `vec3` and `vec4` of 64-bit components count as two locations. Fixed on the way: render bundles never compared the kind of the pipeline with the draw. The count of `cull_distance` and passthrough stages with multiview have no test                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      | Clippy, 820 tests of naga, wgpu-types, wgpu-hal, wgpu-naga-bridge, wgpu-core, wgpu-core-remote and wgpu-core-remote-types, and 199 of wgpu-validation pass, with the rest of C, O31, V11 to V14 and V21. Of 69 deliberate mistakes in the checks, tests notice all but one, which makes no difference for WGSL. The 56 mesh shader tests pass on lavapipe 26.2.6. On an M3 with Metal's API and shader validation, all 140 mesh shader, multiview, primitive index, draw index and indirect tests pass or are skipped. CI hasn't run                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| 11: GPU tests, example, docs     | Half done   | 3336bb136 | **The GPU tests.** All tests of B, L, O, X and R with priority M pass, except B01, which waits for the example, and so do G01 to G07, G15 and G16, V15 to V19, V23 and the random operations of X01. The test plan lists where they are (section 2.4). Of the skips from step 2, only those of indirect draws are left. The check for the bug in Apple's driver only rejects fragment shaders that read per-primitive data. wgpu-hal zeroes workgroup memory in task and mesh shaders on lavapipe, whose driver doesn't. The benchmark checks its images in a third of the time. **Open tests with priority S**: X02. G08 and X03, with priority N, are open too. The second part of V19 has only run on an M3, with the location limit raised by hand. **A gap from before**: vertex shaders count 64-bit `vec3` and `vec4` outputs as one location, but Vulkan says two                                                                                                                                                                                                                                                                                                                | Clippy, the unit tests of naga, wgpu-types, wgpu-hal, wgpu-naga-bridge and wgpu-core, and wgpu-validation pass. The 172 mesh shader, multiview, primitive index, draw index and indirect tests pass or are skipped on lavapipe 26.2.6, and on an M3 with Metal's API and shader validation. Of 22 deliberate mistakes in naga, wgpu-hal and wgpu-core, the GPU and validation tests notice all but one: if only one of the two counts is 0, setting both to 0 makes no difference on lavapipe, so only naga's unit tests notice. On the M3, of the five that are safe to run there, leftover positions and indices don't show, but leftover attributes and a missing barrier do. CI hasn't run                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| 12: indirect draws               | Not started |           |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| 13: benchmarks                   | Not started |           |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| 14: removing checks and zeroing  | Not started |           |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |

## 1. Holes in the spec

Most are decided by now, and the spec has the results. What is left here is the decision, its reason, and what
the code has to do.

The test plan found some of the same problems independently. Where it did, the entry here is short and only adds to
its Q entry. Section 1.25 goes through all of Q1 to Q19. Number 4 was dropped.

| #   | Hole                                                                     | Spec     | State                   | Needed before step |
| --- | ------------------------------------------------------------------------ | -------- | ----------------------- | ------------------ |
| 1   | Equal payload sizes aren't enough (Q2)                                   | 3.3, 4   | Decided                 | 10                 |
| 2   | `setMeshOutputs(0, 0)` doesn't compile on D3D12                          | 3.3, 7.4 | Confirmed, fix tested   | 7                  |
| 3   | Code that never finishes before a placement-checked call                 | 3.2, 3.3 | Decided: no error       | none               |
| 5   | `num_workgroups` in a mesh shader after a task shader on D3D12 (Q1)      | 3.5, 7.4 | Decided                 | 7                  |
| 6   | The payload limit on D3D12 breaks the 47k rule                           | 5.2      | Decided                 | 9                  |
| 7   | `bool` is counted as one byte (Q3)                                       | 3.1, 5   | Decided, separate fix   | 10                 |
| 8   | Base pull requests conflict in meaning: passes rerun uniformity analysis | 7.3, 8   | Recommendation          | 1                  |
| 9   | Copies of the payload in HLSL                                            | 3.1, 7.4 | Decided                 | 7                  |
| 10  | Payload uniformity through functions and pointers                        | 3.1, 7.2 | Recommendation          | 5                  |
| 11  | `draw_index` is non-uniform (Q6)                                         | 3.5      | Decided                 | 5                  |
| 12  | `primitive_index` and unread outputs on D3D12 (Q12)                      | 3.4, 4   | Decided                 | 2                  |
| 13  | Subgroup operations                                                      | 3, 4     | Decided, handed over    | 9                  |
| 14  | Indirect draws are unsafe until #9124 (Q15)                              | 4        | Decided, handed over    | 12                 |
| 15  | Multiview (Q16)                                                          | 3.6, 5.2 | Chosen for now          | 4b, 9, 10          |
| 16  | Metal behavior that isn't documented                                     | 6.4, 7.4 | Partly tested           | 8                  |
| 17  | `cull_distance` and `point_size` in `V`                                  | 5.2      | Recommendation          | 4                  |
| 18  | Pipelines that mix passthrough and WGSL stages                           | 4        | Out of scope            | none               |
| 19  | Resolved override values                                                 | 3.3      | Recommendation          | 2                  |
| 20  | 16-bit outputs on Vulkan                                                 | 3.3      | Recommendation          | 6                  |
| 21  | The payload isn't zeroed if the safe flag is off                         | 3.1, 6.4 | Recommendation          | none               |
| 22  | Small WGSL questions                                                     | 3        | Recommendation          | 3                  |
| 23  | Constant primitive indices don't compile in HLSL                         | 3.3      | Fix tested              | 7                  |
| 24  | Barriers and the payload in SPIR-V                                       | 6.4      | Assumption, with a test | 11                 |

### 1.1 Equal payload sizes aren't enough

**Decided**: the payload types on both sides must be the same, ignoring names. One declaration for both stages, or a copy in two
modules, still works. Two reasons, which also rule out zeroing all padding instead:

- On Vulkan, both stages must end up with the same payload type in SPIR-V. naga does write `Offset` decorations on payload structures
  without a `bool`, but Mesa's drivers ignore them and compute their own. RADV aligns a `vec4` to 4 bytes (`radv_shader.c:320`,
  `shared_var_info`), so `b` below is at offset 4 there, and Intel's driver places it differently again. Vulkan's only rule is that there is "a
  matching variable" (VUID-RuntimeSpirv-MeshEXT-12380).

  ```wgsl
  // Both are 32 bytes in WGSL.
  struct TaskSide { a: f32, b: vec4<f32> }
  var<task_payload> p: TaskSide;           // Module 1, task shader
  var<task_payload> q: array<u32, 8>;      // Module 2, mesh shader
  ```

- The sizes in the generated code can differ although naga's are equal, as with `array<bool, 4>` and `u32` (section 1.7).

Section 9.2 has the comparison. It could be relaxed to "the same size" later, by lowering payloads to `u32` words in a naga pass. Nothing
here may count on that.

### 1.2 `setMeshOutputs(0, 0)` doesn't compile on D3D12

DXC's validator requires a store to every system-value vertex output, such as `SV_Position`, somewhere in
the shader (`ValidateUninitializedOutput`). **Confirmed** with DXC 1.9.0.5512, with the same results for `-Od` and `-O3`:

- It fails for constant zero counts, with or without zeroing loops: "Not all elements of output SV_Position were written".
- It also fails for counts from a buffer if there is no setter call and zero-initialization is off.
- The validator checks only vertex outputs. But DXC drops the stores of primitives too, and D3D12 then rejects a pipeline whose
  pixel shader reads one of those outputs, such as `SV_PrimitiveID`.

**Fix**, which compiles in all these cases, also with a workgroup size of 1. The HLSL backend always writes a store of a vertex, and of
a primitive if there are per-primitive outputs, that never runs, right after `SetMeshOutputCounts`, whatever the flags are:

```hlsl
if (local_invocation_index == 0xffffffffu) { vertices_[0] = (MeshVertexOutput_ms_main)0; primitives_[0] = (MeshPrimitiveOutput_ms_main)0; }
```

Don't use a `groupshared` variable for the comparison: it takes 4 bytes, which breaks a shader with full workgroup memory. S02 and S18
test this.

### 1.3 Code that never finishes before a placement-checked call

```wgsl
fn ts_main(@builtin(local_invocation_index) i: u32) {
    loop {}
    emitMeshTasks(i, 1, 1);     // accepted, although it isn't uniform
}
```

**Decided**: this is not an error, and there is no check for it. Loop bounding, which is on for all untrusted shaders, ends every loop
after 2^64 iterations, so the call is formally reached and DXC accepts the shader. In practice the system stops it long before, like any
shader that hangs. The uniformity analysis of #11056 skips statements after such a loop, which is fine for the same reason.

W33 and S20 check that the shader compiles. Never run it. Timeouts were researched as well: nothing specific to mesh shaders was
found. The gaps in how wgpu-hal reports a lost device are handled elsewhere (`.manager/device-loss-gaps.md`).

### 1.5 `num_workgroups` in a mesh shader after a task shader on D3D12

HLSL has no input for it. naga reads a root constant, which `prepare_dispatch` in `wgpu-hal/src/dx12/command.rs` sets to the arguments of the
draw, so the mesh shader would see the task grid.

**Decided**: naga passes the emitted grid in a hidden payload member, and the limits leave 16 bytes for it. Section 8.2 has the
layout and code. It was compiled with DXC next to 256/256 outputs with 8 `vec4`: a payload of 15344 bytes passes in both stages, and
15352 fails in the mesh shader. The member is only added if the mesh shader uses `num_workgroups`. The limits don't depend on that.

Vulkan's `NumWorkgroups` is allowed in mesh shaders. Its text speaks of "the workgroup count parameters passed into the dispatching commands", which
doesn't clearly cover `OpEmitMeshTasksEXT`. Metal has `threadgroups_per_grid`. G14 must confirm both.

Indirect draws read zeros in the first stage, whether it is a task or a mesh shader. Direct mesh draws are
wrong too: `update_root_elements` writes only two of the three constants in a render pass, so `num_workgroups.z` is never set. Both fixes are
handed over (section 9.4).

### 1.6 The payload limit on D3D12 breaks the 47k rule

D3D12 has the same combined limit of 47k (48128 bytes) for payload and outputs as Vulkan's minimum, and DXC checks it. A payload of 16384 bytes
next to full outputs would meet every rule of the spec and still be rejected.

**Decided**: 48128 - 32768 = 15360, minus the 16 bytes from section 1.5, gives 15344. That is the default on every backend, and the
only value on D3D12.

### 1.7 `bool` is counted as one byte

**Decided**: 4 bytes for all limits, in compute shaders too. The fix is in now, cherry-picked from the wgpu manager's branch: `wgsl_type_sizes` in
`wgpu-core/src/validation.rs`. Step 10 depends on it for C25. Offsets and strides are affected as well, because a
`struct { a: bool, b: bool, c: u32 }` has 8 bytes in naga and 12 in WGSL and HLSL. `BOOL_WIDTH` itself doesn't change. naga still doesn't see every
`@align` (#4377), so the size of a structure with `bool` and `@align` can come out too small.

**Decided**: a payload may contain `bool`, like workgroup memory. WGSL allows `bool` there, both stages must declare the same type, so the layout can't be
observed, and the limits count it as 4 bytes.

### 1.8 Passes rerun the uniformity analysis

#10355 validates the module again after its passes, with `ValidationFlags::all()`
(`naga/src/back/passes/mod.rs`, `finish`, and `inline::process`). #11056 adds the flag
`CONTROL_FLOW_UNIFORMITY`, which is part of `all()`. Textually the branches merge. Afterwards:

- A module that a user accepted with `ShaderRuntimeChecks::uniformity_analysis: false` fails in the backend.
- Inlining replaces parameters and results by local variables and turns `return` into `break`, so the analysis can
  give a different answer for the same shader. That would be an internal error for a valid shader.
- The analysis runs twice.

#11056 already solved this for overrides: `pipeline_constants::revalidate` removes the flag.

Step 1 removed the flag in both places, with a test. Whichever of the two PRs lands second needs the same change. The wgpu
manager chat, which looks after both, has been told. This is a wgpu decision, not a spec one.

### 1.9 Copies of the payload in HLSL

Two problems with one solution:

- **Stale values.** The HLSL backend passes the payload to a function as an `in` parameter if the function only reads it
  (`writer.rs` ~1852 to 1870 and ~2271 to 2280). In a task shader, that copies the `groupshared` variable at the call, so a read after a barrier in
  the function gets the value from before it. This is a bug on trunk today.
- **A crash in DXC.** Copying a payload as a whole fails with "cast<X>() argument of incompatible type!" if it contains an array of vectors
  or matrices, an array of structures with vectors, or a nested structure of two or more members with a vector or matrix. It happens without any
  function call, for a plain `let p = payload;`, in both stages, at `-Od` and `-O3`, and in shader model 6.9. naga's own `in` parameter for
  the nested entry point is such a copy. The evidence is in `/Volumes/ExternalSSD/tmp/dxc-payload-crash`.

**Decided**: never copy a payload as a whole, and never pass it as an argument. Inline helpers that receive it, and load and store it piece
by piece, down to each scalar, vector or matrix. Copying one structure at a time still crashes. Loops over arrays are fine.

This was compiled for a payload with all of these types, inside the hidden structure of section 8.2, in both stages, at `-Od` and `-O3`, with shader
models 6.5 and 6.9. Passing the local copy to a function by value works too.

**Matrices in a payload** have four more problems, found in step 7 with DXC 1.9.0.5512. All are the same at `-Od` and `-O3`:

- In task shaders, `[]` on a matrix fails for loads and stores: "External function 'dx.hl.subscript.colMajor[]…' is not a DXIL function". Swizzles work, so column 1 is
  written as `payload.m._m10_m11_m12`, and a column that isn't constant as a selection between them.
- `payload.m._m00` alone fails with the error from above. No other component does, and neither does `_m00_m01_m02.x`. So naga always writes the whole column and then the component.
- **DXC drops stores without an error** if they go through `[]` on a swizzle and the matrix is reached through an index, such as `payload.a[i]._m10_m11_m12[j] = x`, even if `j` is constant.
  O19 found it on WARP. Loads are fine, and so are stores to a component of the swizzle. So naga selects the row with `if` as well, and stores to `.x`, `.y`, `.z` or `.w`. Changing
  a copy of the column and storing it back would overwrite what other invocations wrote. `cargo xtask validate hlsl dxc` rejects such stores in the text of every HLSL snapshot, because compiling can't show them.
- **DXC transposes arrays of matrices** if a whole array is assigned and only one side is `row_major`. Members of structures are, and variables are not. The payload code
  declares its copy of an array from a structure as `row_major`.

`mesh-payload-matrices` has all these accesses.

**Known problem outside payloads**: the last one also affects ordinary code, for `matCx3` and `matCx4`. Both of these compute shaders write 10 instead of 1:

```wgsl
struct S { ms: array<mat3x3<f32>, 2> }
@group(0) @binding(0) var<storage, read_write> out: array<f32>;

@compute @workgroup_size(1)
fn construct() {
    let m = mat3x3(vec3(0.0, 1.0, 2.0), vec3(10.0, 11.0, 12.0), vec3(20.0, 21.0, 22.0));
    let s = S(array(m, m));
    out[0] = s.ms[1][0].y;
}

@compute @workgroup_size(1)
fn read() {
    let m = mat3x3(vec3(0.0, 1.0, 2.0), vec3(10.0, 11.0, 12.0), vec3(20.0, 21.0, 22.0));
    var s: S;
    s.ms[1] = m;
    let a = s.ms;
    out[0] = a[1][0].y;
}
```

More code triggers it. naga writes the array to a local variable of its own in each of these cases, with only one side `row_major`:

- `s` is a `var` and its array is used as a whole: `payload.ms = s.ms`, or `f(s.ms)`.
- `s` is a value, such as a parameter or `let s = payload.s`, and the array gets a name: `let x = s.ms`, for reads of `x` and for `payload.ms = x`.
- A function returns `s.ms`.
- `s.ms` is passed to a function that also takes a pointer into the payload. DXC gets a call right, but naga inlines this function, and that makes a variable of the parameter.

These are right: `payload.ms = s.ms` and `f(s.ms)` with a value `s` if `f` isn't inlined, passing or copying the whole structure, and `s.ms[i]`.

So a payload still gets transposed matrices from an array that such code loaded or built. That isn't fixed here. Copying such arrays one element at a time, both out of
structures and into them, should fix all these cases. O19 writes its arrays that way.

**A crash in WARP 1.0.20**, found with O19: a null pointer read in `d3d10warp.dll` when the pipeline is first used. An ordinary fragment shader triggers it too, without mesh shaders. The
DXIL has no undefined behavior that the interpreter could find. It uses shader model 6.9, which has native vectors, and WARP crashes on some `select`s with a vector condition. A form of the test with
one `select` for each component survives. WARP 1.0.16.1 and 1.0.23 run both. With `-Od`, 1.0.20 and 1.0.23 also compute a wrong value for a `select` with a constant vector condition, but 1.0.16.1
doesn't. naga and wgpu-hal have no workaround.

**L03 crashed WARP 1.0.20 as well**, with a read of address 0x28 in `d3d10warp.dll`, and 1.0.16.1 and 1.0.23 run it. An experiment in CI with 34 variants showed that the mesh output isn't the reason: smaller outputs crash too, and so does the
same fragment shader behind a vertex shader. It survives with `-Od` and without the comparisons. But comparing vectors isn't enough to crash: with `-Od` the shader has the same comparisons, and the fragment shaders of several tests that pass
on 1.0.20 have them too. Only the crashing shaders have what DXC makes of `scalar.xxxx + uint4(0, 1, 2, 3)` with `-O3`: a `shufflevector` and an `add` of native vectors in which one component is `undef`. That component is replaced
afterwards, so the DXIL is valid. This is the likely trigger, but no variant changed only that. L03 now compares each component, which leaves no vectors in its fragment shader. No other shader of the mesh shader tests that could be compiled this
way has the pattern (binding arrays, `clip_distances`, points and `num_workgroups` need options that `naga-cli` lacks). The crashing form of O19 has such `shufflevector`s as well, and the one that survives has none, so both may be the same bug. The addresses of the two crashes weren't compared.

### 1.10 Payload uniformity through functions and pointers

The spec decides that payload loads are non-uniform in task shaders and uniform in mesh shaders, and says that the
analysis of a function depends on its caller. It leaves open how that works for helpers and pointers:

```wgsl
fn count(p: ptr<task_payload, Payload>) -> u32 { return (*p).n; }
fn ms_main() { setMeshOutputs(count(&payload), 1); }   // must be accepted
fn ts_main() { emitMeshTasks(count(&payload), 1, 1); } // must be rejected
```

#11056 treated every pointer parameter outside the `function` address space as non-uniform, which rejected valid WGSL
together with #10355. A follow-up to step 1 fixed that for read-only parameters (`uniform`, `immediate` and read-only `storage`): a load
through them depends only on the control flow, the pointer and the indices. Parameters in writable address spaces stay non-uniform, and so does
`task_payload` (`Root::Argument`), because the analysis still has no way to say "depends on the stage". Step 5 changes that.

**Recommendation**: treat the payload's contents as a hidden parameter of every function, resolved in the entry
point. Section 6.3 has the design. An entry point has only one payload, so one hidden parameter is enough, and pointer
parameters into `task_payload` can use it too.

Also: a payload load is only uniform if all of a mesh shader's invocations see the same data, which is true because
it is read-only there.

### 1.11 `draw_index` is non-uniform

**Decided**: `draw_index` is uniform in task and mesh shaders. A structure parameter still counts as one value.

`setMeshOutputs(meshlets[draw].vertex_count, ..)` and structures with several inputs are both common in mesh
shaders, so the error message should suggest separate parameters when the value comes from a structure parameter.

### 1.12 `primitive_index` and unread outputs on D3D12

**Decided**: a mesh shader may write `primitive_index` without the fragment shader reading it, so that one mesh shader works with normal and
debug fragment shaders. `MissingPrimitiveIndex` goes away. Reading it still requires that the mesh shader writes it
(`InvalidPrimitiveIndex`).

D3D12's mesh shader specification allows this. With mesh shaders, "Elements must no longer be linked by the packed location", so signatures match
by semantic name and index. Outputs that the pixel shader doesn't read are allowed, and `SV_PrimitiveID` is only needed if it is
read. So the HLSL backend doesn't strip outputs, unlike for vertex shaders.

B14 confirms it on WARP: D3D12 accepts a `primitive_index` and locations that the fragment shader doesn't read, so no fallback is needed. B14 also runs on Vulkan and Metal.

**A bug on trunk, not fixed here**: behind a vertex shader, D3D12 rejects a fragment shader that reads both `primitive_index` and `position`. naga sorts `SV_PrimitiveID` before `SV_Position` in the inputs, so their registers don't match the vertex shader's outputs. CI found it with the benchmark of step 8b.

### 1.13 Subgroup operations

The spec says that mesh and task shaders may use everything that compute shaders may.

- Vulkan: wgpu-hal enables `SUBGROUP` if `supportedStages` has compute and fragment
  (`vulkan/adapter.rs` ~1043). It doesn't check the task and mesh bits, so a shader can use an operation that the
  driver doesn't support there.
- Metal: the Metal Shading Language specification describes the SIMD-group functions as for kernel and fragment functions. It lists
  the SIMD-group inputs for object and mesh functions, so they probably work, but this isn't documented.

**Decided**: on a Vulkan device with `SUBGROUP`, mesh shaders are only offered if `supportedStages` has the task and mesh bits. Only 82 of 15029 gpuinfo
reports with `VK_EXT_mesh_shader` lack them (0.5%), so there is no separate feature. Done: `vulkan-mesh-subgroup-stages` (0204ad277), cherry-picked in step 9. The
check also applies if the device only has `SUBGROUP_VERTEX`, and it doesn't change the subgroup features. On Metal, they passed a test on an M3 in step 8 (section 1.16).

**Decided**: quad operations are an error in task and mesh shaders, on all backends, because `quadOperationsInAllStages` is false on several drivers and the
Vulkan specification is unclear. naga accepts them there today. In `valid/function.rs` (~1742), `QuadBroadcast` and `QuadSwap` limit the stages to fragment and compute, like
other operations that a stage doesn't have. A helper that uses one can then not be called from these stages either. That also rejects them in vertex and
ray tracing shaders, which follows [WGSL](https://gpuweb.github.io/gpuweb/wgsl/#quad-builtin-functions): these functions "must only be used in a fragment or
compute shader stage".

### 1.14 Indirect draws are unsafe until #9124

wgpu-core skips the validation for `DrawMeshTasks` (`command/render.rs` ~3253).

**Decided**: they are validated on the GPU. The wgpu manager does this on trunk, and the prototype's base includes it (section 9.4). In a multi-draw,
only the grid over the limit becomes empty (Q15).

### 1.15 Multiview

**Chosen for now**: multiview is part of the prototype, with the rules in spec 3.6 and 5.2. `EXPERIMENTAL_MESH_SHADER_MULTIVIEW` and
`max_mesh_multiview_view_count` stay. Only `max_mesh_output_layers` is removed.

It comes in two stages. After the first, multiview works, but nothing checks how a shader uses `view_index`. The second adds the check
(section 6.5), and is done. No tool catches a violation: DXC, glslang and `spirv-val` accept all of them.

### 1.16 Metal behavior that isn't documented

Tested in step 8 on one device, an M3 with macOS 26.5.1, with Metal's API and shader validation on. **"It worked on an M3" isn't a promise by Apple**: another
GPU or a later driver may differ, and the Metal Shading Language specification (version 4.1) is silent on all of these. Each has a test that fails if the answer
is another one.

- **The order of primitives** (B12, `MESH_ORDER`): kept within a workgroup, between 1000 workgroups with and without a task shader, and between draws. It was also kept in very large
  draws that were split into partial renders, in an earlier experiment. Apple only documents it between draws and between the triangles of a draw. The spec promises it, marked as "tested on an M3, waiting for Apple".
- **How often a workgroup runs** (G05, `MESH_MOST_WORKGROUPS`): once without multiview, for all of 1048575 workgroups, both drawn directly and emitted. The spec promises "at least once". In an earlier experiment, mesh workgroups
  ran once per view with multiview.
- **`set_primitive_count`** (O09, `MESH_OUTPUT_ORDER`): one thread may call it, and it may come before or after the other threads' `set_vertex`, `set_index` and
  `set_primitive`, without a barrier. The test runs with zero-initialization off, which leaves no barrier in between. It also delays the first invocation and records whether it saw
  that others had finished writing before it set the count. That happened with workgroups of 64 and 128 invocations, and nothing was lost in 1000 workgroups. With 2 invocations, which
  run in the same SIMD group, it never happened. No order had to be added, so the call stays where `setMeshOutputs` is.
- **Two invocations that write the same element** (O11, `MESH_RACING_OUTPUTS`): every component was a value that some invocation wrote. Values of different
  invocations did mix within one structure, in about a quarter of 256 workgroups. The spec allows exactly that.
- **The mesh grid** (G05): 1025x1023x1, exactly the limit, works without a task shader too. The check in the task shader turns 1024x1024x1 into an empty grid. More than the limit was never given to Metal, and the
  limit per dimension was only tested up to 1025.
- **`maxMeshOutputLocations`** (L03, `MESH_MOST_LOCATIONS`): **stays 8**, but the M3 can do more. With the limit raised to 16 and to 31 by hand, all 24 splits passed each time, up to exactly 2048 in the rule of spec 5.2 and
  with 31 locations for 64 vertices and 124 primitives. A mesh with too much output would fail when the pipeline is created. Other GPUs from Apple9 on weren't tested, so raising it is a decision for later.
- **Payloads** (L13, `MESH_LARGEST_PAYLOAD_IN_FLIGHT`): 4096 task workgroups with 16352 bytes each kept every word, with and without `threadgroups_per_grid`.
- **Subgroup operations** (section 1.13, `MESH_SUBGROUPS`): they work in task and mesh shaders, with 32 invocations per subgroup.
- **Zeroing is needed.** Without it, unwritten primitives had leftovers of other draws and values from elsewhere in memory (`MESH_UNWRITTEN_ATTRIBUTES`), and unwritten payloads those of other
  workgroups (`MESH_PAYLOAD_STARTS_ZEROED`). Both only showed up with many workgroups. Leftovers in `threadgroup` memory were never seen, so only I09 checks its zeroing on Metal.
- `set_index` takes a `uchar`. 256 vertices fit exactly (0 to 255). With `mesh_shader_output_checks` off, a larger
  index is silently cut off, which is allowed there.

**Stores to components of the payload.** Metal's compiler turns `payload.v.x = value` into a load of the whole vector and a store of all of it, which loses what other invocations
store to the other components (seen in its AIR output with and without optimization). So the backend writes components through a pointer to a scalar, `reinterpret_cast<object_data float*>(&payload.v)[0] = value`.
`MESH_PAYLOAD_COMPONENTS` fails without this. `threadgroup` variables are still written the old way in all stages.

**Multiview and per-primitive data: a bug in Apple's driver.** V23 passes: 3 and 8 views have the right positions and `view_index`, with and without a task shader. Attributes of vertices are
right too, as is a `cull_primitive` that depends on the view (checked by hand). But a fragment shader that reads per-primitive data gets wrong values if both of these are true:

- The pass has 2 or more views.
- The fragment shader writes to a buffer or a texture, or outputs a depth.

In view `i`, user-defined attributes are then shifted by `i` words. With two views, `primitive_index` is wrong in view 0 and right in view 1. What the shader gets in the gap is apparently a slot that nobody wrote. It is often 0, but also values such as 2113929216
or 0xAAAAAAAA. **So safe WGSL can read uninitialized GPU memory.** Whose memory that is isn't known. The review of step 8 reproduced this in plain Swift with handwritten MSL, on the same M3, so neither wgpu nor naga causes it. The number of vertices, primitives or
locations and shader validation don't matter.

| Fragment shader                          | Attributes | `primitive_index` |
| ---------------------------------------- | ---------- | ----------------- |
| Only writes colors                       | Right      | Right             |
| Reads a buffer                           | Right      | Not tested        |
| `discard`, with depth writes             | Right      | Right             |
| Outputs a sample mask                    | Right      | Not tested        |
| Outputs a depth                          | **Wrong**  | **Wrong**         |
| Writes to a buffer or texture            | **Wrong**  | **Wrong**         |
| The same with `[[early_fragment_tests]]` | Right      | Right             |

`[[early_fragment_tests]]` is `@early_depth_test(force)` in WGSL. Metal's compiler rejects it together with a depth output, but naga leaves out the depth output of such a shader (`discards_frag_depth` in `back/msl/writer.rs`), so that case needs no rule of its own. naga can't add the attribute on its own, because it changes what a shader does that discards or outputs a depth. Through wgpu, V19 tests three of these:
`MESH_LARGEST_MULTIVIEW` writes to a buffer, which wgpu rejects on Metal, and `MESH_LARGEST_MULTIVIEW_EARLY_TESTS` and `MESH_LARGEST_MULTIVIEW_COLOR` pass.

**A second bug crashes Metal's compiler**, so creating the pipeline fails with `XPC_ERROR_CONNECTION_INTERRUPTED`. It isn't a memory safety problem for wgpu. It needs 2 or more views and a fragment
shader that reads `amplification_id` (`view_index`) together with one of these:

- Two `vec4` attributes per primitive, even if the shader only writes colors, and even with early tests. Two scalars work.
- `primitive_index` and one `vec4` attribute, even if the shader only writes colors.
- `primitive_index` and a write to a buffer, as an atomic operation or a plain store. The plain store works with early tests. Without a write, `primitive_index` alone works.

The first case, and the third with an atomic operation, work with 1 view.
More combinations may crash. The crash log shows a null pointer in Apple's LLVM, in `LiveInterval::refineSubRanges`.

**Decided**: wgpu rejects the combination that reads wrong data (section 9.1). The second bug already is an error.

### 1.17 `cull_distance` and `point_size` in `V`

`V` "meets the requirements for a structure returned by a vertex shader". naga's IR also allows
`BuiltIn::CullDistance` and `BuiltIn::PointSize` there (`valid/interface.rs` ~309 and ~322). WGSL has no name for them,
but SPIR-V input and code that builds IR do. The location rule only mentions `clip_distances`.

**Recommendation**: count `cull_distance` like `clip_distances`, one location per element. Reject `PointSize` in `V`:
naga adds its own for points, and a second one is invalid.

### 1.18 Pipelines that mix passthrough and WGSL stages

Out of scope. Such pipelines will probably not be allowed any more, so nothing here handles them.

### 1.19 Resolved override values

`max_vertices` can come from an override, so its value is only known at pipeline creation. Today
`process_mesh_shader_overrides` (`back/pipeline_constants.rs` ~336):

- leaves `max_vertices_override` set, with a handle into the old arena,
- accepts 0 and reports any other problem as `NegativeMeshOutputMax`.

**Recommendation**: set the override fields to `None`, and add an error for 0. The spec says when the errors appear: a constant is a shader-creation error if it is 0 or negative, and everything else is a pipeline-creation error.

Step 2 did this, with one gap for step 4: `process_overrides` returns early in two places, when the module has no overrides, and when none are left after
compaction. Both left an override field that points to a constant expression unresolved, so a maximum of 0 passed. The WGSL frontend never creates such a field,
because it puts constants straight into `max_vertices` and `max_primitives`, but other IR can have one. Step 4 closed this: neither early return is taken while an entry
point has such a field, and `validate_resolved_overrides` rejects a module that still has one. The plain `validate` accepts the field, so a backend that is called
without `process_overrides` can still get one. Steps 6 to 8 must return an error for it, as they do for other overrides.

### 1.20 16-bit outputs on Vulkan

`V` and `P` allow every type for user-defined IO, including `f16`. Without `storageInputOutput16`, naga converts
such inputs and outputs to `f32` (`back/spv/f16_polyfill.rs`). The current mesh shader code creates its output variables without
the conversion (`write_mesh_return_global_variable`), so it writes invalid SPIR-V on such devices.

**Recommendation**: use the conversion for mesh outputs too. The spec needs no change.

### 1.21 The payload isn't zeroed if the safe flag is off

Spec 3.1 says that the payload starts zeroed. `zero_initialize_workgroup_memory`, which safe code can turn off, covers
it. This is less serious than for mesh outputs: it only gives a shader garbage values, and all indices computed from
them are still checked. Workgroup variables work the same way.

**Recommendation**: keep it, and mention the payload in the documentation of the flag next to the new sentence about
mesh outputs.

### 1.22 Small WGSL questions

| Question                                                                 | Recommendation                                                                                          |
| ------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------- |
| `{ emitMeshTasks(1, 1, 1); }` as the last statement                      | Error, since a nested block isn't the top level                                                         |
| `emitMeshTasks(..)` followed by `const_assert` or `;`                    | Accepted, since neither is a statement at run time                                                      |
| `let x = emitMeshTasks(..)`                                              | Error, the functions return nothing                                                                     |
| `setVertex(0, value)` where `value` is a different structure, same shape | Error. WGSL compares structures by declaration                                                          |
| `setPrimitiveIndices(0, vec3(0, 1, 2))`                                  | Accepted: abstract integers convert to `u32`                                                            |
| `setPrimitiveIndices(0, vec3<i32>(..))`                                  | Error, like an `i32` index                                                                              |
| `setPrimitiveIndices(0, vec3(0, 1, 2))` in a helper used for lines       | The type `vec3` fixes the topology to triangles, so calling it from a line shader is an error           |
| `setPrimitiveIndices(0, 0)`                                              | `u32`, so points                                                                                        |
| A user function called `setVertex`                                       | Hides the built-in function, as usual in WGSL                                                           |
| `@payload` on a mesh shader that never reads it                          | Accepted, and still has to match the task shader                                                        |
| An unused `V`, `P` or payload type with invalid attributes               | Only checked where an entry point uses it as `V` or `P`                                                 |
| Two `task_payload` variables in one module                               | Accepted. The rule is per entry point                                                                   |
| `workgroupUniformLoad(&payload.n)`                                       | Error, it needs the `workgroup` address space. A task count needs its own workgroup variable            |
| Atomics in the payload                                                   | Error, atomics aren't constructible. naga accepts them today                                            |
| A constant index or count that is out of range                           | Accepted. The rules for run time apply (**decided**)                                                    |
| `P` without members                                                      | Error, WGSL has no empty structures                                                                     |
| `@interpolate(per_primitive)` in `V`, or on a vertex output              | Error                                                                                                   |
| `max_inter_stage_shader_variables`                                       | Every location in `V` and `P` must be below it, as for vertex outputs. wgpu-core doesn't check it today |

### 1.23 Constant primitive indices don't compile in HLSL

Constant out-of-range arguments are accepted, but DXC rejects them for the indices array, even in code that never runs:

```hlsl
if (300u < np) { triangleIndices[300u] = ...; }   // error: array index 300 is out of bounds
```

A `const uint` fails too. The arrays for vertices and primitives accept it. **Fix**: the backend writes the index through a plain local variable, which
compiles. S22 tests it.

### 1.24 Barriers and the payload in SPIR-V

naga emits `AcquireRelease | WorkgroupMemory` for a `workgroupBarrier` (`back/spv/writer.rs` ~3123). Does that order writes to the payload in a
task shader?

- `SPV_EXT_mesh_shader` changes the definition of `WorkgroupMemory` to "Apply the memory-ordering constraints to Workgroup or TaskPayloadWorkgroupEXT
  Storage Class memory". So by the SPIR-V extension, it does.
- The memory model in Vulkan's specification still limits it to the `Workgroup` storage class, and never mentions the payload. That
  looks like a gap in the wording.
- Mesa follows neither: `vtn_mem_semantics_to_nir_var_modes` (`spirv_to_nir.c`) orders the payload only for `OutputMemory`, in task shaders. Whether
  that has an effect in practice is **unverified**. `OutputMemory` isn't a quick fix, because spirv-val rejects it without
  `VulkanMemoryModelKHR`.

Keep the barrier as it is, as for the outputs (spec 6.4). O34 tests it on the GPU.

### 1.25 The test plan's list

| Entry | Result                                                                                                                                                    |
| ----- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Q1    | Decided: a hidden payload member, see 1.5                                                                                                                 |
| Q2    | Decided: the same type, see 1.1                                                                                                                           |
| Q3    | Decided: 4 bytes, see 1.7                                                                                                                                 |
| Q4    | Decided: the vertex and clipper counters are errors, fragment and compute counters stay. Section 9.3                                                      |
| Q5    | Agree on both. Section 9.3 uses the device's limits, and section 6.3 covers the flag                                                                      |
| Q6    | Decided, see 1.11                                                                                                                                         |
| Q7    | Agree: accept 7 `clip_distances` by default, and use the rules for vertex outputs. Section 9.2 does. `cull_distance` must count as well, see 1.17         |
| Q8    | Agree, checked by trying all combinations again: 16 for (256, 65536) and 31 for (128, 131072). Prefer the formula over a longer table. Section 9.1 has it |
| Q9    | Agree. It needs no code                                                                                                                                   |
| Q10   | Decided: the order is promised, except between mesh workgroups of one task workgroup. Metal is tested on an M3, waiting for Apple                         |
| Q11   | Decided: once, and with multiview at least once and at most once per view. D3D12 doesn't firmly promise it                                                |
| Q12   | Decided: no error, see 1.12                                                                                                                               |
| Q13   | Decided: no error for setter arguments and counts. `@vertices(0, V)` and negative constants stay errors. HLSL needs 1.23                                  |
| Q14   | Agree, also with the error for a function that nothing calls. Section 6.2 does this. Spec 3.3 has the rule now                                            |
| Q15   | Decided and handed over, see 9.4                                                                                                                          |
| Q16   | Chosen for now: multiview is supported, see 1.15                                                                                                          |
| Q17   | Agree. Section 9.2 compares the payload limit without rounding                                                                                            |
| Q18   | Agree, see 1.22                                                                                                                                           |
| Q19   | Agree: 2 bytes is the smallest payload                                                                                                                    |

## 2. Base and branch

### 2.1 Merging the base pull requests

**Decided**: all prototype work lands on `mesh-shader-rework-master`, these pull requests included. There is no separate base branch. Short-lived local
branches are fine for parallel work. The branch is never rewritten.

The prototype needs these open pull requests, at exactly these commits. The first four are based on the trunk commit that the branch is
based on (a0c9d51b7), the last two on older ones. The work that was handed over (section 9.4) comes on top. It has no branches yet.

| Branch                     | PR                    | Commit    | Commits | Why                                                                                                                      |
| -------------------------- | --------------------- | --------- | ------- | ------------------------------------------------------------------------------------------------------------------------ |
| `naga-inline`              | #10355 (+ #10409)     | 909785609 | 16      | Pass runner, `Emitting`, inliner, compaction that sorts expressions                                                      |
| `wgsl-uniformity-analysis` | #11056                | 010c708ea | 1       | Uniform arguments                                                                                                        |
| `fix-10736`                | #10800                | 45dfd7af7 | 6       | Workgroup memory in MSL as one structure declared in the entry point                                                     |
| `multiview-fixes`          | #10804                | e5a8b7fcf | 13      | Views on Metal, `view_index` for masks with gaps, checks at pipeline creation. **Chosen for now**                        |
| Another contributor's      | #11379                | 8053baedd | 2       | Validation of draws with a count buffer. Based on trunk from 2026-12-10 (866211c60)                                      |
| The same contributor's     | #9679                 | 42e9bb5cd | 4       | Count draws on Metal, mesh draws included, and a check of the count's offset. Based on trunk from 2026-12-09 (e75495c3d) |
| Not known yet              | From the wgpu manager |           |         | The rows of the table in section 9.4                                                                                     |

1. Fetch what is missing. 8053baedd and 42e9bb5cd weren't in the local repository when this was written: `git fetch upstream pull/11379/head` and
   `git fetch upstream pull/9679/head`. If a pull request has moved on, fetch the commit itself.
2. Merge the commits into `mesh-shader-rework-master` in this order: `naga-inline`, `wgsl-uniformity-analysis`, `fix-10736`, `multiview-fixes`,
   #11379, #9679. One merge commit for each of the first four. Every pushed commit must have the user's signature, which the commits of the last two, by another
   contributor, can't have. Add each with `git merge --squash` as one signed commit that names the pull request, the commit and the author.
3. Resolve the three small textual conflicts. For `multi_draw_indirect_dawn.rs`, which #11379 and #9679 both add, take the version from #11379 with
   #9679's condition in `assert_icb_used`. In the others, keep both sides. The test from step 0 adds a fourth, in the test list of `mesh_shader/mod.rs`.
4. Fix the conflict in meaning from section 1.8 in a separate commit. #9679 and #11379 work together on Metal, tested on an M3 with macOS 26.5: count draws read the
   validated copies through indirect command buffers, and the tests that compare pixels pass, also for indexed draws and for draws split into chunks. Pipelines
   that can't use these buffers, such as those with textures, fall back to single draws, which pass too. For count draws of mesh shaders, it was only checked that counts of 1 and 512
   draw something and 0 draws nothing, not which pixels. Indirect mesh draws have no validation yet (#9124).
5. Run the naga tests. Snapshots that both sides changed may differ from both, so regenerate them, and check
   that every change is explained by one of the merged pull requests.

### 2.2 Following changes

**Decided**: the pull requests stay at these commits as long as they do what the prototype needs, even if they are changed or land. Newer versions only matter when
somebody tries to land the prototype. The exception is a single fix that the prototype needs: cherry-pick it, and name its source in the message.

The wgpu manager's branches are merged once, when they are ready. The prototype can start before: only steps 7, 9, 11 and 12 use them. Steps 7 and 9 can
start without them and adapt later.

### 2.3 The zero-initialization pass (#11046)

Not needed, and best left out. Its branch (`naga-zero-init`, a53e6d5b0, 23 commits on trunk including the #10409 part)
moves the zeroing of workgroup memory from each backend into a pass. Mesh outputs aren't workgroup memory, so the pass
can't zero them, and leaving it out keeps the prototype smaller.

Two parts of its `workgroup_zero_init.rs` are worth copying, with a note in the code:

- `local_invocation_index()` (~523): finds the built-in among the entry point's arguments or structure members, or adds
  an argument.
- The pattern of `write_distributed()` (~354): a loop over the invocations.

When both have landed, they should share these helpers. In the order of passes, workgroup zero-initialization
goes to the start of the entry point, and mesh output zero-initialization directly after `SetMeshOutputs`. They don't
depend on each other.

## 3. What exists today

What happens to each part: **remove**, **rewrite** (same purpose, new code), **change** (small edit) or **keep**.

### 3.1 naga: IR and shared code

| Place                                            | What                                                             | Action  |
| ------------------------------------------------ | ---------------------------------------------------------------- | ------- |
| `src/ir/mod.rs` ~368                             | `AddressSpace::TaskPayload`                                      | keep    |
| `src/ir/mod.rs` ~449 to 465                      | Mesh built-ins, of which only `CullPrimitive` stays              | remove  |
| `src/ir/mod.rs` ~630                             | `Interpolation`: add `PerPrimitive`                              | change  |
| `src/ir/mod.rs` ~1130 to 1170                    | `Binding::Location::per_primitive`                               | remove  |
| `src/ir/mod.rs` ~2120                            | `Statement`: five new variants                                   | change  |
| `src/ir/mod.rs` ~2636 to 2665, ~2847 to 2880     | `EntryPoint`, `MeshOutputTopology`, `MeshStageInfo`              | change  |
| `src/proc/mod.rs` ~747 to 917                    | `analyze_mesh_shader_info`                                       | remove  |
| `src/proc/mod.rs` ~920 to 980                    | `uses_mesh_shaders`                                              | rewrite |
| `src/proc/mod.rs` ~1109                          | Topology to index built-in                                       | remove  |
| `src/proc/terminator.rs`, `src/back/mod.rs` ~357 | `ensure_block_returns`, `is_terminator`                          | change  |
| `src/front/interpolator.rs` ~40                  | `apply_default_interpolation`: leave `PerPrimitive` alone        | change  |
| `src/valid/interface.rs` ~49, ~118 to 189        | Errors for the output variable and small payloads                | rewrite |
| `src/valid/interface.rs` ~302 to 680             | Table of built-ins. `ViewIndex` (~347) no longer in task shaders | change  |
| `src/valid/interface.rs` ~690 to 830             | Locations and interpolation                                      | change  |
| `src/valid/interface.rs` ~1108, ~1159            | Payload variables: require constructible                         | change  |
| `src/valid/interface.rs` ~1214                   | `validate_mesh_output_type`                                      | rewrite |
| `src/valid/interface.rs` ~1335 to 1375           | Payload of an entry point                                        | keep    |
| `src/valid/interface.rs` ~1536                   | `TaskPayloadTooSmall`                                            | remove  |
| `src/valid/interface.rs` ~1616 to 1672           | Checks of `mesh_info`                                            | rewrite |
| `src/valid/function.rs` ~235 to 242              | Unused errors from an older design                               | remove  |
| `src/valid/analyzer.rs` ~693                     | Payload loads are uniform                                        | change  |
| `src/valid/handles.rs` ~240 to 251               | Handles in `MeshStageInfo`                                       | change  |
| `src/valid/mod.rs` ~201, ~299, ~393              | Capabilities and stages                                          | keep    |
| `src/compact/mod.rs` ~135 to 168, ~386           | Keeps output types and `u32` alive                               | change  |
| `src/back/pipeline_constants.rs` ~48, ~282, ~336 | Overrides (section 1.19)                                         | change  |
| `src/common/wgsl/to_wgsl.rs` ~188                | Names of built-ins                                               | change  |

### 3.2 naga: frontends and backends

| Place                                                                        | What                                                                                                                           | Action  |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ | ------- |
| `front/wgsl/parse/mod.rs` ~232                                               | `@per_primitive`                                                                                                               | remove  |
| `front/wgsl/parse/mod.rs` ~1840 to 2190                                      | `@task`, `@mesh`, `@payload`                                                                                                   | rewrite |
| `front/wgsl/parse/ast.rs` ~216                                               | `EntryPoint`                                                                                                                   | change  |
| `front/wgsl/parse/conv.rs` ~123 to 169                                       | Names of built-ins                                                                                                             | change  |
| `front/wgsl/lower/mod.rs` ~1698 to 1742                                      | Lowering of `mesh_info` and the payload                                                                                        | rewrite |
| `front/spv/mod.rs` ~1618, ~1937, `front/glsl`                                | Decoration to interpolation; no mesh stage                                                                                     | change  |
| `back/spv/mesh_shader.rs`                                                    | Output variables: keep the layout. Wrappers: remove                                                                            | rewrite |
| `back/spv/writer.rs` ~1753 to 1787, ~2067, ~2186 to 2220, ~3455 to 3530      | Entry point setup, wrapper call, execution modes, decorations                                                                  | change  |
| `back/spv/writer.rs` ~3198                                                   | Zeroing the payload in task shaders                                                                                            | keep    |
| `back/hlsl/mesh_shader.rs`                                                   | Wrappers and copy loops                                                                                                        | rewrite |
| `back/hlsl/writer.rs` ~567, ~624 to 735, ~998 to 1025, ~1231                 | Attributes, modifiers, interface structures, payload                                                                           | change  |
| `back/hlsl/writer.rs` ~1765 to 1945, ~2038                                   | The nested entry point                                                                                                         | remove  |
| `back/hlsl/writer.rs` ~1852 to 1870, ~2271                                   | Payload passed to functions (section 1.9)                                                                                      | remove  |
| `back/hlsl/conv.rs` ~201, ~228                                               | Names of built-ins, interpolation (section 4.3)                                                                                | change  |
| `back/msl/mod.rs` ~523 to 575, ~768                                          | Interpolation of locations. `from_binding` ends in `_ => unreachable!()` (section 4.3)                                         | change  |
| `back/glsl/conv.rs` ~183                                                     | Interpolation: an error for `PerPrimitive`                                                                                     | change  |
| `back/msl/mesh_shader.rs`                                                    | `write_mesh_output_types`: keep the idea. Wrapper: remove                                                                      | rewrite |
| `back/msl/writer.rs` ~733 to 768, ~7871 to 8318, ~8741, ~8882                | `object_data`, entry point arguments, wrapper call                                                                             | change  |
| `back/{spv,hlsl,msl}/mod.rs`                                                 | `task_dispatch_limits` stays. Rename the clamp option and add those of section 7.1. HLSL: `mesh_grid_in_payload` (section 8.2) | change  |
| `back/wgsl/writer.rs` ~36, ~220 to 325, ~465, ~623 to 664, ~2332 to 2433     | Attributes and built-ins                                                                                                       | rewrite |
| `back/glsl`                                                                  | Rejects mesh shaders                                                                                                           | keep    |
| `back/dot/mod.rs` ~94                                                        | Statement names                                                                                                                | change  |
| `naga-types/src/lib.rs` ~22                                                  | `TaskDispatchLimits`                                                                                                           | keep    |
| `naga-test/src/lib.rs` ~84, ~188, ~262, `tests/naga/snapshots.rs` ~409, ~479 | `mesh_output_validation`                                                                                                       | change  |
| `naga-cli/src/bin/naga.rs` ~160, ~576                                        | Options for the checks                                                                                                         | change  |

### 3.3 wgpu crates

| Place                                                                    | What                                                                         | Action  |
| ------------------------------------------------------------------------ | ---------------------------------------------------------------------------- | ------- |
| `wgpu-types/src/limits.rs` ~77, ~302 to 337, ~866, ~1049                 | Limits, the recommended values, zeroing for native-only limits               | change  |
| `wgpu-types/src/shader.rs` ~47                                           | `ShaderRuntimeChecks`                                                        | change  |
| `wgpu-types/src/features.rs` ~1003 to 1120, ~1639                        | Features and their outdated documentation                                    | change  |
| `wgpu-types/src/adapter.rs` ~179                                         | `AdapterInfo`: preferences                                                   | change  |
| `wgpu-naga-bridge/src/lib.rs` ~151                                       | Features to capabilities                                                     | keep    |
| `wgpu-core/src/validation.rs` ~128, ~207, ~292, ~576, ~697 to 766        | Interface types and errors                                                   | change  |
| `wgpu-core/src/validation.rs` ~1535 to 1610                              | Collects mesh information and workgroup memory                               | rewrite |
| `wgpu-core/src/validation.rs` ~1845 to 1880                              | Workgroup size and memory                                                    | change  |
| `wgpu-core/src/validation.rs` ~2143 to 2262                              | Mesh checks                                                                  | rewrite |
| `wgpu-core/src/validation.rs` ~382 to 460                                | `RayTracingPayloadType`, reused for task payloads (section 9.2)              | change  |
| `wgpu-core/src/validation/shader_io_deductions.rs` ~92 to 103            | Matches built-ins that are removed                                           | change  |
| `wgpu-core/src/device/stage_compiler.rs` ~134 to 240                     | Order of the steps                                                           | keep    |
| `wgpu-core/src/device/resource.rs` ~5179 to 5210                         | Pipeline creation                                                            | change  |
| `wgpu-core/src/command/render.rs` ~701, ~3151 to 3289, `bundle.rs` ~1240 | Draw calls and grid limits                                                   | change  |
| `wgpu-core/src/command/draw.rs` ~60, ~176                                | Errors and grid limits. Remove `validate_mesh_draw_multiview`                | change  |
| `wgpu-core/src/indirect_validation/`                                     | Indirect draws. Handed over (section 9.4)                                    | keep    |
| `wgpu-hal/src/vulkan/adapter.rs` ~675, ~1043, ~1195, ~1665, ~1974        | Features and limits                                                          | change  |
| `wgpu-hal/src/dx12/adapter.rs` ~789 to 838, ~962 to 1090                 | Features and limits                                                          | change  |
| `wgpu-hal/src/metal/adapter.rs` ~1053, ~1476 to 1497, ~1685, ~1872       | Features and limits                                                          | change  |
| `wgpu-hal/src/{vulkan,dx12,metal}/device.rs`                             | Pipeline creation, naga options. Vulkan reads the flag twice (~1408 to 1450) | change  |
| `wgpu-hal/src/{vulkan,dx12}/command.rs`                                  | Root constants and indirect draws. Handed over (section 9.4)                 | keep    |
| `wgpu-hal/src/gles/adapter.rs` ~927                                      | Lists the removed limits                                                     | change  |
| `wgpu/src/documentation/extensions/mesh_shading.rs`                      | User documentation                                                           | rewrite |
| `wgpu/src/api`                                                           | API. Only documentation changes                                              | change  |
| `wgpu/src/backend/webgpu.rs` ~836 to 852                                 | Lists every removed limit                                                    | change  |
| `wgpu-info/src/human.rs`                                                 | Prints limits                                                                | change  |
| `examples/features/src/mesh_shader/`                                     | Example                                                                      | rewrite |

`wgpu-core-remote`, `wgpu-core-remote-types` and `deno_webgpu` have no code for mesh shaders. They pass on `wgt::Limits`
as a whole. These files have such code but probably need no change: `player/src/lib.rs`, `wgpu-core/src/device/trace/record.rs`,
`wgpu-hal/src/metal/icb.rs`, `naga/src/valid/type.rs` and `naga/src/proc/namer.rs`.

### 3.4 Tests

- naga input: `naga/tests/in/wgsl/mesh-shader*.wgsl` (six files) and `primitive-index-mesh-shader.wgsl`, with output
  for each backend. All get rewritten to the new syntax.
- naga: `naga/tests/naga/{wgsl_errors,validation}.rs`.
- GPU: `tests/tests/wgpu-gpu/mesh_shader/`, `draw_index.rs`, `primitive_index.rs`, `bind_groups.rs`.
- API: `tests/tests/wgpu-validation/api/{mesh_shader,experimental}.rs`.
- naga input: `unrestricted-pointer-parameters-task-payload.{wgsl,toml}`, for pointer parameters to the payload, in all four outputs. Step 2 deleted it, and
  step 3 rewrote it for the IR and WGSL. Steps 6 to 8 add the other outputs.
- #10355 adds `mesh_shader/task_payload_pointer.wgsl`, and #10800 adds tests of its own.

## 4. IR

### 4.1 Definitions

```rust
pub enum Interpolation {
    Perspective,
    Linear,
    Flat,
    PerVertex,
    /// The value belongs to a primitive and is not interpolated.
    /// Only for members of a mesh shader's primitive type, and fragment inputs.
    /// Can't be combined with a [`Sampling`].
    PerPrimitive,
}

pub enum Statement {
    // ...
    /// Dispatch a grid of mesh shader workgroups, and end the task shader.
    ///
    /// A terminator. Must be the last statement of a task entry point's body.
    EmitMeshTasks {
        /// Three uniform `u32` values.
        group_count: [Handle<Expression>; 3],
    },
    /// Set how many vertices and primitives the workgroup outputs.
    SetMeshOutputs {
        /// A uniform `u32`.
        vertex_count: Handle<Expression>,
        /// A uniform `u32`.
        primitive_count: Handle<Expression>,
    },
    /// Write an output vertex.
    SetMeshVertex {
        /// A `u32`.
        index: Handle<Expression>,
        /// A value of [`MeshStageInfo::vertex_output_type`].
        value: Handle<Expression>,
    },
    /// Write the attributes of an output primitive.
    SetMeshPrimitive {
        index: Handle<Expression>,
        /// A value of [`MeshStageInfo::primitive_output_type`].
        value: Handle<Expression>,
    },
    /// Write the vertex indices of an output primitive.
    SetMeshPrimitiveIndices {
        index: Handle<Expression>,
        /// `vec3<u32>`, `vec2<u32>` or `u32`, depending on the topology.
        value: Handle<Expression>,
    },
}

pub struct MeshStageInfo {
    pub topology: MeshOutputTopology,
    /// 0 while `max_vertices_override` is set.
    pub max_vertices: u32,
    /// A global expression, or `None` once overrides are resolved.
    pub max_vertices_override: Option<Handle<Expression>>,
    pub max_primitives: u32,
    pub max_primitives_override: Option<Handle<Expression>>,
    pub vertex_output_type: Handle<Type>,
    pub primitive_output_type: Option<Handle<Type>>,
}
```

`Binding::Location` loses `per_primitive`. Of the mesh built-ins only `CullPrimitive` stays, and `PrimitiveIndex` is used for
both the output and the fragment input. A `ShaderStage::Task` entry point has no result type any more.

### 4.2 Invariants

The validator checks all of these, so backends can rely on them. Backends must return an error, not panic, for a setter
outside an entry point.

1. `EmitMeshTasks` occurs exactly once in every task entry point, as the last statement of its body, and nowhere else.
2. `SetMeshOutputs` occurs exactly once in every mesh entry point, directly in its body, and nowhere else.
3. No setter and no call to a function that uses one comes before `SetMeshOutputs`.
4. The entry point has no `Return` before the call in 1 or 2. For task shaders, that means none at all.
5. All operands are expressions of the types above, evaluated before the statement.
6. All setters that an entry point reaches match its `V`, `P` and topology.
7. After overrides are resolved, both maximums are greater than 0 and both override fields are `None`.

After the shared pass (section 7), two more hold for a written module:

8. Setters only occur in entry points.
9. With `mesh_shader_output_checks`, every operand is in range.

### 4.3 Every match over statements

| Place                                                        | What it must do                                                                     |
| ------------------------------------------------------------ | ----------------------------------------------------------------------------------- |
| `valid/handles.rs` ~897 to 961                               | Check all operand handles                                                           |
| `valid/function.rs` ~1120                                    | Section 6.1 and 6.2                                                                 |
| `valid/analyzer.rs` ~975                                     | `add_ref` for every operand. `EmitMeshTasks` exits like `Return`. Record setter use |
| `valid/uniformity/{tags,walk}.rs` (#11056)                   | Section 6.3. `EmitMeshTasks` has no `NEXT` behavior                                 |
| `compact/statements.rs` ~185 and ~481                        | Trace and adjust all operands                                                       |
| `compact/reorder.rs` ~203 (#10355)                           | Same                                                                                |
| `inline/adjust.rs` (#10355)                                  | Adjust all operands. `EmitMeshTasks` can't occur in a callee                        |
| `inline/mod.rs` (#10355)                                     | Walks blocks with `_` arms, so nothing has to change                                |
| `proc/terminator.rs`                                         | `EmitMeshTasks` ends a block: don't add a `Return`                                  |
| `back/mod.rs` ~357, `is_terminator`                          | `EmitMeshTasks` is one                                                              |
| `back/pipeline_constants.rs` ~973                            | Adjust all operands                                                                 |
| `back/msl/hoist.rs` ~163                                     | No nested blocks                                                                    |
| `back/dot/mod.rs` ~94                                        | Names and edges                                                                     |
| `back/spv/block.rs` ~3940 to 4391, `hlsl` ~2537, `msl` ~4473 | Section 8                                                                           |
| `back/wgsl/writer.rs` ~847                                   | Write the built-in function                                                         |
| `back/glsl/writer.rs` ~2057                                  | Return an error                                                                     |
| `front/spv/mod.rs` ~1618                                     | Never produced: list with the others that have no blocks                            |

The compiler finds these, because the matches are exhaustive. Matches with a `_` arm need a search:
`grep -rn "Statement::" naga/src` and check every `_ =>` nearby.

**The same for `Interpolation::PerPrimitive`.** Today `per_primitive` is a flag next to an interpolation, so the places below have to be found by hand or
look at the flag. `grep -rn "Interpolation::\|I::\|per_primitive" naga/src wgpu-core/src` lists them.

| Place                                  | Found by the compiler                 | What it must do                                                                                                               |
| -------------------------------------- | ------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `back/msl/mod.rs` ~768, `from_binding` | No: `_ => unreachable!()` would panic | Return `Flat` for `PerPrimitive`. List the remaining combinations instead of `_`                                              |
| `valid/interface.rs` ~790 to 832       | No: `!=` and booleans                 | Per-primitive inputs need no other interpolation, and integers no `flat`                                                      |
| `valid/interface.rs` ~767 to 782       | No, but correct                       | `(_, Some(sampling))` rejects a sampling next to it                                                                           |
| `back/hlsl/conv.rs` ~228               | Yes                                   | `nointerpolation`                                                                                                             |
| `back/hlsl/writer.rs` ~684 to 732      | Through the removed field             | Remove `: primitive` (section 8.2)                                                                                            |
| `back/glsl/conv.rs` ~183               | Yes                                   | Return an error. The arm next to it is `unreachable!()`, so don't copy that                                                   |
| `back/spv/writer.rs` ~3479, ~3517      | Yes                                   | `PerPrimitiveEXT`, and `Flat` for integers (section 8.1). Only fragment inputs get it here                                    |
| `back/wgsl/writer.rs` ~640             | No, but correct                       | Writes any interpolation other than `perspective`                                                                             |
| `wgpu-core/src/validation.rs` ~1909    | No: compares interpolations first     | Check for `PerPrimitive` on one side only before that, or the error is `InterpolationMismatch` instead of `WrongPerPrimitive` |

`compact/mod.rs` must keep `vertex_output_type`, `primitive_output_type` and the override expressions of every entry point it
keeps, even if no setter uses them. It must also keep `u32`, `vec2<u32>` and `vec3<u32>`, if the module has
them. It doesn't add them: the pass inserts what it needs.

## 5. WGSL frontend

### 5.1 Parsing

In `front/wgsl/parse/mod.rs` ~1840 to 2190:

| Attribute               | Parsing                                                                                            |
| ----------------------- | -------------------------------------------------------------------------------------------------- |
| `@task`                 | As today                                                                                           |
| `@mesh(topology)`       | An identifier: `triangles`, `lines` or `points`. It is a context-dependent name, not a variable    |
| `@vertices(max, V)`     | An expression like in `@workgroup_size`, a comma, and a type like the type of a parameter          |
| `@primitives(max[, P])` | The same, with an optional second part. A trailing comma is allowed, as elsewhere in WGSL          |
| `@payload(name)`        | An identifier, added to the dependencies of the declaration, so that the variable is lowered first |

`ast::EntryPoint` gets `mesh: Option<MeshAttributes>`, with the topology, both expressions, both types and their spans.

`@interpolate(per_primitive)` is parsed in `conv::map_interpolation`, which already gets the list of enabled extensions
for `per_vertex`. A sampling next to it is rejected there too, while parsing `@interpolate`, and not in `BindingParser::finish`.

Without `enable wgpu_mesh_shader;`, each of these gives the usual error that names the extension to enable. The built-in
functions do too, so a missing `enable` isn't reported as an unknown identifier.

### 5.2 Lowering

In `front/wgsl/lower/mod.rs`, function lowering (~1563 to 1790):

1. Evaluate both maximums like a workgroup size, first as a constant and else as an override-expression. They have their own
   function, because the errors for 0 and for other types name the maximum. An override that isn't an `i32` or `u32` is an error here too.
2. Resolve `V` and `P` to types.
3. Fill in `MeshStageInfo`.
4. After the body, `ensure_block_returns` runs as today. It must not add a `Return` after `EmitMeshTasks`.

The built-in functions become statements, next to other functions without a result (`textureStore`, ~3932):

| Function              | Conversion of arguments                                                                                                                            |
| --------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| `emitMeshTasks`       | Three `u32`                                                                                                                                        |
| `setMeshOutputs`      | Two `u32`                                                                                                                                          |
| `setVertex`           | Index to `u32`. The value is concretized, and its type isn't checked here                                                                          |
| `setPrimitive`        | Same                                                                                                                                               |
| `setPrimitiveIndices` | Index to `u32`. An abstract value converts to `u32`, `vec2<u32>` or `vec3<u32>`, depending on its number of components. Any other type is an error |

The frontend doesn't know the entry point when it lowers a helper, so it can't check that a value matches `V`. That is the
validator's task.

### 5.3 Errors

Frontend errors (`front/wgsl/error.rs`), each with the span in parentheses:

| Case                                                        | Message                                                                                             |
| ----------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| `@mesh(quads)`                                              | unknown mesh topology `quads`; expected `triangles`, `lines` or `points` (the identifier)           |
| `@mesh` without `@vertices` or `@primitives`                | mesh shader entry points need a `@vertices` attribute (the function's name)                         |
| `@vertices`, `@primitives` or `@payload` on another stage   | the `@vertices` attribute is only allowed on mesh shader entry points (the attribute)               |
| `@task` without `@payload`                                  | task shader entry points need a `@payload` attribute (the function's name)                          |
| `@payload(x)`, where `x` isn't a payload variable           | `x` is not a variable in the `task_payload` address space (the identifier)                          |
| `@vertices(0, V)` or a negative constant                    | the maximum number of vertices must be greater than 0 (the expression)                              |
| `setVertex(-1i, ..)`                                        | the usual error for a wrong argument type, which names `u32` (the argument)                         |
| `@task` or `@mesh` without `@workgroup_size`                | mesh shader entry points need a `@workgroup_size` attribute (the function's name)                   |
| `@vertices(5000000000, V)`                                  | the maximum number of vertices doesn't fit in a `u32` (the expression)                              |
| `@vertices(1.5, V)`, or another type that isn't `i32`/`u32` | the maximum number of vertices must be a `u32` or `i32` (the expression)                            |
| `setPrimitiveIndices(0, vec3(0i))`                          | the usual error for a wrong argument type, which lists `vec3<u32>`, `vec2<u32>` and `u32`           |
| `@interpolate(per_primitive, center)`                       | `per_primitive` can't be combined with a sampling parameter (the parameter)                         |
| `@per_primitive`                                            | unknown attribute, with the note "use `@interpolate(per_primitive)`" (the attribute)                |
| A return type on a mesh or task shader                      | mesh shader entry points can't return a value; use `setVertex` and `setPrimitive` (the return type) |

## 6. Validation

Everything in this section also runs for IR that didn't come from WGSL. The frontend checks are only for better messages. For example, a task shader without
a payload gets the message of section 5.3 in WGSL, and `ExpectedTaskPayload` from the validator otherwise.

### 6.1 Placement

Runs in `validate_entry_point`. `FunctionInfo` has the setter use of every function by then (section 6.2), and functions
come before their callers in the arena.

```text
fn check_mesh(body):
    seen = false
    for statement in body:
        if statement is SetMeshOutputs:
            if seen: error DuplicateSetMeshOutputs
            seen = true
            continue
        if any nested statement is SetMeshOutputs: error SetMeshOutputsNotTopLevel
        if not seen:
            if statement is or contains Return:           error ReturnBeforeSetMeshOutputs
            if statement is or contains a setter,
               or a call to a function that uses setters: error SetterBeforeSetMeshOutputs
    if not seen: error MissingSetMeshOutputs

fn check_task(body):
    if last statement of body isn't EmitMeshTasks:
        error MissingEmitMeshTasks, or EmitMeshTasksNotLast if there is one anywhere
    for every other statement:
        if it is or contains EmitMeshTasks: error EmitMeshTasksNotLast
        if it is or contains Return:        error ReturnInTaskEntryPoint
```

A statement that never finishes before the call is accepted (section 1.3).

`Break` and `Continue` need no rule here. Both calls are at the top level, so a jump before them can only leave a `Switch` or `Loop` that ends before
them. The check of setter use (section 6.2) doesn't look at control flow at all, and the uniformity of the payload (section 6.3) uses the control
flow analysis of #11056.

"Missing" is checked before everything else, because the WGSL frontend adds a `Return` without a span to a body that doesn't end with a terminator. Otherwise a
task shader without the call would get the error for `return`.

`EmitMeshTasks` and `SetMeshOutputs` in `module.functions` is an error in `validate_function`, whether or not the function is
called.

All of this, and section 6.2, is in `naga/src/valid/mesh.rs`. Like every check of statements, it only runs with `ValidationFlags::BLOCKS`.

### 6.2 Types and setter use

`FunctionInfo` gets:

```rust
/// What the entry point of a function that uses mesh setters must look like.
pub struct MeshSetterUse {
    pub vertex_type: Option<Handle<Type>>,
    pub primitive_type: Option<Handle<Type>>,
    pub topology: Option<MeshOutputTopology>,
}
```

`validate_block` fills it in, and not the analyzer, because only the former has spans and checks the operands.

- For a setter: resolve the type of `value`. For a vertex or primitive it must be `TypeResolution::Handle` of a structure, so
  comparing handles is exact. For indices, map `vec3<u32>`, `vec2<u32>` and `u32` to a topology, or report an error. The index must be a
  `u32`.
- For a call: merge the use of the callee.
- Merging two different values is an error at the statement: "`setVertex`, called through `helper`, sets a vertex of type `A`, but an
  earlier statement in this function sets a vertex of type `B`". Such a function could never be called from a valid entry point.
  Report it even if nothing calls the function (Q14).
- In a mesh entry point, compare the result with `mesh_info`. In every other stage any setter use is an error.

Rules for the types, in `validate_mesh_output_type`:

- `V`: the rules for a vertex shader's result structure, with a `position`. `PointSize` is rejected (section 1.17).
- `P`: a structure where every member is a `Location` with `PerPrimitive`, or `CullPrimitive` (`bool`), or `PrimitiveIndex`
  (`u32`). At most one of each built-in.
- One bit set of locations for `V` and `P` together. A second use gives `BindingCollision` within one type, and `MeshOutputLocationCollision`, which points at both
  types, between them.
- `PerPrimitive` anywhere else, except for fragment inputs, is an error. A `sampling` next to it too.
- `MESH_SHADER_POINT_TOPOLOGY` is needed for points.
- `DrawIndex` in a mesh shader with a payload stays an error. `NumWorkGroups` is allowed (section 1.5).
- `ViewIndex` is an error in task shaders.

The payload:

- `validate_global_var` requires `CONSTRUCTIBLE` for `TaskPayload`, and also `COPY`. The first flag alone lets
  ray queries through. Cooperative matrices have both flags, but are rejected too, also inside arrays and structures: only compute shaders can use them.
- The existing check of `GlobalUse` (~1543 to 1605) already rejects writes in mesh shaders through helpers, and other payload
  variables than the entry point's own. Pointer parameters need care: a function that writes through a
  `ptr<task_payload>` must mark the variable that its caller passes. #10355 does
  this through `FunctionInfo::written_arguments`. The error is `TaskPayloadWriteInMeshShader`, with the statement that writes.
- `TaskPayloadTooSmall` goes away.

The limits don't belong here. naga has no limits, and wgpu-core knows the values only after overrides are resolved.

### 6.3 Uniformity

In #11056's module:

1. `tags.rs`, `statement_intrinsic`: `EmitMeshTasks` and `SetMeshOutputs` get their arguments as `uniform_operands` with
   `Triggers::UNNAMED`, which is always an error and can't be filtered. Add `Operation::EmitMeshTasks` and
   `Operation::SetMeshOutputs` for the message. Neither needs `call_site`, because the placement rules already guarantee
   uniform control flow. Setting it anyway is harmless and protects against mistakes.
2. `walk.rs`, `statement()` (~485): the setters evaluate their operands and have no requirements.
3. The stage-dependent payload:

```text
FunctionSummary gets
    payload_contents_required: Option<Requirement>
    result_depends_on_payload: bool
ParamDependency gets Payload                       // for pointer_out

In a regular function:
    create one node `payload`, like the node for the contents of a pointer parameter
    contents(p) = payload, if p's root is a TaskPayload variable or a pointer parameter to task_payload
    at the end, search from the "required" nodes as for parameters, and fill in the summary

In a call:
    connect the callee's payload requirement and dependency with the caller's node, as for a parameter

In an entry point:
    Task: contents(p) is a non-uniform source, with a new cause `TaskPayload`
    Mesh: contents(p) is None, which means uniform
```

A load is only uniform if the pointer is, too: `payload.counts[local_invocation_index]` stays non-uniform, since the index has its
own edge.

4. `entry_point_input_cause`: `DrawIndex` is uniform in task and mesh shaders (section 1.11).

The older analysis in `valid/analyzer.rs` (~693) treats payload loads as uniform. It decides about derivatives, which these
stages don't have, and about `NonUniform` decorations for binding arrays, which matter: a task shader that
indexes a binding array with a payload value needs one. Treat the payload as non-uniform there, for both stages. In mesh shaders
that is stricter than needed: the shader then needs the capability for non-uniform indexing. Fixing
that means running that analysis per stage too, which isn't worth it for the prototype.

As built in step 5, with what the design above left open:

- The error names the argument and the cause. For a member of an input structure it says that `X` "makes every member of its structure non-uniform", and suggests
  separate parameters (section 1.11).
- If a requirement on the payload comes from a helper, the error in the task shader is "The task payload must be uniform for ..".
- These cases counted as uniform before, and a wrong answer is undefined behavior here, so they no longer do. This only applies to modules with a task or mesh shader
  (`has_mesh_stages`), so that no other shader can start to fail:
  - calls with several pointers to one variable, or to parts of it, that the function writes to. That includes two different members, as in `f(&s.a, &s.b)`,
    and the error says so. WGSL forbids them, but naga has no alias analysis, and the summary of the function doesn't
    hold for them. The result, and every variable that the function can write to through any pointer, are non-uniform. If the function requires anything to
    be uniform, such as the control flow at a barrier, the call is an error;
  - what a function requires of the contents of a pointer parameter. WGSL's rules check them after the call, but the function may read them before it overwrites
    them. Both must be uniform;
  - code after a loop without a `break`, which the analysis skipped;
  - `RayQueryGetCurrentTMax`;
  - values from code that never runs.

As the WGSL rules say, `arrayLength` of a `read_write` buffer is non-uniform, so `setMeshOutputs(arrayLength(&rw), 1)` is an error. It works for a `read` buffer.

If the uniformity flag is off, which needs `create_shader_module_trusted`, the arguments may differ between invocations. The user is then
responsible, as for every other use of that flag.

### 6.4 What frontends can't be trusted with

A list for the tests: each needs a module built in code, because WGSL can't express it.

- `EmitMeshTasks` in a function, or followed by a `Return`
- Setter operands of wrong types, handles out of range, and operands that no `Emit` covers
- A `mesh_info` whose types aren't structures
- Maximums of 0, with and without an override
- `PerPrimitive` in a vertex output, or with a sampling
- `PointSize` in `V`
- A setter in a fragment shader

### 6.5 The check of `view_index`

**Chosen for now.** New file `naga/src/valid/view_dependence.rs`, about 500 lines, plus about 60 for errors and calls. It checks the rules in spec
3.6 for each mesh entry point that has a `ViewIndex` input, after the functions are validated.

The uniformity analysis of #11056 can't be reused. It has one kind of source, so it can't tell "depends on the view" from "differs between
invocations". It ignores stores to workgroup and private variables, and `workgroupUniformLoad` is always uniform there. It still helps,
because it already rejects a direct use of `view_index` in `setMeshOutputs`.

```text
nodes, for the entry point and every function it reaches:
    exprs, locals, params, pointees of pointer params, results, control at entry
    globals: private and workgroup variables

dep(e)    = e is in exprs
root(p)   = the local, the private or workgroup variable, or the pointee of a pointer param that p points into.
            None for uniform, storage, immediate, task_payload and handle variables
op(xs, p) = any operand in xs is dependent, or dep(p), or the control flow is
write(xs, p):  if op(xs, p), root(p) becomes dependent
read(xs, p) =  any operand in xs is dependent, or dep(p), or root(p) is dependent

apply the two tables below to each function once, as edges of a graph, and search it once from `view_index`

then check, with an error that names the rule and the source span:
    SetMeshOutputs arguments; setter indices; SetMeshPrimitiveIndices value and control flow;
    Access with a dependent index, unless its base is a pointer into uniform, storage, immediate or handle memory, or a value in constant memory
```

A single search finds the same values as repeating the tables until nothing changes, but takes linear time, also for nested loops and long call chains. It also gives
the path from `view_index` to the operand, which the error shows.

`write` and `read` are the only two functions that touch variables. Every statement that writes through a pointer calls the first with **all** its operands, and
every expression that reads through a pointer calls the second. Both matches are exhaustive, without a `_` arm, so that a new variant in the IR doesn't
compile until somebody has decided. The same goes for the matches over `RayQueryFunction`, `AtomicFunction`, `GatherMode`, `SampleLevel`, `ImageQuery`,
`RayPipelineFunction`, `HitObjectFunction` and `AddressSpace`.

Expressions, all 37 variants of `naga/src/ir/mod.rs` at a0c9d51b7:

| Expression                                                                                                                  | Dependent if                                                                                                                                                                                              |
| --------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Literal`, `Constant`, `Override`, `ZeroValue`                                                                              | Never                                                                                                                                                                                                     |
| `Compose`, `Splat`, `Swizzle`, `Unary`, `Binary`, `Select`, `Relational`, `Math`, `As`, `Bitcast`, `CooperativeMultiplyAdd` | An operand is                                                                                                                                                                                             |
| `Derivative`                                                                                                                | An operand is. Only in fragment shaders                                                                                                                                                                   |
| `Access`                                                                                                                    | The base or the index is. This is also where rule 4 is checked                                                                                                                                            |
| `AccessIndex`                                                                                                               | The base is. For a structure argument of the entry point: that member is `view_index`                                                                                                                     |
| `FunctionArgument`                                                                                                          | It is `view_index`, or a structure that contains it (only `AccessIndex` looks at single members), or a caller passes a dependent value. For a pointer, this is about the pointer. Its pointee is separate |
| `GlobalVariable`, `LocalVariable`                                                                                           | Never. These are pointers or handles. What they hold is tracked by `root`                                                                                                                                 |
| `Load`                                                                                                                      | `read([], pointer)`                                                                                                                                                                                       |
| `ImageSample`                                                                                                               | Any operand is: image, sampler, coordinate, array index, offset, depth reference, and the values in `SampleLevel`                                                                                         |
| `ImageLoad`                                                                                                                 | Any operand is: image, coordinate, array index, sample, level                                                                                                                                             |
| `ImageQuery`                                                                                                                | The image is, or the level of `Size`                                                                                                                                                                      |
| `ArrayLength`                                                                                                               | The pointer is                                                                                                                                                                                            |
| `CallResult`                                                                                                                | The function's result is                                                                                                                                                                                  |
| `AtomicResult`, `WorkGroupUniformLoadResult`, `RayQueryProceedResult`, `SubgroupBallotResult`, `SubgroupOperationResult`    | The statement that makes it says so                                                                                                                                                                       |
| `RayQueryGetIntersection`, `RayQueryGetCurrentTMax`, `RayQueryVertexPositions`                                              | `read([], query)`                                                                                                                                                                                         |
| `HitObjectQuery`                                                                                                            | `read([], hit_object)`. Only in ray tracing pipelines                                                                                                                                                     |
| `CooperativeLoad`                                                                                                           | `read([data.stride], data.pointer)`. Only in compute shaders                                                                                                                                              |

Statements, all of them, with the five new ones:

| Statement                                                                                                              | What it does                                                                                                                                                                                                                             |
| ---------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Emit`                                                                                                                 | Evaluates the expressions in its range                                                                                                                                                                                                   |
| `Block`                                                                                                                | Walks the block with the same control flow                                                                                                                                                                                               |
| `If`, `Switch`, `Loop`                                                                                                 | Control flow inside is dependent if the condition, the selector or `break_if` is. For a `Loop` that includes `continuing`                                                                                                                |
| `Break`, in dependent control flow                                                                                     | The whole innermost `Switch` or `Loop` around it is dependent                                                                                                                                                                            |
| `Continue`, in dependent control flow                                                                                  | The whole innermost `Loop` around it is, with any `Switch` in between                                                                                                                                                                    |
| `Return`                                                                                                               | The function's result is dependent if the value or the control flow is. In dependent control flow, also the whole of every `Switch` and `Loop` around it, and what comes after it. The other branch of an `if` isn't affected            |
| `Kill`                                                                                                                 | Like `Return` without a value. Only in fragment shaders                                                                                                                                                                                  |
| `ControlBarrier`, `MemoryBarrier`                                                                                      | Nothing                                                                                                                                                                                                                                  |
| `Store`                                                                                                                | `write([value], pointer)`                                                                                                                                                                                                                |
| `Atomic`                                                                                                               | `write([value, compare], pointer)`, where `compare` comes from `Exchange`. The result is dependent if `op([value, compare], pointer)` or `root(pointer)` is                                                                              |
| `ImageStore`, `ImageAtomic`                                                                                            | Nothing. Storage textures aren't tracked, like storage buffers, and `ImageAtomic` has no result                                                                                                                                          |
| `WorkGroupUniformLoad`                                                                                                 | The result is dependent if `read([], pointer)` or the control flow is                                                                                                                                                                    |
| `Call`                                                                                                                 | See below                                                                                                                                                                                                                                |
| `RayQuery`, for all of `Initialize`, `Proceed`, `GenerateIntersection`, `ConfirmIntersection`, `Terminate` and `Begin` | `write(xs, query)`, where `xs` are `acceleration_structure` and `descriptor`, or `hit_t`, or nothing. The result of `Proceed` is dependent if `root(query)`, the pointer or the control flow is                                          |
| `RayPipelineFunction`: `TraceRay`                                                                                      | `write([acceleration_structure, descriptor], payload)`. Only in ray tracing pipelines, like the next two rows                                                                                                                            |
| `RayPipelineFunction`: `ReorderThread`                                                                                 | Nothing                                                                                                                                                                                                                                  |
| `HitObject`                                                                                                            | `write(xs, hit_object)`, where `xs` are all operands of the function, and `read([], query)` for `RecordFromQuery`. `TraceRay` and `ExecuteShader` also do `write(xs + [hit_object], payload)`, with `read([], hit_object)` as an operand |
| `SubgroupBallot`, `SubgroupGather`, `SubgroupCollectiveOperation`, `SubgroupBallotFindBit`                             | The result is dependent if the argument or predicate, the index in `GatherMode`, or the control flow is                                                                                                                                  |
| `CooperativeStore`                                                                                                     | `write([target, data.stride], data.pointer)`. Only in compute shaders                                                                                                                                                                    |
| `DebugPrintf`                                                                                                          | Nothing                                                                                                                                                                                                                                  |
| `EmitMeshTasks`                                                                                                        | Can't occur, since the check only looks at mesh shaders                                                                                                                                                                                  |
| `SetMeshOutputs`, `SetMeshVertex`, `SetMeshPrimitive`, `SetMeshPrimitiveIndices`                                       | Write no variables. They are checked at the end                                                                                                                                                                                          |

For a `Call`:

- A dependent argument makes the parameter dependent, and dependent control flow makes the callee's control flow dependent at entry.
- For a pointer argument, the pointee of the parameter and `root(argument)` are kept the same, in both directions. So a write in the callee marks the caller's
  variable, and the callee sees what the caller wrote. If the pointer itself is dependent, a write through it marks the root, as everywhere.
- The callee marks private and workgroup variables directly.
- The result is dependent if the callee's result or the control flow at the call is.

Variants that can't occur in a mesh shader are handled anyway. It costs nothing, and the check then doesn't depend on other parts of the validator.

- A `Break` belongs to the innermost `Switch` or `Loop`, but a `Continue` always to a `Loop`. Keep a stack of both while walking, with the kind of each.
  "The whole" means all its blocks, also what comes before the jump, and the `continuing` block. For a `Switch`, only the part after the jump
  would be needed, but the whole is simpler. After the `Switch`, control flow is the same for all views again.
- A variable that is written where control flow is dependent becomes dependent, so an index or a count that is computed after the `Switch` from
  such a variable is found as well (V06).
- Rule 4 rejects `payload.x[view]` and allows `immediates.x[view]`. **Chosen for now**, like the rest.
- For rule 4, a value is in constant memory if its expression only consists of literals, constants, zero values, `Compose` and `Splat`, or if it is an `Access` or `AccessIndex` whose
  base is in constant memory, whatever the index is. So `OFFSETS[i][view]` is allowed. This is about where the value lives, not about whether it is known: the result of `OFFSETS[view]` still
  depends on the view, through the rule for `Access`, and can't be a primitive index. The IR doesn't tell a `let` with
  a constant from the constant itself.
- Treat each function once, for all its callers together. A helper called with and without `view_index` is then judged by the worst
  call. Accept that in the prototype.
- Look at structure arguments member by member. An input structure with `view_index` and `local_invocation_index` is common, and
  treating it as a whole would reject valid shaders. This only works for `in.member` in the entry point. A structure that is stored in a variable or
  passed to a helper counts as a whole.
- An override isn't in constant memory for rule 4, and neither is a value that is composed from one.
- Skip the check when passes validate the module again, for the same reason as in section 1.8. Use the same flag as the uniformity analysis. If
  it's off, which needs `create_shader_module_trusted`, the user is responsible.

The shared pass needs no change. Its checks and zeroing only use the counts, `local_invocation_index` and setter indices, and none of those can
depend on the view. Inlining puts helper variables in the `function` address space, which rule 4 covers anyway.

## 7. Shared pass

### 7.1 Interface

New file `naga/src/back/passes/mesh_output.rs`, called from `passes::run`:

```rust
pub(crate) struct Passes {
    pub compact: bool,
    pub inline: InlineStrategy,
    /// Prepare mesh shader outputs. `None` for backends without mesh shaders.
    pub mesh_output: Option<MeshOutputOptions>,
}

pub struct MeshOutputOptions {
    /// Clamp counts and vertex indices, and check output indices.
    pub checks: bool,
    pub zero_init: bool,
}
```

The options of the SPIR-V, HLSL and MSL backends get `mesh_output: MeshOutputOptions`, with both on by default. wgpu-hal
sets them from `ShaderRuntimeChecks`. With both off, the pass only inlines.

`PassError` gets a `MeshOutputError`, for a maximum or workgroup size that still comes from an override, sizes that overflow (section 7.4), and an entry point without
`SetMeshOutputs`, which is only possible if the module was validated without `ValidationFlags::BLOCKS`. An unresolved maximum and a missing `SetMeshOutputs` are errors with both
flags off too, because the backends rely on them.

### 7.2 Order

1. **Inlining**, once for both reasons: what the backend can't express, and every function with a non-empty `MeshSetterUse`. The
   `Checker` in `inline/mod.rs` gets a second condition. `MeshSetterUse` already includes callees, so a chain
   `ms_main -> a -> b -> setVertex` is inlined completely. It must apply with `InlineStrategy::Never` too, which needs more than a
   condition: `Checker::new` returned `None` for `Never`, and got only the module. The runner now passes it the `ModuleInfo`, which has `MeshSetterUse`, and
   it returns `None` only if no function has a setter either. HLSL's condition for payloads (section 8.2) goes into `function_needs_inline`. The public
   functions of `naga::inline` have no `ModuleInfo` and don't inline setters. The backends do it later anyway. A `ModuleInfo` from a validation without `ValidationFlags::BLOCKS`
   doesn't record setters, so the runner returns an error if anything but a mesh entry point still has one at the end. It looks at the function bodies for that, not at the
   `ModuleInfo`: if no pass changed the module, that is still the caller's own, which may have nothing recorded.
2. **Mesh outputs**, for every mesh entry point.
3. Later passes, such as workgroup zero-initialization or a uniform layout pass.
4. **Compaction and validation**, once at the end, in `finish`. Without the uniformity flag (section 1.8).

Overrides are resolved before `passes::run`, so the maximums are numbers. If one isn't, return an error.

Entry points that share helpers need nothing special: every entry point gets its own copy. Helpers that no other
function calls any more are dropped, as #10355 does for its own inlining.

### 7.3 Storing the counts

No variable is needed. `SetMeshOutputs` is directly in the body of the entry point, so expressions that are emitted before it are
visible in everything that follows, including nested blocks. After inlining, all setters are in that function. `nv` and `np` are
therefore plain expression handles.

That has two advantages over a local variable: drivers and later analyses see immutable values, and nothing can overwrite
them. Never use a `private` variable: the uniformity analysis treats those as non-uniform.

### 7.4 Algorithm

```text
for ep in mesh entry points:
    split ep.body at SetMeshOutputs { v, p } into before and after

    emit before
    if checks:
        v1 = Math(Min, v, max_vertices)
        p1 = Math(Min, p, max_primitives)
        none = (v1 == 0) || (p1 == 0)      // BinaryOperator::LogicalOr
        nv = Select(none, 0, v1)
        np = Select(none, 0, p1)
    else:
        nv = v;  np = p
    push SetMeshOutputs { nv, np }

    if zero_init:
        i_wg = local invocation index        // see below
        write_loop(i_wg, nv, |i| SetMeshVertex { i, ZeroValue(V) })
        write_loop(i_wg, np, |i| {
            SetMeshPrimitiveIndices { i, ZeroValue(index type) }
            if P: SetMeshPrimitive { i, ZeroValue(P) }
        })
        push ControlBarrier(WORK_GROUP)

    if checks:
        last = nv - 1
        rewrite every setter in after, in all nested blocks:
            SetMeshVertex { i, value }           -> If (i < nv) { the same }
            SetMeshPrimitive { i, value }        -> If (i < np) { the same }
            SetMeshPrimitiveIndices { i, value } -> If (i < np) {
                                                        SetMeshPrimitiveIndices { i, Min(value, splat(last)) }
                                                    }
    emit after

fn write_loop(start, count, body):
    if max_count <= workgroup size:
        If (start < count) { body(start) }
    else:
        var i = start                     // a local variable, set explicitly
        Loop {
            If !(i < count) { Break }
            body(i)
            continuing { i = i + workgroup_size }
        }
```

Details:

- `last` wraps if `nv` is 0, but then `np` is 0 too and no index is written. Compute it once, after `SetMeshOutputs`. With
  `checks` off it isn't needed.
- `i + workgroup_size` can't wrap: the maximums are limited to 256 by wgpu-core. Users of naga alone could pass larger
  ones, so with zero-initialization on, return an error if `max + workgroup_size` doesn't fit in a `u32`. The product of the workgroup size's dimensions can overflow too:
  naga allows 16384 for each. An unresolved override in the workgroup size is an error as well, because the loops would take wrong steps.
- With zero-initialization on and `checks` off, the counts may be above the maximum. Use `Min(count, max)` in `write_loop` in
  that case, for the `Loop` and also for the `If (start < count)`: a workgroup can be larger than the maximum. The two flags must be safe
  one at a time.
- The checks go around the statement only. `value` was evaluated before, in the order the shader asked for.
- The local invocation index: use the entry point's own argument or structure member if it has one, because two arguments with the
  same built-in are invalid. Else add an argument. #11046 has this code (section 2.3).
- `Emitting` creates the expressions in the right `Emit` ranges. New expressions come after old ones in the arena but are used
  earlier. The runner's `try_compact` sorts them.
- Don't name `nv` and `np` through `named_expressions` if nothing uses them, because named expressions count as used.

### 7.5 Interplay

- **Loop bounding**: a zero-initialization loop is an ordinary `Statement::Loop`, so backends add a counter to it if
  `force_loop_bounding` is on. It is only a small cost. Leave it, and measure it in step 13.
- **Index bounds checks**: setters aren't pointer accesses, so the policies don't apply to them. The values are ordinary
  expressions, and their checks stay as they are.
- **Return**: a user's `return` after `SetMeshOutputs` ends the invocation. The counts and the zeroing are already done, and
  there is nothing left to do at the end. No wrapper is needed.
- **Setters in loops of a helper**: #10355 turns `return` into a `break` from a `switch` with one case. A `continue` in the caller's
  loop then crosses that `switch`, which HLSL needs its forwarding for (`back/continue_forward.rs`). The inliner handles that already.
- **Multiview**: nothing changes for the backends (section 6.5). But an inlined module can fail the check of `view_index`, although the shader was valid: an early `return` in a helper becomes
  a `break` out of a `switch`, and all of a `switch` that is left in control flow that depends on the view counts as dependent, also a setter before the `break`. `finish` skips the check, because it
  doesn't set `CONTROL_FLOW_UNIFORMITY`. Never turn it on there.
- **Flags off**: `nv` and `np` are the shader's own values.

| `checks` | `zero_init` | What the pass does                                                  |
| -------- | ----------- | ------------------------------------------------------------------- |
| on       | on          | Everything above                                                    |
| on       | off         | Clamps and branches. No loops, no barrier                           |
| off      | on          | Loops up to `min(count, max)`, barrier. The counts stay as they are |
| off      | off         | Only inlining                                                       |

### 7.6 Removing checks and zeroing, later

For step 14. Only prove simple cases.

**Checks of the output index.** The check compares with `nv` for `setVertex`, and with `np` for the other two setters. It can go if:

- the index and both original counts are constants, both counts are above 0, and the index is below the clamped count; or
- the setter is in the usual loop `for (var i = local_invocation_index; i < end; i += workgroup_size)`, where `end` is the handle of the final `nv` or `np` itself.

A comparison with the original count `n` proves nothing by itself, not even if `n` is known to be at most the maximum. The other count matters too: after `setMeshOutputs(64, 0)`,
both `nv` and `np` are 0, so a loop up to 64 would write out of bounds. If the shader's loop uses `n`, there are two ways:

- Replace `n` by `nv` or `np` in the loop's condition. That is only allowed if the loop has no other effects than setters that use the same count, it contains no `return`,
  and `i` isn't read after the loop. A `return` in an iteration that no longer runs would let the code after the loop run.
- Prove that `n` is at most the maximum and that the other count can't be 0, for example because it is a constant above 0. Then `n` equals the final count.

**The loop.** All of this must hold:

- `i` is a local variable that is written exactly twice: by the initialization before the loop, and by the increment in `continuing`. No pointer to it
  is passed to a function.
- The setter is in the loop's body, not in `continuing`, where `i` may already be incremented.
- The setter's index is a load of `i` itself, not a value computed from it. The load is evaluated in the same body, after the condition. A `let k = i;` from before the loop
  is also a load of `i`, but has an old value.
- The condition is checked at the start of each iteration, before any setter.

**Zeroing** is decided for each output array on its own: the vertices, the primitive indices, and, if there is a `P`, the primitive data. An array needs no zeroing
if a loop as above writes it completely:

- The loop starts at `local_invocation_index`, and the step is exactly the workgroup size.
- It is at the top level of the entry point, and has no `break`, `continue` or `return` except its own condition.
- The setter is called unconditionally, directly in the loop's body, not in an `If` or a `Switch`. The inliner puts a helper that returns early into a `Switch`,
  and a `break` there can skip the setter.
- It directly follows `SetMeshOutputs`. Between the two, there may only be `Emit`, stores to `function` variables, and other loops that meet all of these conditions. So
  a loop over the vertices followed by one over the primitives works, and a barrier, a call, a `return` or another setter in between doesn't.

A proven `setPrimitiveIndices` loop says nothing about `setPrimitive`, and the other way round. The zeroing of every array that isn't proven stays, and as long as any
is left, the barrier stays too. Only if all arrays are proven do both go.

Even then, HLSL needs the store that never runs (section 1.2). Its backend always writes it.

### 7.7 Measured speed, and the cost of the checks and the zeroing

From step 8b. **The limits**: one M3 with macOS 26.5.1, only GPU time, and shaders whose extra work is only integer math. Other GPUs, and work that overlaps differently with
the checks, may give other results. The benchmark is `Mesh Shader` in `benches`, and trunk is a0c9d51b7 with the same shaders in its old syntax. The scripts, the patches for trunk and the summaries aren't in the repository.

Times are medians in ns per meshlet, and a draw has 8192 meshlets. "Size" is the workgroup size.

**Compared with trunk**, in two ways, with 228 samples per variant from 12 groups of processes, each with its own order:

- **Everything off**: no zeroing, no mesh output checks, bounds checks, loop bounding or division checks in either version.
- **Everything on**: the new design with its defaults, and trunk with its defaults and #11046 (section 2.3, a53e6d5b0). That spreads the zeroing of workgroup variables over all invocations, also for the output variable of trunk's mesh shaders. The new design checks more here, because trunk's MSL never clamps vertex indices.

| Scene                       | Size | Off: new | Off: trunk | Difference (range)       | On: new | On: trunk with #11046 | Difference (range)       | On: plain trunk |
| --------------------------- | ---- | -------- | ---------- | ------------------------ | ------- | --------------------- | ------------------------ | --------------- |
| `culled`                    | 64   | 60.9     | 60.9       | +0.1 % (-2.2 to +4.8)    | 61.0    | 60.9                  | +0.1 % (-2.0 to +4.8)    | 100.2           |
|                             | 128  | 61.0     | 60.9       | +0.1 % (-1.1 to +4.5)    | 61.0    | 60.9                  | +0.3 % (-2.2 to +2.4)    | 97.2            |
| `culled, own data`          | 64   | 62.8     | 86.5       | -27.7 % (-29.7 to -24.3) | 62.9    | 90.9                  | -30.7 % (-32.8 to -25.7) | 126.7           |
|                             | 128  | 62.4     | 70.0       | -11.7 % (-13.2 to -9.4)  | 62.8    | 71.3                  | -11.5 % (-17.0 to -10.3) | 116.7           |
| `visible, own data`         | 64   | 150.1    | 154.5      | -2.4 % (-7.6 to +0.1)    | 150.4   | 157.4                 | -4.1 % (-7.9 to -3.2)    | 196.2           |
|                             | 128  | 150.2    | 150.7      | +0.1 % (-7.6 to +1.7)    | 150.7   | 150.7                 | +0.5 % (-7.8 to +1.8)    | 185.2           |
| `typical, 64 steps`         | 64   | 67.8     | 90.1       | -24.8 % (-25.6 to -24.2) | 127.3   | 155.3                 | -18.1 % (-18.8 to -17.5) | 191.3           |
|                             | 128  | 72.2     | 83.7       | -13.7 % (-13.8 to -13.6) | 127.5   | 130.8                 | -2.4 % (-2.6 to -2.4)    | 148.0           |
| `many primitives, 0 steps`  | 64   | 256.8    | 293.2      | -13.0 % (-16.4 to -7.7)  | 286.3   | 328.7                 | -13.3 % (-16.1 to -9.6)  | about 34000     |
|                             | 128  | 261.8    | 271.0      | -3.7 % (-8.9 to -0.8)    | 279.2   | 289.6                 | -3.6 % (-4.6 to -1.6)    | about 34000     |
| `many primitives, 64 steps` | 64   | 473.8    | 522.2      | -9.3 % (-10.9 to -8.1)   | 691.1   | 749.2                 | -7.7 % (-10.7 to -7.2)   | not measured    |
|                             | 128  | 340.5    | 377.4      | -9.1 % (-11.9 to -5.1)   | 468.4   | 509.7                 | -8.1 % (-11.7 to -6.0)   | not measured    |
| `many vertices, 0 steps`    | 64   | 176.6    | 453.4      | -61.2 % (-61.8 to -60.8) | 191.3   | 511.9                 | -63.2 % (-63.6 to -62.4) | about 66500     |
|                             | 128  | 176.1    | 400.5      | -56.2 % (-58.2 to -55.9) | 180.5   | 441.6                 | -59.4 % (-60.1 to -58.9) | about 66500     |
| `many vertices, 64 steps`   | 64   | 295.7    | 925.5      | -67.9 % (-68.4 to -67.3) | 460.4   | 1376.2                | -66.1 % (-66.8 to -65.6) | not measured    |
|                             | 128  | 215.6    | 637.8      | -66.2 % (-66.7 to -65.3) | 298.3   | 870.0                 | -65.7 % (-66.0 to -65.1) | not measured    |

A negative difference means that the new design is faster. The ranges are those of the 12 groups. The same vertex shader in the three builds differs by at most 0.2 % in the median, but by up to 6 % in single groups. So **these differences are within noise**: `culled` in both comparisons, where all versions
reach the triangle limit, `visible, own data` with 128 invocations in both, and with 64 invocations when everything is off.

- **Real meshlets**: 12 to 31 % less time in `culled, own data`, and 4 % less in `visible, own data` with 64 invocations when everything is on.
- **`typical`**: 14 to 25 % less with everything off, and 2 to 18 % less with everything on.
- **`many primitives`**: 4 to 13 % less in both. **`many vertices`**: 56 to 68 % less in both.
- **#11046 alone** makes trunk's defaults 12 to 39 % faster in the first four scenes. In `many primitives` and `many vertices` it is about 100 times faster or more, because plain trunk zeroes about 25 KB with one invocation there. Plain trunk was measured on a single row of 128 meshlets for these, so its times are approximate.

**Where the difference comes from.** With everything off, what is left is how the outputs are written: trunk collects them in a workgroup variable, waits at a barrier and copies them, and the new design writes them directly. Trunk also still clamps the two counts. Which part costs the most wasn't measured. The new design also writes `max_total_threads_per_threadgroup` for mesh shaders, which
trunk only does for compute shaders. Adding only that to trunk has no clear effect: 31 of 32 medians are within 1.2 %. The other is -3.4 % (-5.5 to -0.5 %), for trunk with #11046 in `many primitives, 64 steps` with 128 invocations, and isn't explained.

**Compared with a vertex shader** that draws the same triangles, the new design with all checks takes 2 to 3 % more time in the two culled scenes, and 7 to 8 % more in `visible, own data`.

**Loop bounding is probably expensive on Metal**, and that isn't specific to mesh shaders. In the scenes with 64 steps, turning off bounds checks, loop bounding and division checks as well as the mesh output flags takes another 20 to 45 % off the time of the new design. The most is in `typical` with 64 invocations, from 122 to 68 ns. Without extra steps it changes less than 1 %.
The cause is most likely the bounding of the loop that repeats the steps. In the MSL of these shaders, turning the three off only removes loop bounding and division checks. Without extra steps, the same loops and divisions are there and only the number of steps differs. The bounding adds a comparison and a 64-bit counter to each step, which itself is only a multiplication and an XOR, and may keep the compiler from unrolling the loop.
Loop bounding wasn't measured alone. It also means that with everything on, much of the "extra work" is probably this bounding.

**The mesh output checks and the zeroing.** This table is from an earlier measurement, with 240 samples per variant from 12 pairs of processes. All processes of a build used the same orders there. The costs are the medians of
differences within a process, so they aren't exactly the differences of the times, and the two costs don't add up exactly to "both". The later measurement only repeated "both". It agrees, except that `many primitives, 0 steps` has 14.1 and 9.3 % there.

| Scene                       | Size | New design | Cost of checks | Cost of zeroing | Cost of both     |
| --------------------------- | ---- | ---------- | -------------- | --------------- | ---------------- |
| `culled`                    | 64   | 61.0       | 0.1            | 0.0             | 0.0 (0.0 %)      |
|                             | 128  | 61.0       | 0.1            | 0.1             | 0.1 (0.1 %)      |
| `culled, own data`          | 64   | 61.3       | 0.0            | 0.1             | 0.1 (0.2 %)      |
|                             | 128  | 61.2       | 0.1            | 0.1             | 0.1 (0.2 %)      |
| `visible, own data`         | 64   | 142.2      | 0.2            | 0.7             | 0.8 (0.5 %)      |
|                             | 128  | 142.3      | 0.0            | 0.5             | 0.7 (0.5 %)      |
| `typical, 64 steps`         | 64   | 127.3      | 2.5            | 4.5             | 5.3 (4.3 %)      |
|                             | 128  | 127.6      | 1.1            | 2.2             | 3.2 (2.6 %)      |
| `many primitives, 0 steps`  | 64   | 283.5      | 8.2            | 37.3            | 40.1 (16.5 %)    |
|                             | 128  | 275.9      | 5.4            | 31.1            | 32.1 (13.2 %)    |
| `many primitives, 64 steps` | 64   | 671.3      | 10.0           | 24.7            | 32.3 (5.1 %)     |
|                             | 128  | 453.2      | 7.2            | 23.8            | 31.8 (7.6 %)     |
| `many vertices, 0 steps`    | 64   | 191.0      | 3.2            | 10.6            | 13.6 (7.7 %)     |
|                             | 128  | 180.4      | 2.0            | 5.5             | 6.2 (3.6 %)      |
| `many vertices, 64 steps`   | 64   | 458.4      | 14.4           | 31.0            | -38.0, see below |
|                             | 128  | 297.8      | 7.2            | 17.7            | 13.8 (4.8 %)     |

**What limits each scene.** The first three have meshlets of 64/124 that read their data. Their shader isn't the limit. For the two culled ones it is the number of triangles, about 2 billion per second. The variants of the new
design take the same time, fewer triangles take less, and in probes about 16 extra steps of calculation for each vertex and primitive cost nothing. So these scenes show what such a user pays, and not what the
checks cost in the shader. The other scenes compute their output, and repeat a small calculation ("steps") for each vertex or primitive. If the shader is the limit, each step takes as long as the one before:

- `typical` and `many primitives` count as limited by the shader from 64 steps on. The time per step was about the same from 64 to 128 steps, and in a probe up to 192.
- With 0 steps, `many primitives` and `many vertices` are only partly limited by it.
- `many vertices` with 64 steps doesn't count. With both flags off, a step takes 5.0 ns up to 64 and 3.4 ns from 64 to 128 for workgroups of 64, and 1.7 and 2.3 ns for workgroups of 128.

**Compared with "a few percent"**, the threshold of step 8b:

- **Real meshlets of 64/124** stay far below it, with at most 0.5 %.
- **`typical`** is around it, with 2.6 and 4.3 %. The cost in ns is what counts here, because the percentage depends on the 64 steps that the benchmark adds. If a shader is only just the limit, the same 5.3 ns would be up to 9 % of 61 ns. That is a calculation, not a measurement.
- **Large outputs per primitive** (256 primitives with 5 locations) are above it, with 13 to 17 % without extra work and 5 to 8 % with it. Many vertices cost 4 to 8 % without extra work.

**Zeroing costs more than the checks** in every scene that computes its output, so step 14 should look at it first. For `many primitives` without extra work it is nearly all of the cost. In `culled` it is the other way around, but both are at most 0.2 % there.

One part may be simple: if there are more elements than invocations, the pass zeroes them in a loop, and the backend adds loop bounding to it, although it always ends. With 124 primitives that happens with 64 invocations, but not with 128, where it is a plain `if`.
**What leaving out this bounding would save isn't known.** Zeroing in `typical` costs twice as much with 64 invocations as with 128 (4.5 and 2.2 ns), but so do the checks (2.5 and 1.1 ns), which have nothing to do with that loop.

**Not explained**: in `many vertices, 64 steps` with 64 invocations, turning off both flags makes the shader 38 ns slower, although turning off either one makes it faster.

- Both measurements show it in all 12 processes, so the order isn't the reason. The other checks were on. With everything off the shader takes 296 ns, but there it wasn't measured with the flags on.
- The MSL doesn't explain it. Compared with only zeroing turned off, it only lacks the clamps, the comparisons and the `min` of the indices.
- In a probe, a separate build with the same shader, most samples were between 430 and 452 ns, where both measurements have 496 to 499.
- Trunk has something similar in the same scene: with the zeroing of #11046 it is 7 % faster than without any zeroing.
- So the cause is after naga, in Metal's compiler or in how the GPU runs it. Which one isn't known. Don't use this case for the cost of both flags.

## 8. Backends

One example for all three. It uses a payload, both kinds of built-ins, clip distances and attributes for each primitive.

```wgsl
enable wgpu_mesh_shader;
enable clip_distances;
enable primitive_index;

struct Payload { offset: vec2<f32>, scale: f32, visible: u32 }

struct V {
    @builtin(position) position: vec4<f32>,
    @builtin(clip_distances) clip: array<f32, 2>,
    @location(0) color: vec4<f32>,
}
struct P {
    @builtin(cull_primitive) cull: bool,
    @builtin(primitive_index) id: u32,
    @location(1) @interpolate(per_primitive) tint: vec4<f32>,
}

var<task_payload> payload: Payload;
var<workgroup> total: u32;

@task @payload(payload) @workgroup_size(4)
fn ts_main(@builtin(local_invocation_index) li: u32) {
    if li == 0 {
        payload = Payload(vec2(0.0), 1.0, 1);
        total = 2;
    }
    let count = workgroupUniformLoad(&total);
    emitMeshTasks(count, 1, 1);
}

fn write_vertex(i: u32) {
    var v: V;
    v.position = vec4(payload.offset + f32(i) * payload.scale, 0.0, 1.0);
    v.clip[0] = 1.0;
    setVertex(i, v);
}

@mesh(triangles) @vertices(64, V) @primitives(126, P) @payload(payload) @workgroup_size(32)
fn ms_main(@builtin(local_invocation_index) li: u32) {
    setMeshOutputs(payload.visible * 64, payload.visible * 126);
    write_vertex(li);
    setPrimitiveIndices(li, vec3(li, li + 1, li + 2));
    setPrimitive(li, P(false, li, vec4(1.0)));
}
```

It has `LV = 1 + 2 + 1 = 4` and `LP = 3`: 7 locations, and `64 * 4 + 128 * 3 = 640` of 2048.

After the shared pass, `ms_main` is this, written as WGSL. The names are only for reading.

```wgsl
fn ms_main(@builtin(local_invocation_index) li: u32) {
    let v = min(payload.visible * 64, 64u);
    let p = min(payload.visible * 126, 126u);
    let none = (v == 0) || (p == 0);
    let nv = select(v, 0u, none);
    let np = select(p, 0u, none);
    setMeshOutputs(nv, np);
    for (var i = li; i < nv; i += 32) { setVertex(i, V()); }
    for (var i = li; i < np; i += 32) { setPrimitiveIndices(i, vec3u()); setPrimitive(i, P()); }
    workgroupBarrier();
    let last = nv - 1;

    // write_vertex, inlined
    var v1: V;
    v1.position = vec4(payload.offset + f32(li) * payload.scale, 0.0, 1.0);
    v1.clip[0] = 1.0;
    if li < nv { setVertex(li, v1); }

    if li < np { setPrimitiveIndices(li, min(vec3(li, li + 1, li + 2), vec3(last))); }
    if li < np { setPrimitive(li, P(false, li, vec4(1.0))); }
}
```

The outputs below are written by hand from today's snapshots and haven't been compiled. The snapshots in the
backend steps replace them.

### 8.1 SPIR-V

Declarations. Each output kind has its own variables, as today:

```text
OpEntryPoint MeshEXT %ms_main "ms_main" %li %payload %v_loc0 %v_builtins %indices %p_loc1 %p_builtins
OpExecutionMode %ms_main LocalSize 32 1 1
OpExecutionMode %ms_main OutputTrianglesEXT
OpExecutionMode %ms_main OutputVertices 64
OpExecutionMode %ms_main OutputPrimitivesEXT 126

OpDecorate %VBuiltins Block
OpMemberDecorate %VBuiltins 0 BuiltIn Position
OpMemberDecorate %VBuiltins 1 BuiltIn ClipDistance
OpDecorate %v_loc0 Location 0

OpDecorate %indices BuiltIn PrimitiveTriangleIndicesEXT

OpDecorate %PBuiltins Block
OpMemberDecorate %PBuiltins 0 BuiltIn CullPrimitiveEXT
OpMemberDecorate %PBuiltins 0 PerPrimitiveEXT
OpMemberDecorate %PBuiltins 1 BuiltIn PrimitiveId
OpMemberDecorate %PBuiltins 1 PerPrimitiveEXT
OpDecorate %p_builtins PerPrimitiveEXT
OpDecorate %p_loc1 Location 1
OpDecorate %p_loc1 PerPrimitiveEXT

%VBuiltins  = OpTypeStruct %vec4f %arr_f32_2
%v_builtins = OpVariable %ptr_Output_arr_VBuiltins_64 Output
%v_loc0     = OpVariable %ptr_Output_arr_vec4f_64 Output
%indices    = OpVariable %ptr_Output_arr_vec3u_126 Output
%PBuiltins  = OpTypeStruct %bool %uint
%p_builtins = OpVariable %ptr_Output_arr_PBuiltins_126 Output
%p_loc1     = OpVariable %ptr_Output_arr_vec4f_126 Output
```

`CullPrimitiveEXT` is in the block with the other primitive built-ins, as in the current code. That is what has been tested on
drivers.

Statements:

```text
; setMeshOutputs(nv, np)
OpSetMeshOutputsEXT %nv %np

; setVertex(li, v1), with v1 loaded as %val
%pos  = OpCompositeExtract %vec4f %val 0
; the y coordinate is negated here if ADJUST_COORDINATE_SPACE is set
%a0   = OpAccessChain %ptr_Output_vec4f %v_builtins %li %uint_0
        OpStore %a0 %pos
%clip = OpCompositeExtract %arr_f32_2_stride %val 1
%c0   = OpCompositeExtract %float %clip 0
%c1   = OpCompositeExtract %float %clip 1
%out  = OpCompositeConstruct %arr_f32_2 %c0 %c1
%a1   = OpAccessChain %ptr_Output_arr_f32_2 %v_builtins %li %uint_1
        OpStore %a1 %out
%col  = OpCompositeExtract %vec4f %val 2
%a2   = OpAccessChain %ptr_Output_vec4f %v_loc0 %li
        OpStore %a2 %col

; setPrimitiveIndices(li, value)
%a3   = OpAccessChain %ptr_Output_vec3u %indices %li
        OpStore %a3 %value

; emitMeshTasks, at the end of ts_main
%exceeds = ...                       ; any count or half of a product above its limit
%x = OpSelect %uint %exceeds %uint_0 %count
     OpEmitMeshTasksEXT %x %y %z %payload
OpFunctionEnd
```

- `OpEmitMeshTasksEXT` ends the block, so there is no `OpReturn`. It takes the arguments of the first invocation. Use
  `OpSelect`, not a branch, so that every invocation runs it in uniform control flow.
- It acts as a workgroup barrier that covers the payload, so no extra barrier is needed.
- The structure type in the value and the types of the output variables differ, so members are always stored one at
  a time. An array in `val` has a type with `ArrayStride`, which outputs must not have, so clip distances are rebuilt from their elements.
- 16-bit members use `F16IoPolyfill` for the type and the conversion (section 1.20). `store_io_with_f16_polyfill` can't be used, because it only knows whole variables.
- The products of the grid check come from `OpUMulExtended`, whose high half must be zero.
- No primitive type: leave out `%p_builtins` and all location arrays of `P`. The indices stay.
- Points: `OutputPoints`, and an index array of `u32` with `PrimitivePointIndicesEXT`. `PointSize` becomes another member of
  `%VBuiltins`, and every `SetMeshVertex` stores 1.0 to it, including those from zero-initialization. Lines use `vec2<u32>`
  and `PrimitiveLineIndicesEXT`.
- Fragment inputs with `PerPrimitive` get `PerPrimitiveEXT`, and integers also get `Flat`. `spirv-val --target-env vulkan1.3` rejects them without it
  (VUID-StandaloneSpirv-Flat-04744). Outputs don't get `Flat`. WGSL doesn't ask for `flat`. The module needs `MeshShadingEXT`, as today.
- The payload can't have an initializer, so with `ZeroInitializeWorkgroupMemoryMode::Native` nothing zeroed it. Now the first invocation of a task shader stores zero to it in
  `Native` and `Polyfill` mode, also if only the mesh shader uses it.
- `ViewIndex` is an ordinary input. Keep it when the wrappers go away.
- `NumWorkGroups` is the ordinary built-in `NumWorkgroups`, with or without a task shader (section 1.5).
- `write_mesh_shader_wrapper`, `write_task_shader_wrapper` and `MeshReturnInfo` go away. The grid check moves to the
  statement.
- `EntryPointContext` keeps the output variables for the statements. A setter without them is an error.

### 8.2 HLSL

```hlsl
struct Payload { float2 offset; float scale; uint visible; };
struct V { float4 position; float clip[2]; float4 color; };
struct P { bool cull; uint id; float4 tint; };

groupshared Payload payload;
groupshared uint total;

struct MeshVertexOutput_ms_main {
    float4 color : LOC0;
    float clip[2] : SV_ClipDistance;
    float4 position : SV_Position;
};
struct MeshPrimitiveOutput_ms_main {
    nointerpolation float4 tint : LOC1;
    bool cull : SV_CullPrimitive;
    uint id : SV_PrimitiveID;
};

[numthreads(4, 1, 1)]
void ts_main(uint li : SV_GroupIndex) {
    /* zeroing of payload and total, barrier */
    /* the body */
    uint3 grid = uint3(count, 1u, 1u);
    if (/* the existing check */) { grid = uint3(0, 0, 0); }
    DispatchMesh(grid.x, grid.y, grid.z, payload);
}

[numthreads(32, 1, 1)]
[outputtopology("triangle")]
void ms_main(
    uint li : SV_GroupIndex,
    out indices uint3 triangleIndices[126],
    out vertices MeshVertexOutput_ms_main vertices_[64],
    out primitives MeshPrimitiveOutput_ms_main primitives_[126],
    in payload Payload payload_1
) {
    /* v, p, none, nv, np */
    SetMeshOutputCounts(nv, np);
    /* the store from section 1.2 */
    /* zeroing loops */
    GroupMemoryBarrierWithGroupSync();
    /* ... */
    if (li < nv) {
        const V value = v1;
        vertices_[li].color = value.color;
        vertices_[li].clip = value.clip;
        vertices_[li].position = value.position;
    }
    if (li < np) { triangleIndices[li] = min(uint3(li, li + 1u, li + 2u), (last).xxx); }
    if (li < np) {
        const P value_1 = ConstructP(false, li, (1.0).xxxx);
        primitives_[li].tint = value_1.tint;
        /* cull, id */
    }
}
```

- There are no nested functions any more. The entry point is written like a compute shader, with extra parameters.
- `triangleIndices[i]` must be written as a whole. DXC doesn't allow writing one component.
- Copy the value into a local variable first, so that its expression isn't repeated for each member.
- `DispatchMesh` must be called exactly once, and `SetMeshOutputCounts` must dominate all writes. The placement
  rules guarantee both. `DispatchMesh` is a barrier, so none is needed before it.
- The payload parameter hides the `groupshared` variable of the same name if a module has both stages. Give the parameter its
  own name, and use it for `Expression::GlobalVariable` in mesh shaders. `function_task_payload_var` goes away.
- An index into `triangleIndices` goes through a plain local variable, not a `const` (section 1.23).
- **No `: primitive` any more.** naga writes `float4 tint : LOC1 : primitive` today. DXC reads that as a second semantic, and only keeps the last: the output is called
  `primitive`, not `LOC1`. With one such member the names still match, but two fail to compile: "Semantic 'primitive' overlap at 0". This is a bug on trunk. What makes an output
  per-primitive is the `out primitives` parameter.
- `PerPrimitive` becomes `nointerpolation`, in `P` and in the fragment inputs. DXC adds it to primitive outputs and to integers by itself, but a `float` input would otherwise be
  `linear`. This was compiled with two such members in both stages. That WARP links them is checked by B08 and L01.
- `ViewIndex` is `SV_ViewID`, an ordinary input.
- **Constant arrays indexed by `view_index`.** D3D12's mesh shader specification forbids indexing "a temporary or groupshared array" with a value that depends on
  `SV_ViewID`. naga writes an abstract `const` array, such as `positions` in spec 2, as a call at each use: `Constructarray2_float4_(..)[i]`. With `-Od`, DXC
  turns that into a temporary array. A typed `const` becomes a `static const`, but its initializer is such a call too, and with `-Od` DXC makes a writable
  global of it. What stays a constant at `-Od` and `-O3` is a `static const` whose initializer only has braces,
  scalars and vectors: `static const float4 a[2] = { float4(..), float4(..) };`. Matrices need braces with plain scalars, since DXC makes a writable global of an
  array with `float2x2(..)` in it, even with `-O3`. This was compiled for arrays of vectors, arrays, matrices, and structures. So if a mesh shader has a
  `ViewIndex` input, write every constant array that is indexed with a value that isn't constant this way, at module scope. A function with a
  `switch` that returns each element also works. DXC doesn't report the violation, so V22 looks at the output.
- **Vectors indexed by `view_index`.** DXC turns an index into a vector into a temporary array as well: `a[view]` for a `float4 a` in a constant buffer at `-Od` and
  `-O3`, and `float2(..)[view]` at `-Od`. It is the same for `a[view + 1]`, for an index that comes from a variable, and for the component in `m[view][view]`. So in a mesh
  shader with a `ViewIndex` input, write **every** index that isn't constant into a vector from a uniform buffer or immediates, or into a constant vector that isn't a
  `static const`, as a selection, whether or not it depends on the view. The same goes for a column of a matrix that isn't in memory: one from immediates, which naga assembles in a
  `static` variable, and a `matCx2` in a structure, which it assembles from its columns:

  ```hlsl
  float naga_select_float4(float4 v, uint i) { return i == 0u ? v.x : (i == 1u ? v.y : (i == 2u ? v.z : v.w)); }
  ```

  Every index above the last component gives the last one, which is what naga's bounds check does too. This form was compiled with vectors in constant
  buffers, immediates (`ConstantBuffer<T>`), matrix columns and constants, with `view`, `view + 1` and an index from a variable, at `-Od` and `-O3`. None has a temporary array, and
  neither has a `switch`. These need no change: a component of a `static const` vector or of a vector in a `static const` array, a column of a matrix, an element of an array in a constant buffer, and storage
  buffers, which naga reads by address. A component of a column does need the selection, also for a `static const` matrix.

- **Parts of constant arrays.** `K[i][view]` on a `static const` has no temporary array, but `float2 row = K[i]; row[view]` has one at `-Od` and `-O3`, and so do a row of an array of arrays and a
  matrix from an array of matrices. So in a mesh shader with a `ViewIndex` input, never write an array, structure or matrix from constant memory to a local variable if it is indexed further. Repeat its path
  at each use instead, also if it has a name from a `let`. The indices in the path are safe to repeat, since loads are always written to a local first. A vector may be
  in a local, because its components are selected.
- `back/hlsl/view_index.rs` does all this, for every function in a module with such a mesh shader. A zero array of vectors or structures must be spelled out as well, because DXC makes a variable
  of `(float2[3])0`. `cargo xtask validate hlsl dxc` rejects a mesh shader that uses `SV_ViewID` if its DXIL has a temporary array or a writable global.

- No primitive type: leave out the `out primitives` parameter. DXC accepts this.
- Lines: `uint2` and `"line"`. Points: an error, because D3D12 has none. This replaces the `unreachable!()` at ~570.
- Write all outputs, also those that the fragment shader doesn't read (section 1.12).
- wgpu doesn't expose `clip_distances` on D3D12, so only naga's other users see that member. An array of 3 or more elements crashes DXC, also in vertex shaders. That is a bug in DXC.
- Shader model 6.5 is needed. `min` works on vectors.

**The hidden grid and small payloads.** The example above has neither. If the mesh shader uses `num_workgroups` behind a task shader, both
stages wrap the payload, and every access becomes `payload.inner`:

```hlsl
struct TaskPayload_ { Payload inner; uint3 _grid; };

groupshared TaskPayload_ payload;                              // task shader

    uint3 grid = uint3(count, 1u, 1u);
    if (/* the existing check */) { grid = uint3(0, 0, 0); }
    if (li == 0u) { payload._grid = grid; }                    // DispatchMesh implies the barrier
    DispatchMesh(grid.x, grid.y, grid.z, payload);

    in payload TaskPayload_ payload_1                          // mesh shader; num_workgroups is payload_1._grid
```

- The member goes after the user's type and adds at most 16 bytes. The sizes that DXC declares are 16 for a `u32`, `f16` or `bool`, 20 for
  `vec3<f16>` and 24 for `vec3<f32>` or `u64`.
- A new option `mesh_grid_in_payload: bool` turns it on. It must be the same for both stages. `create_render_pipeline`
  (`dx12/device.rs` ~2225 to 2255) has both before it compiles either, and sets it if the mesh shader has a `NumWorkGroups` input. Compiled shaders
  are cached by their source, so both variants can exist.
- If it's off, a mesh shader that has a payload and uses `num_workgroups` is an error in the backend.
- Without a task shader, and in task shaders, `num_workgroups` stays in the root constants, like `draw_index`. How both are packed there is decided by the
  handed-over work (section 9.4). The rewritten entry points must read them the same way.
- DXC only accepts structures as payloads. So a payload of any other type is wrapped as `{ T inner; }`, also without the member.
- The grid check divides the total instead of multiplying the counts, which can't overflow: `any(grid > D) || grid.x > T / max(grid.y, 1u) / max(grid.z, 1u)`.
- Without the member, a payload under 4 bytes is written as `{ T inner; uint _pad; }` in both stages. `bool` already takes 4 bytes in HLSL, so in
  practice this means a single 16-bit value. With the member, no padding is needed.
- DXC doesn't count the payload towards the 28672 bytes of mesh workgroup memory. Only the specification does, so wgpu-core has to.

**Copies of the payload** (section 1.9). Two parts:

1. Inline every function that has a `ptr<task_payload>` parameter, and in modules with a mesh entry point that has a payload, every function that uses
   the payload variable. This is a new condition for `InlineTarget::Hlsl`. In task shaders, functions can use the `groupshared` variable
   directly.
2. A `Load` or `Store` through a pointer into the payload, whose type is an array or a structure, is written member by member:

```hlsl
// let p = payload;
Payload p;
p.offset = payload.offset;
for (uint i = 0u; i < 2u; i++) { p.items[i].a = payload.items[i].a; p.items[i].m = payload.items[i].m; }
```

- Go down to scalars, vectors and matrices. Matrices that naga already splits into columns are copied like its other matrices.
- Such a load is always written to a local variable, never repeated as an expression. The local can then be passed to functions by value.
- Zeroing with `payload = (T)0` is fine as a whole.
- This applies to every payload, not only to the types that crash. The rule is simpler, and other DXC versions may differ.

### 8.3 MSL

```metal
struct ms_mainVertexOutput {
    metal::float4 position [[position]];
    float clip [[clip_distance]] [2];
    metal::float4 color [[user(loc0), center_perspective]];
};
struct ms_mainPrimitiveOutput {
    bool cull [[primitive_culled]];
    uint id [[primitive_id]];
    metal::float4 tint [[user(loc1), flat]];
};

[[max_total_threads_per_threadgroup(64)]] [[object]] void ts_main(
  metal::mesh_grid_properties nagaMeshGrid
, uint li [[thread_index_in_threadgroup]]
, object_data Payload& payload [[payload]]
) {
    /* workgroup memory of #10800, zeroing, barriers, the body */
    reinterpret_cast<object_data float*>(&payload.v)[1] = 2.0;
    if (li == 0u) {
        metal::uint3 grid = metal::uint3(count, 1u, 1u);
        if (metal::any(grid > 65535u) || grid.x > total / metal::max(grid.y, 1u) / metal::max(grid.z, 1u)) {
            grid = metal::uint3(0u);
        }
        nagaMeshGrid.set_threadgroups_per_grid(grid);
    }
}

[[max_total_threads_per_threadgroup(64)]] [[mesh]] void ms_main(
  metal::mesh<ms_mainVertexOutput, ms_mainPrimitiveOutput, 64, 126, metal::topology::triangle> meshOutput
, uint li [[thread_index_in_threadgroup]]
, object_data Payload const& payload [[payload]]
) {
    /* v, p, none, nv, np */
    if (li == 0u) { meshOutput.set_primitive_count(np); }
    /* zeroing loops */
    metal::threadgroup_barrier(metal::mem_flags::mem_threadgroup);
    /* ... */
    if (li < nv) {
        const auto value = v1;
        meshOutput.set_vertex(li, ms_mainVertexOutput { value.position, {value.clip.inner[0], value.clip.inner[1]}, value.color });
    }
    if (li < np) {
        const uint first_index = li * 3u;
        const auto indices = metal::min(metal::uint3(li, li + 1u, li + 2u), metal::uint3(last));
        meshOutput.set_index(first_index + 0u, static_cast<metal::uchar>(indices.x));
        meshOutput.set_index(first_index + 1u, static_cast<metal::uchar>(indices.y));
        meshOutput.set_index(first_index + 2u, static_cast<metal::uchar>(indices.z));
    }
    /* set_primitive */
}
```

This is in `back/msl/mesh_shader.rs`, and the entry points in `back/msl/writer.rs`.

**The barrier question** from spec 7.4: payload writes need no explicit barrier. The Metal Shading Language specification
says about `object_data` that "Without any additional synchronization, all writes to object_data inside a threadgroup of an object
function are visible to the threadgroup of a mesh function that the object function launches". A `workgroupBarrier` in the shader itself still has to cover the payload, with
`mem_object_data`, because another invocation may read it. The entry points of task shaders with a payload do that. Ordinary functions don't know who calls them, so
they do it if any task shader in the module has a payload.

**First invocation only**: every invocation computes the same values, but only the first calls `set_threadgroups_per_grid`
and `set_primitive_count`. The specification says that the first behaves like a write to threadgroup memory by each thread
that calls it, so several identical calls would probably work too. The backend adds the local invocation index for this if the entry point has none.

- The grid check divides the total, because a product of the counts can overflow.
- Per-primitive members get `flat`, in the primitive output and in the fragment input.
- `num_workgroups` is `threadgroups_per_grid`, with or without a task shader.
- `set_vertex` takes a whole structure. Metal wants different member names in the vertex and primitive structures, so both get theirs from one namer.
- No primitive type: `metal::mesh<V, void, NV, NP, t>`, and no `set_primitive`.
- Points: `metal::topology::point`, one `set_index` for each primitive, and a hidden `_point_size [[point_size]]` of 1.0.
- The payload is always a parameter of both stages if the entry points name it, and a task shader zeroes it even if it doesn't use it, because the mesh shader may read it.
- Stores to components of the payload go through a pointer to a scalar (section 1.16).
- A pointer to a `vec3` in the payload can't be a parameter, because the vector may be packed there. Calls of such functions are inlined. The same problem in other address spaces is older, and still open.
- `mem_object_data` in a barrier needs a payload. It is left out in mesh shaders. `subgroupBarrier` doesn't order the payload: only `workgroupBarrier` promises that (spec 6.4), and SPIR-V and HLSL don't order it either.
- Workgroup variables come from #10800.
- `draw_index` isn't supported in MSL, so S09 has no MSL output. `mesh-metal` has the other inputs, together with name collisions, an unused payload, packed vectors, and a barrier in a compute shader of the same module.

### 8.4 WGSL and the others

The WGSL backend writes the new attributes and functions, so a module can be read again. This is the easiest way
to test the output of the frontend. GLSL returns an error for the stages, statements and `PerPrimitive`.

Maximums, workgroup sizes and initializers of overrides can be override-expressions. The WGSL backend writes those that consist of literals, constants, overrides
and unary, binary and `select` expressions. It returns an error for a cast, a part of a composite (`vec2(N, 2).x`) or a math function, such as `@vertices(max(N, 2), V)`.

## 9. wgpu

### 9.1 Limits, features and flags

Removed from `wgt::Limits`, with constants in `wgpu-types` instead:

| Field                                                                      | Constant                      |
| -------------------------------------------------------------------------- | ----------------------------- |
| `max_task_workgroup_total_count`                                           | 2^22                          |
| `max_task_workgroups_per_dimension`, `max_mesh_workgroups_per_dimension`   | 65535                         |
| `max_task_invocations_per_workgroup`, `max_task_invocations_per_dimension` | 128                           |
| `max_mesh_invocations_per_workgroup`, `max_mesh_invocations_per_dimension` | 128                           |
| `max_mesh_output_vertices`, `max_mesh_output_primitives`                   | 256                           |
| `max_mesh_output_layers`                                                   | none, layers aren't an output |

Kept or new:

| Field                                  | Baseline | Vulkan                                                                                 | D3D12                          | Metal                                      |
| -------------------------------------- | -------- | -------------------------------------------------------------------------------------- | ------------------------------ | ------------------------------------------ |
| `max_mesh_workgroup_total_count`       | 1048575  | `maxMeshWorkGroupTotalCount`                                                           | 4194304                        | 1048575 on Apple9, 4194303 from Apple10    |
| `max_task_payload_size`                | 15344    | `min(maxTaskPayloadSize, maxMeshPayloadAndOutputMemorySize - maxMeshOutputMemorySize)` | 15344, see section 1.6         | 16352                                      |
| `max_task_workgroup_storage_size`, new | 32752    | `min(maxTaskSharedMemorySize, maxTaskPayloadAndSharedMemorySize)`                      | 32752                          | 32752                                      |
| `max_mesh_workgroup_storage_size`, new | 28656    | `min(maxMeshSharedMemorySize, maxMeshPayloadAndSharedMemorySize)`                      | 28656                          | 28672                                      |
| `max_mesh_output_locations`, new       | 8        | The formula below. Needs `maxMeshOutputComponents` >= 124                              | 31                             | 8, until it is known                       |
| `max_mesh_multiview_view_count`        | 0        | `maxMeshMultiviewViewCount` with `multiviewMeshShader`, else 0. At most 32             | 4 with view instancing, else 0 | The vertex amplification count, 8 on an M3 |

`max_mesh_output_locations` on Vulkan is computed instead of read from a table (Q8). `gV` is the granularity for vertices and `gP` the one for primitives:

```text
if gV or gP is 0 or more than 256: no mesh shaders
for limit from 31 down to 8:
    for all LV >= 1, LP >= 0 with LV + LP <= limit, and all NV, NP in 32, 64, .., 256:
        if NV * LV + NP * LP <= 2048 and (roundUp(gV, NV) * LV + roundUp(gP, NP) * LP) * 16 > memory: try the next limit
    return limit
no mesh shaders
```

This is exactly [Vulkan's formula](https://docs.vulkan.org/spec/latest/chapters/VK_NV_mesh_shader/mesh.html#mesh-output), in which each count has its own
granularity. An earlier version used the larger granularity for both, which is wrong for two values that aren't powers of two, because rounding with a larger
one can give a smaller result. Example with `gV = 48`, `gP = 64` and 32768 bytes, for 256 vertices with 8 locations and no locations per primitive:

- wgpu's rule: 256 * 8 = 2048, which is allowed.
- With the larger granularity: roundUp(64, 256) = 256, and 256 * 8 * 16 = 32768 bytes, which fits. The adapter would report 8 locations.
- What Vulkan counts: roundUp(48, 256) = 288, and 288 * 8 * 16 = 36864 bytes, which is too much. No mesh shaders is the right answer.

It also allows more when the two differ: 128 and 32 with 65536 bytes give 27 instead of 22, in either order. No report in the database has different values or one that
isn't a power of two.

Multiples of 32 are enough for every granularity: wgpu's rule only sees counts rounded up to 32, and `roundUp(g, n)` never gets smaller when `n` grows, so the
rounded count is the worst one. A unit test compares this with all counts from 1 to 256.

The loop can also end without a value: with 32768 bytes, a granularity of 24, 48 or 192 rounds 256 up to more
than 256, so not even 8 locations always fit, and the device gets no mesh shaders. With 65536 bytes, 24 and 48 give 31, and 192 gives 13.

Location numbers: the limit is about how many locations there are, but Vulkan also limits the number in each `@location`. From section "Location Assignment" in the chapter
[Shader Interfaces](https://docs.vulkan.org/spec/latest/chapters/interfaces.html#interfaces-iointerfaces-locations): "Each effective `Location` must have a value less
than the number of `Location` slots available for the given interface". The table below it gives `maxMeshOutputComponents / 4` for "mesh output", and VUID-RuntimeSpirv-Location-06272
says the same. So a shader with `@location(20)` as its only location would be invalid on a device with 32 components, although it only
has 2 locations.

- The baseline therefore requires 124 components, which is 31 locations. Vulkan requires 128, and the lowest report is 127. The minimum with `maxMeshOutputComponents / 4` is
  then not needed in the formula.
- Step 10 rejects user-defined locations of 31 or higher in the outputs of a mesh shader, `V` and `P` together, whatever `max_mesh_output_locations` is. A type that takes two locations must end
  below 31 too. Fragment inputs keep their own rule, `max_inter_stage_shader_variables`, which matches Vulkan's row "fragment input".
- D3D12 has no such rule: the DirectX [mesh shader specification](https://microsoft.github.io/DirectX-Specs/d3d/MeshShader.html) only says that all elements "must fit into a single 32-row" signature, and a semantic index isn't a row.
  In Metal, `[[user(locN)]]` is only a name. This is an inference: no text says that every number is allowed. Both count locations only, but the check applies on every backend.

The formula only looks at `LV >= 1`. That holds because naga requires a `@builtin(position)` in `V`, so that rule must stay. Without it, a shader could have `LV = 0`, for which
the limit proves nothing.

Multiview: Vulkan multiplies the locations that depend on `ViewIndex` by the number of views. The rule in spec 5.2 multiplies all
locations, in both conditions. With `LV' = VC * LV` and `LP' = VC * LP` it is the case that the limit was computed for, so it is safe with every driver, and only stricter than
needed.

The subtraction must saturate, because of the drivers that report zeros.

D3D12's values leave room for the hidden grid (section 1.5). Metal's 16352 already leaves out the 16 bytes that `threadgroups_per_grid` costs and the
16 of Xcode's mesh viewer, so it stays. On Vulkan, the view count is only passed on with the feature.

**Decided**: Metal reports the number of views that the device supports, 8 on an M3. V23 passes on an M3 with 3 and with 8 views. Apple's
[feature set tables](https://developer.apple.com/metal/Metal-Feature-Set-Tables.pdf) ("Maximum vertex count for vertex amplification") say 8 from Apple7, and an M3 answers
`supportsVertexAmplificationCount(8)` with yes. Against it is only the comment of `setVertexAmplificationCount` in `MTLRenderCommandEncoder.h`, "The maximum value is currently 2", which looks
outdated. An earlier version of this plan said 2 because of it.

**Decided**: Apple's driver has two bugs with 2 or more views and per-primitive data (section 1.16). One makes some pipelines fail to compile. That is safe: Metal returns an error,
which wgpu-hal passes on (`metal/device.rs` ~1971), so nothing is done about it. The other gives wrong values and uninitialized memory. wgpu rejects only that combination, when the pipeline is created:

- The pipeline has a mesh shader and a mask with 2 or more bits. wgpu-hal sets the amplification count to the number of bits, so a mask of `0b10` is 1 view.
- The fragment shader reads a `primitive_index` or `@interpolate(per_primitive)` input. Inputs that it only declares don't count, and `MESH_MULTIVIEW_UNREAD_PRIMITIVE_DATA` checks on Metal that the rest is then right. Reading a structure with such a member counts, whichever member it is.
- The fragment shader outputs a depth, or it or a function that it calls can write to a storage buffer or storage texture, with atomics or plain stores. A write that never runs counts too.
- It doesn't have `@early_depth_test(force)`. With `@early_depth_test(unchanged)`, naga leaves out the depth output, so only writes count.

How it works: `wgpu_hal::Capabilities::mesh_multiview_corrupts_per_primitive_data` says whether the device has the bug. Only Metal sets it, for all GPUs. `Interface` finds out whether a fragment shader
is affected, and `create_render_pipeline` in wgpu-core returns `RenderError::MeshMultiviewDriverBug`. The check is there and not in wgpu-hal because naga's analysis of the whole module is there, and the noop backend can test it.
It is a capability and not a downlevel flag because applications can't do anything with it that the error doesn't say. It is an internal error, not a validation error, because the pipeline is valid.
If Apple fixes the bug, `metal/adapter.rs` can set the capability only for some GPUs or versions of macOS. To remove the check, delete the capability and follow the compiler's errors.

What it can't cover: a passthrough fragment shader has no reflection, so its author must avoid the combination. The documentation of multiview says so. Only the combinations in the table of section 1.16 were tested, on one M3.
Behind a vertex shader, `primitive_index` was right with multiview on the same M3, also in a fragment shader that writes to a buffer, so wgpu doesn't reject that. `debugPrintf` doesn't trigger the bug.

Where the values of D3D12 and Metal come from: D3D12's are in the DirectX [mesh shader specification](https://microsoft.github.io/DirectX-Specs/d3d/MeshShader.html), minus the 16 bytes. Metal's grid totals and payload are in the
[feature set tables](https://developer.apple.com/metal/Metal-Feature-Set-Tables.pdf). Its 28672 bytes of mesh workgroup memory were measured on an M3 (spec 5), and its 8 locations are a safe guess.

The defaults stay 0 for devices without mesh shaders, as for other native limits. `using_recommended_minimum_mesh_shader_values`
is updated to the baseline.

An adapter only gets `EXPERIMENTAL_MESH_SHADER` if it reaches the whole baseline, including the fixed values:

- **Vulkan**: `mesh_shader_limits` in `vulkan/mesh_shader.rs` returns the limits, or `None` below the baseline. It has every
  comparison from spec 5, a granularity of at most 256, and a result of at least 8 from the formula above. The features `meshShader` and `taskShader` are needed too.
  The bits for subgroups are in section 1.13.
- **D3D12**: the mesh shader tier is enough. The code currently uses the compute limits for task shaders (~962 to 1090);
  the constants replace them.
- **Metal**: require `MTLGPUFamily::Apple9` instead of Apple7, Mac2 or Metal3 (~1053).

Creating a device: with the feature, wgpu-core checks nothing new, because the requested limits are compared with the adapter's as usual.
A device with the feature but limits below the baseline is allowed: it is useless but safe.

`ShaderRuntimeChecks`: rename `mesh_shader_primitive_indices_clamp` to `mesh_shader_output_checks`, and add
`mesh_shader_output_zero_init`. This happens in step 2, because the options of all three naga backends, `naga-cli` and `naga-test` have the old name too.
wgpu-hal reads both where it reads `task_shader_dispatch_tracking`:

- Vulkan `vulkan/device.rs`: the options for SPIR-V.
- D3D12 `dx12/device.rs` ~280 to 325, Metal `metal/device.rs` ~261.

`PipelineCompilationOptions::zero_initialize_workgroup_memory` gets the sentence from spec 6.4, and one about the payload.

`AdapterInfo::mesh_shader_preferences` is an `Option<MeshShaderPreferences>` with the six values from spec 5.3, on Vulkan from the properties. It is `None`
where they are unknown: on the other backends, and without the feature. Limit bucketing always sets it to `None`, because it tells devices apart.
The preferred workgroup sizes can be higher than wgpu's 128.

Everything that lists all fields breaks at compile time: the macros and the destructuring in `limits.rs`, `wgpu-info`, the
WebGPU backend's conversion, `ShaderRuntimeChecks::all`, and the trace format through serde. The compiler finds them all. Old
traces with mesh shaders don't load any more, which is fine.

### 9.2 Pipeline creation

`StageCompiler` already has the right order for each stage: resolve overrides, build the `Interface`, `check_stage`,
`check_inlined_size`, then wgpu-hal. The maximums are numbers when `check_stage` runs.

Counting: 1 for each member, or `n` for `clip_distances` and `cull_distance` with `n` elements, or 2 for a `vec3` or `vec4` of 64-bit components, and 1 more per
vertex for points. `MeshOutputs` (`validation.rs`) has the counts and the maximums, and its `check` has the rules of spec 5.2, so that V13 and V21 can test it without shaders.

`check_stage` does these checks for a mesh or task stage, in this order:

1. The payload size, without rounding (Q17). It comes first, because its error is clearer than the one about workgroup memory, which includes the payload.
2. The bindings.
3. `workgroup_storage_size` times `VC`, plus `roundUp(16, payload)`, against the limit of the stage instead of `max_compute_workgroup_storage_size`. `bool` counts 4 bytes, from the
   separate fix (section 1.7).
4. Every dimension of the workgroup size and the product: at most 128, and not 0.
5. The payload type matches the previous stage's (section 1.1), compared as described below.
6. `max_vertices` and `max_primitives`: at most 256. naga checks that they aren't 0, also for overrides.
7. The two conditions of spec 5.2, in `u64`, with `VC` and the additional location per primitive if there is a multiview mask.
8. Every user-defined location is below 31 (section 9.1).
9. The rules for vertex outputs and `max_inter_stage_shader_variables`, applied to `V` and `P` together, including the deductions in
   `validation/shader_io_deductions.rs` (Q7). Vertex and mesh shaders share the function.
10. The topology, as today.

After all stages, `create_render_pipeline` checks `EXPERIMENTAL_MESH_SHADER_MULTIVIEW` and compares the highest layer with `max_mesh_multiview_view_count`, next to the existing checks of
`MULTIVIEW`, `SELECTIVE_MULTIVIEW` and `max_multiview_view_count` for all render pipelines (`device/resource.rs` ~5310). They need no reflection, so they also cover passthrough modules. The check for the bug in
Apple's driver (section 9.1) follows them. It needs reflection.

Nothing new is needed for `primitive_index`, `draw_index` and `view_index`: naga checks `PRIMITIVE_INDEX`, `DRAW_INDEX` and `MULTIVIEW` for each input and output with
these built-ins, and `wgpu-naga-bridge` sets them from the features. The frontend requires `enable primitive_index;` and `enable draw_index;`, also for a member of `P`.
naga also rejects `draw_index` in a mesh shader with a payload. A mesh shader without one doesn't match a task stage, so `StageError::DrawIdError` could never happen and is gone.

`cull_distance` can't be used through wgpu, because nothing sets naga's `CULL_DISTANCE` capability. Its count has no test.

**Passthrough modules** aren't checked, as before, and mixing them with WGSL stages is out of scope (section 1.18). A passthrough stage leaves the information about the previous stage as it
was. So a WGSL mesh shader without a payload is accepted behind a passthrough task shader, and one with a payload isn't. All of this needs `unsafe` calls. `create_shader_module_trusted` only
turns off checks at runtime, so its pipelines are checked like all others.

Payload comparison: `PayloadType` replaces `RayTracingPayloadType` and serves both uses. It describes a type without names, with offsets, sizes and strides, so two payloads
match exactly if the values are equal. The old one was a tree that a recursive function built. A small shader could make it use exponential memory, with structures that contain the
previous one twice, or much stack. The new one is a list with each type once, built without recursion. `StageIo::task_payload` has it together with the size for the
error message. C01 and C02 test it.

Fragment inputs: `InterfaceVar` gets its interpolation from the binding. Per-primitive inputs match only per-primitive outputs, and
the other way round (`WrongPerPrimitive`). `primitive_index` in a fragment shader of a mesh pipeline needs it in `P` (`InvalidPrimitiveIndex`).
`MissingPrimitiveIndex` is gone since step 2 (section 1.12). A fragment shader without a mesh or vertex stage before it can't happen.

`primitive.topology` and `strip_index_format` need no new code. wgpu-core requires the matching list topology, and rejects an
index format for topologies that aren't strips (`resource.rs` ~4927).

### 9.3 Draws

`draw_mesh_tasks` (`command/render.rs` ~3151 to 3195, `bundle.rs` ~1240): the limits depend on whether the pipeline has a task
stage. Per dimension 65535. The product is checked with `checked_mul` or `u64`, against 2^22 for task shaders or
`max_mesh_workgroup_total_count` without one. An error names the limit.

wgpu-hal passes the limits of the mesh grid to naga as `TaskDispatchLimits` (65535 for each dimension,
`max_mesh_workgroup_total_count` in total). Use the device's limits, not the adapter's, so that shaders behave the same
on every adapter.

Only a `u64` is right: `WorkgroupSizeCheck` used a saturating `u32`, which accepted 65535x65535x65535 with a limit of 4294967295. `validate_mesh_draw_grid` has both checks, for passes and bundles.

A mesh draw while a pipeline statistics query with `VERTEX_SHADER_INVOCATIONS`, `CLIPPER_INVOCATIONS` or `CLIPPER_PRIMITIVES_OUT` is active is an
error (Q4). Fragment and compute counters are allowed. `BeginPipelineStatisticsQuery` is handled at ~2607, so the render pass state has to
remember the active query's types. Only Vulkan exposes the feature. `State::is_ready` calls the check, so it covers direct, indirect, multi and count draws.

Bundles need it as well: `execute_bundle` (`command/render.rs` ~3530) replays the draws without going through those functions. Give `RenderBundle` a
`has_mesh_draws: bool`, set when the bundle is finished if it contains a direct or indirect mesh draw, and check it in `execute_bundle`. The bundle itself
can't know which query will be active. A draw with an empty grid counts too, although it isn't replayed, so that a bundle behaves like the same draws in a pass.

**A bug on trunk, fixed here**: a render bundle never compared the kind of the pipeline with the draw. So a safe `draw` with a mesh pipeline, which `wgpu` allows, reached wgpu-hal. The check is now in the bundle's `is_ready`, as in a render pass.

`validate_mesh_draw_multiview` (`command/draw.rs` ~176) goes away: the pipeline is checked when it is created, and a pass only accepts pipelines
with its own mask.

Metal: `draw_mesh_tasks` needs the workgroup sizes of both stages (`metal/command.rs` ~1611 to 1744). That stays, including the
ICB code.

### 9.4 Indirect draws and other handed-over work

**Handed over**: the wgpu manager does this on trunk with the current shader syntax, because none of it needs the rework. The prototype doesn't
implement it. The results are merged into the branch, as are #11379 and #9679 (section 2.1). The full text is in
`.manager/indirect-draws-handover.md`, with the draft of the design in `.manager/mesh-shaders-indirect-draft.md`.

| Part                                                                                     | What the prototype needs from it                                                                 |
| ---------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| Two bugs with root constants on D3D12                                                    | `num_workgroups.z` is right in direct mesh draws, and constants are right after an indirect draw |
| Multi-draws keep together                                                                | A mesh multi-draw is never split, so `draw_index` never starts again                             |
| Validation of indirect mesh draws (#9124), on top of #11379 and #9679                    | The rules below                                                                                  |
| `draw_index` on D3D12                                                                    | `draw_index` in task shaders, and in mesh shaders without a task shader                          |
| Research on `draw_index` on Metal                                                        | Only the answer                                                                                  |
| Subgroups on Vulkan (section 1.13), and Metal's mesh grid totals, which are one too high | Correct features and limits. The wgpu manager asks the user before starting these                |

**Rules**, all **decided**:

- The limits are those of the first stage, from the device. A grid over them becomes an empty draw and keeps its place in a multi-draw.
- More than 65535 draws in one mesh multi-draw is a validation error, for the fixed count and for `max_count`. 2^16 - 1 is the smallest
  `maxDrawIndirectCount` that Vulkan allows with `multiDrawIndirect`.
- A mesh multi-draw is never split. 65535 draws take 1572840 bytes on D3D12, more than today's buffer, so the buffers must be larger there.
- The draw count is clamped on the GPU where the device has a limit, which is Vulkan. D3D12 and Metal take the smaller of the count and `max_count`
  themselves.
- On Vulkan devices without `multiDrawIndirect`, `SHADER_DRAW_INDEX` isn't offered together with mesh shaders, and `MULTI_DRAW_INDIRECT_COUNT` isn't offered at all.
  wgpu-hal issues single draws there, so each would have a `draw_index` of 0, and the device's limit would clamp every count to 1.
- Without `InstanceFlags::VALIDATION_INDIRECT_CALL`, there is neither a check of the grids nor a clamp. A grid over a limit and a count over the device's
  limit are then undefined behavior, and the flag's documentation has to name both.

**What is left for the prototype**:

- The validation gets its limits from `max_task_*` and `max_mesh_*`. Those that are fixed now become the constants of section 9.1: 65535 per
  dimension, and 2^22 in total for task grids. The mesh total stays `max_mesh_workgroup_total_count`.
- The rewritten HLSL entry points read `num_workgroups` and `draw_index` where the handed-over work puts them (section 8.2).
- The tests with the current syntax are ported (the test plan's section 10).

The limits don't depend on the number of views, so multiview changes nothing here.

**Open: `num_workgroups` in indirect mesh draws on D3D12.** It is 0 today, in the first stage of the pipeline. A mesh shader behind a task shader isn't affected,
because it reads the grid from the payload (section 1.5).

Indirect dispatches solve this in three parts, which only work together:

- wgpu-core sets `INDIRECT_BUILTIN_UPDATE` on the pipeline layout if it validates indirect calls.
- wgpu-hal then creates command signatures for this layout with two arguments: three root constants, and the dispatch.
- The validation shader (`indirect_validation/dispatch.rs`) writes the grid twice into wgpu's own buffer, 24 bytes in total. The first copy ends up in the
  root constants, the second one is the dispatch.

Without `InstanceFlags::VALIDATION_INDIRECT_CALL`, nothing writes this buffer, and `num_workgroups` is 0 there too. For mesh draws, wgpu-hal sets `draw_mesh: None`
in the signatures of the layout, so they always use the plain signature, and `draw_mesh_tasks_indirect` writes zeros into the constants.

| Option | What                                                                                                                                                  | Cost                                                                                                                                                               |
| ------ | ----------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| A      | The same for mesh draws: add `draw_mesh` to the signatures of the layout, and let the validation of mesh draws write three constants before each grid | About 40 lines in wgpu-hal and the shader. The buffer already has 24 bytes per draw in the calculation above. No cost for a pipeline whose shaders don't read it   |
| B      | Bind the validated arguments as a buffer, and let naga read `args[draw_index]`                                                                        | A root parameter for every mesh pipeline, a new input for naga's HLSL backend, and the buffer in two states at once. It needs the constant for `draw_index` anyway |
| C      | An error for indirect draws if the first stage reads `num_workgroups` on D3D12                                                                        | Little code, but the same program works on Vulkan and Metal                                                                                                        |
| D      | Document that it is 0                                                                                                                                 | Nothing, but wrong results without an error                                                                                                                        |

**Recommendation**: A, as part of the validation of mesh draws (#9124). The constants should have the layout of `dx12-draw-index`: `x | y << 16`, `z`, `draw_index`. Both values
then need one signature. `.manager/mesh-shaders-indirect-draft.md` has the code for wgpu-hal, without this packing. The packing is only correct if no dimension is over 65535, so the shader must check the grid before it packs it. A grid over the limit
gets zeros. Three more things belong to it:

- Call `invalidate_special_constants` from `dx12-root-constants` after indirect mesh draws as well, because the signature then changes the constants.
- Count draws of mesh shaders need validated copies too. Until then they read 0. Those of vertex shaders already have them, since step 1, so they get their `draw_index`.
- Without the instance flag it stays 0, as in compute shaders. That is a wrong value, not undefined behavior. The documentation has to say so.

## 10. Steps

Each step builds on its own and passes `cargo clippy --all-targets --all-features`, `cargo fmt` and the naga tests, unless noted. "Tests"
means those from `mesh-shader-rework-tests.md` for that part.

This table is the order that counts. The spec and the test plan refer to it. The numbers are names, not the order: step 9 comes before step 6, because every GPU test
needs its limits. "All of W" means every test of that group with priority M; those with
priority S should follow before step 13.

Mesh shaders don't work on any GPU between steps 2 and 6, and on D3D12 and Metal until steps 7 and 8. In that time, every test that contains a
shader with the old syntax is marked as skipped, in one commit in step 2. Nothing else may break.

| Skipped in step 2                                                                                                                                                                                                          | Ported in     |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------- |
| The cases for mesh shaders in `naga/tests/naga/wgsl_errors.rs`                                                                                                                                                             | Step 3        |
| `tests/tests/wgpu-validation/api/mesh_shader.rs`, on the noop backend. The two tests about binding visibility have no shader and keep running                                                                              | Step 10       |
| `tests/tests/wgpu-validation/api/workgroup_memory_limits.rs`: `task_payload_bool_array_limit` and `task_payload_sizes_must_match` (section 1.7)                                                                            | Step 10, done |
| `tests/tests/wgpu-gpu/`: `mesh_shader`, the mesh cases of `primitive_index.rs` and `draw_index.rs`, and `multiview/mesh.wgsl` of #10804. Also the mesh shader example, and its shader in `naga/tests/naga/example_wgsl.rs` | Step 11       |
| The tests of the handed-over work, including I18 and I20 on the noop backend                                                                                                                                               | Step 12       |

| Step | What                                     | Depends on                 | Can run next to   |
| ---- | ---------------------------------------- | -------------------------- | ----------------- |
| 0    | Lift the lavapipe skip (R01)             |                            | 1                 |
| 1    | Base pull requests                       |                            | 0                 |
| 2    | IR, flags, and removal of the old design | 0, 1                       |                   |
| 3    | WGSL frontend and WGSL backend           | 2                          | 4, 9              |
| 4    | Validator                                | 2, and 3 to finish         | 3, 9              |
| 4b   | Check of `view_index` (chosen for now)   | 3, 4                       | 5 to 10           |
| 5    | Uniformity                               | 3, 4                       | 4b, 6 to 10       |
| 6    | Shared pass, then SPIR-V                 | 3, 4, 9                    | 4b, 5, 10         |
| 7    | HLSL                                     | 6                          | 4b, 5, 8, 10      |
| 8    | MSL                                      | 6                          | 4b, 5, 7, 10      |
| 8b   | Early benchmark on an M3                 | 8                          | 4b, 5, 7, 9 to 12 |
| 9    | Limits and features                      | 2                          | 3, 4, 4b, 5       |
| 10   | wgpu-core validation                     | 4, 9                       | 4b to 8           |
| 11   | GPU tests, example and documentation     | 4b to 10                   |                   |
| 12   | Indirect draws with the new shaders      | 11, and all of section 9.4 | 13                |
| 13   | Benchmarks                               | 11                         | 12                |
| 14   | Removing checks and zeroing              | 13                         |                   |

**Step 0: lavapipe.** Remove the skip for vendor `0x10005` from the existing tests, with the current design (R01). If CI fails, limit the skip to
the old Mesa versions. This comes first for two reasons: afterwards, CI has a GPU test of mesh shaders at all, and a failure found
now is lavapipe's or CI's, not the prototype's. It is a small change against trunk, and useful without the prototype. The second part of R01,
the shader that reads the index before a barrier, can use the current syntax too. In the same step, add the two validator runs from
the test plan's section 2.2: `spirv-val --target-env vulkan1.3`, and DXC with `-O3`.

With `--target-env vulkan1.3`, `spirv-val` rejected all seven snapshots with mesh shaders in step 0 (VUID-StandaloneSpirv-None-10684, #7696), because naga puts `Offset` and
`ArrayStride` on types of workgroup variables. S15 and S17 will still have such types. **Decided**: don't write a fix here. #11173 covers mesh shaders, and #11034
covers a part. Both are open and have conflicts. wgpu-hal already hides the error. Until a fix lands, the run ignores this VUID and no other.
Don't just filter the message: `spirv-val` reports only one error per module, so this one can hide another. When a module hits it, validate a copy without these decorations on the types of workgroup variables as well.

**Step 1: base pull requests.** Section 2.1, on `mesh-shader-rework-master` itself, including the fix for section 1.8 with a test: a module with a non-uniform barrier, validated
without the uniformity flag, that needs inlining. _Done when_ all existing naga tests pass, including those of the merged pull requests.

**Step 2: IR.** Sections 4 and 3.1. Files: `naga/src/ir`, `proc`, `common/wgsl/to_wgsl.rs`, `compact`, `back/pipeline_constants.rs`, `inline/adjust.rs`, all matches from
section 4.3, and the few uses in `wgpu-core/src/validation.rs`. Delete the old attributes, built-ins, wrappers and
`analyze_mesh_shader_info`. The backends return a "not implemented" error for the new statements.
The validator checks the handles, expression types and stages of the new statements and accepts them otherwise, without the placement rules, the setter rules and the rules for `V` and `P`, which come
in step 4. Step 3 needs that, because its tests have shaders that must be accepted (W22, W31, I14). It is safe, since no backend can write such a shader yet. Resolve overrides as in section 1.19. Rename
`mesh_shader_primitive_indices_clamp` and add `mesh_shader_output_zero_init`, in `ShaderRuntimeChecks`, wgpu-hal and all places in naga that have it, since steps
6 to 8 need both flags. Remove `MissingPrimitiveIndex` from wgpu-core (section 1.12), which B14 needs. The other mesh checks in
wgpu-core stay as they are until step 10, but read the new `MeshStageInfo`. The SPIR-V frontend maps `PerPrimitiveEXT` to the interpolation, but still rejects the `SPV_EXT_mesh_shader` extension that valid modules with this decoration declare. Delete the snapshots of mesh shaders. _Done when_ everything compiles, I08 and I12 pass on modules built by hand, and no other snapshot changed, except that IR snapshots lose the line `per_primitive: false` of each location.

**Step 3: frontend.** Section 5 and the WGSL backend. Rewrite the inputs from section 3.4 under the names of the test plan's section 7, and enable only
the IR and WGSL output. _Done when_ W01, W02, W07, W08, W12, W22, W27 and W31 pass, I14 passes for S01 to S24, and every error of section 5.3 has a test.

**Step 4: validator.** Sections 6.1, 6.2 and 6.4, section 1.17, and the quad operations of section 1.13. It needs only the IR, and can use modules built by hand until
step 3 is merged. `view_index` is rejected in task shaders and accepted in mesh shaders. Two more things about the maximum counts:

- Resolve the override fields on both early returns of `process_overrides` too (section 1.19), or have `validate_resolved_overrides` reject a module that still has one.
- Reject maximums from overrides that aren't integers. `f32` and `bool` pass today, and fail at pipeline creation with a wrong message.

_Done when_ the rest of W, I01, I02, I03, I19 and V01 pass.

**Step 4b: check of `view_index`.** Section 6.5. Update the comment of `ShaderRuntimeChecks::uniformity_analysis`: turning it off also turns off the rules of spec 3.6, and breaking
them is undefined behavior. _Done when_ V02 to V10 pass.

**Step 5: uniformity.** Section 6.3. Update the comment of `ShaderRuntimeChecks::uniformity_analysis`: the caller must also guarantee that
the arguments of `setMeshOutputs` and `emitMeshTasks` are the same in all invocations. The comment recommends turning the flag off for shaders that were translated from SPIR-V or
other languages. For mesh shaders, say that this is only safe if the original shader followed both groups of rules. Vulkan and D3D12 require the uniform arguments as well, but
SPIR-V has no rules like spec 3.6, so a translated shader may break those without its author knowing. naga's SPIR-V frontend has no mesh shaders, so this is about WGSL that other tools write. _Done when_ all of U passes, including U05 and U06 (section 1.10), and U11 to U13.

**Step 6: shared pass and SPIR-V.** Sections 7 and 8.1. The pass alone has no output to look at, so SPIR-V belongs to
the same step. Do it in three commits: inlining, checks and zeroing with unit tests on the IR, then the backend. This is the
largest step. If one agent can't do it, split after the unit tests. _Done when_ I04 to I07, I09, I10 and I13 pass, the SPIR-V output of all of S passes
both spirv-val runs, the SPIR-V of V20 does too, and R01, X05, X06 and all of B except B01 pass on lavapipe. B01 needs the example, which step 11 ports. Getting
pixels here, before the other backends start, is worth porting the test harness early. These tests don't depend on the new checks in wgpu-core
(step 10), because all their pipelines are valid.

**Step 7: HLSL.** Section 8.2, and sections 1.2, 1.5, 1.9 and 1.23. Two local branches are ready for it:

- `dx12-root-constants` (8c21f03b5) fixes the two root constant bugs of section 9.4. Cherry-pick it before the step. `tests/tests/wgpu-gpu/mesh_shader/mod.rs` conflicts.
- `hlsl-mesh-primitive-semantic` removes the `primitive` semantic from per-primitive locations. This step rewrites the output side, so only the part
  for fragment inputs may still apply.

_Done when_ the HLSL output of all of S and V20 that supports HLSL
passes DXC with `-Od` and `-O3`, S19 also with shader model 6.9, V22 passes, and R02, R04, R07 and all of B except B01 pass on WARP. B14
decides there whether unread outputs can stay (section 1.12). Also test that a fragment entry point can still be written when the module has an unused helper
with mesh statements and `PassOptions::compact` is off. R07 has no GPU test: S08 shows that no function gets the output arrays.

**Step 8: MSL.** Section 8.3. _Done when_ the MSL output of all of S compiles, B except B01 passes on an M3, and the open questions of
section 1.16 are answered there as far as possible (O09, O11, G05, L03, L13 and V19 help). V23 runs mesh pipelines with 3 and 8 views, with and without a task shader. If it fails on the M3, Metal's view limit for mesh pipelines becomes `min(probed, 2)` (section 9.1). The test with the unused helper from step 7 passes for MSL too.

**Step 8b: early benchmark.** A small part of step 13, so that a problem shows early: P01 with 64/124 and workgroup sizes 64 and 128 on an M3, against trunk, and
the same with each of the two flags off (P03 and P04, without the temporary builds). If the checks or the zeroing cost more than a few percent of the GPU time,
or the new design is slower than trunk, report it before going on. Benchmarks need the machine to themselves. _Done when_ the numbers are in the progress table and section 7.7.

**Step 9: limits and features.** Section 9.1 for `wgpu-types`, all adapters, `wgpu-info` and `wgpu-naga-bridge`. wgpu-core's uses
of the removed limits switch to the constants here, so that it compiles.
The base's validation of indirect draws uses some of them too (section 9.4). Check the subgroup rule of section 1.13 and Metal's grid totals, and add
what the branch doesn't have.
Go through the 28 Vulkan properties as in spec 5.3, and put the result there as a table: covered by the baseline, exposed, or irrelevant.
_Done when_ all of H, C28 and C29 pass, and that table exists.

**Step 10: wgpu-core.** Section 9.2 and all of 9.3, because O31 also needs indirect, multi and count draws and bundles. The tests need no GPU: the noop backend is enough if it reports the
mesh shader feature. It includes the checks for multiview. Port `tests/tests/wgpu-validation/api/mesh_shader.rs`, whose four draw tests become V11, and the two payload tests of `workgroup_memory_limits.rs`. Apply every limit only after the overrides are resolved: with
`override O = 0`, naga accepts a maximum of `O - 1u`, and it wraps to 4294967295. The shared location check of step 4 counts a `vec3` or `vec4` of 64-bit
scalars as one location, but [Vulkan](https://docs.vulkan.org/spec/latest/chapters/interfaces.html#interfaces-iointerfaces-locations) says that they consume two. Count two, both
for collisions between `V` and `P` and for the limit. Reject user-defined locations of 31 (`MAX_MESH_OUTPUT_LOCATIONS`) or higher in the outputs of a mesh shader (section 9.1). _Done when_ the rest of C, O31, V11 to V14 and V21 pass.

**Step 11: GPU tests, example, documentation.** Update `metal-mesh-workgroup-count.md`, which names a limit that step 9 removed. Port `tests/tests/wgpu-gpu/mesh_shader`, the example, and
`wgpu/src/documentation/extensions/mesh_shading.rs`, and add changelog fragments. They must cover the limits that step 9 removed and added, and that Metal now needs Apple9. `view_index` no longer works in task shaders, so change
#10804's `wgpu/src/documentation/extensions/multiview.rs` and the comment of `Features::MULTIVIEW`, which says "vertex, fragment, task and mesh shaders". The first should also
name the rules of spec 3.6. Port `PRIMITIVE_INDEX_MESH_NOT_FRAGMENT` (`tests/tests/wgpu-gpu/primitive_index.rs`) to expect success (B14). Check the changelog fragments
`hlsl-msl-mesh-task-nested-inputs.md` and `msl-mesh-clip-distances.md`, because this branch deletes the code that they describe. One fragment must say that quad
operations are now an error in every stage but fragment and compute, including vertex and ray tracing (section 1.13).
_Done when_ B (now with B01), L, O, X and R pass with priority M, and G without its indirect draws, on lavapipe and WARP in CI and on an Apple9 or newer Mac by hand.

V15 to V19 and V23 need multiview, so they run on WARP, on a Mac and on a real Vulkan device. lavapipe doesn't support it.

**Step 12: indirect draws with the new shaders.** What is left of section 9.4: port the tests of the handed-over work to the new syntax, including I18 and I20, and check that the
validation uses the new limits. If a branch of the wgpu manager isn't ready, wait for it. Don't write a second version. Handed over so far are the local branches
`multi-draw-no-split` (50b1be7ad), and `dx12-draw-index`, which is in progress. `num_workgroups` on D3D12 needs a decision first (section 9.4). _Done when_ I15 to I18, I20, G09 to G14, G17 to G22, G24 and G25 pass.

**Step 13: benchmarks.** The full set: P01 to P08, and the device pack D. Compare with trunk on at least Apple, NVIDIA, AMD and one mobile GPU.

**Step 14: removing checks and zeroing.** Section 7.6, only where step 13 shows a cost. Start with the zeroing, which cost more than the checks in step 8b. Measure what the loop bounding of its loop costs, which isn't known (section 7.7). _Done when_ I11 and X02 pass.

### Estimates

Only for the parts that were added to the plan. Rough, in lines. The handed-over work isn't included.

| Part                                             | Source     | Tests              |
| ------------------------------------------------ | ---------- | ------------------ |
| Multiview, first stage (steps 2, 4, 8, 9 and 10) | 100 to 150 | 250                |
| Check of `view_index` (step 4b)                  | 560        | 500                |
| Indirect draws with the new shaders (step 12)    | 20 to 50   | 150, mostly ported |

Snapshots: each backend step creates the ones for its own backend. Nobody regenerates another backend's. After step 8 one
full run must produce no changes.

## 11. Changes to the spec that don't need a decision

Done. The spec has all of them, in sections 3.3 and 5.2.

## 12. Not verified

Apart from steps 0 and 1, no naga or wgpu code was compiled or run for this plan. Step 6 ran the SPIR-V code on lavapipe only. Small HLSL shaders were compiled with DXC 1.9.0.5512 (sections 1.2, 1.5, 1.9, 1.23 and 8.2). Open are:

- Section 1.12: that D3D12 accepts outputs that nobody reads. This comes from its specification. B14 checks it.
- Section 1.5: that `num_workgroups` behind a task shader is the emitted grid on Vulkan and Metal. G14 checks it.
- Section 1.24: that the payload is ordered across a barrier in practice. O34 checks it.
- Section 1.9: whether newer versions of DXC still crash.
- Spec 3.3: that Metal promises the order of primitives. It is tested on an M3 only, and Apple hasn't confirmed it. That D3D12's "redundant shader invocations" are about vertex
  caching is an assumption.
- Section 1.16: everything about Metal there was tested on one M3, and none of it is documented.
- Section 7.7: the speed and the cost of the checks and the zeroing were only measured on one M3, and two of the results aren't explained. That loop bounding is the expensive check is a conclusion from the MSL, not a measurement.
- Spec 3.3: that a filled triangle with a corner at `(0, 0, 0, 0)` draws nothing. No API promises it, and lavapipe draws something if only one corner is there. O04 and O07 check it elsewhere.
- Section 6.5 and spec 5.2, multiview: nothing ran on a Vulkan device. D3D12's checks come from the specification. On Metal,
  with two or more views, a driver bug makes some fragment shaders read wrong per-primitive data and uninitialized memory (section 1.16). wgpu rejects the combinations that failed (section 9.1), but only one M3 was tested, and not every combination.
- Section 9.4: the handed-over work. It comes from reading code. For count draws of mesh shaders on Metal, it was only checked whether anything is drawn (section 2.1).
- Section 2.1: the combined base on D3D12, on Vulkan hardware and in CI. It was only tested on a Mac, with Metal, lavapipe and KosmicKrisp.
