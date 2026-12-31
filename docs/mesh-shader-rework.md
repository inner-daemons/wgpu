# Mesh shader rework: draft

Status: draft for discussion. Nothing here is implemented. It replaces the design in
`wgpu/src/documentation/extensions/mesh_shading.rs` if the prototype works out.

This is both a wgpu implementation plan and a superset of what an upstream WebGPU proposal
would need. Sections 2 to 5 are the proposal. Sections 6 to 9 are the wgpu plan. Section 10
lists alternatives and section 11 what is left for later.

Labels used below:

- **Decided**: agreed on, change only deliberately.
- **Research**: needs facts or measurements first.
- **Chosen for now**: used in the prototype. The user will check it later.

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

`enable wgpu_mesh_shader;` enables the attributes, functions and the address space in this section, and `cull_primitive`. An upstream version would be
called `mesh_shader`. Built-ins that also exist without mesh shaders keep their own conditions, in every stage:

| Built-in          | Extension                 | Feature in wgpu     |
| ----------------- | ------------------------- | ------------------- |
| `primitive_index` | `enable primitive_index;` | `PRIMITIVE_INDEX`   |
| `draw_index`      | `enable draw_index;`      | `SHADER_DRAW_INDEX` |
| `clip_distances`  | `enable clip_distances;`  | `CLIP_DISTANCES`    |
| `view_index`      | none                      | `MULTIVIEW`         |

Task and mesh shaders may use everything that compute shaders may use, including workgroup
memory, storage writes, atomics, barriers and subgroup operations. The exception is quad operations (`quadBroadcast`, `quadSwapX` and
so on), which are an error in both stages on all backends. Several Vulkan drivers report `quadOperationsInAllStages` as false, and the specification doesn't
clearly say what that means for task and mesh shaders.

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

Code that never finishes before the call, such as `loop {}`, is not an error. naga's loop bounding makes such
a loop finite, so the shader formally still reaches the call. In practice the system stops it first, like any shader that hangs. The
same goes for `setMeshOutputs`. **Decided**

Other rules:

- All three arguments must be uniform. Otherwise it is a shader-creation error, which
  `@diagnostic` can't turn off. Native users can turn the analysis off with `ShaderRuntimeChecks`, and must then
  guarantee it themselves.
- Payload writes made by any invocation before the call are visible to the mesh shaders.
- If the grid exceeds a limit from section 5, as requested for the device, an implementation may make it empty or cap it to a grid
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

It has `@payload(variable)` exactly when the pipeline has a task shader, so it can't have a payload
without one. **Decided**

The payload types on both sides must be the same, ignoring the names of structures and members. **Decided** The same
size is not enough:

- Vulkan has no rule for matching payloads of different types. The offsets that naga writes don't help either: Mesa's drivers
  ignore them, and RADV and Intel place the members differently. A type with other members could therefore read the
  wrong bytes.
- Padding is never written, and a `bool` with a value other than 0 or 1 has no defined meaning.

A payload may contain `bool`, like workgroup memory. **Decided** WGSL allows `bool` in workgroup memory, both stages must declare the same type, so the
layout can't be observed, and the limits count it as 4 bytes.

This could be relaxed to "the same size" later, by having naga lower every payload to an array of `u32`. Nothing should count
on that.

`topology` is `triangles`, `lines` or `points`. `points` is part of the first version, as a separate
feature because D3D12 doesn't support it. It also uses up one output location per vertex, see section
5.2. **Decided**

`max_vertices` and `max_primitives` are override-expressions of type `u32` or `i32`, must be
greater than 0, and are subject to the limits in section 5. A constant of 0 or below is a shader-creation error. If the value depends on an override, it is a
pipeline-creation error. Section 5.2 limits the number of locations
in `V` and `P`.

`V` meets the requirements for a structure returned by a vertex shader, including a
`@builtin(position)` member. `@interpolate(per_primitive)` is an error in `V`, as it is on the outputs of a vertex shader.

`P` is optional, because most shaders are expected not to need it. **Decided** Every member has
one of:

| Attribute                                  | Type                                 | Meaning                                  |
| ------------------------------------------ | ------------------------------------ | ---------------------------------------- |
| `@location(n) @interpolate(per_primitive)` | any type allowed for user-defined IO | Passed to the fragment shader            |
| `@builtin(cull_primitive)`                 | `bool`                               | If true, the primitive is not rasterized |
| `@builtin(primitive_index)`                | `u32`                                | The fragment shader's `primitive_index`  |

`primitive_index` is an output so that fragment shaders that use it also work with mesh pipelines. Writing it needs the same extension and feature as
reading it.
**Decided**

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
- Each count is clamped to its declared maximum. A constant above it is not an error. **Decided**
- With zero vertices, no primitives are output.
- With a count of zero, invocations still run to completion. See the note in section 12. **Decided**
- All output vertices, primitives and primitive indices start zeroed. A primitive whose indices
  are never set uses vertex 0 for each corner.
- An unwritten vertex is therefore at `(0, 0, 0, 0)`. What a primitive with such a corner draws isn't specified, but it never accesses memory out of
  bounds or shows uninitialized data. A filled triangle with such a corner has no area, so we expect that it draws nothing, and test that. No API
  promises it.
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
- The index `i` is a `u32`, and an `i32` is not accepted. An abstract integer converts to `u32` as usual.
  **Decided**
