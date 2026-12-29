+++
category = "bug-fixes"
area = "validation"
+++

The `max_compute_workgroup_storage_size` and `max_task_payload_size` checks now count `bool` as 4 bytes, as WGSL does, instead of 1. Shaders whose `bool` data exceeds these limits are now rejected.
