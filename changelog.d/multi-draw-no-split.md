+++
category = "bug-fixes"
area = "general"
+++

With indirect validation on, `multi_draw_indirect` and `multi_draw_indexed_indirect` are no longer split into several draws just because of the pass's earlier indirect draws, which restarted `@builtin(draw_index)` at 0. Multi-draws too large for one internal validation buffer are still split.
