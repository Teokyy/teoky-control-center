#version 330 core

// TEOKY dark liquid-glass material, calibrated against the supplied Glass Dock 2.0.1 screenshots.
// This shader is the live egui_glow path. The D3D11 path remains a separate off-screen prototype.
uniform sampler2D u_scene;
uniform vec2 u_viewport_size;
uniform float u_refraction;       // artistic refraction amount
uniform float u_blur_radius;      // blur radius in pixels
uniform float u_tint_strength;    // dark graphite tint
uniform vec3 u_tint_color;
uniform float u_rim_strength;     // edge lighting
uniform float u_ior;              // curvature amount
uniform float u_time;
uniform vec2 u_uv_min;
uniform vec2 u_uv_max;
uniform float u_corner_radius;
uniform int u_passthrough;

in vec2 v_uv;
out vec4 frag_color;

vec2 scene_uv(vec2 uv) {
    vec2 mapped = mix(u_uv_min, u_uv_max, clamp(uv, 0.0, 1.0));
    return vec2(mapped.x, 1.0 - mapped.y);
}

vec3 scene_sample(vec2 uv) {
    return texture(u_scene, scene_uv(clamp(uv, 0.001, 0.999))).rgb;
}

vec3 sample_blur(vec2 uv, float radius_px) {
    vec2 px = radius_px / max(u_viewport_size, vec2(1.0));
    vec3 c = scene_sample(uv) * 0.28;
    c += scene_sample(uv + vec2( px.x, 0.0)) * 0.12;
    c += scene_sample(uv + vec2(-px.x, 0.0)) * 0.12;
    c += scene_sample(uv + vec2(0.0,  px.y)) * 0.12;
    c += scene_sample(uv + vec2(0.0, -px.y)) * 0.12;
    c += scene_sample(uv + vec2( px.x,  px.y)) * 0.06;
    c += scene_sample(uv + vec2(-px.x,  px.y)) * 0.06;
    c += scene_sample(uv + vec2( px.x, -px.y)) * 0.06;
    c += scene_sample(uv + vec2(-px.x, -px.y)) * 0.06;
    return c;
}

float rounded_box_distance(vec2 p, vec2 half_size, float radius) {
    vec2 q = abs(p) - half_size + vec2(radius);
    return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

void main() {
    vec2 pixel = v_uv * u_viewport_size;
    vec2 half_size = u_viewport_size * 0.5;
    float sdf = rounded_box_distance(pixel - half_size, half_size, u_corner_radius);
    float shape_alpha = 1.0 - smoothstep(-1.25, 1.25, sdf);
    if (shape_alpha <= 0.001) discard;
    if (u_passthrough == 1) {
        frag_color = vec4(scene_sample(v_uv), shape_alpha);
        return;
    }

    // Approximate surface normal for a gently curved lens.
    vec2 centered = v_uv * 2.0 - 1.0;
    float radial_len = max(length(centered), 0.00001);
    vec2 radial = centered / radial_len;
    float curvature = dot(centered, centered);
    vec2 bend = radial * curvature * u_ior * u_refraction;
    vec2 refracted_uv = clamp(v_uv + bend, vec2(0.001), vec2(0.999));

    vec3 glass = sample_blur(refracted_uv, u_blur_radius);

    // Subtle chromatic separation at the curved perimeter, not across the whole panel.
    vec2 dispersion = bend * 0.22;
    float red = scene_sample(refracted_uv + dispersion).r;
    float blue = scene_sample(refracted_uv - dispersion).b;
    glass = mix(glass, vec3(red, glass.g, blue), clamp(curvature * 0.16, 0.0, 0.16));

    // The reference uses a graphite/dark material with visible content underneath.
    glass = mix(glass, u_tint_color, clamp(u_tint_strength, 0.0, 0.72));

    // A narrow bright rim plus a much softer outer glow creates the glass edge.
    float edge_distance = max(-sdf, 0.0);
    float inner_rim = 1.0 - smoothstep(0.0, 2.2, edge_distance);
    float soft_rim = 1.0 - smoothstep(0.0, 12.0, edge_distance);
    float rim_light = inner_rim * 0.52 + soft_rim * 0.10;

    // Broad horizontal reflection visible in the supplied Glass Dock screenshots.
    float band_y = 0.235 + 0.012 * sin(u_time * 0.22);
    float reflection_band = exp(-pow((v_uv.y - band_y) / 0.028, 2.0));
    float upper_reflection = exp(-pow((v_uv.y - 0.035) / 0.018, 2.0));
    float side_reflection = pow(1.0 - abs(centered.x), 7.0) * 0.10;
    float highlight = rim_light * u_rim_strength
                   + reflection_band * 0.075
                   + upper_reflection * 0.12
                   + side_reflection * 0.10;
    glass += vec3(highlight * 0.96, highlight, highlight * 0.92);

    // Slight cool/warm iridescence is confined to the perimeter.
    float spectral = inner_rim * 0.035;
    glass += vec3(spectral * 0.72, spectral * 0.88, spectral);

    frag_color = vec4(clamp(glass, 0.0, 1.0), shape_alpha);
}
