#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <d3d11.h>
#include <d3dcompiler.h>
#include <dxgi.h>
#include <cstdint>
#include <cstdio>

#pragma comment(lib, "d3d11.lib")
#pragma comment(lib, "d3dcompiler.lib")

struct TeokyD3D11State {
    ID3D11Device* device;
    ID3D11DeviceContext* context;
    ID3D11VertexShader* vertex_shader;
    ID3D11PixelShader* pixel_shader;
    ID3D11InputLayout* input_layout;
    ID3D11Buffer* vertex_buffer;
    ID3D11Buffer* constants;
    ID3D11SamplerState* sampler;
    ID3D11Texture2D* scene_texture;
    ID3D11ShaderResourceView* scene_srv;
    ID3D11Texture2D* shared_surface;
    ID3D11RenderTargetView* shared_rtv;
    HANDLE shared_handle;
    UINT surface_width;
    UINT surface_height;
};

extern "C" __declspec(dllexport)
int teoky_d3d11_create(const char* shader_source, size_t shader_len,
                       TeokyD3D11State** out_state,
                       char* error, size_t error_cap) {
    if (!shader_source || !out_state) return E_INVALIDARG;
    *out_state = nullptr;

    const D3D_FEATURE_LEVEL levels[] = {
        D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0,
        D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_10_0
    };
    D3D_FEATURE_LEVEL obtained{};
    ID3D11Device* device = nullptr;
    ID3D11DeviceContext* context = nullptr;
    HRESULT hr = D3D11CreateDevice(nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr,
        D3D11_CREATE_DEVICE_BGRA_SUPPORT, levels, ARRAYSIZE(levels),
        D3D11_SDK_VERSION, &device, &obtained, &context);
    if (hr == E_INVALIDARG) {
        hr = D3D11CreateDevice(nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr,
            D3D11_CREATE_DEVICE_BGRA_SUPPORT, levels + 1, ARRAYSIZE(levels) - 1,
            D3D11_SDK_VERSION, &device, &obtained, &context);
    }
    if (FAILED(hr)) {
        if (error && error_cap) std::snprintf(error, error_cap, "D3D11CreateDevice failed: 0x%08lX", (unsigned long)hr);
        return (int)hr;
    }

    ID3DBlob* vs_bytecode = nullptr;
    ID3DBlob* diagnostics = nullptr;
    hr = D3DCompile(shader_source, shader_len, "teoky_liquid_glass.hlsl", nullptr, nullptr,
        "VSMain", "vs_4_0", D3DCOMPILE_ENABLE_STRICTNESS, 0, &vs_bytecode, &diagnostics);
    if (FAILED(hr)) {
        if (error && error_cap) {
            const char* message = diagnostics ? (const char*)diagnostics->GetBufferPointer() : "unknown vertex shader compiler error";
            std::snprintf(error, error_cap, "Vertex shader compile failed: %.380s", message);
        }
        if (diagnostics) diagnostics->Release();
        if (vs_bytecode) vs_bytecode->Release();
        context->Release(); device->Release();
        return (int)hr;
    }
    if (diagnostics) diagnostics->Release();

    ID3D11VertexShader* vertex_shader = nullptr;
    hr = device->CreateVertexShader(vs_bytecode->GetBufferPointer(), vs_bytecode->GetBufferSize(), nullptr, &vertex_shader);
    vs_bytecode->Release();
    if (FAILED(hr)) {
        if (error && error_cap) std::snprintf(error, error_cap, "CreateVertexShader failed: 0x%08lX", (unsigned long)hr);
        context->Release(); device->Release();
        return (int)hr;
    }

    ID3DBlob* ps_bytecode = nullptr;
    hr = D3DCompile(shader_source, shader_len, "teoky_liquid_glass.hlsl", nullptr, nullptr,
        "PSMain", "ps_4_0", D3DCOMPILE_ENABLE_STRICTNESS, 0, &ps_bytecode, &diagnostics);
    if (FAILED(hr)) {
        if (error && error_cap) {
            const char* message = diagnostics ? (const char*)diagnostics->GetBufferPointer() : "unknown pixel shader compiler error";
            std::snprintf(error, error_cap, "Pixel shader compile failed: %.380s", message);
        }
        if (diagnostics) diagnostics->Release();
        if (ps_bytecode) ps_bytecode->Release();
        vertex_shader->Release(); context->Release(); device->Release();
        return (int)hr;
    }
    if (diagnostics) diagnostics->Release();

    ID3D11PixelShader* pixel_shader = nullptr;
    hr = device->CreatePixelShader(ps_bytecode->GetBufferPointer(), ps_bytecode->GetBufferSize(), nullptr, &pixel_shader);
    ps_bytecode->Release();
    if (FAILED(hr)) {
        if (error && error_cap) std::snprintf(error, error_cap, "CreatePixelShader failed: 0x%08lX", (unsigned long)hr);
        vertex_shader->Release(); context->Release(); device->Release();
        return (int)hr;
    }

    D3D11_INPUT_ELEMENT_DESC elements[] = {
        {"POSITION", 0, DXGI_FORMAT_R32G32_FLOAT, 0, 0, D3D11_INPUT_PER_VERTEX_DATA, 0},
        {"TEXCOORD", 0, DXGI_FORMAT_R32G32_FLOAT, 0, 8, D3D11_INPUT_PER_VERTEX_DATA, 0}
    };
    // Recompile VS bytecode for input-layout creation.
    ID3DBlob* layout_blob = nullptr;
    hr = D3DCompile(shader_source, shader_len, "teoky_liquid_glass.hlsl", nullptr, nullptr,
        "VSMain", "vs_4_0", D3DCOMPILE_ENABLE_STRICTNESS, 0, &layout_blob, nullptr);
    ID3D11InputLayout* input_layout = nullptr;
    if (SUCCEEDED(hr)) hr = device->CreateInputLayout(elements, ARRAYSIZE(elements),
        layout_blob->GetBufferPointer(), layout_blob->GetBufferSize(), &input_layout);
    if (layout_blob) layout_blob->Release();
    if (FAILED(hr)) { pixel_shader->Release(); vertex_shader->Release(); context->Release(); device->Release(); return (int)hr; }

    struct Vertex { float x, y, u, v; };
    const Vertex vertices[] = {{-1.f,-1.f,0.f,1.f},{-1.f,1.f,0.f,0.f},{1.f,-1.f,1.f,1.f},{1.f,1.f,1.f,0.f}};
    D3D11_BUFFER_DESC vb{}; vb.ByteWidth=sizeof(vertices); vb.Usage=D3D11_USAGE_IMMUTABLE; vb.BindFlags=D3D11_BIND_VERTEX_BUFFER;
    D3D11_SUBRESOURCE_DATA vd{}; vd.pSysMem=vertices;
    ID3D11Buffer* vertex_buffer=nullptr; hr=device->CreateBuffer(&vb,&vd,&vertex_buffer);
    D3D11_BUFFER_DESC cb{}; cb.ByteWidth=96; cb.Usage=D3D11_USAGE_DYNAMIC; cb.BindFlags=D3D11_BIND_CONSTANT_BUFFER; cb.CPUAccessFlags=D3D11_CPU_ACCESS_WRITE;
    ID3D11Buffer* constants=nullptr; if (SUCCEEDED(hr)) hr=device->CreateBuffer(&cb,nullptr,&constants);
    D3D11_SAMPLER_DESC sd{}; sd.Filter=D3D11_FILTER_MIN_MAG_MIP_LINEAR; sd.AddressU=sd.AddressV=sd.AddressW=D3D11_TEXTURE_ADDRESS_CLAMP; sd.MaxLOD=D3D11_FLOAT32_MAX;
    ID3D11SamplerState* sampler=nullptr; if (SUCCEEDED(hr)) hr=device->CreateSamplerState(&sd,&sampler);
    if (FAILED(hr)) { if(sampler)sampler->Release(); if(constants)constants->Release(); if(vertex_buffer)vertex_buffer->Release(); input_layout->Release(); pixel_shader->Release(); vertex_shader->Release(); context->Release(); device->Release(); return (int)hr; }

    TeokyD3D11State* state = new TeokyD3D11State{device, context, vertex_shader, pixel_shader, input_layout, vertex_buffer, constants, sampler, nullptr, nullptr, nullptr, nullptr, nullptr, 0, 0};
    *out_state = state;
    if (error && error_cap) error[0] = '\0';
    return 0;
}

