#version 300 es

precision highp float;
precision highp int;

uniform uint naga_vs_first_instance;

uniform uint naga_vs_draw_index;


void main() {
    uint draw_index = naga_vs_draw_index;
    uint instance_index = (uint(gl_InstanceID) + naga_vs_first_instance);
    gl_Position = vec4(float(draw_index), float(instance_index), 0.0, 1.0);
    gl_Position.yz = vec2(-gl_Position.y, gl_Position.z * 2.0 - gl_Position.w);
    return;
}

