#version 450

layout(location = 0) in vec2 v_pos;
layout(location = 1) in vec2 v_p0;
layout(location = 2) in vec2 v_p1;
layout(location = 3) in vec2 v_p2;
layout(location = 4) in float v_half_width;
layout(location = 5) in vec4 v_color;

layout(location = 0) out vec4 out_color;

// Quadratic Bezier B(t) = (1-t)^2 p0 + 2(1-t)t p1 + t^2 p2.
vec2 quad_eval(float t) {
    float u = 1.0 - t;
    return u * u * v_p0 + 2.0 * u * t * v_p1 + t * t * v_p2;
}

vec2 quad_deriv(float t) {
    return 2.0 * (1.0 - t) * (v_p1 - v_p0) + 2.0 * t * (v_p2 - v_p1);
}

// Closest-point solve: d/dt ||B(t) - p||^2 = 0 is a cubic in t.
float closest_t(vec2 p) {
    vec2 a = v_p1 - v_p0;
    vec2 b = v_p0 - 2.0 * v_p1 + v_p2;
    // Sample + Newton: robust on mobile GPUs, analytical cubic optional later.
    float best_t = 0.0;
    float best_d = 1e20;
    for (int i = 0; i <= 8; ++i) {
        float t = float(i) / 8.0;
        vec2 d = quad_eval(t) - p;
        float dd = dot(d, d);
        if (dd < best_d) {
            best_d = dd;
            best_t = t;
        }
    }
    float t = best_t;
    for (int n = 0; n < 4; ++n) {
        vec2 bt = quad_eval(t) - p;
        vec2 dt = quad_deriv(t);
        vec2 ddt = 2.0 * b;
        float num = dot(bt, dt);
        float den = dot(dt, dt) + dot(bt, ddt);
        if (abs(den) < 1e-6) {
            break;
        }
        t = clamp(t - num / den, 0.0, 1.0);
    }
    return t;
}

void main() {
    float t = closest_t(v_pos);
    float dist = length(v_pos - quad_eval(t));
    float aa = max(fwidth(dist), 0.75);
    float cover = 1.0 - smoothstep(v_half_width - aa, v_half_width + aa, dist);
    if (cover <= 0.0) {
        discard;
    }
    out_color = vec4(v_color.rgb, v_color.a * cover);
}
