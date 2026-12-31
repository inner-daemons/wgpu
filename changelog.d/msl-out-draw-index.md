+++
category = "added"
area = "naga"
+++

The MSL backend supports the `draw_index` built-in. MSL has no such built-in, so the shader reads the draw index from an extra last `u32` in the buffer at `EntryPointResources::sizes_buffer`. Users of naga who are not using wgpu must write that `u32` before each draw; `TranslationInfo::entry_point_uses_draw_index` tells which entry points read it.
