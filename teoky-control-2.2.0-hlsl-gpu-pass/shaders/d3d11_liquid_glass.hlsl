// TEOKY material-parity shader, authored from reflected parameter names observed
// in Glass Dock 2.0.1. This is an independent implementation, not copied source.
// Compile targets: vs_4_0 and ps_4_0 (D3D11 / feature level 10+).
Texture2D<float4> Scene : register(t0);
SamplerState LinearClamp : register(s0);
cbuffer GlassParams : register(b0) {
    float2 ViewportSize;
    float2 UvMin;
    float2 UvMax;
    float Time;
    float uLens;
    float uRad;
    float uLod;
    float uBez;
    float uBr;
    float uSat;
    float uChroma;
    float uVeil;
    float uSpec;
    float uShadow;
    float uBulge;
    float4 uTint;
};
struct VSIn { float2 pos : POSITION; float2 uv : TEXCOORD0; };
struct VSOut { float4 pos : SV_POSITION; float2 uv : TEXCOORD0; };
VSOut VSMain(VSIn i) { VSOut o; o.pos=float4(i.pos,0,1); o.uv=i.uv; return o; }
float roundedBoxSdf(float2 p, float2 b, float r) {
    float2 q=abs(p)-b+r;
    return length(max(q,0.0))+min(max(q.x,q.y),0.0)-r;
}
float3 sampleScene(float2 uv, float2 offset) {
    float2 lo=UvMin, hi=UvMax;
    float2 suv=clamp(uv+offset,lo,hi);
    float2 px=1.0/max(ViewportSize,1.0);
    float3 c=Scene.SampleLevel(LinearClamp,suv,uLod).rgb;
    if (uLod>0.01) {
        c += Scene.SampleLevel(LinearClamp,clamp(suv+float2(px.x,0),lo,hi),uLod).rgb;
        c += Scene.SampleLevel(LinearClamp,clamp(suv-float2(px.x,0),lo,hi),uLod).rgb;
        c += Scene.SampleLevel(LinearClamp,clamp(suv+float2(0,px.y),lo,hi),uLod).rgb;
        c += Scene.SampleLevel(LinearClamp,clamp(suv-float2(0,px.y),lo,hi),uLod).rgb;
        c *= 0.2;
    }
    return c;
}
float4 PSMain(VSOut i) : SV_TARGET {
    float2 uv=lerp(UvMin,UvMax,i.uv);
    float2 centered=(i.uv-0.5)*2.0;
    float radius=saturate(uRad/max(min(ViewportSize.x,ViewportSize.y),1.0));
    float edge=1.0-smoothstep(-0.012,0.012,roundedBoxSdf(centered,float2(0.96,0.96),radius));
    float2 normal=normalize(centered+1e-5);
    float lens=uLens*(0.012+uBulge*0.025)*(1.0+uBez*0.35);
    float2 bend=normal*(dot(centered,centered))*lens;
    float3 base=sampleScene(uv,bend);
    float2 px=1.0/max(ViewportSize,1.0);
    float blur=saturate(uLod*0.25);
    float3 soft=(sampleScene(uv,bend+px*float2(uRad,0))+sampleScene(uv,bend-px*float2(uRad,0))+
                 sampleScene(uv,bend+px*float2(0,uRad))+sampleScene(uv,bend-px*float2(0,uRad)))*0.25;
    base=lerp(base,soft,blur);
    float luma=dot(base,float3(0.2126,0.7152,0.0722));
    base=lerp(luma.xxx,base,uSat)*uBr;
    float2 redUv=uv+bend*(1.0+uChroma*0.35);
    float2 blueUv=uv+bend*(1.0-uChroma*0.35);
    float3 chroma=float3(Scene.SampleLevel(LinearClamp,clamp(redUv,UvMin,UvMax),uLod).r,base.g,
                         Scene.SampleLevel(LinearClamp,clamp(blueUv,UvMin,UvMax),uLod).b);
    base=lerp(base,chroma,uChroma);
    base=lerp(base,uTint.rgb,uVeil*0.35);
    float rim=pow(saturate(1.0-abs(roundedBoxSdf(centered,float2(0.96,0.96),radius))*30.0),2.0)*uSpec;
    float glint=pow(saturate(dot(normalize(float2(-0.45,-0.8)),normal)),18.0)*uSpec;
    float shadow=pow(saturate(1.0-length(centered*float2(0.8,1.0))),2.0)*uShadow;
    base += rim*0.22 + glint*0.12;
    base *= 1.0-shadow*0.18;
    base=lerp(base,uTint.rgb,uTint.a);
    return float4(base,edge);
}
