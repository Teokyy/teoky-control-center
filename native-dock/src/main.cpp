#include "dock_renderer.hpp"
#include <shellapi.h>
#include <dwmapi.h>
#include <memory>

namespace {
constexpr wchar_t kClassName[] = L"TEOKY_NATIVE_DOCK";
constexpr UINT kTrayMessage = WM_APP + 7;
constexpr UINT kTrayOpen = 1001;
constexpr UINT kTrayExit = 1002;
constexpr int kDockWidth = 920;
constexpr int kDockHeight = 88;
std::unique_ptr<DockRenderer> g_renderer;
NOTIFYICONDATAW g_tray{};

void PlaceDock(HWND hwnd) {
    const int screen_w = GetSystemMetrics(SM_CXSCREEN);
    const int screen_h = GetSystemMetrics(SM_CYSCREEN);
    const int x = (screen_w - kDockWidth) / 2;
    const int y = screen_h - kDockHeight - 8;
    SetWindowPos(hwnd, HWND_TOPMOST, x, y, kDockWidth, kDockHeight,
        SWP_NOACTIVATE | SWP_SHOWWINDOW);
}

void ShowTrayMenu(HWND hwnd) {
    HMENU menu = CreatePopupMenu();
    if (!menu) return;
    AppendMenuW(menu, MF_STRING, kTrayOpen, L"Показать TEOKY Dock");
    AppendMenuW(menu, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(menu, MF_STRING, kTrayExit, L"Выход");
    POINT p{}; GetCursorPos(&p);
    SetForegroundWindow(hwnd);
    TrackPopupMenu(menu, TPM_RIGHTBUTTON, p.x, p.y, 0, hwnd, nullptr);
    DestroyMenu(menu);
}

void AddTrayIcon(HWND hwnd) {
    g_tray = {};
    g_tray.cbSize = sizeof(g_tray);
    g_tray.hWnd = hwnd;
    g_tray.uID = 1;
    g_tray.uFlags = NIF_MESSAGE | NIF_TIP | NIF_ICON;
    g_tray.uCallbackMessage = kTrayMessage;
    g_tray.hIcon = LoadIconW(nullptr, IDI_APPLICATION);
    wcscpy_s(g_tray.szTip, L"TEOKY Dock");
    Shell_NotifyIconW(NIM_ADD, &g_tray);
}

void RemoveTrayIcon() { Shell_NotifyIconW(NIM_DELETE, &g_tray); }

LRESULT CALLBACK WindowProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    switch (msg) {
    case WM_CREATE:
        AddTrayIcon(hwnd);
        return 0;
    case WM_SIZE:
        if (g_renderer && wp != SIZE_MINIMIZED)
            g_renderer->Resize(LOWORD(lp), HIWORD(lp));
        return 0;
    case WM_DISPLAYCHANGE:
        PlaceDock(hwnd);
        return 0;
    case WM_ERASEBKGND:
        return 1;
    case WM_PAINT: {
        PAINTSTRUCT ps{}; BeginPaint(hwnd, &ps); EndPaint(hwnd, &ps);
        if (g_renderer) g_renderer->Render();
        return 0;
    }
    case WM_TIMER:
        if (g_renderer) g_renderer->Render();
        return 0;
    case kTrayMessage:
        if (lp == WM_RBUTTONUP) ShowTrayMenu(hwnd);
        if (lp == WM_LBUTTONUP) { ShowWindow(hwnd, SW_SHOWNOACTIVATE); PlaceDock(hwnd); }
        return 0;
    case WM_COMMAND:
        if (LOWORD(wp) == kTrayOpen) { ShowWindow(hwnd, SW_SHOWNOACTIVATE); PlaceDock(hwnd); }
        if (LOWORD(wp) == kTrayExit) DestroyWindow(hwnd);
        return 0;
    case WM_CLOSE:
        ShowWindow(hwnd, SW_HIDE);
        return 0;
    case WM_DESTROY:
        KillTimer(hwnd, 1);
        RemoveTrayIcon();
        if (g_renderer) { g_renderer->Shutdown(); g_renderer.reset(); }
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcW(hwnd, msg, wp, lp);
}
}

int WINAPI wWinMain(HINSTANCE instance, HINSTANCE, PWSTR, int) {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    WNDCLASSEXW wc{};
    wc.cbSize = sizeof(wc);
    wc.lpfnWndProc = WindowProc;
    wc.hInstance = instance;
    wc.hCursor = LoadCursorW(nullptr, IDC_ARROW);
    wc.hIcon = LoadIconW(nullptr, IDI_APPLICATION);
    wc.lpszClassName = kClassName;
    if (!RegisterClassExW(&wc)) return 1;

    const int sw = GetSystemMetrics(SM_CXSCREEN);
    const int sh = GetSystemMetrics(SM_CYSCREEN);
    HWND hwnd = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        kClassName, L"TEOKY Dock", WS_POPUP,
        (sw-kDockWidth)/2, sh-kDockHeight-8, kDockWidth, kDockHeight,
        nullptr, nullptr, instance, nullptr);
    if (!hwnd) return 2;

    g_renderer = std::make_unique<DockRenderer>();
    if (!g_renderer->Initialize(hwnd, kDockWidth, kDockHeight)) {
        MessageBoxW(nullptr, L"Не удалось инициализировать Direct3D / DirectComposition.", L"TEOKY Dock", MB_ICONERROR);
        DestroyWindow(hwnd);
        return 3;
    }

    PlaceDock(hwnd);
    SetTimer(hwnd, 1, 16, nullptr);
    MSG msg{};
    while (GetMessageW(&msg, nullptr, 0, 0) > 0) {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    return static_cast<int>(msg.wParam);
}
