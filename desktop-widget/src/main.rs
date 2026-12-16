mod tasks;

use std::{cell::RefCell, mem::size_of, rc::Rc};
use tasks::{Task, TaskStore};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{BOOL, COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM},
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
unsafe fn text(hdc: HDC, x: i32, y: i32, value: &str, color: u32, height: i32, weight: i32) {
    let wide: Vec<u16> = value.encode_utf16().collect();
    // Transparent glyph background is essential: OPAQUE mode painted a dark
    // rectangle behind every line and made the text look selected/corrupted.
    let _ = SetBkMode(hdc, TRANSPARENT);
    let font = CreateFontW(
        height, 0, 0, 0, weight, 0, 0, 0,
        DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS,
        CLEARTYPE_QUALITY, DEFAULT_PITCH | FF_DONTCARE, w!("Segoe UI")
    );
    let old_font = SelectObject(hdc, font);
    let old_color = SetTextColor(hdc, COLORREF(color));
    let _ = TextOutW(hdc, x, y, &wide);
    SetTextColor(hdc, old_color);
    SelectObject(hdc, old_font);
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
            // Let DWM render the system backdrop; only draw foreground content here.
            // Filling the client rect would cover the acrylic/mica backdrop.
            text(hdc, 24, 22, "TEOKY", 0x00ffffff, 17, 700);
            text(hdc, 24, 55, "Сегодня", 0x00ffffff, 29, 600);
            if let Some(s) = state() {
                let s = s.borrow();
                let (open, done) = s.store.counts().unwrap_or((0, 0));
                text(hdc, 24, 105, &format!("{open} осталось  ·  {done} выполнено"),
                    0x00c5c1bb, 14, 400);
                if s.tasks.is_empty() {
                    text(hdc, 24, TOP, "На сегодня задач пока нет", 0x00e2ded8, 15, 400);
                    text(hdc, 24, TOP + 27, "Нажми N, чтобы добавить дело", 0x00aaa49d, 12, 400);
                } else {
                    for (i, task) in s.tasks.iter().enumerate() {
                        let y = TOP + i as i32 * ROW;
                        let color = if task.done { 0x008acb75 } else { 0x00d7d2ca };
                        let pen = CreatePen(PS_SOLID, 1, COLORREF(color));
                        let old_pen = SelectObject(hdc, pen);
                        let old_brush = SelectObject(hdc, GetStockObject(HOLLOW_BRUSH));
                        let _ = RoundRect(hdc, 24, y + 3, 43, y + 22, 5, 5);
                        SelectObject(hdc, old_brush);
                        SelectObject(hdc, old_pen);
                        let _ = DeleteObject(HGDIOBJ(pen.0));
                        let label = if task.done { format!("✓ {}", task.title) } else { task.title.clone() };
                        text(hdc, 54, y + 2, &label,
                            if task.done { 0x009b9b9b } else { 0x00ffffff }, 14, 500);
                        if let Some(due) = &task.due_at {
                            text(hdc, 54, y + 19, due, 0x00aaa49d, 10, 400);
                        }
                    }
                }
                if s.adding {
                    text(hdc, 24, HEIGHT - 70, &format!("Новое дело: {}", s.input), 0x00ffffff, 14, 500);
                    text(hdc, 24, HEIGHT - 43, "Enter — сохранить · Esc — отмена", 0x00aaa49d, 11, 400);
                } else {
                    text(hdc, 24, HEIGHT - 43, "N — добавить · нажми на задачу — выполнить",
                        0x00aaa49d, 11, 400);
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
                    x if x == 0x1B => { s.adding = false; s.input.clear(); }
                    x if x == 0x0D && s.adding => {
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
        WM_ERASEBKGND => {
            // WM_PAINT owns the complete client-area background.
            LRESULT(1)
        },
        WM_CLOSE => { let _ = ShowWindow(hwnd, SW_HIDE); LRESULT(0) }
        WM_DESTROY => { PostQuitMessage(0); LRESULT(0) }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
fn main() {
    let store = match TaskStore::open() {
        Ok(store) => store,
        Err(error) => {
            let message = format!("Не удалось открыть базу задач TEOKY:\n{error}");
            let wide: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
            unsafe { let _ = MessageBoxW(None, PCWSTR(wide.as_ptr()), w!("TEOKY — ошибка запуска"), MB_ICONERROR | MB_OK); }
            return;
        }
    };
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
        let hwnd = match CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, CLASS, w!("TEOKY — Сегодня"),
            WS_POPUP, 40, 80, WIDTH, HEIGHT, None, None, instance, None) {
            Ok(hwnd) => hwnd,
            Err(error) => {
                let message = format!("Не удалось создать окно TEOKY:\n{error}");
                let wide: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
                let _ = MessageBoxW(None, PCWSTR(wide.as_ptr()), w!("TEOKY — ошибка запуска"), MB_ICONERROR | MB_OK);
                return;
            }
        };
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = UpdateWindow(hwnd);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
