// TEOKY Liquid Glass material prototype.
// Input: a captured desktop/window texture (not wired to the current egui renderer yet).
// The capture texture must be supplied by a Windows Graphics Capture + D3D11 pipeline.

Texture2D<float4> Scene : register(t0);
SamplerState LinearClamp : register(s0);

cbuffer GlassParams : register(b0)
{
    float2 ViewportSize;
    float  Refraction;       // 0..1; 0 = neutral glass, 1 = stronger distortion
    float  BlurRadius;       // 0..8 pixels
    float  TintStrength;    // 0..1
    float3 TintColor;
    float  RimStrength;     // 0..2
    float  Ior;             // artistic index-of-refraction control, usually 0.02..0.12
    float  TimeSeconds;
    float2 _Padding;
};

struct PSIn { float4 position : SV_Position; float2 uv : TEXCOORD0; };

float4 SampleBlurred(float2 uv, float2 offset)
{
    float2 px = offset / max(ViewportSize, float2(1.0, 1.0));
    float4 c = Scene.Sample(LinearClamp, uv) * 0.28;
    c += Scene.Sample(LinearClamp, uv + float2( px.x, 0)) * 0.12;
    c += Scene.Sample(LinearClamp, uv + float2(-px.x, 0)) * 0.12;
    c += Scene.Sample(LinearClamp, uv + float2(0,  px.y)) * 0.12;
    c += Scene.Sample(LinearClamp, uv + float2(0, -px.y)) * 0.12;
    c += Scene.Sample(LinearClamp, uv + float2( px.x,  px.y)) * 0.06;
    c += Scene.Sample(LinearClamp, uv + float2(-px.x,  px.y)) * 0.06;
    c += Scene.Sample(LinearClamp, uv + float2( px.x, -px.y)) * 0.06;
    c += Scene.Sample(LinearClamp, uv + float2(-px.x, -px.y)) * 0.06;
    return c;
}

float4 main(PSIn input) : SV_Target
{
    float2 uv = input.uv;
    float2 centered = uv * 2.0 - 1.0;
    float2 radial = normalize(centered + 1e-5);

    // Subtle curved-lens displacement, stronger near the perimeter.
    float edge = saturate(dot(centered, centered));
    float2 bend = radial * (edge * Ior * Refraction);
    float2 refractedUv = saturate(uv + bend);

    float4 glass = SampleBlurred(refractedUv, BlurRadius);
    glass.rgb = lerp(glass.rgb, TintColor, saturate(TintStrength));

    // Soft Fresnel-like rim and restrained moving specular glint.
    float rim = pow(saturate(edge), 2.4) * RimStrength;
    float glintBand = pow(saturate(1.0 - abs(uv.y - (0.18 + 0.025 * sin(TimeSeconds)))), 28.0);
    float highlight = saturate(rim * 0.10 + glintBand * 0.055);
    glass.rgb = saturate(glass.rgb + highlight.xxx);
    glass.a = 1.0;
    return glass;
}
