+++
category = "bug-fixes"
area = "vulkan"
+++

On Vulkan, `Features::SHADER_DRAW_INDEX` and `Features::MULTI_DRAW_INDIRECT_COUNT` are now only offered on devices that support `multiDrawIndirect`. Without it, `draw_index` was always 0 in multi-draws, and the device could not be relied on to draw more than one command per indirect draw.
