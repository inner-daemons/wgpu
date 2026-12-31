+++
category = "major"
+++

#### #### New WGSL syntax for mesh shaders

Task and mesh shaders now write their outputs directly, instead of returning a grid size and filling a `var<workgroup>` output variable. All mesh shaders have to be changed.

```diff
  @task
  @payload(payload)
  @workgroup_size(1)
- fn ts_main() -> @builtin(mesh_task_size) vec3<u32> {
-     return vec3(1, 1, 1);
+ fn ts_main() {
+     emitMeshTasks(1, 1, 1);
  }

- var<workgroup> mesh_output: MeshOutput;
-
- @mesh(mesh_output)
+ @mesh(triangles)
+ @vertices(3, VertexOutput)
+ @primitives(1, PrimitiveOutput)
  @payload(payload)
  @workgroup_size(1)
  fn ms_main() {
-     mesh_output.vertex_count = 3;
-     mesh_output.primitive_count = 1;
-     mesh_output.vertices[0] = vertex;
-     mesh_output.primitives[0].indices = vec3(0, 1, 2);
-     mesh_output.primitives[0].color = color;
+     setMeshOutputs(3, 1);
+     setVertex(0, vertex);
+     setPrimitiveIndices(0, vec3(0, 1, 2));
+     setPrimitive(0, PrimitiveOutput(color));
  }
```

- `@per_primitive` is now `@interpolate(per_primitive)`, both on the members of the primitive type and on fragment inputs.
- Primitive indices are no longer a member of the primitive type.
- `emitMeshTasks` is the last statement of the task entry point, `setMeshOutputs` is at the top level of the mesh entry point, and the arguments of both must be uniform.
- The payload types of the task and the mesh shader must be the same.
- Task shaders no longer have `view_index`, and mesh shaders may not let it affect counts or indices.
- `ShaderRuntimeChecks::mesh_shader_primitive_indices_clamp` is renamed to `mesh_shader_output_checks`, and `mesh_shader_output_zero_init` is added.
- The mesh shader statements and `MeshStageInfo` of naga's IR have changed too.

See the [mesh shading documentation](https://github.com/gfx-rs/wgpu/blob/trunk/wgpu/src/documentation/extensions/mesh_shading.rs) for all rules.
