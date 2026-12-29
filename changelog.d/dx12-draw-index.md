+++
category = "added"
area = "dx12"
+++

Added `Features::SHADER_DRAW_INDEX` (`@builtin(draw_index)`) on D3D12, when `InstanceFlags::VALIDATION_INDIRECT_CALL` is set. It is 0 in every draw of `multi_draw_indirect_count`, `multi_draw_indexed_indirect_count` and indirect mesh draws.
