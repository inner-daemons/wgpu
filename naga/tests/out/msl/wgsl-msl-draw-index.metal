// language: metal1.0
#include <metal_stdlib>
#include <simd/simd.h>

using metal::uint;

struct _mslBufferSizes {
    uint size0;
    uint buffer_size1;
    uint draw_index;
};

typedef metal::float2 type_1[1];
struct VertexInput {
    metal::float2 position;
    uint draw_index;
    char _pad2[4];
};
metal::float2 unpackFloat32x2_(uint b0, uint b1, uint b2, uint b3, uint b4, uint b5, uint b6, uint b7) {
    return metal::float2(as_type<float>(b3 << 24 | b2 << 16 | b1 << 8 | b0), as_type<float>(b7 << 24 | b6 << 16 | b5 << 8 | b4));
}

struct main_Output {
    metal::float4 member [[position]];
};
struct vb_1_type { metal::uchar data[8]; };
vertex main_Output main_(
  device type_1 const& offsets [[buffer(0)]]
, uint v_id [[vertex_id]]
, const device vb_1_type* vb_1_in [[buffer(1)]]
, constant _mslBufferSizes& _buffer_sizes [[buffer(24)]]
) {
    const uint draw_index = _buffer_sizes.draw_index;
    metal::float2 position = {};
    if (v_id < (_buffer_sizes.buffer_size1 / 8)) {
        const vb_1_type vb_1_elem = vb_1_in[v_id];
        position = unpackFloat32x2_(vb_1_elem.data[0], vb_1_elem.data[1], vb_1_elem.data[2], vb_1_elem.data[3], vb_1_elem.data[4], vb_1_elem.data[5], vb_1_elem.data[6], vb_1_elem.data[7]);
    }
    const VertexInput input = { position, draw_index };
    metal::float2 _e5 = offsets[input.draw_index];
    return main_Output { metal::float4(input.position + _e5, 0.0, 1.0) };
}
