// language: metal1.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct _mslBufferSizes {
    uint draw_index;
};

struct Input {
    uint draw_index;
};

struct vertex_Input {
};
struct vertex_Output {
    metal::float4 member [[position]];
};
vertex vertex_Output vertex_(
  constant _mslBufferSizes& _buffer_sizes [[buffer(24)]]
) {
    const uint draw_index_1 = _buffer_sizes.draw_index;
    const Input input = { draw_index_1 };
    return vertex_Output { metal::float4(static_cast<float>(input.draw_index), 1.0, 1.0, 1.0) };
}


struct vertex_argsInput {
};
struct vertex_argsOutput {
    metal::float4 member_1 [[position]];
};
vertex vertex_argsOutput vertex_args(
  uint vertex_index [[vertex_id]]
, constant _mslBufferSizes& _buffer_sizes [[buffer(24)]]
) {
    const uint draw_index = _buffer_sizes.draw_index;
    return vertex_argsOutput { metal::float4(static_cast<float>(vertex_index), static_cast<float>(draw_index), 1.0, 1.0) };
}