extern "C" __declspec(dllexport)
void teoky_d3d11_destroy(TeokyD3D11State* state) {
    if (!state) return;
    if (state->scene_srv) state->scene_srv->Release();
    if (state->scene_texture) state->scene_texture->Release();
    if (state->sampler) state->sampler->Release();
    if (state->constants) state->constants->Release();
    if (state->vertex_buffer) state->vertex_buffer->Release();
    if (state->input_layout) state->input_layout->Release();
    if (state->shared_rtv) state->shared_rtv->Release();
    if (state->shared_surface) state->shared_surface->Release();
    if (state->pixel_shader) state->pixel_shader->Release();
    if (state->vertex_shader) state->vertex_shader->Release();
    if (state->context) state->context->Release();
    if (state->device) state->device->Release();
    delete state;
}


// Allocate a shareable GPU surface. The handle is valid while the D3D11 state lives.
extern "C" __declspec(dllexport)
int teoky_d3d11_create_shared_surface(TeokyD3D11State* state, uint32_t width,
                                     uint32_t height, void** shared_handle,
                                     char* error, size_t error_cap) {
    if (!state || !shared_handle || width == 0 || height == 0 || width > 16384 || height > 16384)
        return E_INVALIDARG;
    *shared_handle = nullptr;
    if (state->shared_rtv && state->shared_surface && state->surface_width == width && state->surface_height == height) {
        IDXGIResource* existing = nullptr;
        HRESULT existing_hr = state->shared_surface->QueryInterface(__uuidof(IDXGIResource), (void**)&existing);
        if (SUCCEEDED(existing_hr)) { existing_hr = existing->GetSharedHandle(&state->shared_handle); existing->Release(); }
        if (SUCCEEDED(existing_hr)) { *shared_handle = state->shared_handle; return 0; }
    }
    if (state->shared_rtv) { state->shared_rtv->Release(); state->shared_rtv = nullptr; }
    if (state->shared_surface) { state->shared_surface->Release(); state->shared_surface = nullptr; }
    state->shared_handle = nullptr;

    D3D11_TEXTURE2D_DESC desc{};
    desc.Width = width;
    desc.Height = height;
    desc.MipLevels = 1;
    desc.ArraySize = 1;
    desc.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
    desc.SampleDesc.Count = 1;
    desc.Usage = D3D11_USAGE_DEFAULT;
    desc.BindFlags = D3D11_BIND_SHADER_RESOURCE | D3D11_BIND_RENDER_TARGET;
    desc.MiscFlags = D3D11_RESOURCE_MISC_SHARED;

    HRESULT hr = state->device->CreateTexture2D(&desc, nullptr, &state->shared_surface);
    if (FAILED(hr)) {
        if (error && error_cap) std::snprintf(error, error_cap, "CreateTexture2D(shared) failed: 0x%08lX", (unsigned long)hr);
        return (int)hr;
    }
    hr = state->device->CreateRenderTargetView(state->shared_surface, nullptr, &state->shared_rtv);
    if (FAILED(hr)) {
        state->shared_surface->Release(); state->shared_surface = nullptr;
        if (error && error_cap) std::snprintf(error, error_cap, "CreateRenderTargetView failed: 0x%08lX", (unsigned long)hr);
        return (int)hr;
    }
    IDXGIResource* resource = nullptr;
    hr = state->shared_surface->QueryInterface(__uuidof(IDXGIResource), (void**)&resource);
    if (SUCCEEDED(hr)) {
        hr = resource->GetSharedHandle(&state->shared_handle);
        resource->Release();
    }
    if (FAILED(hr)) {
        state->shared_rtv->Release(); state->shared_rtv = nullptr;
        state->shared_surface->Release(); state->shared_surface = nullptr;
        if (error && error_cap) std::snprintf(error, error_cap, "GetSharedHandle failed: 0x%08lX", (unsigned long)hr);
        return (int)hr;
    }
    state->surface_width = width;
    state->surface_height = height;
    *shared_handle = state->shared_handle;
    if (error && error_cap) error[0] = '\0';
    return 0;
}

