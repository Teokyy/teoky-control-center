# Material parity 1.9.0

This version adds UI controls whose labels correspond to reflected identifiers observed in Glass Dock 2.0.1: `uLens`, `uRad`, `uBez`, `uLod`, `uBr`, `uSat`, `uChroma`, `uVeil`, `uSpec`, `uShadow`, `uBulge`, and `uTint`.

## Evidence vs implementation

- The identifiers above were observed in shader reflection metadata in the supplied Glass Dock executable.
- The HLSL in `shaders/d3d11_liquid_glass.hlsl` is a new, independent approximation using those concepts. It is not Glass Dock's original shader and does not claim bit-for-bit parity.
- The existing application still renders through `egui_glow` / OpenGL and the existing OpenGL shader. The new HLSL file is not yet compiled or bound to a D3D11 pipeline.
- The extra controls are stored in the in-memory settings model and shown in the UI, but the current OpenGL renderer only consumes the legacy five values.

## Next implementation boundary

To activate this HLSL material, replace the current `screenshots` capture worker with a Windows Graphics Capture session producing a D3D11 texture, then render the UI/material in a D3D11 composition surface. Sharing a D3D11 texture with the current OpenGL `egui_glow` backend is not implemented here.

## Build status

Not compiled or runtime-tested in this environment. Validate HLSL with `fxc /T vs_4_0` and `fxc /T ps_4_0`, then compile the Rust application on Windows 11.
