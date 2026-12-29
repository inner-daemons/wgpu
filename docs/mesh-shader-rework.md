# Mesh shader rework: draft

Status: draft for discussion. Nothing here is implemented. It replaces the design in
`wgpu/src/documentation/extensions/mesh_shading.rs` if the prototype works out.

This is both a wgpu implementation plan and a superset of what an upstream WebGPU proposal
would need. Sections 2 to 5 are the proposal. Sections 6 to 9 are the wgpu plan. Section 10
lists alternatives and section 11 the open questions.

Labels used below:

- **Decided**: agreed on, change only deliberately.
- **Proposed**: a suggestion that has not been agreed on yet.
- **Research**: needs facts or measurements first.

## 1. Goals

The current design collects all mesh outputs in a workgroup variable and copies them out in a
wrapper at the end of the entry point. That costs a large workgroup variable, an extra copy of
all data, and a wrapper with barriers.

Goals:

- Write outputs directly, as SPIR-V, HLSL and MSL do.
- Stay safe for untrusted shaders: no undefined behavior, and no uninitialized data visible.
- Keep runtime validation cheap, and remove it where it is provably unnecessary.
- Fix limits to one value where devices agree, and make them adjustable only where that helps.

Not goals for this draft:

- Landing in wgpu. The first implementation is a prototype.
- Apple devices without hardware mesh shaders (before Apple9), and Intel Macs. **Decided**
- Mesh shader queries. **Decided**
- Multiview. Deferred, see section 11.1. **Decided**

## 2. Example

```wgsl
enable wgpu_mesh_shader;

struct Payload {
    color_mask: vec4<f32>,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}
struct PrimitiveOutput {
    @builtin(cull_primitive) cull: bool,
    @location(1) @interpolate(per_primitive) color_mask: vec4<f32>,
}
struct PrimitiveInput {
    @location(1) @interpolate(per_primitive) color_mask: vec4<f32>,
}

const positions = array(
    vec4(0., 1., 0., 1.),
    vec4(-1., -1., 0., 1.),
    vec4(1., -1., 0., 1.),
);
const colors = array(
    vec4(0., 1., 0., 1.),
    vec4(0., 0., 1., 1.),
    vec4(1., 0., 0., 1.),
);

var<task_payload> payload: Payload;

@task
@payload(payload)
@workgroup_size(1)
fn ts_main() {
    payload.color_mask = vec4(1., 1., 0., 1.);
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles)
@payload(payload)
@vertices(3, VertexOutput)
@primitives(1, PrimitiveOutput)
@workgroup_size(1)
fn ms_main() {
    setMeshOutputs(3, 1);

    for (var i = 0u; i < 3u; i++) {
        setVertex(i, VertexOutput(positions[i], colors[i] * payload.color_mask));
    }

    setPrimitiveIndices(0, vec3(0, 1, 2));
    setPrimitive(0, PrimitiveOutput(false, vec4(1., 0., 1., 1.)));
}

@fragment
fn fs_main(vertex: VertexOutput, primitive: PrimitiveInput) -> @location(0) vec4<f32> {
    return vertex.color * primitive.color_mask;
}
```

## 3. WGSL extension

`enable wgpu_mesh_shader;` enables everything in this section. An upstream version would be
called `mesh_shader`.

Task and mesh shaders may use everything that compute shaders may use, including workgroup
memory, storage writes, atomics, barriers and subgroup operations.

### 3.1 The `task_payload` address space

- A module-scope `var<task_payload>` holds the data passed from a task shader workgroup to the
  mesh shader workgroups it dispatches.
- Its type must be constructible and not empty. There is no other minimum size. **Decided**
- It counts as `roundUp(16, SizeOf(T))` bytes towards the workgroup memory limit in both stages, where
  `T` is its type. WebGPU counts workgroup variables the same way. **Decided**
- It is readable and writable in task shaders, and read-only in mesh shaders. A function that
  writes to it can't be called from a mesh shader.
- In a task shader, each workgroup has its own instance, which starts zeroed.
- An entry point names its payload with `@payload(variable)`, and can't use any other
  `task_payload` variable.

Uniformity (**Decided**):

- In task shaders it behaves like workgroup memory: loads are non-uniform.
- In mesh shaders it behaves like a uniform buffer: a load is uniform if the pointer is.

The analysis of a function that reads the payload therefore depends on the stage that calls it.

### 3.2 Task shaders

An entry point with `@task` must have:

- `@workgroup_size`
- `@payload(variable)`. The payload is required because HLSL's `DispatchMesh` requires one. Vulkan
  allows having none. **Decided**
- No return type

#### `emitMeshTasks(x: u32, y: u32, z: u32)`

Dispatches a grid of `x * y * z` mesh shader workgroups and ends the task shader.

Placement rules (**Decided**):

- It is the last statement of the entry point's body, at the top level.
- The entry point calls it exactly once. No other function may call it.
- The entry point has no `return` statement.

