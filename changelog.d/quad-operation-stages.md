+++
category = "changes"
area = "naga"
+++

Quad operations, such as `quadBroadcast` and `quadSwapX`, are now a validation error in every shader stage but fragment and compute. This includes vertex, task, mesh and ray tracing shaders.
