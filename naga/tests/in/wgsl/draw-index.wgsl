enable draw_index;

struct Input {
    @builtin(draw_index) draw_index: u32,
}

@vertex
fn vertex(input: Input) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(input.draw_index), 1.0, 1.0, 1.0);
}

@vertex
fn vertex_args(
    @builtin(vertex_index) vertex_index: u32,
    @builtin(draw_index) draw_index: u32,
) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(vertex_index), f32(draw_index), 1.0, 1.0);
}
