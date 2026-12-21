#version 450

// Viewport-local quad covering one quadratic-Bezier stroke segment.
layout(location = 0) in vec2 in_pos;
layout(location = 1) in vec2 in_p0;
layout(location = 2) in vec2 in_p1;
layout(location = 3) in vec2 in_p2;
layout(location = 4) in float in_half_width;
layout(location = 5) in vec4 in_color;

layout(location = 0) out vec2 v_pos;
layout(location = 1) out vec2 v_p0;
layout(location = 2) out vec2 v_p1;
layout(location = 3) out vec2 v_p2;
layout(location = 4) out float v_half_width;
layout(location = 5) out vec4 v_color;

layout(push_constant) uniform Push {
    vec2 viewport;
} pc;

void main() {
    v_pos = in_pos;
    v_p0 = in_p0;
    v_p1 = in_p1;
    v_p2 = in_p2;
    v_half_width = in_half_width;
    v_color = in_color;
    vec2 ndc = vec2(
        (in_pos.x / pc.viewport.x) * 2.0 - 1.0,
        (in_pos.y / pc.viewport.y) * 2.0 - 1.0
    );
    gl_Position = vec4(ndc, 0.0, 1.0);
}
