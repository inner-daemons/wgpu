+++
category = "changes"
area = "validation"
+++

A mesh draw while a pipeline statistics query for vertex shader invocations or clipper invocations or primitives is active is now an error, since Vulkan forbids it. On Metal, mesh pipelines that would hit a driver bug with multiview and per-primitive data are rejected, see the multiview documentation.
