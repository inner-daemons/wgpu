# Mesh shader rework: draft 1

Status: draft for discussion. Nothing here is implemented. It replaces the design in
`wgpu/src/documentation/extensions/mesh_shading.rs` if the prototype works out.

This is both a wgpu implementation plan and a superset of what an upstream WebGPU proposal
would need. Sections 2 to 5 are the proposal. Sections 6 to 9 are the wgpu plan. Section 10
lists alternatives and section 11 the open questions.

Labels used below:

- **Decided**: agreed on, change only deliberately.
- **Proposed**: a suggestion that has not been discussed in detail.
- **Research**: needs facts or measurements first.

## 1. Goals

The current design collects all mesh outputs in a workgroup variable and copies them out in a
wrapper at the end of the entry point. That costs a large workgroup variable, an extra copy of
all data, and a wrapper with barriers.

Goals:

- Write outputs directly, as SPIR-V, HLSL and MSL do.
- Stay safe for untrusted shaders: no undefined behavior, and no uninitialized data visible.
- Keep runtime validation cheap, and remove it where it is provably unnecessary.
- Use one fixed set of limits as far as possible, and add new limits only when needed.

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

@mesh
@payload(payload)
@vertices(VertexOutput, 3)
@primitives(triangles, 1, PrimitiveOutput)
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
- Its type must be constructible and at least 4 bytes in size.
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
- `@payload(P)`. The payload is required because HLSL's `DispatchMesh` requires one. **Decided**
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
- If the grid exceeds a limit from section 5, it is replaced by an empty grid.
- An empty grid is valid and dispatches nothing.

A count computed in workgroup memory has to go through `workgroupUniformLoad`, which adds the
barrier that is needed anyway.

### 3.3 Mesh shaders

An entry point with `@mesh` must have:

- `@workgroup_size`
- `@vertices(V, max_vertices)`
- `@primitives(topology, max_primitives)` or `@primitives(topology, max_primitives, P)`
- No return type

It has `@payload(P)` exactly when the pipeline has a task shader. The types on both sides must
have the same size.

`topology` is `triangles`, `lines` or `points`. `points` needs a separate extension, because
D3D12 doesn't support it.

`max_vertices` and `max_primitives` are override-expressions of type `u32` or `i32`, must be
greater than 0, and are subject to limits.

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
- If either count is zero, both become zero and the workgroup outputs nothing. Its invocations
  still run to completion. See the note in section 12.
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
- A function that calls them, directly or indirectly, can only be used by mesh shaders whose `V`,
  `P` and topology match. The maximum counts don't matter, so such a function can be shared
  between entry points with different maximums.
- If `i` is not less than the count, the write is either dropped or goes to another element that
  is in range.
- A vertex index in `setPrimitiveIndices` that is not less than the vertex count is replaced by
  some valid index.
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
- `primitive.topology` agrees with the shader's topology. **Proposed**: remove the redundancy, or
  define which one wins.
- Fragment inputs match `V` and `P`, including per-primitive interpolation.
- The limits in section 5, after overrides are resolved.

