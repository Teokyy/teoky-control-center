#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod tasks;

use std::{cell::RefCell, mem::size_of, rc::Rc};
use tasks::{Task, TaskStore};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{BOOL, HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::{Dwm::{DwmSetWindowAttribute, DWMWINDOWATTRIBUTE}, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
};

const CLASS: PCWSTR = w!("TEOKY_DESKTOP_WIDGET");
const WIDTH: i32 = 360;
const HEIGHT: i32 = 430;
const TOP: i32 = 148;
const ROW: i32 = 40;

struct State {
    store: TaskStore,
    tasks: Vec<Task>,
    input: String,
    adding: bool,
}
thread_local! {
    static STATE: RefCell<Option<Rc<RefCell<State>>>> = const { RefCell::new(None) };
}
fn state() -> Option<Rc<RefCell<State>>> {
    STATE.with(|slot| slot.borrow().clone())
}
fn reload(hwnd: HWND) {
    if let Some(s) = state() {
        let tasks = { s.borrow().store.list().ok() };
        if let Some(tasks) = tasks { s.borrow_mut().tasks = tasks; }
    }
    unsafe { let _ = InvalidateRect(hwnd, None, true); }
}
unsafe fn text(hdc: HDC, x: i32, y: i32, value: &str, color: COLORREF, height: i32, weight: i32) {
    let wide: Vec<u16> = value.encode_utf16().collect();
    let font = CreateFontW(height, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET,
        OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY,
        DEFAULT_PITCH | FF_DONTCARE, w!("Segoe UI"));
    let old = SelectObject(hdc, font);
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, color);
    TextOutW(hdc, x, y, &wide);
    SelectObject(hdc, old);
    let _ = DeleteObject(HGDIOBJ(font.0));
}
unsafe fn configure_glass(hwnd: HWND) {
    // Windows 11 system-managed transient backdrop; no desktop screenshot pipeline.
    let backdrop = 3i32;
    let _ = DwmSetWindowAttribute(hwnd, DWMWINDOWATTRIBUTE(38),
        &backdrop as *const _ as _, size_of::<i32>() as u32);
    let corner = 2i32;
    let _ = DwmSetWindowAttribute(hwnd, DWMWINDOWATTRIBUTE(33),
        &corner as *const _ as _, size_of::<i32>() as u32);
}
unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => { configure_glass(hwnd); LRESULT(0) }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let brush = CreateSolidBrush(COLORREF(0x00231f1b));
            let _ = FillRect(hdc, &rc, brush);
            let _ = DeleteObject(HGDIOBJ(brush.0));
            text(hdc, 24, 22, "TEOKY", COLORREF(0x00ffffff), 17, 700);
            text(hdc, 24, 55, "Сегодня", COLORREF(0x00ffffff), 29, 600);
            if let Some(s) = state() {
                let s = s.borrow();
                let (open, done) = s.store.counts().unwrap_or((0, 0));
                text(hdc, 24, 105, &format!("{open} осталось  ·  {done} выполнено"),
                    COLORREF(0x00c5c1bb), 14, 400);
                if s.tasks.is_empty() {
                    text(hdc, 24, TOP, "На сегодня задач пока нет", COLORREF(0x00e2ded8), 15, 400);
                    text(hdc, 24, TOP + 27, "Нажми N, чтобы добавить дело", COLORREF(0x00aaa49d), 12, 400);
                } else {
                    for (i, task) in s.tasks.iter().enumerate() {
                        let y = TOP + i as i32 * ROW;
                        let color = if task.done { COLORREF(0x008acb75) } else { COLORREF(0x00d7d2ca) };
                        let pen = CreatePen(PS_SOLID, 1, color);
                        let old_pen = SelectObject(hdc, pen);
                        let old_brush = SelectObject(hdc, GetStockObject(HOLLOW_BRUSH));
                        let _ = RoundRect(hdc, 24, y + 3, 43, y + 22, 5, 5);
                        SelectObject(hdc, old_brush);
                        SelectObject(hdc, old_pen);
                        let _ = DeleteObject(HGDIOBJ(pen.0));
                        let label = if task.done { format!("✓ {}", task.title) } else { task.title.clone() };
                        text(hdc, 54, y + 2, &label,
                            if task.done { COLORREF(0x009b9b9b) } else { COLORREF(0x00ffffff) }, 14, 500);
                        if let Some(due) = &task.due_at {
                            text(hdc, 54, y + 19, due, COLORREF(0x00aaa49d), 10, 400);
                        }
                    }
                }
                if s.adding {
                    text(hdc, 24, HEIGHT - 70, &format!("Новое дело: {}", s.input), COLORREF(0x00ffffff), 14, 500);
                    text(hdc, 24, HEIGHT - 43, "Enter — сохранить · Esc — отмена", COLORREF(0x00aaa49d), 11, 400);
                } else {
                    text(hdc, 24, HEIGHT - 43, "N — добавить · нажми на задачу — выполнить",
                        COLORREF(0x00aaa49d), 11, 400);
                }
            }
            EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let y = (lp.0 as u32 >> 16) as i32;
            if let Some(s) = state() {
                let mut s = s.borrow_mut();
                if y >= TOP && y < TOP + ROW * s.tasks.len() as i32 {
                    let idx = ((y - TOP) / ROW) as usize;
                    if let Some(task) = s.tasks.get(idx) {
                        let id = task.id.clone();
                        let _ = s.store.toggle(&id);
                    }
                }
            }
            reload(hwnd);
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if let Some(s) = state() {
                let mut s = s.borrow_mut();
                match wp.0 as u32 {
                    0x4e if !s.adding => { s.adding = true; s.input.clear(); }
                    VK_ESCAPE => { s.adding = false; s.input.clear(); }
                    VK_RETURN if s.adding => {
                        let title = s.input.clone();
                        let _ = s.store.add(&title);
                        s.input.clear();
                        s.adding = false;
                    }
                    _ => {}
                }
            }
            reload(hwnd);
            LRESULT(0)
        }
        WM_CHAR => {
            if let Some(s) = state() {
                let mut s = s.borrow_mut();
                if s.adding {
                    let ch = char::from_u32(wp.0 as u32).unwrap_or('\0');
                    if ch == '\u{8}' { s.input.pop(); }
                    else if !ch.is_control() && s.input.encode_utf16().count() < 90 { s.input.push(ch); }
                }
            }
            let _ = InvalidateRect(hwnd, None, true);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_CLOSE => { let _ = ShowWindow(hwnd, SW_HIDE); LRESULT(0) }
        WM_DESTROY => { PostQuitMessage(0); LRESULT(0) }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
unsafe extern "system" fn find_desktop_host(top: HWND, data: LPARAM) -> BOOL {
    let view = FindWindowExW(top, HWND(0), w!("SHELLDLL_DefView"), PCWSTR::null());
    if view.0 != 0 {
        let worker = FindWindowExW(HWND(0), top, w!("WorkerW"), PCWSTR::null());
        if worker.0 != 0 {
            *(data.0 as *mut HWND) = worker;
            return BOOL(0);
        }
    }
    BOOL(1)
}
unsafe fn attach_to_desktop(hwnd: HWND) {
    let progman = FindWindowW(w!("Progman"), PCWSTR::null());
    if progman.0 != 0 {
        let mut result = 0usize;
        let _ = SendMessageTimeoutW(progman, 0x052C, WPARAM(0xD), LPARAM(1),
            SMTO_NORMAL, 1000, Some(&mut result));
    }
    let mut host = HWND(0);
    let _ = EnumWindows(Some(find_desktop_host), LPARAM(&mut host as *mut HWND as isize));
    if host.0 == 0 { host = progman; }
    if host.0 != 0 {
        let _ = SetParent(hwnd, host);
        let _ = SetWindowPos(hwnd, HWND(0), 40, 80, WIDTH, HEIGHT,
            SWP_NOACTIVATE | SWP_FRAMECHANGED | SWP_SHOWWINDOW);
    }
}
fn main() {
    let store = TaskStore::open().expect("cannot open TEOKY task database");
    let tasks = store.list().unwrap_or_default();
    STATE.with(|slot| *slot.borrow_mut() = Some(Rc::new(RefCell::new(State {
        store, tasks, input: String::new(), adding: false
    }))));
    unsafe {
        let instance = GetModuleHandleW(None).expect("GetModuleHandleW").into();
        let wc = WNDCLASSW {
            hCursor: LoadCursorW(None, IDC_ARROW).expect("cursor"),
            hInstance: instance,
            lpszClassName: CLASS,
            lpfnWndProc: Some(wndproc),
            ..Default::default()
        };
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW, CLASS, w!("TEOKY — Сегодня"),
            WS_POPUP, 40, 80, WIDTH, HEIGHT, None, None, instance, None)
            .expect("CreateWindowExW");
        attach_to_desktop(hwnd);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = UpdateWindow(hwnd);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
