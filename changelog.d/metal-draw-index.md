+++
category = "added"
area = "metal"
+++

Added support for `Features::SHADER_DRAW_INDEX` on Metal. Pipelines that read `draw_index` run their indirect multi-draws as a loop of single draws, not through indirect command buffers.