Every invocation therefore reaches the call, in uniform control flow, without needing a separate
check. Functions called by the entry point may return wherever they like.

Other rules:

- All three arguments must be uniform. Otherwise it is a shader-creation error, which
  `@diagnostic` can't turn off.
- Payload writes made by any invocation before the call are visible to the mesh shaders.
- If the grid exceeds a limit from section 5, an implementation may make it empty or cap it to a grid
  within the limits. wgpu makes it empty. **Decided**
- An empty grid is valid and dispatches nothing.

A count computed in workgroup memory has to go through `workgroupUniformLoad`, which adds the
barrier that is needed anyway.

### 3.3 Mesh shaders

An entry point with `@mesh(topology)` must have:

- `@workgroup_size`
- `@vertices(max_vertices, V)`, where `V` is the vertex type
- `@primitives(max_primitives, P)`, where `P` is the primitive type, or `@primitives(max_primitives)`
  without one
- No return type

For example, `@mesh(triangles) @vertices(64, VertexOutput) @primitives(124, PrimitiveOutput)`.
**Decided**

It has `@payload(variable)` exactly when the pipeline has a task shader. The types on both sides must
have the same size.

`topology` is `triangles`, `lines` or `points`. `points` is part of the first version, as a separate
feature because D3D12 doesn't support it. It also uses up one output location per vertex, see section
5.2. **Decided**

`max_vertices` and `max_primitives` are override-expressions of type `u32` or `i32`, must be
greater than 0, and are subject to the limits in section 5. Section 5.2 limits the number of locations
in `V` and `P`.

`V` meets the requirements for a structure returned by a vertex shader, including a
`@builtin(position)` member.

`P` is optional, because most shaders are expected not to need it. **Decided** Every member has
one of:

| Attribute                                  | Type                                 | Meaning                                  |
| ------------------------------------------ | ------------------------------------ | ---------------------------------------- |
| `@location(n) @interpolate(per_primitive)` | any type allowed for user-defined IO | Passed to the fragment shader            |
| `@builtin(cull_primitive)`                 | `bool`                               | If true, the primitive is not rasterized |
| `@builtin(primitive_index)`                | `u32`                                | The fragment shader's `primitive_index`  |

Every `@location` member must spell out `@interpolate(per_primitive)`, so that a structure can be
shared with the fragment shader. **Decided**

`V` and `P` share one set of locations, which must not overlap. Primitive indices are not a
member of `P`. **Decided**

#### `setMeshOutputs(vertex_count: u32, primitive_count: u32)`

Sets how many vertices and primitives the workgroup outputs.

Placement rules (**Decided**):

- It is a statement at the top level of the entry point's body.
- The entry point calls it exactly once. No other function may call it.
- No `return` statement precedes it in the entry point, not even a uniform one. To output
  nothing, call `setMeshOutputs(0, 0)` and then return.
- No setter call precedes it, directly or through a called function.

As with `emitMeshTasks`, this guarantees uniform control flow and exactly one call per invocation.

Other rules:

- Both arguments must be uniform, with the same error rules as `emitMeshTasks`. Every
  invocation therefore knows the counts, which makes the later checks cheap. **Decided**
- Each count is clamped to its declared maximum.
- With zero vertices, no primitives are output.
- With a count of zero, invocations still run to completion. See the note in section 12. **Decided**
- All output vertices, primitives and primitive indices start zeroed. A primitive whose indices
  are never set uses vertex 0 for each corner.
- Writes to outputs after the call are ordered after the zeroing. The call is not a
  `workgroupBarrier`, and shaders must not rely on it as one.

#### Setters

| Function                             | `value`                                                            |
| ------------------------------------ | ------------------------------------------------------------------ |
| `setVertex(i: u32, value: V)`        | The vertex type                                                    |
| `setPrimitive(i: u32, value: P)`     | The primitive type. An error if the entry point has none           |
| `setPrimitiveIndices(i: u32, value)` | `vec3<u32>` for triangles, `vec2<u32>` for lines, `u32` for points |

- Any function may call them, at any point after `setMeshOutputs`, in non-uniform control flow
  too.
- Helper functions follow ordinary type checking. A function that uses a setter, directly or through
  other functions, can only be called from entry points that match what the setter takes:
  `setVertex` needs the same vertex type, `setPrimitive` the same primitive type, and
  `setPrimitiveIndices` the same topology. Nothing else has to match, including the maximum counts.
  **Decided**
- If `i` is not less than the count, the write is either dropped or goes to another element that
  is in range.
- A vertex index in `setPrimitiveIndices` that is not less than the vertex count is replaced by
  some valid index. With zero vertices there would be none, but then there are no primitives either,
  so there is no index to replace. **Decided**
- Two writes to the same element from different invocations without a `workgroupBarrier` between
  them are a data race. The element then holds a mix of the written values, but never
  uninitialized data.
