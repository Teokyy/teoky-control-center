# Liquid Glass — OpenGL material port (1.5.0)

This directory contains a GLSL 330 core translation of the experimental HLSL material.
It is intended for the existing `eframe` + `egui` `glow` renderer.

## Uniform contract

| Uniform | Meaning | Range |
|---|---|---|
| `u_scene` | Captured desktop texture | texture unit 0 |
| `u_viewport_size` | Material viewport in pixels | positive dimensions |
| `u_refraction` | Lens displacement strength | 0..1 |
| `u_blur_radius` | Blur sample radius | 0..8 px |
| `u_tint_strength` | Tint mix | 0..1 |
| `u_tint_color` | Glass tint RGB | 0..1 per channel |
| `u_rim_strength` | Edge highlight strength | 0..2 |
| `u_ior` | Artistic curvature factor | 0.02..0.12 |
| `u_time` | Animation clock | seconds |
| `u_uv_min`, `u_uv_max` | Crop of the captured monitor corresponding to the app window | normalized UV |

## Current integration status

- `liquid_glass.vert` and `liquid_glass.frag` are source assets only.
- `src/desktop_capture.rs` still supplies CPU-captured frames to egui.
- The current app does **not** compile or execute these shaders yet.
- The next renderer step is an `egui_glow::CallbackFn` that owns GL program/VAO/VBO/texture resources, uploads the newest frame, binds the uniforms, and draws the material inside the app's glass regions.
- Shader resources must be created and destroyed while the GL context is current. Do not create GL objects on the desktop-capture worker thread.

The original HLSL is retained at `shaders/liquid_glass.hlsl` as the reference material definition.