extern "C" __declspec(dllexport)
int teoky_d3d11_clear_shared_surface(TeokyD3D11State* state, float r, float g, float b, float a) {
    if (!state || !state->shared_rtv) return E_FAIL;
    const float color[4] = {r, g, b, a};
    state->context->ClearRenderTargetView(state->shared_rtv, color);
    return S_OK;
}


// Upload the newest captured scene and execute the HLSL material into the shared GPU surface.
extern "C" __declspec(dllexport)
int teoky_d3d11_render_scene(TeokyD3D11State* state, const uint8_t* pixels,
    uint32_t width, uint32_t height, float lens, float radius, float lod,
    float bezier, float brightness, float saturation, float chroma,
    float veil, float specular, float shadow, float bulge,
    char* error, size_t error_cap) {
    if (!state || !pixels || !width || !height || !state->shared_rtv) return E_INVALIDARG;
    if (width > 16384 || height > 16384) return E_INVALIDARG;
    if (!state->scene_texture || state->surface_width != width || state->surface_height != height) {
        if (state->scene_srv) { state->scene_srv->Release(); state->scene_srv=nullptr; }
        if (state->scene_texture) { state->scene_texture->Release(); state->scene_texture=nullptr; }
        D3D11_TEXTURE2D_DESC td{}; td.Width=width; td.Height=height; td.MipLevels=1; td.ArraySize=1;
        td.Format=DXGI_FORMAT_R8G8B8A8_UNORM; td.SampleDesc.Count=1; td.Usage=D3D11_USAGE_DEFAULT; td.BindFlags=D3D11_BIND_SHADER_RESOURCE;
        HRESULT hr=state->device->CreateTexture2D(&td,nullptr,&state->scene_texture);
        if (FAILED(hr)) { if(error&&error_cap)std::snprintf(error,error_cap,"Scene texture creation failed: 0x%08lX",(unsigned long)hr); return (int)hr; }
        hr=state->device->CreateShaderResourceView(state->scene_texture,nullptr,&state->scene_srv);
        if (FAILED(hr)) return (int)hr;
    }
    state->context->UpdateSubresource(state->scene_texture,0,nullptr,pixels,width*4,0);
    D3D11_MAPPED_SUBRESOURCE mapped{};
    HRESULT hr=state->context->Map(state->constants,0,D3D11_MAP_WRITE_DISCARD,0,&mapped);
    if (FAILED(hr)) return (int)hr;
    // HLSL cbuffer packing: six 16-byte registers.
    float* c=(float*)mapped.pData;
    c[0]=(float)width; c[1]=(float)height; c[2]=0.f; c[3]=0.f;
    c[4]=1.f; c[5]=1.f; c[6]=0.f; c[7]=lens;
    c[8]=radius; c[9]=lod; c[10]=bezier; c[11]=brightness;
    c[12]=saturation; c[13]=chroma; c[14]=veil; c[15]=specular;
    c[16]=shadow; c[17]=bulge; c[18]=0.82f; c[19]=0.86f;
    c[20]=0.92f; c[21]=0.12f; c[22]=0.f; c[23]=0.f;
    state->context->Unmap(state->constants,0);
    D3D11_VIEWPORT vp{}; vp.Width=(float)state->surface_width; vp.Height=(float)state->surface_height; vp.MinDepth=0.f; vp.MaxDepth=1.f;
    state->context->RSSetViewports(1,&vp);
    const float clear[4]={0.f,0.f,0.f,0.f}; state->context->ClearRenderTargetView(state->shared_rtv,clear);
    state->context->OMSetRenderTargets(1,&state->shared_rtv,nullptr);
    UINT stride=sizeof(float)*4, offset=0; state->context->IASetInputLayout(state->input_layout);
    state->context->IASetVertexBuffers(0,1,&state->vertex_buffer,&stride,&offset);
    state->context->IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
    state->context->VSSetShader(state->vertex_shader,nullptr,0); state->context->PSSetShader(state->pixel_shader,nullptr,0);
    state->context->PSSetShaderResources(0,1,&state->scene_srv); state->context->PSSetSamplers(0,1,&state->sampler);
    state->context->PSSetConstantBuffers(0,1,&state->constants); state->context->Draw(4,0);
    ID3D11ShaderResourceView* null_srv=nullptr; state->context->PSSetShaderResources(0,1,&null_srv);
    state->context->OMSetRenderTargets(0,nullptr,nullptr);
    if(error&&error_cap)error[0]='\0'; return 0;
}


