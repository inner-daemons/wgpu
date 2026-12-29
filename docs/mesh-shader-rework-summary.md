# Mesh shader rework: short version

A summary of [the full draft](mesh-shader-rework.md), which has the details and reasons. Section
numbers refer to it.

## Shape

```wgsl
@task @payload(payload) @workgroup_size(1)
fn ts_main() {
    payload.color_mask = vec4(1., 1., 0., 1.);
    emitMeshTasks(1, 1, 1);
}

@mesh(triangles) @payload(payload) @workgroup_size(1)
@vertices(3, VertexOutput)
@primitives(1, PrimitiveOutput) // or @primitives(1), without a primitive type
fn ms_main() {
    setMeshOutputs(3, 1);
    for (var i = 0u; i < 3u; i++) {
        setVertex(i, VertexOutput(positions[i], colors[i] * payload.color_mask));
    }
    setPrimitiveIndices(0, vec3(0, 1, 2));
    setPrimitive(0, PrimitiveOutput(false, vec4(1., 0., 1., 1.)));
}
```

## Shader rules (section 3)

**`emitMeshTasks(x, y, z)`**

- Exactly once, as the last statement of the task entry point, which has no `return`.
- Arguments must be uniform.
- Code before it that never finishes is not an error, since loop bounding ends it. The same goes for `setMeshOutputs`.
- A grid over the limits may be made empty or capped to a grid within the limits. wgpu makes it empty.

**`setMeshOutputs(vertex_count, primitive_count)`**

- Exactly once, at the top level of the mesh entry point, with no `return` and no setter before it.
- Arguments must be uniform, and are clamped to the declared maximums.
- Zero vertices means no primitives. With a count of zero, the shader keeps running.
- Zeroes all outputs. It is not a `workgroupBarrier`.

**`setVertex`, `setPrimitive`, `setPrimitiveIndices`**

- Allowed anywhere after `setMeshOutputs`, including in helper functions and divergent control flow.
- An out-of-range write is dropped or goes to another valid element.
- An invalid vertex index is replaced by a valid one. Constant indices follow the same rules, without an error.
- An unwritten vertex is at `(0, 0, 0, 0)`. A filled triangle with such a corner is expected to draw nothing, but no API promises it.
- Outputs can't be read back.
- Helper functions follow ordinary type checking. A helper that uses `setVertex`, directly or through
  other helpers, can only be called from entry points with the same vertex type. For `setPrimitive` it
  is the primitive type, and for `setPrimitiveIndices` the topology. Nothing else has to match,
  including the maximum counts.

**Payload**

- Required in task shaders. Any non-empty type works.
- Both sides must declare the same type, ignoring names. Equal sizes aren't enough, because Vulkan drivers lay out members
  differently.
- Counts as `roundUp(16, SizeOf(T))` bytes towards workgroup memory in both stages.
- Uniformity: like workgroup memory in task shaders, like a uniform buffer in mesh shaders.

**Per-primitive data**

- `@interpolate(per_primitive)` replaces `@per_primitive`, and is required on every `@location` member
  of the primitive type and on the matching fragment inputs.
- Indices are no longer part of the primitive type.
- `primitive_index` may be written without being read. Reading it requires writing it. Both need `enable primitive_index;` and its feature.

**Order and number of runs** (section 3.3)

- Primitives are drawn in order within a workgroup, between workgroups without a task shader, between task workgroups and between draws. Only
  the order of mesh workgroups from the same task workgroup is undefined. Metal is tested on an M3, waiting for Apple.
- Each workgroup runs once. With multiview, it runs at least once and at most once per view, so storage writes and atomics may
  repeat. D3D12 doesn't firmly promise a single run.

**Point primitives** are in the first version, as a separate feature, since D3D12 lacks them.

**Multiview** is in the first version, as a separate feature (chosen for now, to be checked later). `view_index` is available in mesh
shaders but not in task shaders. It can't affect counts, output slots, primitive indices or indices into variables, also not through
another variable, an atomic or a ray query (section 3.6).

**Indirect draws** are validated on the GPU (section 4). A grid over the limits becomes an empty draw. More than 65535 draws in one multi-draw is an error.
A multi-draw is never split, so `draw_index` never starts again. Turning off
`VALIDATION_INDIRECT_CALL` also turns off the clamp of the draw count. This lands on trunk separately, and so does `draw_index` on D3D12.
Vulkan devices without `multiDrawIndirect` offer neither `draw_index` with mesh shaders nor count draws.