- Helper functions follow ordinary type checking. A function that uses a setter, directly or through
  other functions, can only be called from entry points that match what the setter takes:
  `setVertex` needs the same vertex type, `setPrimitive` the same primitive type, and
  `setPrimitiveIndices` the same topology. Nothing else has to match, including the maximum counts.
  **Decided**
- A function that uses two different vertex types, primitive types or topologies, directly or through other functions, is an error, even if nothing calls it.
- If `i` is not less than the count, the write is either dropped or goes to another element that
  is in range.
- A vertex index in `setPrimitiveIndices` that is not less than the vertex count is replaced by
  some valid index. With zero vertices there would be none, but then there are no primitives either,
  so there is no index to replace. **Decided**
- Constant indices that are out of range are not an error. They follow the same two rules. **Decided**
- Two writes to the same element from different invocations without a `workgroupBarrier` between
  them are a data race. The element then holds a mix of the written values, but never
  uninitialized data.
- Outputs can't be read back. A shader that needs to read its vertices, for example to compute
  face normals, keeps them in its own workgroup array.

#### Order and number of runs

**Order of primitives. Decided.** Primitives are drawn in this order:

- within a workgroup: by index;
- between mesh workgroups, if the pipeline has no task shader: by workgroup;
- between task workgroups: by workgroup, with everything that they emit;
- between draws, including those of a multi-draw: by draw.

The one exception is mesh workgroups that come from the same task workgroup. Their order is undefined, because D3D12 allows any.

Metal is **tested on an M3, waiting for Apple**. It kept the order at every level in all tests, but Apple only documents it between draws and
between the triangles of a draw, and doesn't say what that means for mesh workgroups.

**Number of runs. Decided.** Each task and mesh workgroup runs once. With multiview, each runs at least once and at most once per view, so its storage writes
and atomics may happen more than once.

D3D12 doesn't firmly promise a single run. Its view instancing specification says that the work before the rasterizer "may include redundant
shader invocations". We assume that this is about vertex caching and doesn't apply to mesh shaders. On an M3, every workgroup ran once
without multiview. With 2 views, mesh workgroups ran once per view, and task workgroups once.

### 3.4 Fragment shaders

- `@interpolate(per_primitive)` is allowed on user-defined inputs. It replaces the current
  `@per_primitive` attribute. **Decided**
- It can't be combined with a sampling parameter, and integer types don't also need `flat`.
- Such an input must match a member of `P` in location, type and interpolation.
- `@builtin(primitive_index)` can be used in a mesh pipeline only if `P` contains it. The reverse is fine: a mesh shader may write
  it without the fragment shader reading it, so one mesh shader works with normal and with debug fragment shaders. **Decided** Both stages need
  `enable primitive_index;` and its feature.

### 3.5 Built-in inputs

| Built-in                    | Task | Mesh                                       |
| --------------------------- | ---- | ------------------------------------------ |
| Compute and subgroup inputs | yes  | yes                                        |
| `draw_index`                | yes  | only without a task shader in the pipeline |
| `view_index`                | no   | yes, with the rules in section 3.6         |

`draw_index` and `view_index` also need what the table at the start of section 3 says.

With a task shader, `workgroup_id`, `global_invocation_id` and `num_workgroups` in the mesh
shader refer to the grid dispatched by that task shader workgroup.

`draw_index` is uniform in both stages. **Decided** As everywhere in WGSL, a structure parameter counts as one value, so
it is non-uniform if any of its members is.

### 3.6 `view_index` in mesh shaders

**Chosen for now**, the whole section.

With multiview, one draw renders to several array layers. `view_index` is the layer that the current invocation renders to. It
is 0 in a pipeline without multiview.

An implementation may run a mesh shader once for each view, or once for all views while duplicating only what depends on
the view. Both must give the same primitives, so these must not depend on `view_index`:

1. The arguments of `setMeshOutputs`.
2. The index `i` of `setVertex`, `setPrimitive` and `setPrimitiveIndices`.
3. The value of `setPrimitiveIndices`, and whether the call runs.
4. An index into a variable in the `workgroup`, `private`, `function` or `task_payload` address space, or into a value that isn't a
   constant. A `let` that holds a constant counts as one, and so does a part of a constant, such as `OFFSETS[i]` in `OFFSETS[i][view]`.

Breaking a rule is a shader-creation error, which `@diagnostic` can't turn off.

Everything else may depend on it: all members of `V` and `P` including the position and `cull_primitive`, whether `setVertex` and
`setPrimitive` run, and indices into uniform buffers, storage buffers, immediates, binding arrays and constants.

```wgsl
struct Camera { view_proj: array<mat4x4<f32>, 2> }
@group(0) @binding(0) var<uniform> camera: Camera;

@mesh(triangles) @vertices(64, V) @primitives(124) @workgroup_size(64)
fn ms_main(@builtin(view_index) view: u32, @builtin(local_invocation_index) i: u32) {
    setMeshOutputs(64, 124);
    setVertex(i, V(camera.view_proj[view] * position(i)));   // allowed
    setVertex(i + view, V());                                // error: rule 2
    setPrimitiveIndices(i, vec3(0, 1, view));                // error: rule 3
}
```

