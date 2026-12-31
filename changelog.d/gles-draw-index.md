+++
category = "added"
area = "gles"
+++

Added support for `Features::SHADER_DRAW_INDEX`, the `draw_index` shader builtin, on GLES and WebGL2. naga's GLSL backend gained `WriterFlags::EMULATE_DRAW_INDEX`, which reads `draw_index` from a uniform.