Indirect draws need the same validation as indirect dispatches, but against the task or mesh grid
limits, depending on the pipeline (#9124). An invalid grid becomes empty. This work should follow
the planned change of wgpu's indirect draws to match Chrome's API.

Features:

- Base: mesh shaders
- Secondary: point primitives
- Secondary: multiview, later

## 5. Limits

Vulkan's required minimums for `VK_EXT_mesh_shader` are almost the same as D3D12's limits. Most
devices in the [Vulkan hardware database](https://vulkan.gpuinfo.org) meet them, so a fixed baseline
works. Output memory needs the most care.

| What                            | D3D12        | Vulkan required minimum | Lowest reported (Vulkan) | Metal, Apple9+                  | Proposed baseline          |
| ------------------------------- | ------------ | ----------------------- | ------------------------ | ------------------------------- | -------------------------- |
| Grid size per dimension         | below 64k    | 65535                   | 65535                    | see total                       | 65535                      |
| Task grid total                 | 2^22         | 2^22                    | 2^22                     | no practical limit              | 2^22                       |
| Mesh grid total                 | 2^22         | 2^22                    | 2^22                     | 2^20 on Apple9, 2^22 on Apple10 | **open**: 2^20, or a limit |
| Invocations per workgroup       | 128          | 128                     | 128                      | 1024                            | 128                        |
| Workgroup size per dimension    | 128          | 128                     | 128                      | 1024                            | 128                        |
| Payload bytes                   | 16384        | 16384                   | 16384                    | 16352                           | 15360, see 5.2             |
| Task workgroup memory           | 32768        | 32768                   | 32752                    | research                        | 32752                      |
| Task workgroup memory + payload | 32768        | 32768                   | 32768                    | research                        | 32768                      |
| Mesh workgroup memory + payload | 28672        | 28672                   | 28672                    | research                        | 28672                      |
| Output vertices                 | 256          | 256                     | 256                      | 256                             | 256                        |
| Output primitives               | 256          | 256                     | 256                      | 256                             | 256                        |
| Output memory                   | 32768        | 32768                   | 32768                    | research                        | always met, see 5.2        |
| Payload + output memory         | 47k          | 48128 (47k)             | 48128                    | research                        | always met, see 5.2        |
| Output components, `V` and `P`  | 32 vec4 rows | 128                     | 127                      | research                        | 8 locations, see 5.2       |
| Output layers                   | 8            | 8                       | 8                        | texture layers                  | not exposed                |

"Lowest reported" leaves out the broken reports from section 5.1. Other sources are the D3D12 mesh
shader specification, the Vulkan required limits table, and wgpu-hal's adapter code for Metal. The 128
invocations for D3D12 are documented for mesh shaders. wgpu-hal currently reports the compute limit
for task shaders there, which needs checking.

wgpu currently enforces none of the combined memory limits, nor the output memory limit.

### 5.1 Hardware database results

Collected on 2026-12-27 from about 675 devices that report `VK_EXT_mesh_shader`, about 100 of them on
Android. Values are self-reported, and one device can appear once per driver or spelling of its name.

Below the baseline, or broken:

- Three Qualcomm devices report zero for every limit, and five more report a grid total of 65535, at
  least four of them with an output memory of zero. These are mostly 512.819 drivers and a Turnip wrapper.
- An Apple M4 reports an output memory of 12284, from a Vulkan driver on macOS, where wgpu normally
  uses Metal.

**Proposed**: don't expose mesh shaders on a device that misses any part of the baseline, instead of
lowering it.

Slightly below the Vulkan minimum:

- 127 output components on 106 AMD and Samsung devices. 31 full locations fit everywhere.
- 32752 bytes of task workgroup memory on 4 devices.

Multiview:

- 108 devices report a maximum of 0 views and 103 a maximum of 1. These include Intel Arc and llvmpipe,
  which therefore can't combine multiview with mesh shaders. The others report 4, 6 or 8 views.

### 5.2 Output memory and granularity

Vulkan and D3D12 calculate the output size in the same way, apart from the rounding `g`:

```text
align(max_vertices, g) * 16 * (locations in V)
    + align(max_primitives, g) * 16 * (locations in P) <= 32768
```

Built-ins count too, except for primitive indices. D3D12 uses `g = 32` and counts single scalars.
Vulkan counts whole locations and lets the driver report `g`. Its specification caps `g` at 32, but
drivers report more:

| Granularity | Devices | Which                               |
| ----------- | ------- | ----------------------------------- |
| 1           | 266     | Not looked up                       |
| 8           | 25      | Intel on Mesa                       |
| 32          | 224     | Not looked up                       |
| 128         | 16      | AMD RX 9000 series, Samsung Xclipse |
| 256         | 178     | AMD's own driver, Qualcomm Adreno   |
| 1024        | 12      | AMD's own driver, old versions      |

With `g = 256`, all shaders are treated as if they output 256 vertices and 256 primitives. `V` and `P`
together can then have at most 8 locations, including the position. A shader with 64 vertices, 124
primitives, 8 locations in `V` and 2 in `P` counts as 40960 bytes, which is over the limit. With
`g = 32` it counts as 12288 bytes.

D3D12 allows that shader on the same AMD hardware, so these drivers may report more than they need.
wgpu still follows what the driver reports, and doesn't expose the granularity. Limits that are
simpler to understand are reduced instead. **Decided**

Reducing the vertex or primitive maximum doesn't help, because small counts are rounded up to 256
anyway. `max_inter_stage_shader_variables` can't be reduced either, because it also applies to vertex
pipelines and WebGPU guarantees 16. **Proposed**:

- `V` and `P` together have at most **8 locations**, including the position. Every other built-in
  counts as a location of its own, or as many as it needs.
- The payload has at most **15360 bytes**.
- A device with a granularity above 256 doesn't expose mesh shaders. These are 12 old AMD driver
  reports. Newer drivers for the same GPUs report 256.

With these, no memory formula is needed at all:

- 8 locations with 256 vertices and 256 primitives take exactly 32768 bytes, for every granularity up
  to 256.
- Together with a payload of 15360 bytes, that is exactly 48128 bytes. The payload also fits Metal's
  maximum.

The cost is that devices with a finer granularity can't use more than 8 locations with small
meshlets, although they support it. A limit that raises this can be added later without breaking
anything.

### 5.3 Remaining work

**Research**

- Go through each of the 28 Vulkan properties and mark it as covered by the baseline, exposed, or
  irrelevant.
- Find Metal's memory limits.

**Proposed**: report these preferences in `AdapterInfo`, not as limits: preferred task and mesh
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

```wgsl
// setMeshOutputs(v, p)
nv = min(v, MAX_VERTICES);
np = min(p, MAX_PRIMITIVES);
if (nv == 0 || np == 0) { nv = 0; np = 0; }

// setVertex(i, value)
if (i < nv) { vertices[i] = value; }

// setPrimitive(i, value)
if (i < np) { primitives[i] = value; }

// setPrimitiveIndices(i, value)
if (i < np) { indices[i] = min(value, vec3(nv - 1)); }
```

naga's SPIR-V, HLSL and MSL backends already clamp primitive indices
(`mesh_shader_primitive_indices_clamp`) and check task grids (`task_dispatch_limits`). Both options
stay, and move to the shared pass. The grid check has to account for `x * y * z` overflowing a `u32`.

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

**Research, not blocking**: whether a barrier orders writes to outputs from different invocations.

- Vulkan without the Vulkan memory model orders `Output` writes only for tessellation control
  shaders, and a note calls that the only stage with shared outputs. Mesh shaders look forgotten.
- With the Vulkan memory model, `OutputMemory` semantics should cover it.
- D3D12 says that the last written value is exported, but not how barriers affect the order.

It is expected to work in practice. It has to be tested on many devices before anything merges. If
it fails somewhere, the fallback is to track which elements were written and zero the rest at the
end.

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
- `FunctionInfo` records the vertex type, primitive type and topology that a function requires.
  Conflicts are reported at the call.
- Argument uniformity comes from the uniformity analysis (#11056). It currently treats
  `task_payload` as non-uniform in every stage, which has to change for mesh shaders.

### 7.3 Shared IR pass

All backends need the checks and zero-initialization from section 6, so they belong in one pass:

1. Inline every function that calls a setter, recursively, into the entry point.
2. Insert the count clamps, checks and zero-initialization.
3. Remove what is provably unnecessary.

Inlining is needed because the output objects are tied to one entry point:

- MSL: the mesh object's type includes `V`, `P`, both maximums and the topology.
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
  shaders.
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
| `@mesh(var)` with an output structure                         | `@mesh @vertices(..) @primitives(..)`      |
| Writes to `out.vertices[i]`                                   | `setVertex(i, ..)`, with a whole structure |
| `@builtin(triangle_indices)` in `P`                           | `setPrimitiveIndices`                      |
| `vertex_count` and `primitive_count` members, set at any time | `setMeshOutputs`, before any output        |
| `-> @builtin(mesh_task_size) vec3<u32>`                       | `emitMeshTasks` as the last statement      |
| `@per_primitive`                                              | `@interpolate(per_primitive)`              |
| Reading outputs back                                          | A separate workgroup array                 |

## 9. Testing

- Each placement and typing rule, with one accepted and one rejected shader
- Non-uniform arguments, including values that come from the payload in each stage
- Counts of zero, at the maximum and above it
- Out-of-range output and vertex indices
- Outputs that are never written: they must be zero
- Zero-initialization order: one invocation zeroes an element, another writes it
- Setters called from nested functions that are shared between entry points
- Each limit at its boundary, alone and combined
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

**A separate `@topology` attribute.** Replaced by the first argument of `@primitives`.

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

Still to answer: whether multiview lowers other limits, how per-view attributes count towards output
memory, how support differs between drivers, and what Metal allows.

### 11.2 Others

1. Mesh grid total: use 2^20 as the baseline, or expose a limit for Apple9?
2. Are 8 output locations enough, or is a limit to raise that needed from the start?
3. Is `per_primitive` the right name for the interpolation type?
4. Do built-ins such as `cull_primitive` really count as whole locations in Vulkan's formula?
5. Should setters also accept `i32` indices, as array indexing does?
6. Is `primitive_index` worth having as an output? It mainly helps to share fragment shaders with
   vertex pipelines.
7. Should a pipeline be allowed to have a payload in the mesh shader without a task shader?
8. Should the layer (`render_target_array_index`) be an output at some point?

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