A value depends on `view_index` if:

- it is computed from `view_index` or from another value that depends on it;
- it is loaded with an index that depends on it;
- it is read in any way from a `workgroup`, `private` or `function` variable that a dependent operation writes to. The order of the operations doesn't
  matter;
- it is the result of an atomic, subgroup or ray query operation that is dependent;
- it is the result of a function that returns a dependent value, or returns in dependent control flow.

An operation is dependent if any of its operands is, if its pointer is, or if it runs in dependent control flow. That goes for every operation that can
write to a variable, not only for assignments:

- All operands of an atomic operation count. The comparison value of `atomicCompareExchangeWeak` decides whether the variable is written.
- Every ray query function that takes a pointer to the query may write to it, and all results are read from it. A query that was initialized with a dependent
  ray, or inside `if view == 1`, is therefore dependent as a whole.
- A function that is called with a pointer writes to the variable behind it if its body does.

```wgsl
atomicCompareExchangeWeak(&a, view, 1u);
workgroupBarrier();
setPrimitiveIndices(0, vec3(0, 1, atomicLoad(&a))); // error: rule 3
```

Control flow depends on it:

- inside an `if`, `switch` or `loop` whose condition does, including a `break if`;
- in the whole of the `switch` or loop that a `break` in dependent control flow leaves;
- in the whole of the loop that a `continue` in dependent control flow continues, also from inside a `switch`;
- after a `return` in dependent control flow, and in the whole of every `switch` and loop around it.

For example, the indices below are an error, because one view may skip them:

```wgsl
switch un.x {
    case 0: {
        if view == 1 { break; }
        setPrimitiveIndices(0, vec3(0, 1, 2)); // error: rule 3
    }
        default: {}
}
```

A `for` loop with a setter inside `if view == 1` is also an error, because its counter is then written in dependent control flow. Moving the
`if` into the loop, around the setter, fixes it.

A `break` that depends on the view makes the loop's counter dependent too, so indexing a local array with it is an error (rule 4). This happens in culling code
that tests 8 corners against the camera of each view and stops at the first one outside. Removing the `break` works, and so does a `const` array or a uniform buffer for the corners.

Three consequences:

- **Uniformity isn't the same thing.** `view_index` counts as non-uniform, so most uses in `setMeshOutputs` are already errors. But
  `workgroupUniformLoad` returns a uniform value that can still depend on the view.
- **Storage memory isn't tracked.** A value written to a storage buffer and read back doesn't count as dependent. D3D12 has the
  same rule. Storage writes can happen up to once for each view (section 3.3).
- **Native users can turn the check off**, together with the uniformity analysis: `ShaderRuntimeChecks::uniformity_analysis` covers both, and also the uniform
  arguments of `setMeshOutputs` and `emitMeshTasks`. The shader must then follow all of these rules itself. Otherwise the behavior is undefined.

## 4. Host API

The existing API stays:

- `Device::create_mesh_pipeline` with an optional task stage and a required mesh stage
- `RenderPass::draw_mesh_tasks(x, y, z)`
- `draw_mesh_tasks_indirect`, `multi_draw_mesh_tasks_indirect` and
  `multi_draw_mesh_tasks_indirect_count`

Pipeline creation additionally checks:

- The payload is present on both sides or neither, with the same type (section 3.3).
- `primitive.topology` is the list topology that matches the shader's: `TriangleList`, `LineList` or
  `PointList`. `primitive.strip_index_format` is `None`. wgpu-core already checks both, and the checks
  stay. **Decided**
- Fragment inputs match `V` and `P`, including per-primitive interpolation. A `primitive_index` that the fragment shader reads must
  be in `P`.
- The limits in section 5, after overrides are resolved.

With a `multiview_mask`, it also checks (**chosen for now**):

- The device has `MULTIVIEW` and `EXPERIMENTAL_MESH_SHADER_MULTIVIEW`. A mask with gaps, or one that doesn't start at layer 0, also needs
  `SELECTIVE_MULTIVIEW`.
- The highest layer in the mask is less than `max_multiview_view_count`, as in every pipeline, and less than `max_mesh_multiview_view_count`.
- The rule in section 5.2 with the view count.
- On Metal, the fragment shader doesn't combine two things if the mask has 2 or more layers: reading per-primitive data (`primitive_index` or a
  `@interpolate(per_primitive)` input), and writing to a storage buffer or storage texture or outputting a depth. A bug in Apple's driver then gives
  it wrong values and uninitialized memory. `@early_depth_test(force)` avoids the bug, so shaders with it are accepted. The pipeline itself is
  valid, so this is an internal error and not a validation error, and it only lasts as long as the bug.

A mesh draw while a pipeline statistics query with the vertex or clipper counters is active is an error, because Vulkan forbids those
(VUID-vkCmdDrawMeshTasksEXT-pipelineStatistics-07076, and the same for the indirect commands). This covers direct, indirect, multi and count draws,
and render bundles that contain any mesh draw. Queries for fragment and compute invocations stay allowed. **Decided**

