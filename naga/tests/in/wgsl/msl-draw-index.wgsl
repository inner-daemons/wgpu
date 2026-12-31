// The draw index follows the runtime array and vertex buffer sizes in `_mslBufferSizes`.
enable draw_index;

@group(0) @binding(0) var<storage> offsets: array<vec2<f32>>;

struct VertexInput {
    @location(0) position: vec2<f32>,
    @builtin(draw_index) draw_index: u32,
}

@vertex
fn main(input: VertexInput) -> @builtin(position) vec4<f32> {
    return vec4<f32>(input.position + offsets[input.draw_index], 0.0, 1.0);
}
