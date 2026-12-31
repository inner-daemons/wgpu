+++
category = "added"
area = "vulkan"
+++

Devices now enable `VK_KHR_external_semaphore_fd` when the driver supports it, so custom device creation is no longer needed to use it through `wgpu-hal`.