Indirect draws are validated on the GPU (#9124). **Decided**

- The limits are those of the first stage: the task grid if the pipeline has a task shader, otherwise the mesh grid. They
  come from the device, not the adapter.
- A grid over a limit becomes an empty draw. In a multi-draw, only that draw becomes empty, and the `draw_index` of the others
  doesn't change.
- More than 65535 draws in one multi-draw is a validation error, both for a fixed count and for `max_count`. 2^16 - 1 is the smallest
  `maxDrawIndirectCount` that Vulkan allows with `multiDrawIndirect`.
- A multi-draw is never split, and `draw_index` never starts again within one. It tells a draw which work is its own.
- If the draw count in a count buffer is above `max_count`, `max_count` draws run. Where the device has a limit for the count, wgpu also clamps it on
  the GPU, because Vulkan forbids a higher count even if `max_count` is lower.
- Turning off `InstanceFlags::VALIDATION_INDIRECT_CALL` turns the validation on the GPU off, and with it the clamp of the count. Two things are then
  undefined behavior: a grid over a limit, and on Vulkan a count above the device's `maxDrawIndirectCount`, even if `max_count` is lower. Also,
  `num_workgroups` is 0 for indirect draws on D3D12, as for indirect dispatches. The check of 65535 draws stays on, because it runs on the CPU.

`draw_index` will be supported on D3D12 too. Whether Metal can support it is being researched. It stays a separate feature. On Vulkan, devices
without `multiDrawIndirect` don't offer it together with mesh shaders, and don't offer `MULTI_DRAW_INDIRECT_COUNT`. **Decided**

This work doesn't need the new shader syntax, so it goes to trunk separately. The prototype builds on it (section 8).

Features:

- Base: mesh shaders. On a Vulkan device with `SUBGROUP`, they are only offered if subgroup operations are supported in task and mesh
  shaders too (section 5.1)
- Secondary: point primitives, in the first version
- Secondary: multiview, in the first version. **Chosen for now**

## 5. Limits

**Decided**. A fixed limit has the same value on every device. An adjustable limit has a default, and
a device can be requested with a higher value if the adapter supports it.

| Limit                                                       | Default                         | Kind                                                                         |
| ----------------------------------------------------------- | ------------------------------- | ---------------------------------------------------------------------------- |
| Output vertices / primitives                                | 256 / 256                       | Fixed                                                                        |
| Invocations per workgroup, and workgroup size per dimension | 128                             | Fixed                                                                        |
| Task grid                                                   | 65535 per dimension, 2^22 total | Fixed                                                                        |
| Mesh grid per dimension                                     | 65535                           | Fixed                                                                        |
| Mesh grid total                                             | 2^20 - 1, the maximum on Apple9 | Adjustable                                                                   |
| Payload size                                                | 15344 bytes                     | Adjustable, 15360 or 16384 on many devices                                   |
| Task workgroup memory, including payload                    | 32752 bytes                     | Adjustable                                                                   |
| Mesh workgroup memory, including payload                    | 28656 bytes                     | Adjustable                                                                   |
| Output locations                                            | 8                               | Adjustable, up to 31, see section 5.2                                        |
| Views in a mesh pipeline                                    | 0, which means no multiview     | Adjustable: 4 on D3D12, 8 on Metal, 4 to 8 on Vulkan drivers that support it |

In wgpu, `Limits::default()` keeps 0 for all adjustable mesh limits, like other native limits. The values in the "Default" column come from
`Limits::using_recommended_minimum_mesh_shader_values`, which has to be updated to them.

The defaults are the baseline. A device that misses any part of it doesn't get mesh shaders. This only
affects a few old or broken drivers, listed in section 5.1. **Decided** Multiview is not part of the baseline: a device without it
still gets mesh shaders.

The payload limit compares `SizeOf(T)` without rounding. For all memory limits, a `bool` counts as 4 bytes, as WGSL defines it.
naga stores it as 1 byte, and wgpu-core uses naga's sizes today, so that is fixed separately, for compute shaders too. **Decided**

The baseline comes from comparing the APIs. Vulkan's required minimums for `VK_EXT_mesh_shader` are
almost the same as D3D12's limits, and most devices in the
[Vulkan hardware database](https://vulkan.gpuinfo.org) meet them.

| What                            | D3D12        | Vulkan required minimum | Lowest reported (Vulkan) | Metal, Apple9+                          | Baseline             |
| ------------------------------- | ------------ | ----------------------- | ------------------------ | --------------------------------------- | -------------------- |
| Grid size per dimension         | below 64k    | 65535                   | 65535                    | see total                               | 65535                |
| Task grid total                 | 2^22         | 2^22                    | 2^22                     | no practical limit                      | 2^22                 |
| Mesh grid total                 | 2^22         | 2^22                    | 2^22                     | 1048575 on Apple9, 4194303 on Apple10+  | 1048575 (2^20 - 1)   |
| Invocations per workgroup       | 128          | 128                     | 128                      | 1024                                    | 128                  |
| Workgroup size per dimension    | 128          | 128                     | 128, or 64 for z in 5.1  | 1024                                    | 128                  |
| Payload bytes                   | 16384        | 16384                   | 16384                    | 16352, see below                        | 15344, see 5.2       |
| Task workgroup memory           | 32768        | 32768                   | 32752                    | 32752                                   | see next row         |
| Task workgroup memory + payload | 32768        | 32768                   | 32768                    | payload not counted                     | 32752                |
| Mesh workgroup memory + payload | 28672        | 28672                   | 28672                    | with output: 61440, payload not counted | 28656, see 5.2       |
| Output vertices                 | 256          | 256                     | 256                      | 256                                     | 256                  |
| Output primitives               | 256          | 256                     | 256                      | 256                                     | 256                  |
| Output memory                   | 32768        | 32768                   | 32768                    | 32768                                   | always met, see 5.2  |
| Payload + output memory         | 47k          | 48128 (47k)             | 48128                    | payload not counted (M3)                | always met, see 5.2  |
| Output components, `V` and `P`  | 32 vec4 rows | 128                     | 127                      | 8 vec4 at 256 / 256 outputs             | 124, and 8 locations |
| Output layers                   | 8            | 8                       | 8                        | texture layers                          | not exposed          |

"Lowest reported" leaves out the broken reports from section 5.1. Other sources are the D3D12 mesh
shader specification, the Vulkan required limits table, and wgpu-hal's adapter code for Metal. The 128
invocations for D3D12 are documented for mesh shaders. It is the same for
task shaders, and DXC rejects more in both. wgpu-hal currently reports the higher compute limits for them.

Metal's memory limits were measured by creating pipelines on an M3:

- Mesh workgroup memory and output memory together can take 61440 bytes. That leaves exactly 28672
  bytes of workgroup memory next to 32768 bytes of output.
- The payload doesn't count as workgroup memory in either stage. In D3D12 it counts in both, and
  Vulkan's combined limits have the same effect, so the limits here include it.
- An Apple talk from WWDC22 says that a mesh can't exceed 16 KB. The M3 accepts 32768 bytes, but
  other devices with Apple9 or newer are unchecked.

Metal's payload limit is 16384 bytes, but Apple's feature set tables (note 11) subtract from it: reading `threadgroups_per_grid` costs
16 bytes, and Xcode's mesh viewer 16 more. Metal doesn't report a payload that is too large. On an M3, payloads from 16372 bytes were
silently corrupted with many payloads in flight, but not with 2. wgpu-hal's 16352 already covers both, so it stays. **Decided** The
Vulkan specification has no such cost, and none was found in Mesa's drivers, so Vulkan gets no reduction. A test at the exact limit
with many payloads in flight checks both.

Mesh grid totals on Metal are one less than a power of two. wgpu-hal currently reports 2^20 and 2^22,
which is one too many.

wgpu currently enforces none of the combined memory limits, nor the output memory limit.

### 5.1 Hardware database results

Collected on 2026-12-27 from about 675 devices that report `VK_EXT_mesh_shader`, about 100 of them on
Android. Values are self-reported, and one device can appear once per driver or spelling of its name.

Below the baseline, or broken:

- Three Qualcomm devices report zero for every limit, and five more report a grid total of 65535, at
  least four of them with an output memory of zero. These are mostly 512.819 drivers and a Turnip wrapper.
- Five Qualcomm reports from four devices have a maximum workgroup size of only 64 in z: POCO F1 (report 45681, driver 512.819.0), Redmi K30 Pro Zoom Edition
  (41744, 512.819.2), Nothing A063 (52559 and 48942, both 512.863.1), and "Wrapper(Adreno (TM) 619)" (48946, 512.863.1).
- Two reports for an Apple M4 come from a Vulkan driver on macOS, where wgpu normally uses Metal. Driver
  0.2.2209 reports an output memory and granularity of 0, and 0.2.2211 an output memory of 12284.

None of these get mesh shaders, and neither do old AMD drivers with a granularity of 1024 (section
5.2).

Slightly below the Vulkan minimum:

- 127 output components on 106 AMD and Samsung devices. 31 full locations fit everywhere.
- 32752 bytes of task workgroup memory on 4 devices.

Subgroups:

- 82 of 15029 reports with `VK_EXT_mesh_shader` (0.5%) have subgroups, but not in task and mesh shaders. These are mostly old integrated AMD
  drivers, older Adreno drivers and translation layers. That is too few for a separate feature, so they get no mesh shaders. **Decided**

Multiview:

108 reports have a maximum of 0 views and 103 a maximum of 1, which both mean no support. They are Intel on Mesa, older Intel drivers for
Windows, llvmpipe, and a few Qualcomm and Apple entries. NVIDIA reports 4 views, AMD on Windows, Qualcomm and Samsung 6, and RADV 8.
Newer Intel drivers for Windows (from about 101.88) report 4, so Intel Arc can combine multiview with mesh shaders there.

### 5.2 Output locations and memory

#### Rule

**Decided**. Let `LV` and `LP` be the number of locations per vertex and per primitive, and `NV` and
`NP` the declared maximum vertex and primitive counts. A mesh shader must meet both:

- `LV + LP <= maxMeshOutputLocations`
- `roundUp(32, NV) * LV + roundUp(32, NP) * LP <= 2048`

**Decided**: locations are counted like this:

- Each user-defined member and each built-in, including the position, counts as one location. A user-defined `vec3` or `vec4` of 64-bit
  components (`f64`, `i64` or `u64`, all native extensions) counts as two and takes the location after its own too, as in Vulkan.
- `clip_distances` counts as one location per element. So does naga's `cull_distance`, which WGSL has no name for.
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

`max_inter_stage_shader_variables` still applies to user-defined locations, with the rules for vertex shader outputs, applied to `V` and
`P` together.

#### Rule with multiview

**Chosen for now**. Let `VC` be the view count: the highest layer in the pipeline's `multiview_mask`, plus 1, if the mesh shader has a
`view_index` input. Otherwise `VC` is 1. In a pipeline with a multiview mask, a mesh shader must meet:

- `VC * (LV + LP) <= maxMeshOutputLocations`
- `VC * (roundUp(32, NV) * LV + roundUp(32, NP) * (LP + 1)) <= 2048`
- `payload + VC * workgroup memory <= max_mesh_workgroup_storage_size`, both sizes as in section 3.1

Without a multiview mask the rule doesn't change.

What is left, as locations per vertex and primitive together, including the position:

| Vertices / primitives | Limit 8, 2 views | Limit 31, 2 views | Limit 31, 4 views |
| --------------------- | ---------------- | ----------------- | ----------------- |
| 256 / 256             | 3                | 3                 | 1                 |
| 128 / 128             | 4                | 7                 | 3                 |
| 64 / 124              | 4                | 14                | 6                 |
| 64 / 64               | 4                | 15                | 7                 |

These are the best cases, with everything in `V`. Locations in `P` cost more when there are more primitives than vertices.

- Vulkan and D3D12 count an output once per view if it depends on `view_index`, and once otherwise. Counting all of them per view can only
  be too strict.
- Both conditions need the factor. With only the second one, a driver with a granularity of 256 can still go over its limit.
- The extra location per primitive in the second condition covers D3D12. Its specification always counts one more 32-bit value for each
  primitive when it checks views. It applies with a `VC` of 1 too, which leaves 7 locations with 256 vertices and 256 primitives.
- The masks 0b11 and 0b10 both count as 2 views, because D3D12 is told about every view up to the highest one.

Later improvement: count members of `V` and `P` that don't depend on the view once. The position usually does and most attributes
don't, so the default limit of 8 would then allow 7 locations with 2 views instead of 4.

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

| Granularity                     | Output memory    | `maxMeshOutputLocations` |
| ------------------------------- | ---------------- | ------------------------ |
| 32, on D3D12                    | 32768            | 31                       |
| 1, 2, 4, 8, 16 or 32, on Vulkan | 32768 or higher  | 31                       |
| 128, on Vulkan                  | 65536            | 22                       |
| 64, 128 or 256, on Vulkan       | 32768            | 8                        |
| 256, on Vulkan                  | 65536            | 16                       |
| 128, on Vulkan                  | 131072 or higher | 31                       |
| More than 256, on Vulkan        | any              | No mesh shaders          |

These are examples. wgpu computes the value from the driver's formula, with the granularity that the driver reports for each of the two counts, so every combination has
one. 128 for one and 32 for the other with 65536 bytes gives 27. If not even 8 locations always fit, the device gets no mesh shaders. That happens with 32768 bytes and a granularity that isn't a power of two, such
as 24, 48 or 192, because it rounds 256 up to more than 256. No device in the database reports one.

**Chosen for now**: the number in `@location` must be below 31 in the outputs of a mesh shader, even if there are only a few locations. Vulkan requires it to be less
than `maxMeshOutputComponents / 4`, so the baseline includes 124 output components.

The cap of 31 comes from the devices that report 127 output components. Of 539 device names in the
database, 392 have a driver that allows more than 8 locations. These are names, not market share.

8 locations are about half of what vertex shaders get: WebGPU guarantees them 16 user-defined variables,
not counting the position. A higher default isn't possible without lowering the output counts, because
D3D12 and Apple9 also stop at 8 `vec4`s, including the position, with 256 vertices and 256 primitives.

#### Payload

8 locations with 256 vertices and 256 primitives take exactly 32768 bytes, for every granularity that is a power of two up to 256. The lowest combined limit for payload and output is 48128 bytes, which NVIDIA reports and D3D12 requires. That leaves 15360 bytes
for the payload.

D3D12 needs 16 of them. HLSL has no input for `num_workgroups` in a mesh shader after a task shader, so naga passes the grid in a hidden
payload member (section 7.4). The payload counts towards the 28672 bytes of mesh workgroup memory and the 32768 bytes of task workgroup memory
too. The defaults on every backend are therefore 15344 bytes for the payload, 28656 for mesh and 32752 for task workgroup memory, and D3D12
reports exactly these. The 16 bytes are off the limit whether or not a shader needs the member, so that limits don't depend on
use. **Decided**

**Decided**: on Vulkan, an adapter reports this payload limit, so that no combined rule is needed:

```text
min(maxTaskPayloadSize, maxMeshPayloadAndOutputMemorySize - maxMeshOutputMemorySize)
```

### 5.3 Remaining work

**Research**

- Check Metal's output memory on devices with Apple9 or newer other than the M3, because of the 16 KB
  statement.
- Find out which `maxMeshOutputLocations` to report on Metal.

**Decided**: report these preferences in `AdapterInfo`, not as limits: preferred task and mesh
workgroup sizes, whether compact output is preferred, whether an invocation should write the
vertex matching its own index, and whether `cull_primitive` is a good idea. The preferred mesh
workgroup sizes in the database range from 16 to 1024, so this information is useful.

**Vulkan's properties.** What happens to each of the 28 members of
[`VkPhysicalDeviceMeshShaderPropertiesEXT`](https://docs.vulkan.org/refpages/latest/refpages/source/VkPhysicalDeviceMeshShaderPropertiesEXT.html):

| Property                                | Result                  | How                                                                                  |
| --------------------------------------- | ----------------------- | ------------------------------------------------------------------------------------ |
| `maxTaskWorkGroupTotalCount`            | Covered by the baseline | At least 2^22                                                                        |
| `maxTaskWorkGroupCount`                 | Covered by the baseline | At least 65535 per dimension                                                         |
| `maxTaskWorkGroupInvocations`           | Covered by the baseline | At least 128                                                                         |
| `maxTaskWorkGroupSize`                  | Covered by the baseline | At least 128 per dimension                                                           |
| `maxTaskPayloadSize`                    | Exposed                 | `max_task_payload_size`, together with the two properties for output memory          |
| `maxTaskSharedMemorySize`               | Exposed                 | `max_task_workgroup_storage_size`, the smaller of the two                            |
| `maxTaskPayloadAndSharedMemorySize`     | Exposed                 | As above                                                                             |
| `maxMeshWorkGroupTotalCount`            | Exposed                 | `max_mesh_workgroup_total_count`                                                     |
| `maxMeshWorkGroupCount`                 | Covered by the baseline | At least 65535 per dimension                                                         |
| `maxMeshWorkGroupInvocations`           | Covered by the baseline | At least 128                                                                         |
| `maxMeshWorkGroupSize`                  | Covered by the baseline | At least 128 per dimension                                                           |
| `maxMeshSharedMemorySize`               | Exposed                 | `max_mesh_workgroup_storage_size`, the smaller of the two                            |
| `maxMeshPayloadAndSharedMemorySize`     | Exposed                 | As above                                                                             |
| `maxMeshOutputMemorySize`               | Exposed                 | Part of `max_mesh_output_locations` and `max_task_payload_size`                      |
| `maxMeshPayloadAndOutputMemorySize`     | Exposed                 | Part of `max_task_payload_size`                                                      |
| `maxMeshOutputComponents`               | Covered by the baseline | At least 124, which is 31 locations                                                  |
| `maxMeshOutputVertices`                 | Covered by the baseline | At least 256                                                                         |
| `maxMeshOutputPrimitives`               | Covered by the baseline | At least 256                                                                         |
| `maxMeshOutputLayers`                   | Irrelevant              | Layers aren't an output (section 11). With multiview, the view count applies         |
| `maxMeshMultiviewViewCount`             | Exposed                 | `max_mesh_multiview_view_count`, 0 without `multiviewMeshShader`                     |
| `meshOutputPerVertexGranularity`        | Exposed                 | Part of `max_mesh_output_locations`, and at most 256                                 |
| `meshOutputPerPrimitiveGranularity`     | Exposed                 | As above                                                                             |
| `maxPreferredTaskWorkGroupInvocations`  | Exposed                 | A preference in `AdapterInfo`                                                        |
| `maxPreferredMeshWorkGroupInvocations`  | Exposed                 | A preference in `AdapterInfo`                                                        |
| `prefersLocalInvocationVertexOutput`    | Exposed                 | A preference in `AdapterInfo`                                                        |
| `prefersLocalInvocationPrimitiveOutput` | Exposed                 | A preference in `AdapterInfo`                                                        |
| `prefersCompactVertexOutput`            | Exposed                 | A preference in `AdapterInfo`                                                        |
| `prefersCompactPrimitiveOutput`         | Exposed                 | A preference in `AdapterInfo`. If it is false, `cull_primitive` is the better choice |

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
| Counts, slots or indices that depend on the view           | Rules in section 3.6, statically     |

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
  wasn't changed, so the clamped value has to be compared, or it has to be proven that the count is at most the declared maximum and that the other count isn't 0. A
  count of 0 for either sets both to 0.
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

Setters write whole structures, so there are no partially written elements. Zeroing
can be dropped for each output array where every element is provably written, for example by the loop in 6.3 when nothing
can leave it early. The barrier can only be dropped if no zeroing is left.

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

The same assumption covers the payload in task shaders: after a `workgroupBarrier`, an invocation sees what others wrote to it. The
`SPV_EXT_mesh_shader` extension says so, because it extends the `WorkgroupMemory` semantics, which naga uses, to the
`TaskPayloadWorkgroupEXT` storage class. Vulkan's memory model only mentions the `Workgroup` storage class there, and Mesa orders the
payload only for `OutputMemory`. A GPU test covers it.

### 6.5 Timeouts

A shader that runs for too long loses the device. Nothing was found that makes this more dangerous in mesh shaders than in other shaders, but
no API promises that it's safe. The gaps in how wgpu-hal reports a lost device on Metal and D3D12 aren't specific to mesh shaders, and
are handled elsewhere.

## 7. Naga

### 7.1 IR

**Decided**:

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
  task shaders. #11056 treats it as non-uniform in every stage, which is too strict for mesh shaders. Only #11056's analysis has to
  depend on the stage. The older one can treat the payload as non-uniform everywhere.
- A new analysis checks the rules for `view_index` in section 3.6. The uniformity analysis can't be reused for it, because that doesn't
  follow workgroup and private variables. **Chosen for now**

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

- **SPIR-V**: built-ins go in one array of structures for vertices and one for primitives, `CullPrimitiveEXT` included. The primitive
  indices get their own array, and so does each location. This is today's layout. Some drivers misbehave with other valid ones.
- **HLSL**: `DispatchMesh` and `EmitMeshTasksEXT` already imply a barrier, so payload writes need no
  extra one. The payload is a `groupshared` variable in task shaders and an `in` parameter in mesh shaders. Three quirks:
  - **Small payloads.** DXC's validator rejects payloads under 4 bytes in task shaders, such as a single `f16`. This
    looks like a DXC bug, and SPIR-V and Metal have no minimum. naga pads small payloads for HLSL, and
    the rounding to 16 bytes in section 3.1 already covers the padding. **Decided**
  - **`num_workgroups`.** If the pipeline has a task shader and the mesh shader reads `num_workgroups`, both stages get a hidden `uint3`
    after the user's payload. The task shader writes the emitted grid to it just before `DispatchMesh`. Vulkan (`NumWorkgroups`) and Metal
    (`threadgroups_per_grid`) have a built-in for it. **Decided**
  - **Copies.** DXC crashes on a copy of a whole payload that contains an array of vectors or matrices, an array of structures with vectors, or a
    nested structure of two or more members with a vector or matrix. It is a clean compile error, and no wrong code was found. naga never copies a payload
    as a whole and never passes it to a function. It inlines helpers that receive it, and loads and stores it piece by piece, down to each
    scalar, vector or matrix. Copying one structure at a time still crashes. **Decided**
- **MSL**: payload writes need no explicit barrier before the mesh grid is set. The Metal Shading Language specification says that all writes
  to `object_data` are visible to the mesh shaders "without any additional synchronization". Without `P`, the mesh object uses `void`
  as its primitive type.

### 7.5 SPIR-V input

Not planned for the prototype, but the IR shouldn't rule it out. SPIR-V writes single members of
separate output arrays, which don't map to whole-structure setters.

**Decided**: the frontend gives each output array a workgroup variable and wraps the entry point.
The wrapper runs the original code, then a barrier, then `SetMeshOutputs` with the stored counts, and
then copies everything through the setters. That needs no additional IR and performs about as well as
today's design.

## 8. Prototype plan

Branch: `mesh-shader-rework-master`, off trunk. All prototype work lands there, including the pull requests it builds on. The prototype replaces the
current design.

Treat this as a rewrite, not a port. Nearly every part of the current implementation changes or
disappears, including the entry point wrappers, so it is only a loose reference. What stays useful is
its knowledge of driver quirks, such as the SPIR-V output layout, and its tests. **Decided**

It builds on:

| Dependency                                                                            | Needed for                                                              |
| ------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| Uniformity analysis (#11056)                                                          | Uniform arguments                                                       |
| IR pass stack and inlining (#10409, #10355)                                           | The shared pass                                                         |
| Static workgroup memory in MSL (#10800)                                               | Removing the mesh shader workaround                                     |
| Multiview fixes (#10804)                                                              | Multiview on Metal, and checks at pipeline creation. **Chosen for now** |
| Validation of draws with a count buffer (#11379), and count draws on Metal (#9679)    | Indirect draws                                                          |
| Indirect mesh draws, `draw_index` on D3D12, and D3D12 fixes, done separately on trunk | Sections 3.5 and 4                                                      |
| `bool` counted as 4 bytes, a separate fix                                             | Payload and workgroup memory limits                                     |

The order of the work is in section 10 of [the plan](mesh-shader-rework-plan.md).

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
- `max_mesh_output_layers` is removed, because layers aren't an output (section 11).
- The payload types of the two stages must be the same, not only as large. Atomics in a payload are an error.
- A `primitive_index` that the fragment shader doesn't read is no longer an error.
- The default payload limit is 15344 bytes.
- `view_index` is no longer accepted in task shaders. Vulkan and D3D12 never allowed it.
- `view_index` can't be used for counts, output indices, primitive indices or indices into variables.
- Multiview pipelines have fewer output locations.
- An unsupported multiview mask fails when the pipeline is created, not at the draw.

## 9. Testing

- Each placement and typing rule, with one accepted and one rejected shader
- Non-uniform arguments, including values that come from the payload in each stage
- Counts of zero, at the maximum and above it, including zero vertices with a nonzero primitive count
- Out-of-range output and vertex indices
- An `i32` setter index, which is rejected
- A mesh shader with a payload in a pipeline without a task shader, which is rejected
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
- Payloads at the exact limit with many in flight, on Vulkan and Metal
- Payload types that DXC can't copy as a whole
- `num_workgroups` after a task shader, with the smallest and the largest payload
- A `primitive_index` that no fragment shader reads, on Vulkan and Metal. WARP accepts it
- `loop {}` before `setMeshOutputs` and `emitMeshTasks`, with loop bounding
- Each rule for `view_index`, and two views that differ
- Indirect grids at and over every limit, and multi-draws of 65535 and 65536 draws
- Primitive order, and how often workgroups run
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

## 11. Left for later

### Layers

The layer (`render_target_array_index`) is not an output in this version. **Decided**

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
