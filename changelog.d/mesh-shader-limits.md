+++
category = "changes"
area = "general"
+++

The mesh shader limits have changed.

- Limits with the same value on every adapter are now constants instead of fields of `Limits`: `max_task_workgroup_total_count`, `max_task_workgroups_per_dimension`, `max_mesh_workgroups_per_dimension`, `max_task_invocations_per_workgroup`, `max_task_invocations_per_dimension`, `max_mesh_invocations_per_workgroup`, `max_mesh_invocations_per_dimension`, `max_mesh_output_vertices` and `max_mesh_output_primitives`. `max_mesh_output_layers` is removed, since layers can't be output.
- `Limits::max_task_workgroup_storage_size`, `max_mesh_workgroup_storage_size` and `max_mesh_output_locations` are new.
- `Limits::using_recommended_minimum_mesh_shader_values` has new values. `max_mesh_workgroup_total_count` rose from 1024 to 1048575, but `max_task_payload_size` fell from 16352 to 15344. Adapters that don't reach the values no longer offer mesh shaders.
- `AdapterInfo::mesh_shader_preferences` is new, and says what a device is fastest with.
