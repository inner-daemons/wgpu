# Mesh shader rework: short version

A summary of [the full draft](mesh-shader-rework.md), which has the details and reasons. Section
numbers refer to it. **(?)** marks what hasn't been agreed on yet.

## Shape

```wgsl
@task @payload(payload) @workgroup_size(1)
fn ts_main() {
    payload.color_mask = vec4(1., 1., 0., 1.);
    emitMeshTasks(1, 1, 1);
}

@mesh @payload(payload) @workgroup_size(1)
@vertices(VertexOutput, 3)
@primitives(triangles, 1, PrimitiveOutput) // PrimitiveOutput is optional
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
- A grid over the limits becomes empty.

**`setMeshOutputs(vertex_count, primitive_count)`**

- Exactly once, at the top level of the mesh entry point, with no `return` and no setter before it.
- Arguments must be uniform, and are clamped to the declared maximums.
- If either count is zero, nothing is output, but the shader keeps running.
- Zeroes all outputs. It is not a `workgroupBarrier`.

**`setVertex`, `setPrimitive`, `setPrimitiveIndices`**

- Allowed anywhere after `setMeshOutputs`, including in helper functions and divergent control flow.
- An out-of-range write is dropped or goes to another valid element.
- An invalid vertex index is replaced by a valid one.
- Outputs can't be read back.
- **(?)** A helper that calls setters works only with mesh shaders that have the same vertex type,
  primitive type and topology. The maximum counts may differ.

**Payload**

- Required in task shaders, and at least 4 bytes.
- Uniformity: like workgroup memory in task shaders, like a uniform buffer in mesh shaders.

**Per-primitive data**

- `@interpolate(per_primitive)` replaces `@per_primitive`, and is required on every `@location` member
  of the primitive type and on the matching fragment inputs.
- Indices are no longer part of the primitive type.

## Limits (section 5)

One fixed baseline, based on D3D12 and Vulkan's required minimums. Devices below it don't get mesh
shaders **(?)**.

|                                                 | Baseline                                          |
| ----------------------------------------------- | ------------------------------------------------- |
| Output vertices / primitives                    | 256 / 256                                         |
| Invocations per workgroup                       | 128                                               |
| Output locations, vertex and primitive together | 8, including position and other built-ins **(?)** |
| Payload                                         | 15360 bytes **(?)**                               |
| Workgroup memory, task                          | 32752 bytes, or 32768 with payload                |
| Workgroup memory, mesh                          | 28672 bytes with payload                          |
| Task grid                                       | 65535 per dimension, 2^22 total                   |
| Mesh grid                                       | 65535 per dimension, 2^20 or 2^22 total **(?)**   |

8 locations and 15360 bytes are chosen so that no output memory formula or granularity limit is
needed. The price is that some devices could do more.

## Naga (sections 6 and 7)

- A rewrite. The current code is only a loose reference.
- Five new statements, one for each function above.
- One shared IR pass inlines every function that calls a setter, then adds the clamps, checks and
  zero-initialization. Backends then translate the statements directly.
- Cost: one compare for each setter call, one `min` for each `setPrimitiveIndices`, and zeroing plus a
  barrier once per workgroup. Later work removes what is provably unnecessary.
- SPIR-V input buffers outputs in workgroup memory, as today. Not part of the prototype.
- Builds on uniformity analysis (#11056), the IR passes (#10409, #10355) and #10800.

## Left for later

- **Multiview** (11.1): the direction is to follow Vulkan and D3D12, so no `view_index` in task shaders,
  and in mesh shaders it can't affect counts, output slots or indices.
- **Point primitives**: a separate extension.
- **Zero-initialization order** (6.4): needs testing on many devices before anything merges.
- **Dropping side effects** (12): we may want to let implementations end a shader early when a count is
  zero.

## Please decide

1. Are 8 output locations enough to start with?
2. Mesh grid total: keep the existing limit with a default of 2^20? Only Apple9 needs the lower value.
3. Is the setter type rule for helpers fine?
4. Is it right to not expose mesh shaders below the baseline?

Section 11.2 has the smaller questions, such as whether `primitive_index` is worth keeping.
