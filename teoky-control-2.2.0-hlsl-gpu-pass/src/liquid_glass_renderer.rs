//! OpenGL renderer for the live desktop scene.
//! The callback owns its GL objects and updates a single in-memory scene texture.
use std::sync::{Arc, Mutex};

use egui::Rect;
use std::sync::OnceLock;
use std::time::Instant;
use egui_glow::{CallbackFn, Painter};
use glow::HasContext as _;

use crate::desktop_capture::DesktopFrame;
use crate::glass::LiquidGlassSettings;

#[derive(Default)]
pub struct SceneState {
    pub latest: Option<Arc<DesktopFrame>>,
}

pub struct RendererState {
    inner: Mutex<Option<GlRenderer>>,
    settings: Mutex<LiquidGlassSettings>,
}

impl Default for RendererState {
    fn default() -> Self { Self { inner: Mutex::new(None), settings: Mutex::new(LiquidGlassSettings::default()) } }
}

impl RendererState {
    pub fn set_settings(&self, mut settings: LiquidGlassSettings) {
        settings.clamp();
        if let Ok(mut current) = self.settings.lock() { *current = settings; }
    }

    fn settings(&self) -> LiquidGlassSettings {
        self.settings.lock().map(|value| *value).unwrap_or_default()
    }
}

struct GlRenderer {
    program: glow::Program,
    vao: glow::VertexArray,
    texture: glow::Texture,
    u_scene: glow::UniformLocation,
    u_viewport_size: glow::UniformLocation,
    u_refraction: glow::UniformLocation,
    u_blur_radius: glow::UniformLocation,
    u_tint_strength: glow::UniformLocation,
    u_tint_color: glow::UniformLocation,
    u_rim_strength: glow::UniformLocation,
    u_ior: glow::UniformLocation,
    u_time: glow::UniformLocation,
    u_uv_min: glow::UniformLocation,
    u_uv_max: glow::UniformLocation,
    u_corner_radius: glow::UniformLocation,
    u_passthrough: glow::UniformLocation,
    last_dimensions: (usize, usize),
}

impl GlRenderer {
    unsafe fn new(gl: &glow::Context) -> Result<Self, String> {
        let vertex_source = include_str!("../shaders/gl/liquid_glass.vert");
        let fragment_source = include_str!("../shaders/gl/liquid_glass.frag");
        let vertex = compile_shader(gl, glow::VERTEX_SHADER, vertex_source)?;
        let fragment = compile_shader(gl, glow::FRAGMENT_SHADER, fragment_source)?;
        let program = gl.create_program()?;
        gl.attach_shader(program, vertex);
        gl.attach_shader(program, fragment);
        gl.link_program(program);
        gl.detach_shader(program, vertex);
        gl.detach_shader(program, fragment);
        gl.delete_shader(vertex);
        gl.delete_shader(fragment);
        if !gl.get_program_link_status(program) {
            let message = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(format!("Liquid Glass program link failed: {message}"));
        }

        let vao = gl.create_vertex_array()?;
        let texture = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);

