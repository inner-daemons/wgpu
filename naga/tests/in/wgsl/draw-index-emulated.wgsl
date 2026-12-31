enable draw_index;

@vertex
fn vertex(
    @builtin(draw_index) draw_index: u32,
    @builtin(instance_index) instance_index: u32,
) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(draw_index), f32(instance_index), 0.0, 1.0);
}
