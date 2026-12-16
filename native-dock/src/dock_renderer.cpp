#include "dock_renderer.hpp"
#include <algorithm>

using Microsoft::WRL::ComPtr;

bool DockRenderer::CreateDevice() {
    UINT flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
#ifdef _DEBUG
    flags |= D3D11_CREATE_DEVICE_DEBUG;
#endif
    const D3D_FEATURE_LEVEL levels[] = { D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_1 };
    D3D_FEATURE_LEVEL obtained{};
    HRESULT hr = D3D11CreateDevice(nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr, flags,
        levels, ARRAYSIZE(levels), D3D11_SDK_VERSION, &device_, &obtained, &context_);
    if (hr == E_INVALIDARG) {
        hr = D3D11CreateDevice(nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr, flags,
            levels + 1, ARRAYSIZE(levels) - 1, D3D11_SDK_VERSION, &device_, &obtained, &context_);
    }
    return SUCCEEDED(hr);
}

bool DockRenderer::CreateComposition(UINT width, UINT height) {
    ComPtr<IDXGIDevice> dxgi_device;
    if (FAILED(device_.As(&dxgi_device))) return false;
    if (FAILED(DCompositionCreateDevice(dxgi_device.Get(), IID_PPV_ARGS(&composition_)))) return false;
    if (FAILED(composition_->CreateTargetForHwnd(hwnd_, TRUE, &target_))) return false;
    if (FAILED(composition_->CreateVisual(&visual_))) return false;

    ComPtr<IDXGIAdapter> adapter;
    ComPtr<IDXGIFactory2> factory;
    if (FAILED(dxgi_device->GetAdapter(&adapter))) return false;
    if (FAILED(adapter->GetParent(IID_PPV_ARGS(&factory)))) return false;

    DXGI_SWAP_CHAIN_DESC1 desc{};
    desc.Width = width;
    desc.Height = height;
    desc.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
    desc.Stereo = FALSE;
    desc.SampleDesc.Count = 1;
    desc.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
    desc.BufferCount = 2;
    desc.Scaling = DXGI_SCALING_STRETCH;
    desc.SwapEffect = DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL;
    desc.AlphaMode = DXGI_ALPHA_MODE_PREMULTIPLIED;
    desc.Flags = 0;
    if (FAILED(factory->CreateSwapChainForComposition(device_.Get(), &desc, nullptr, &swap_chain_))) return false;
    if (FAILED(visual_->SetContent(swap_chain_.Get()))) return false;
    if (FAILED(target_->SetRoot(visual_.Get()))) return false;
    if (FAILED(composition_->Commit())) return false;
    return true;
}

bool DockRenderer::Initialize(HWND hwnd, UINT width, UINT height) {
    hwnd_ = hwnd; width_ = width; height_ = height;
    if (!CreateDevice() || !CreateComposition(width, height)) return false;
    Resize(width, height);
    return rtv_ != nullptr;
}

void DockRenderer::Resize(UINT width, UINT height) {
    if (!swap_chain_ || width == 0 || height == 0) return;
    width_ = width; height_ = height;
    context_->OMSetRenderTargets(0, nullptr, nullptr);
    rtv_.Reset();
    if (FAILED(swap_chain_->ResizeBuffers(0, width, height, DXGI_FORMAT_UNKNOWN, 0))) return;
    ComPtr<ID3D11Texture2D> back_buffer;
    if (FAILED(swap_chain_->GetBuffer(0, IID_PPV_ARGS(&back_buffer)))) return;
    device_->CreateRenderTargetView(back_buffer.Get(), nullptr, &rtv_);
}

void DockRenderer::Render() {
    if (!context_ || !rtv_ || !swap_chain_) return;
    const float clear[4] = { 0.035f, 0.047f, 0.067f, 0.91f };
    context_->OMSetRenderTargets(1, rtv_.GetAddressOf(), nullptr);
    D3D11_VIEWPORT vp{};
    vp.Width = static_cast<float>(width_);
    vp.Height = static_cast<float>(height_);
    vp.MinDepth = 0.0f; vp.MaxDepth = 1.0f;
    context_->RSSetViewports(1, &vp);
    context_->ClearRenderTargetView(rtv_.Get(), clear);
    swap_chain_->Present(1, 0);
    composition_->Commit();
}

void DockRenderer::Shutdown() {
    if (context_) context_->ClearState();
    rtv_.Reset(); visual_.Reset(); target_.Reset(); swap_chain_.Reset();
    composition_.Reset(); context_.Reset(); device_.Reset();
    hwnd_ = nullptr;
}