        let uniform = |name: &str| gl.get_uniform_location(program, name)
            .ok_or_else(|| format!("Missing Liquid Glass uniform: {name}"));
        Ok(Self {
            program, vao, texture,
            u_scene: uniform("u_scene")?,
            u_viewport_size: uniform("u_viewport_size")?,
            u_refraction: uniform("u_refraction")?,
            u_blur_radius: uniform("u_blur_radius")?,
            u_tint_strength: uniform("u_tint_strength")?,
            u_tint_color: uniform("u_tint_color")?,
            u_rim_strength: uniform("u_rim_strength")?,
            u_ior: uniform("u_ior")?,
            u_time: uniform("u_time")?,
            u_uv_min: uniform("u_uv_min")?,
            u_uv_max: uniform("u_uv_max")?,
            u_corner_radius: uniform("u_corner_radius")?,
            u_passthrough: uniform("u_passthrough")?,
            last_dimensions: (0, 0),
        })
    }

    unsafe fn paint(&mut self, gl: &glow::Context, frame: &DesktopFrame, info: egui::PaintCallbackInfo, settings: LiquidGlassSettings) {
        if self.last_dimensions != (frame.width, frame.height) {
            gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            gl.tex_image_2d(
                glow::TEXTURE_2D, 0, glow::RGBA8 as i32,
                frame.width as i32, frame.height as i32, 0,
                glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&frame.rgba)),
            );
            self.last_dimensions = (frame.width, frame.height);
        } else {
            // Re-upload the newest captured desktop frame without allocating another texture.
            gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            gl.tex_sub_image_2d(
                glow::TEXTURE_2D, 0, 0, 0,
                frame.width as i32, frame.height as i32,
                glow::RGBA, glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&frame.rgba)),
            );
        }

        gl.use_program(Some(self.program));
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.texture));
        gl.uniform_1_i32(Some(&self.u_scene), 0);
        gl.uniform_2_f32(Some(&self.u_viewport_size), info.viewport.width_px as f32, info.viewport.height_px as f32);
        gl.uniform_1_f32(Some(&self.u_refraction), settings.refraction);
        gl.uniform_1_f32(Some(&self.u_blur_radius), settings.blur_radius);
        gl.uniform_1_f32(Some(&self.u_tint_strength), settings.tint_strength);
        gl.uniform_3_f32(Some(&self.u_tint_color), 0.075, 0.085, 0.105);
        gl.uniform_1_f32(Some(&self.u_rim_strength), settings.rim_strength);
        gl.uniform_1_f32(Some(&self.u_ior), settings.ior);
        gl.uniform_1_f32(Some(&self.u_corner_radius), 20.0);
        gl.uniform_1_i32(Some(&self.u_passthrough), if frame.d3d11_processed { 1 } else { 0 });
        static START: OnceLock<Instant> = OnceLock::new();
        let elapsed = START.get_or_init(Instant::now).elapsed().as_secs_f32();
        gl.uniform_1_f32(Some(&self.u_time), elapsed);
        gl.uniform_2_f32(Some(&self.u_uv_min), frame.uv_min[0], frame.uv_min[1]);
        gl.uniform_2_f32(Some(&self.u_uv_max), frame.uv_max[0], frame.uv_max[1]);
        gl.bind_vertex_array(Some(self.vao));
        gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        gl.bind_vertex_array(None);
        gl.use_program(None);
    }
}

unsafe fn compile_shader(gl: &glow::Context, kind: u32, source: &str) -> Result<glow::Shader, String> {
    let shader = gl.create_shader(kind)?;
    gl.shader_source(shader, source);
    gl.compile_shader(shader);
    if !gl.get_shader_compile_status(shader) {
        let message = gl.get_shader_info_log(shader);
        gl.delete_shader(shader);
        return Err(format!("Liquid Glass shader compile failed: {message}"));
    }
    Ok(shader)
}

/// Adds a native OpenGL paint callback covering the supplied window rectangle.
pub fn callback(
    rect: Rect,
    scene: Arc<Mutex<SceneState>>,
    renderer_state: Arc<RendererState>,
) -> egui::PaintCallback {
    egui::PaintCallback {
        rect,
        callback: Arc::new(CallbackFn::new(move |info, painter: &Painter| {
            let frame = scene.lock().ok().and_then(|state| state.latest.clone());
            let Some(frame) = frame else { return; };
            let gl = painter.gl();
            let mut slot = match renderer_state.inner.lock() { Ok(slot) => slot, Err(_) => return };
            if slot.is_none() {
                match unsafe { GlRenderer::new(gl) } {
                    Ok(created) => *slot = Some(created),
                    Err(error) => { eprintln!("{error}"); return; }
                }
            }
            if let Some(renderer) = slot.as_mut() {
                let settings = renderer_state.settings();
                unsafe {
                    gl.enable(glow::BLEND);
                    gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
                    renderer.paint(gl, &frame, info, settings);
                    gl.disable(glow::BLEND);
                }
            }
        })),
    }
}
