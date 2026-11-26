+++
category = "changes"
area = "general"
+++

`MAP_WRITE` buffers without `MAP_READ`, including staging buffers, are now placed in host memory on Vulkan instead of CPU-visible VRAM (BAR/ReBAR). On discrete GPUs, GPU access to `MAP_WRITE` buffers with other GPU usages is slower than before; use a non-mappable buffer with `Queue::write_buffer` for GPU-heavy data. Buffers with both `MAP_READ` and `MAP_WRITE` now use CPU-cached memory on Vulkan, DX12 and Metal.
