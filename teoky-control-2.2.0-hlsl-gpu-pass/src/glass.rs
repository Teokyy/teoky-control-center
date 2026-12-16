//! Material controls inspired by the reflected parameter names found in Glass Dock 2.0.1.
//! The current egui_glow renderer consumes the legacy fields; the expanded fields are
//! authored for the HLSL/D3D11 renderer migration and are not yet wired to GPU uniforms.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiquidGlassSettings {
    pub refraction: f32,
    pub blur_radius: f32,
    pub tint_strength: f32,
    pub rim_strength: f32,
    pub ior: f32,
    // Material-parity controls (names are based on reflected shader identifiers).
    pub lens: f32,
    pub radius: f32,
    pub lod: f32,
    pub bezier: f32,
    pub brightness: f32,
    pub saturation: f32,
    pub chroma: f32,
    pub veil: f32,
    pub specular: f32,
    pub shadow: f32,
    pub bulge: f32,
}

impl Default for LiquidGlassSettings {
    fn default() -> Self { Self {
        refraction: 0.50, blur_radius: 4.0, tint_strength: 0.42, rim_strength: 0.85, ior: 0.075,
        lens: 0.42, radius: 22.0, lod: 1.0, bezier: 0.5, brightness: 1.0,
        saturation: 1.0, chroma: 0.0, veil: 0.12, specular: 0.65, shadow: 0.22, bulge: 0.35,
    }} }

impl LiquidGlassSettings {
    pub fn clamp(&mut self) {
        self.refraction = self.refraction.clamp(0.0, 1.0);
        self.blur_radius = self.blur_radius.clamp(0.0, 8.0);
        self.tint_strength = self.tint_strength.clamp(0.0, 1.0);
        self.rim_strength = self.rim_strength.clamp(0.0, 2.0);
        self.ior = self.ior.clamp(0.0, 0.15);
        self.lens = self.lens.clamp(0.0, 1.0);
        self.radius = self.radius.clamp(0.0, 64.0);
        self.lod = self.lod.clamp(0.0, 4.0);
        self.bezier = self.bezier.clamp(0.0, 1.0);
        self.brightness = self.brightness.clamp(0.0, 2.0);
        self.saturation = self.saturation.clamp(0.0, 2.0);
        self.chroma = self.chroma.clamp(0.0, 1.0);
        self.veil = self.veil.clamp(0.0, 1.0);
        self.specular = self.specular.clamp(0.0, 2.0);
        self.shadow = self.shadow.clamp(0.0, 1.0);
        self.bulge = self.bulge.clamp(0.0, 1.0);
    }
}

#[cfg(test)] mod tests { use super::*; #[test] fn defaults_are_in_range() { let mut s=LiquidGlassSettings::default(); s.clamp(); assert!((0.0..=1.0).contains(&s.lens)); assert!((0.0..=64.0).contains(&s.radius)); } #[test] fn values_are_clamped() { let mut s=LiquidGlassSettings::default(); s.lens=9.0; s.radius=100.0; s.chroma=-1.0; s.clamp(); assert_eq!(s.lens,1.0); assert_eq!(s.radius,64.0); assert_eq!(s.chroma,0.0); } }
