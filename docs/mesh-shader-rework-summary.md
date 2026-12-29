# Mesh shader rework: short version

A summary of [the full draft](mesh-shader-rework.md), which has the details and reasons. Section
numbers refer to it. **(proposed)** marks what hasn't been agreed on yet.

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
- A grid over the limits may be made empty or capped to a grid within the limits. wgpu makes it empty.

**`setMeshOutputs(vertex_count, primitive_count)`**

- Exactly once, at the top level of the mesh entry point, with no `return` and no setter before it.
- Arguments must be uniform, and are clamped to the declared maximums.
- Zero vertices means no primitives. With a count of zero, the shader keeps running.
- Zeroes all outputs. It is not a `workgroupBarrier`.

**`setVertex`, `setPrimitive`, `setPrimitiveIndices`**

- Allowed anywhere after `setMeshOutputs`, including in helper functions and divergent control flow.
- An out-of-range write is dropped or goes to another valid element.
- An invalid vertex index is replaced by a valid one.
- Outputs can't be read back.
- Helper functions follow ordinary type checking. A helper that uses `setVertex`, directly or through
  other helpers, can only be called from entry points with the same vertex type. For `setPrimitive` it
  is the primitive type, and for `setPrimitiveIndices` the topology. Nothing else has to match,
  including the maximum counts.

**Payload**

- Required in task shaders. Any non-empty type works.
- Counts as `roundUp(16, SizeOf(T))` bytes towards workgroup memory in both stages.
- Uniformity: like workgroup memory in task shaders, like a uniform buffer in mesh shaders.

**Per-primitive data**

- `@interpolate(per_primitive)` replaces `@per_primitive`, and is required on every `@location` member
  of the primitive type and on the matching fragment inputs.
- Indices are no longer part of the primitive type.

**Point primitives** are in the first version, as a separate feature, since D3D12 lacks them.

## Limits (section 5)

| Limit                                                       | Default                         | Kind                              |
| ----------------------------------------------------------- | ------------------------------- | --------------------------------- |
| Output vertices / primitives                                | 256 / 256                       | Fixed                             |
| Invocations per workgroup, and workgroup size per dimension | 128                             | Fixed                             |
| Task grid                                                   | 65535 per dimension, 2^22 total | Fixed                             |
| Mesh grid per dimension                                     | 65535                           | Fixed                             |
| Mesh grid total                                             | 2^20 - 1, the maximum on Apple9 | Adjustable                        |
| Payload size                                                | 15360 bytes                     | Adjustable, 16384 on many devices |
| Task workgroup memory, including payload                    | 32752 bytes                     | Adjustable                        |
| Mesh workgroup memory, including payload                    | 28672 bytes                     | Adjustable                        |
| Output locations                                            | 8                               | Adjustable, up to 31, see below   |

Devices that miss any of the defaults don't get mesh shaders. These are only a few old or broken
drivers.

On Vulkan, the payload limit to report is
`min(maxTaskPayloadSize, maxMeshPayloadAndOutputMemorySize - maxMeshOutputMemorySize)`.

The wgpu `Limits` fields for the fixed limits are removed.

**Output locations.** `LV` and `LP` are the locations per vertex and per primitive, `NV` and `NP` the
declared maximum counts. Both must hold:

- `LV + LP <= maxMeshOutputLocations`
- `roundUp(32, NV) * LV + roundUp(32, NP) * LP <= 2048`

wgpu trusts the limits that Vulkan reports, and doesn't expose the granularity, which is what a driver
rounds the counts up to.

Each user-defined member and each built-in, including the position, counts as one location.
`clip_distances` counts one per element, and primitive indices don't count. With `points`, one more
location per vertex counts, for a hidden point size output that naga adds.

In short: up to 8 counted locations always work, and more need smaller maximum counts. About 73% of the
device names in the Vulkan database can go above 8. With 256 vertices and 256 primitives, the maximum is
8 on every device, because D3D12 and Apple9 can't do more.

## Naga (sections 6 and 7)

- A rewrite. The current code is only a loose reference.
- Five new statements, one for each function above. **(proposed)**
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
  ones.
- SPIR-V input buffers outputs in workgroup memory, as today. Not part of the prototype.
- Builds on uniformity analysis (#11056), the IR passes (#10409, #10355) and #10800.

## Left for later

- **Multiview** (11.1): the direction is to follow Vulkan and D3D12, so no `view_index` in task shaders,
  and in mesh shaders it can't affect counts, output slots or indices.
- **Zero-initialization order** (6.4): we assume that a barrier orders output writes on every API.
  Testing it is low priority and blocks nothing.
- **Dropping side effects** (12): we may want to let implementations end a shader early when a count is
  zero.

## Please decide

- The IR statements (7.1).
- The questions in section 11.2, such as the name `per_primitive` and whether `primitive_index` is worth
  keeping.
