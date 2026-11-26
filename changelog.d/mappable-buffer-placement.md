+++
category = "changes"
area = "general"
+++

Mappable buffers are placed in host memory on every backend: cached for `MAP_READ`, write-combined for `MAP_WRITE`. On Vulkan, staging buffers and `MAP_WRITE` buffers with GPU usages no longer use the BAR/ReBAR VRAM window, and `MAP_READ | MAP_WRITE` buffers no longer use uncached memory.