- Outputs can't be read back. A shader that needs to read its vertices, for example to compute
  face normals, keeps them in its own workgroup array.

### 3.4 Fragment shaders

- `@interpolate(per_primitive)` is allowed on user-defined inputs. It replaces the current
  `@per_primitive` attribute. **Decided** in direction, the name is open.
- It can't be combined with a sampling parameter, and integer types don't also need `flat`.
- Such an input must match a member of `P` in location, type and interpolation.
- `@builtin(primitive_index)` can be used in a mesh pipeline only if `P` contains it.

### 3.5 Built-in inputs

| Built-in                    | Task | Mesh                                       |
| --------------------------- | ---- | ------------------------------------------ |
| Compute and subgroup inputs | yes  | yes                                        |
| `draw_index`                | yes  | only without a task shader in the pipeline |
| `view_index`                | no   | no, until multiview is designed            |

With a task shader, `workgroup_id`, `global_invocation_id` and `num_workgroups` in the mesh
shader refer to the grid dispatched by that task shader workgroup.

## 4. Host API

The existing API stays:

- `Device::create_mesh_pipeline` with an optional task stage and a required mesh stage
- `RenderPass::draw_mesh_tasks(x, y, z)`
- `draw_mesh_tasks_indirect`, `multi_draw_mesh_tasks_indirect` and
  `multi_draw_mesh_tasks_indirect_count`

Pipeline creation additionally checks:

- The payload is present on both sides or neither, with equal sizes.
- `primitive.topology` is the list topology that matches the shader's: `TriangleList`, `LineList` or
  `PointList`. `primitive.strip_index_format` is `None`. wgpu-core already checks both, and the checks
  stay. **Decided**
- Fragment inputs match `V` and `P`, including per-primitive interpolation.
- The limits in section 5, after overrides are resolved.