## Limits (section 5)

| Limit                                                       | Default                         | Kind                                       |
| ----------------------------------------------------------- | ------------------------------- | ------------------------------------------ |
| Output vertices / primitives                                | 256 / 256                       | Fixed                                      |
| Invocations per workgroup, and workgroup size per dimension | 128                             | Fixed                                      |
| Task grid                                                   | 65535 per dimension, 2^22 total | Fixed                                      |
| Mesh grid per dimension                                     | 65535                           | Fixed                                      |
| Mesh grid total                                             | 2^20 - 1, the maximum on Apple9 | Adjustable                                 |
| Payload size                                                | 15344 bytes                     | Adjustable, 15360 or 16384 on many devices |
| Task workgroup memory, including payload                    | 32752 bytes                     | Adjustable                                 |
| Mesh workgroup memory, including payload                    | 28656 bytes                     | Adjustable                                 |
| Output locations                                            | 8                               | Adjustable, up to 31, see below            |
| Views in a mesh pipeline                                    | 0, no multiview                 | Adjustable, 2 to 8 where supported         |

In wgpu, these come from `Limits::using_recommended_minimum_mesh_shader_values`. `Limits::default()` stays 0. Devices that miss any of the defaults don't get mesh shaders. These are only a few old or broken
drivers.

On Vulkan, the payload limit to report is
`min(maxTaskPayloadSize, maxMeshPayloadAndOutputMemorySize - maxMeshOutputMemorySize)`. D3D12 reports the default, because naga
needs 16 bytes there to pass `num_workgroups` to the mesh shader. Metal reports 16352. A `bool` counts as 4 bytes.

The wgpu `Limits` fields for the fixed limits are removed.

**Output locations.** `LV` and `LP` are the locations per vertex and per primitive, `NV` and `NP` the
declared maximum counts. Both must hold:

- `LV + LP <= maxMeshOutputLocations`
- `roundUp(32, NV) * LV + roundUp(32, NP) * LP <= 2048`

wgpu trusts the limits that Vulkan reports, and doesn't expose the granularity, which is what a driver
rounds the counts up to. A device where not even 8 locations always fit gets no mesh shaders.

Each user-defined member and each built-in, including the position, counts as one location.
`clip_distances` counts one per element, and primitive indices don't count. With `points`, one more
location per vertex counts, for a hidden point size output that naga adds.

In short: up to 8 counted locations always work, and more need smaller maximum counts. About 73% of the
device names in the Vulkan database can go above 8. With 256 vertices and 256 primitives, the maximum is
8 on every device, because D3D12 and Apple9 can't do more.

With multiview and a `view_index` input, everything counts once per view: with 2 views and the default limit, at most 4 locations are
left (section 5.2).

## Naga (sections 6 and 7)

- A rewrite. The current code is only a loose reference.
- Five new statements, one for each function above.
- One shared IR pass inlines every function that calls a setter, then adds the clamps, checks and
  zero-initialization. Backends then translate the statements directly. Inlining is needed because the
  backends depend on more than the helper rule does, such as the maximum counts.
- Cost: one compare for each setter call, one `min` for each `setPrimitiveIndices`, and zeroing plus a
  barrier once per workgroup. Later work removes what is provably unnecessary.
- Native users can turn off the checks and the zero-initialization with two separate flags in
  `ShaderRuntimeChecks`, `mesh_shader_output_checks` and `mesh_shader_output_zero_init`, which need
  unsafe code. Their cost therefore mainly matters for the web.
- `zero_initialize_workgroup_memory` doesn't cover mesh outputs, and its documentation must say so. It is
  safe to set, and unwritten primitive indices could then point outside the vertex array.
- HLSL needs payloads of at least 4 bytes because of a quirk in DXC's validator, so naga pads smaller
  ones. DXC also crashes on whole copies of some payloads, so naga copies them piece by piece and inlines helpers that
  receive them.
- SPIR-V input buffers outputs in workgroup memory, as today. Not part of the prototype.
- Builds on uniformity analysis (#11056), the IR passes (#10409, #10355), #10800, and #10804 for multiview. The separate work on
  indirect draws builds on #11379 and #9679.

## Left for later

- **Layers** (11): `render_target_array_index` is not an output in this version.
- **Zero-initialization order** (6.4): we assume that a barrier orders output writes on every API.
  Testing it is low priority and blocks nothing.
- **Dropping side effects** (12): we may want to let implementations end a shader early when a count is
  zero.