// Read back the D3D11 material output so the existing egui/OpenGL compositor can present it.
extern "C" __declspec(dllexport)
int teoky_d3d11_readback(TeokyD3D11State* state, uint8_t* output, size_t output_len,
                        char* error, size_t error_cap) {
    if (!state || !state->shared_surface || !output) return E_INVALIDARG;
    const size_t required = (size_t)state->surface_width * state->surface_height * 4;
    if (output_len < required) return E_INVALIDARG;
    D3D11_TEXTURE2D_DESC desc{};
    state->shared_surface->GetDesc(&desc);
    desc.Usage = D3D11_USAGE_STAGING;
    desc.BindFlags = 0;
    desc.MiscFlags = 0;
    desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ;
    ID3D11Texture2D* staging = nullptr;
    HRESULT hr = state->device->CreateTexture2D(&desc, nullptr, &staging);
    if (FAILED(hr)) {
        if (error && error_cap) std::snprintf(error, error_cap, "Readback staging texture failed: 0x%08lX", (unsigned long)hr);
        return (int)hr;
    }
    state->context->CopyResource(staging, state->shared_surface);
    D3D11_MAPPED_SUBRESOURCE mapped{};
    hr = state->context->Map(staging, 0, D3D11_MAP_READ, 0, &mapped);
    if (SUCCEEDED(hr)) {
        for (UINT y = 0; y < state->surface_height; ++y) {
            const uint8_t* src = (const uint8_t*)mapped.pData + (size_t)y * mapped.RowPitch;
            uint8_t* dst = output + (size_t)y * state->surface_width * 4;
            for (UINT x = 0; x < state->surface_width; ++x) {
                dst[x*4+0] = src[x*4+2]; // BGRA -> RGBA
                dst[x*4+1] = src[x*4+1];
                dst[x*4+2] = src[x*4+0];
                dst[x*4+3] = src[x*4+3];
            }
        }
        state->context->Unmap(staging, 0);
    }
    staging->Release();
    if (FAILED(hr) && error && error_cap) std::snprintf(error, error_cap, "Readback Map failed: 0x%08lX", (unsigned long)hr);
    else if (error && error_cap) error[0] = '\0';
    return (int)hr;
}