Indirect draws need the same validation as indirect dispatches, but against the task or mesh grid
limits, depending on the pipeline (#9124). An invalid grid becomes empty. This work should follow
the planned change of wgpu's indirect draws to match Chrome's API.

Features:

- Base: mesh shaders
- Secondary: point primitives, in the first version
- Secondary: multiview, later

## 5. Limits

**Decided**. A fixed limit has the same value on every device. An adjustable limit has a default, and
a device can be requested with a higher value if the adapter supports it.

| Limit                                                       | Default                         | Kind                                  |
| ----------------------------------------------------------- | ------------------------------- | ------------------------------------- |
| Output vertices / primitives                                | 256 / 256                       | Fixed                                 |
| Invocations per workgroup, and workgroup size per dimension | 128                             | Fixed                                 |
| Task grid                                                   | 65535 per dimension, 2^22 total | Fixed                                 |
| Mesh grid per dimension                                     | 65535                           | Fixed                                 |
| Mesh grid total                                             | 2^20 - 1, the maximum on Apple9 | Adjustable                            |
| Payload size                                                | 15360 bytes                     | Adjustable, 16384 on many devices     |
| Task workgroup memory, including payload                    | 32752 bytes                     | Adjustable                            |
| Mesh workgroup memory, including payload                    | 28672 bytes                     | Adjustable                            |
| Output locations                                            | 8                               | Adjustable, up to 31, see section 5.2 |

The defaults are the baseline. A device that misses any part of it doesn't get mesh shaders. This only
affects a few old or broken drivers, listed in section 5.1. **Decided**

The baseline comes from comparing the APIs. Vulkan's required minimums for `VK_EXT_mesh_shader` are
almost the same as D3D12's limits, and most devices in the
[Vulkan hardware database](https://vulkan.gpuinfo.org) meet them.

| What                            | D3D12        | Vulkan required minimum | Lowest reported (Vulkan) | Metal, Apple9+                          | Baseline             |
| ------------------------------- | ------------ | ----------------------- | ------------------------ | --------------------------------------- | -------------------- |
| Grid size per dimension         | below 64k    | 65535                   | 65535                    | see total                               | 65535                |
| Task grid total                 | 2^22         | 2^22                    | 2^22                     | no practical limit                      | 2^22                 |
| Mesh grid total                 | 2^22         | 2^22                    | 2^22                     | 1048575 on Apple9, 4194303 on Apple10+  | 1048575 (2^20 - 1)   |
| Invocations per workgroup       | 128          | 128                     | 128                      | 1024                                    | 128                  |
| Workgroup size per dimension    | 128          | 128                     | 128                      | 1024                                    | 128                  |
| Payload bytes                   | 16384        | 16384                   | 16384                    | 16384, 16352 in the worst case          | 15360, see 5.2       |
| Task workgroup memory           | 32768        | 32768                   | 32752                    | 32752                                   | see next row         |
| Task workgroup memory + payload | 32768        | 32768                   | 32768                    | payload not counted                     | 32752                |
| Mesh workgroup memory + payload | 28672        | 28672                   | 28672                    | with output: 61440, payload not counted | 28672                |
| Output vertices                 | 256          | 256                     | 256                      | 256                                     | 256                  |
| Output primitives               | 256          | 256                     | 256                      | 256                                     | 256                  |
| Output memory                   | 32768        | 32768                   | 32768                    | 32768                                   | always met, see 5.2  |
| Payload + output memory         | 47k          | 48128 (47k)             | 48128                    | payload not counted (M3)                | always met, see 5.2  |
| Output components, `V` and `P`  | 32 vec4 rows | 128                     | 127                      | 8 vec4 at 256 / 256 outputs             | 8 locations, see 5.2 |
| Output layers                   | 8            | 8                       | 8                        | texture layers                          | not exposed          |

"Lowest reported" leaves out the broken reports from section 5.1. Other sources are the D3D12 mesh
shader specification, the Vulkan required limits table, and wgpu-hal's adapter code for Metal. The 128
invocations for D3D12 are documented for mesh shaders. wgpu-hal currently reports the compute limit
for task shaders there, which needs checking.

Metal's memory limits were measured by creating pipelines on an M3:

- Mesh workgroup memory and output memory together can take 61440 bytes. That leaves exactly 28672
  bytes of workgroup memory next to 32768 bytes of output.
- The payload doesn't count as workgroup memory in either stage. In D3D12 it counts in both, and
  Vulkan's combined limits have the same effect, so the limits here include it.
- An Apple talk from WWDC22 says that a mesh can't exceed 16 KB. The M3 accepts 32768 bytes, but
  other devices with Apple9 or newer are unchecked.

Mesh grid totals on Metal are one less than a power of two. wgpu-hal currently reports 2^20 and 2^22,
which is one too many.

wgpu currently enforces none of the combined memory limits, nor the output memory limit.

### 5.1 Hardware database results

Collected on 2026-12-27 from about 675 devices that report `VK_EXT_mesh_shader`, about 100 of them on
Android. Values are self-reported, and one device can appear once per driver or spelling of its name.

Below the baseline, or broken:

- Three Qualcomm devices report zero for every limit, and five more report a grid total of 65535, at
  least four of them with an output memory of zero. These are mostly 512.819 drivers and a Turnip wrapper.
- Two reports for an Apple M4 come from a Vulkan driver on macOS, where wgpu normally uses Metal. Driver
  0.2.2209 reports an output memory and granularity of 0, and 0.2.2211 an output memory of 12284.

None of these get mesh shaders, and neither do old AMD drivers with a granularity of 1024 (section
5.2).

Slightly below the Vulkan minimum:

- 127 output components on 106 AMD and Samsung devices. 31 full locations fit everywhere.
- 32752 bytes of task workgroup memory on 4 devices.

Multiview:

- 108 devices report a maximum of 0 views and 103 a maximum of 1. These include Intel Arc and llvmpipe,
  which therefore can't combine multiview with mesh shaders. The others report 4, 6 or 8 views.

### 5.2 Output locations and memory

#### Rule

**Decided**. Let `LV` and `LP` be the number of locations per vertex and per primitive, and `NV` and
`NP` the declared maximum vertex and primitive counts. A mesh shader must meet both:

- `LV + LP <= maxMeshOutputLocations`
- `roundUp(32, NV) * LV + roundUp(32, NP) * LP <= 2048`

**Decided**: locations are counted like this:

- Each user-defined member and each built-in, including the position, counts as one location.
- `clip_distances` counts as one location per element.
- Primitive indices don't count.
- With `points`, one more location per vertex counts towards `LV`, on every backend. Without
  `maintenance5`, Vulkan requires a mesh shader that outputs points to write `PointSize`
  (VUID-RuntimeSpirv-MeshEXT-09218). WGSL has no point size, so naga adds a hidden output, which counts
  in the driver's formula.

In short: up to 8 counted locations always work, and more need smaller maximum counts.

`maxMeshOutputLocations` (`max_mesh_output_locations` in wgpu) is 8 by default and can be raised to at
most 31. If the device allows it, 128 vertices and 128 primitives can have 16 locations, and 64 vertices
and 124 primitives can have 28 per vertex and 2 per primitive. With `points`, one of the locations per
vertex is the extra one.

`max_inter_stage_shader_variables` still applies to user-defined locations.

#### Reasons

Counting each built-in as a location matches Vulkan: "With the exception of primitive indices, all
output built-ins and custom attributes count", with 4 scalars per location, and an array of `n` elements
takes `n` locations. Vulkan doesn't say how a single built-in maps to locations, so a full one each is
the safe reading. D3D12 counts single scalars, so the rule can be stricter than D3D12 needs, but never
allows too much.

Vulkan and D3D12 calculate the output size in the same way, apart from the rounding `g`:

```text
roundUp(g, NV) * 16 * LV + roundUp(g, NP) * 16 * LP <= 32768
```

The second condition of the rule is this formula with `g = 32`, divided by 16. D3D12 uses `g = 32` and
counts single scalars. Vulkan counts whole locations, built-ins included, and lets the driver report
`g`. Its specification caps `g` at 32, but drivers report more:

| Granularity | Reports | Which                                                                                   |
| ----------- | ------- | --------------------------------------------------------------------------------------- |
| 1           | 266     | Includes Mesa on AMD, and AMD's own driver from 2.0.406                                 |
| 8           | 25      | Intel on Mesa                                                                           |
| 32          | 224     | Includes NVIDIA, Intel on Windows, and Qualcomm Adreno from 512.886/887                 |
| 128         | 16      | AMD RX 9000 series and Radeon AI PRO R9700 with drivers before 2.0.406, Samsung Xclipse |
| 256         | 178     | Older drivers from AMD and Qualcomm                                                     |
| 1024        | 12      | AMD's own driver, very old versions                                                     |

With `g = 256`, all shaders are treated as if they output 256 vertices and 256 primitives, so they can
never have more than 8 locations in 32768 bytes, and reducing the maximum counts doesn't help. A shader
with 64 vertices, 124 primitives, 8 locations in `V` and 2 in `P` counts as 40960 bytes, which is over
the limit. With `g = 32` it counts as 12288 bytes.

wgpu trusts the limits that Vulkan reports, and never exposes the granularity. **Decided** Instead, an
adapter reports the highest `maxMeshOutputLocations`, up to 31, for which every shader that meets the
rule also meets the driver's formula:

| Granularity              | Output memory   | `maxMeshOutputLocations` |
| ------------------------ | --------------- | ------------------------ |
| 32, on D3D12             | 32768           | 31                       |
| At most 32, on Vulkan    | 32768 or higher | 31                       |
| 128, on Vulkan           | 65536           | 22                       |
| 128 or 256, on Vulkan    | 32768           | 8                        |
| More than 256, on Vulkan | any             | No mesh shaders          |

The cap of 31 comes from the devices that report 127 output components. Of 539 device names in the
database, 392 have a driver that allows more than 8 locations. These are names, not market share.

8 locations are about half of what vertex shaders get: WebGPU guarantees them 16 user-defined variables,
not counting the position. A higher default isn't possible without lowering the output counts, because
D3D12 and Apple9 also stop at 8 `vec4`s, including the position, with 256 vertices and 256 primitives.

#### Payload

8 locations with 256 vertices and 256 primitives take exactly 32768 bytes, for every granularity up
to 256. Together with a payload of 15360 bytes, that is exactly 48128 bytes, which is the lowest combined
limit. NVIDIA reports this value, and D3D12 has the same limit.

**Decided**: on Vulkan, an adapter reports this payload limit, so that no combined rule is needed:

```text
min(maxTaskPayloadSize, maxMeshPayloadAndOutputMemorySize - maxMeshOutputMemorySize)
```

### 5.3 Remaining work

**Research**

- Go through each of the 28 Vulkan properties and mark it as covered by the baseline, exposed, or
  irrelevant.
- Check Metal's output memory on devices with Apple9 or newer other than the M3, because of the 16 KB
  statement.
- Find out which `maxMeshOutputLocations` to report on Metal.

**Decided**: report these preferences in `AdapterInfo`, not as limits: preferred task and mesh
workgroup sizes, whether compact output is preferred, whether an invocation should write the
vertex matching its own index, and whether `cull_primitive` is a good idea. The preferred mesh
workgroup sizes in the database range from 16 to 1024, so this information is useful.

## 6. Runtime validation and its cost

### 6.1 What the APIs leave undefined

| Undefined in Vulkan and D3D12                              | Prevented by                         |
| ---------------------------------------------------------- | ------------------------------------ |
| Output call missing, repeated or in divergent control flow | Placement rules, statically          |
| Writing an output before the counts are set                | Placement rules, statically          |
| Counts above the declared maximum                          | Clamp, once per invocation           |
| Output index not below the count                           | Check for each setter call           |
| Vertex index not below the vertex count                    | Clamp for each `setPrimitiveIndices` |
| Task grid above the limits                                 | Check, once per workgroup            |
| Outputs never written                                      | Zero-initialization                  |

### 6.2 The checks

Native users can turn these checks and the zero-initialization off with flags in `ShaderRuntimeChecks`,
which need the unsafe `create_shader_module_trusted`. Their cost therefore mainly matters for the web.
**Decided**

- `task_shader_dispatch_tracking`, which exists today, covers the task grid check.
- `mesh_shader_output_checks` covers the count clamps, setter index checks and vertex index clamp. It
  replaces the existing `mesh_shader_primitive_indices_clamp`, which nothing implements.
- `mesh_shader_output_zero_init` covers zero-initialization of the mesh outputs, see section 6.4.

```wgsl
// setMeshOutputs(v, p)
nv = min(v, MAX_VERTICES);
np = min(p, MAX_PRIMITIVES);
if (nv == 0 || np == 0) { nv = 0; np = 0; } // implementation detail

// setVertex(i, value)
if (i < nv) { vertices[i] = value; }

// setPrimitive(i, value)
if (i < np) { primitives[i] = value; }

// setPrimitiveIndices(i, value)
if (i < np) { indices[i] = min(value, vec3(nv - 1)); }
```

naga's SPIR-V, HLSL and MSL backends already check task grids (`task_dispatch_limits`), including for
`x * y * z` overflowing a `u32`. The shared pass implements the mesh shader checks.

- `nv` and `np` are private to each invocation. They hold the same values everywhere because the
  arguments are uniform.
- `nv - 1` can't wrap: `i < np` implies `np > 0`, which implies `nv > 0`.
- Clamping `i` instead of branching fails for a count of zero, since no element is valid. See
  section 12.

### 6.3 Removing checks

The same analysis as for bounds check elision should apply:

- `for (var i = local_index; i < count; i += workgroup_size)`, where `count` is what was passed to
  `setMeshOutputs`. This is the usual pattern for mesh shaders. It is only valid if the count
  wasn't clamped, so the declared maximum needs to be proven too, or the clamped value compared.
- Constant indices with constant counts.
- Constant vertex indices with a constant vertex count.

### 6.4 Zero-initialization

Only elements below the counts are zeroed, so small and empty meshlets cost less than they do
today. The work is spread over the invocations, followed by a barrier:

```wgsl
for (var i = local_index; i < nv; i += WORKGROUP_SIZE) { vertices[i] = V(); }
for (var i = local_index; i < np; i += WORKGROUP_SIZE) { indices[i] = vec3(0); primitives[i] = P(); }
barrier();
```

Setters write whole structures, so there are no partially written elements. Zeroing and its barrier
can be dropped when every element is provably written, for example by the loop in 6.3 when nothing
can leave it early.

Zero-initialization of the mesh outputs has its own flag (section 6.2). `zero_initialize_workgroup_memory`
in `PipelineCompilationOptions` does not cover them, and its documentation must say so. That field can
be set from safe code, and primitive indices that were never written could then be garbage and point
outside the vertex array. The checks can't catch this, since they run in setters that were never called.
`ShaderRuntimeChecks` needs unsafe code. **Decided**

**Decided**: we assume that a barrier orders writes to outputs from different invocations, on every API.

- D3D12 calls the outputs shared arrays, and says that the last value written is the one used.
  [DXC PR #7242](https://github.com/microsoft/DirectXShaderCompiler/pull/7242) says that the indices
  array is shared across invocations, so only touched elements may be written.
- GLSL promises this order after `barrier()`, and Mesa implements it.
- Vulkan's text only has a wording gap.
- No statement was found for Metal.

Testing it, mainly on Vulkan and Metal, is low priority and blocks nothing. If it fails somewhere, the
fallback is to track which elements were written and zero the rest at the end.

## 7. Naga

### 7.1 IR

**Proposed**:

- `Statement::EmitMeshTasks { group_count: [Handle<Expression>; 3] }`
- `Statement::SetMeshOutputs { vertex_count, primitive_count }`
- `Statement::SetMeshVertex { index, value }`
- `Statement::SetMeshPrimitive { index, value }`
- `Statement::SetMeshPrimitiveIndices { index, value }`
- `MeshStageInfo` loses `output_variable`, and `primitive_output_type` becomes optional.
- The built-ins `mesh_task_size`, `vertex_count`, `primitive_count`, `vertices`, `primitives`,
  `triangle_indices`, `line_indices` and `point_index` are removed.
- `Binding::Location::per_primitive` becomes an `Interpolation` value.

### 7.2 Validator

- Checks the placement rules, which only needs a walk over the entry point's top-level block and
  a per-function flag for "calls a setter".
- `FunctionInfo` records which vertex type, primitive type and topology a function requires, each only
  if it uses the matching setter. Conflicts are reported at the call.
- The check that rejects payloads under 4 bytes is removed. **Decided**
- Argument uniformity comes from the uniformity analysis (#11056). `task_payload` has to depend on the
  stage: non-uniform in task shaders, uniform in mesh shaders. Neither analysis does that yet. The
  existing one in `naga/src/valid/analyzer.rs` treats it as uniform in every stage, which is wrong for
  task shaders. #11056 treats it as non-uniform in every stage, which is too strict for mesh shaders.

### 7.3 Shared IR pass

All backends need the checks and zero-initialization from section 6, so they belong in one pass:

1. Inline every function that calls a setter, recursively, into the entry point.
2. Insert the count clamps, checks and zero-initialization.
3. Remove what is provably unnecessary.

The helper function rule in section 3.3 is a WGSL rule. The backends depend on more properties of the
entry point, including the maximum counts, so a helper can't be translated once and shared. Inlining
solves that:

| Setter                | SPIR-V and HLSL depend on      | MSL depends on                           |
| --------------------- | ------------------------------ | ---------------------------------------- |
| `setVertex`           | `V` and the vertex maximum     | `V`, `P`, both maximums and the topology |
| `setPrimitive`        | `P` and the primitive maximum  | The same five                            |
| `setPrimitiveIndices` | Topology and primitive maximum | The same five                            |

- MSL: all five are part of the mesh object's type.
- SPIR-V: output variables belong to an entry point and have fixed array sizes.
- HLSL: outputs are entry point parameters. Passing them to functions as `inout` works in DXC,
  but isn't clearly documented.

After the pass, backends translate the statements directly. A backend must return an error if it
meets a setter outside an entry point, instead of writing bad code.

### 7.4 Backends

|                       | SPIR-V                     | HLSL                  | MSL                                                |
| --------------------- | -------------------------- | --------------------- | -------------------------------------------------- |
| `emitMeshTasks`       | `OpEmitMeshTasksEXT`       | `DispatchMesh`        | `set_threadgroups_per_grid`, first invocation only |
| `setMeshOutputs`      | `OpSetMeshOutputsEXT`      | `SetMeshOutputCounts` | `set_primitive_count`, first invocation only       |
| `setVertex`           | One store per output array | Element store         | `set_vertex`                                       |
| `setPrimitive`        | One store per output array | Element store         | `set_primitive`                                    |
| `setPrimitiveIndices` | Store to the indices array | Element store         | One `set_index` per corner                         |

- **SPIR-V**: built-ins go in one array of structures, except the indices and `CullPrimitiveEXT`,
  which get their own arrays. Each location also gets its own array. Some drivers misbehave with
  other valid layouts.
- **HLSL**: `DispatchMesh` and `EmitMeshTasksEXT` already imply a barrier, so payload writes need no
  extra one. The payload is a `groupshared` variable in task shaders and an `in` parameter in mesh
  shaders. DXC's validator rejects payloads under 4 bytes in task shaders, such as a single `f16`. This
  looks like a DXC bug, and SPIR-V and Metal have no minimum. naga pads small payloads for HLSL, and
  the rounding to 16 bytes in section 3.1 already covers the padding. **Decided**
- **MSL**: whether payload writes need an explicit barrier has to be checked. Without `P`, the mesh
  object uses `void` as its primitive type.

### 7.5 SPIR-V input

Not planned for the prototype, but the IR shouldn't rule it out. SPIR-V writes single members of
separate output arrays, which don't map to whole-structure setters.

**Decided**: the frontend gives each output array a workgroup variable and wraps the entry point.
The wrapper runs the original code, then a barrier, then `SetMeshOutputs` with the stored counts, and
then copies everything through the setters. That needs no additional IR and performs about as well as
today's design.

## 8. Prototype plan

Branch: `mesh-shader-rework-master`, off trunk. The prototype replaces the current design.

Treat this as a rewrite, not a port. Nearly every part of the current implementation changes or
disappears, including the entry point wrappers, so it is only a loose reference. What stays useful is
its knowledge of driver quirks, such as the SPIR-V output layout, and its tests. **Decided**

It builds on:

| Dependency                                  | Needed for                          |
| ------------------------------------------- | ----------------------------------- |
| Uniformity analysis (#11056)                | Uniform arguments                   |
| IR pass stack and inlining (#10409, #10355) | The shared pass                     |
| Static workgroup memory in MSL (#10800)     | Removing the mesh shader workaround |
| Indirect draws matching Chrome's API        | Indirect validation, can come later |

Suggested order:

1. WGSL frontend, IR and validator, with snapshot and error tests
2. Shared pass, without removing any checks
3. SPIR-V, HLSL and MSL backends
4. wgpu-core validation and limits, then the example and GPU tests
5. Benchmarks against the current design
6. Removal of unnecessary checks and zero-initialization

### Changes for existing users

| Now                                                           | New                                        |
| ------------------------------------------------------------- | ------------------------------------------ |
| `@mesh(var)` with an output structure                         | `@mesh(..) @vertices(..) @primitives(..)`  |
| Writes to `out.vertices[i]`                                   | `setVertex(i, ..)`, with a whole structure |
| `@builtin(triangle_indices)` in `P`                           | `setPrimitiveIndices`                      |
| `vertex_count` and `primitive_count` members, set at any time | `setMeshOutputs`, before any output        |
| `-> @builtin(mesh_task_size) vec3<u32>`                       | `emitMeshTasks` as the last statement      |
| `@per_primitive`                                              | `@interpolate(per_primitive)`              |
| Reading outputs back                                          | A separate workgroup array                 |

Also:

- The wgpu `Limits` fields for limits that are now fixed, such as `max_mesh_output_vertices` and the task
  and mesh invocation limits, are removed. **Decided**
- `ShaderRuntimeChecks::mesh_shader_primitive_indices_clamp` becomes `mesh_shader_output_checks`, and
  `mesh_shader_output_zero_init` is new.
- `zero_initialize_workgroup_memory` doesn't cover mesh outputs.

## 9. Testing

- Each placement and typing rule, with one accepted and one rejected shader
- Non-uniform arguments, including values that come from the payload in each stage
- Counts of zero, at the maximum and above it, including zero vertices with a nonzero primitive count
- Out-of-range output and vertex indices
- Outputs that are never written: they must be zero
- Zero-initialization order: one invocation zeroes an element, another writes it (low priority, mainly
  on Vulkan and Metal)
- Outputs stay zeroed with `zero_initialize_workgroup_memory` turned off
- Each mesh flag in `ShaderRuntimeChecks` turned off on its own
- Setters called from nested functions that are shared between entry points, with different maximum
  counts and with a mismatch of each type and of the topology
- A `primitive.topology` that doesn't match the shader's, and a set `strip_index_format`
- Each limit at its boundary, alone and combined
- The output location rule at 8 locations and above, with built-ins and `clip_distances`
- Payloads under 4 bytes, on every backend
- Point primitives, where supported
- No primitive type, and a primitive type with only built-ins
- Storage writes after `setMeshOutputs(0, 0)`: they must happen
- A wide range of devices, once the design has settled

Benchmarks: the current design against the new one, `min` against a branch in setters, the cost of
zero-initialization, and the cost of index clamping.

## 10. Alternatives

**Outputs in a workgroup variable** (the current design). It has no ordering rules, allows reading
back and is easy to validate. Rejected because of the extra copy, the workgroup memory and the
wrapper.

**Returning `@builtin(mesh_task_size) vec3<u32>` from task shaders** (the current design). It allows
divergent returns, but naga then has to wrap the entry point and add a barrier, and the value of one
invocation is silently used. It could still be offered upstream if `emitMeshTasks` proves unpopular.

**A returned task size that must be uniform.** It needs no wrapper. Rejected because it attaches too
many special rules to `return`.

**Allowing a uniform `return` before `setMeshOutputs`.** D3D12 and GLSL allow it. Rejected as an edge
case without a benefit, since setting zero counts does the same.

**Using the first invocation's arguments**, as the native APIs do. Other invocations then don't know
the real counts, and checking indices would need a broadcast through workgroup memory.

**Setters only in the entry point.** It avoids inlining, but makes helper functions much less useful.

**Sharing helpers without inlining.** naga could duplicate a helper for each combination of properties,
or use templates in HLSL and MSL. Inlining needs no extra work per backend.

**A separate `@topology` attribute.** Replaced by the argument of `@mesh`.

## 11. Open questions

### 11.1 Multiview

At least one wgpu user combines mesh shaders with multiview for VR, so this needs a real answer
after the first draft.

Planned direction: follow the rules that Vulkan and D3D12 share.

- `view_index` is not available in task shaders. The current documentation says it
  is, and naga's validator accepts it.
- In mesh shaders, these must not depend on `view_index`: the output counts, the element that a
  setter writes, and the vertex indices of primitives. Vertex and primitive attributes may.
- Vulkan and D3D12 also restrict indexing workgroup and private arrays with values that depend on
  `view_index`.

The likely reason is that some hardware runs a mesh shader once for all views, and duplicates only
the attributes that differ. The dependency check could reuse the uniformity graph.

Attributes that depend on the view count once per view towards output memory, in both Vulkan and D3D12.
The location rule in section 5.2 has to include that.

Still to answer: whether multiview lowers other limits, how support differs between drivers, and what
Metal allows.

### 11.2 Others

1. Is `per_primitive` the right name for the interpolation type?
2. Should setters also accept `i32` indices, as array indexing does?
3. Is `primitive_index` worth having as an output? It mainly helps to share fragment shaders with
   vertex pipelines.
4. Should a pipeline be allowed to have a payload in the mesh shader without a task shader?
5. Should the layer (`render_target_array_index`) be an output at some point?

## 12. Note: leaving room for dropping side effects

This draft says that invocations keep running after `setMeshOutputs` with a zero count, so storage
writes after it still happen. Depending on which implementation turns out to be fastest, we might
want to let implementations drop side effects in certain cases. This is worth revisiting with
benchmarks, because it would be visible to shaders and hard to change later.

The options are:

1. **Must end**: with a zero count, invocations end at `setMeshOutputs`. Afterwards both counts are at
   least 1, so setters can use `min(i, count - 1)` instead of a branch. It affects shaders the most,
   because an ordinary-looking call can end the shader.
2. **May end**: an implementation chooses, so storage writes after the call would be unportable.
3. **Must continue, optimized**: end early only if nothing after the call has side effects, which no
   shader can observe. Setters use `min` in that case and a branch otherwise. The specification
   doesn't need to mention it.
4. **Must continue, always branch**: this draft.

Option 3 remains possible under this draft, because an out-of-range write may either be dropped or go
to another element. Options 1 and 2 would need a change to the specification.
