mod tasks;

use std::{cell::RefCell, mem::size_of, rc::Rc};
use tasks::{Task, TaskStore};
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::{
            Dwm::{DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMWINDOWATTRIBUTE},
            Gdi::*,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{Controls::MARGINS, WindowsAndMessaging::*},
    },
};

const CLASS: PCWSTR = w!("TEOKY_DESKTOP_WIDGET");
const WIDTH: i32 = 340;
const TOP: i32 = 136;
const ROW: i32 = 40;
const MIN_ROWS: usize = 2;
const FOOTER_HEIGHT: i32 = 62;

struct State {
    store: TaskStore,
    tasks: Vec<Task>,
    input: String,
    adding: bool,
    error: Option<String>,
}
thread_local! {
    static STATE: RefCell<Option<Rc<RefCell<State>>>> = const { RefCell::new(None) };
}
fn state() -> Option<Rc<RefCell<State>>> {
    STATE.with(|slot| slot.borrow().clone())
}
fn panel_height(task_count: usize, adding: bool, has_error: bool) -> i32 {
    TOP + task_count.max(MIN_ROWS) as i32 * ROW
        + FOOTER_HEIGHT
        + if adding { 40 } else { 0 }
        + if has_error { 20 } else { 0 }
}
fn reload(hwnd: HWND) {
    if let Some(s) = state() {
        // Finish the immutable SQLite/state borrow before taking a mutable borrow.
        // Keeping the query result outside the match avoids RefCell borrow overlap.
        let result = { s.borrow().store.list() };
        match result {
            Ok(tasks) => {
                let mut current = s.borrow_mut();
                current.tasks = tasks;
                current.error = None;
            }
            Err(error) => {
                s.borrow_mut().error = Some(format!("Не удалось прочитать задачи: {error}"));
            }
        }
        let height = {
            let current = s.borrow();
            panel_height(current.tasks.len(), current.adding, current.error.is_some())
        };
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                WIDTH,
                height,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
    unsafe {
        let _ = InvalidateRect(hwnd, None, true);
    }
}
unsafe fn text(hdc: HDC, x: i32, y: i32, value: &str, color: u32, height: i32, weight: i32) {
    let wide: Vec<u16> = value.encode_utf16().collect();
    // Transparent glyph background is essential: OPAQUE mode painted a dark
    // rectangle behind every line and made the text look selected/corrupted.
    let _ = SetBkMode(hdc, TRANSPARENT);
    let font = CreateFontW(
        height,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
        w!("Segoe UI"),
    );
    let old_font = SelectObject(hdc, font);
    let old_color = SetTextColor(hdc, COLORREF(color));
    let _ = TextOutW(hdc, x, y, &wide);
    SetTextColor(hdc, old_color);
    SelectObject(hdc, old_font);
    let _ = DeleteObject(HGDIOBJ(font.0));
}
unsafe fn configure_glass(hwnd: HWND) -> Result<(), String> {
    // Extend the Windows 11 transient (acrylic) system backdrop through the client area.
    let backdrop = 3i32;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWINDOWATTRIBUTE(38),
        &backdrop as *const _ as _,
        size_of::<i32>() as u32,
    )
    .map_err(|error| format!("DWM backdrop: {error}"))?;
    let corner = 2i32;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWINDOWATTRIBUTE(33),
        &corner as *const _ as _,
        size_of::<i32>() as u32,
    )
    .map_err(|error| format!("DWM corners: {error}"))?;
    let dark_mode = 1i32;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWINDOWATTRIBUTE(20),
        &dark_mode as *const _ as _,
        size_of::<i32>() as u32,
    )
    .map_err(|error| format!("DWM dark mode: {error}"))?;
    let frame = MARGINS {
        cxLeftWidth: -1,
        cxRightWidth: -1,
        cyTopHeight: -1,
        cyBottomHeight: -1,
    };
    DwmExtendFrameIntoClientArea(hwnd, &frame)
        .map_err(|error| format!("DWM glass surface: {error}"))?;
    Ok(())
}
unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            if let Err(error) = configure_glass(hwnd) {
                if let Some(state) = state() {
                    state.borrow_mut().error = Some(format!("Liquid Glass недоступен: {error}"));
                }
            }
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            // Let DWM render the system backdrop; only draw foreground content here.
            // Filling the client rect would cover the acrylic/mica backdrop.
            text(hdc, 24, 22, "TEOKY", 0x00ffffff, 17, 700);
            text(hdc, 24, 55, "Сегодня", 0x00ffffff, 29, 600);
            if let Some(s) = state() {
                let s = s.borrow();
                let panel_h = panel_height(s.tasks.len(), s.adding, s.error.is_some());
                let (open, done) = match s.store.counts() {
                    Ok(counts) => counts,
                    Err(error) => {
                        text(
                            hdc,
                            24,
                            panel_h - 18,
                            &format!("Ошибка базы: {error}"),
                            0x00f0a5a5,
                            11,
                            500,
                        );
                        (0, 0)
                    }
                };
                text(
                    hdc,
                    24,
                    105,
                    &format!("{open} осталось  ·  {done} выполнено"),
                    0x00c5c1bb,
                    14,
                    400,
                );
                if s.tasks.is_empty() {
                    text(
                        hdc,
                        24,
                        TOP,
                        "На сегодня задач пока нет",
                        0x00e2ded8,
                        15,
                        400,
                    );
                    text(
                        hdc,
                        24,
                        TOP + 27,
                        "Нажми N, чтобы добавить дело",
                        0x00aaa49d,
                        12,
                        400,
                    );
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
                        let label = if task.done {
                            format!("✓ {}", task.title)
                        } else {
                            task.title.clone()
                        };
                        text(
                            hdc,
                            54,
                            y + 2,
                            &label,
                            if task.done { 0x009b9b9b } else { 0x00ffffff },
                            14,
                            500,
                        );
                        if let Some(due) = &task.due_at {
                            text(hdc, 54, y + 19, due, 0x00aaa49d, 10, 400);
                        }
                    }
                }
                if s.adding {
                    text(
                        hdc,
                        24,
                        panel_h - 70,
                        &format!("Новое дело: {}", s.input),
                        0x00ffffff,
                        14,
                        500,
                    );
                    text(
                        hdc,
                        24,
                        panel_h - 43,
                        "Enter — сохранить · Esc — отмена",
                        0x00aaa49d,
                        11,
                        400,
                    );
                } else {
                    text(
                        hdc,
                        24,
                        panel_h - 43,
                        "N — добавить · нажми на задачу — выполнить",
                        0x00aaa49d,
                        11,
                        400,
                    );
                }
                if let Some(error) = &s.error {
                    text(hdc, 24, panel_h - 18, error, 0x00f0a5a5, 10, 500);
                }
            }
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let y = (lp.0 as u32 >> 16) as i32;
            if let Some(s) = state() {
                let mut s = s.borrow_mut();
                if !s.adding && y >= TOP && y < TOP + ROW * s.tasks.len() as i32 {
                    let idx = ((y - TOP) / ROW) as usize;
                    if let Some(task) = s.tasks.get(idx) {
                        let id = task.id.clone();
                        match s.store.toggle(&id) {
                            Ok(()) => s.error = None,
                            Err(error) => {
                                s.error = Some(format!("Не удалось изменить задачу: {error}"))
                            }
                        }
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
                    0x4e if !s.adding => {
                        s.adding = true;
                        s.input.clear();
                    }
                    x if x == 0x1B => {
                        s.adding = false;
                        s.input.clear();
                    }
                    x if x == 0x0D && s.adding => {
                        let title = s.input.clone();
                        if title.trim().is_empty() {
                            s.error = Some("Введите название задачи".to_string());
                        } else {
                            match s.store.add(&title) {
                                Ok(()) => {
                                    s.input.clear();
                                    s.adding = false;
                                    s.error = None;
                                }
                                Err(error) => {
                                    s.error = Some(format!("Не удалось сохранить задачу: {error}"))
                                }
                            }
                        }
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
                    if ch == '\u{8}' {
                        s.input.pop();
                    } else if !ch.is_control() && s.input.encode_utf16().count() < 90 {
                        s.input.push(ch);
                    }
                }
            }
            let _ = InvalidateRect(hwnd, None, true);
            LRESULT(0)
        }
        WM_SETFOCUS => {
            let _ = InvalidateRect(hwnd, None, true);
            LRESULT(0)
        }
        WM_KILLFOCUS => {
            if let Some(s) = state() {
                let mut current = s.borrow_mut();
                if current.adding {
                    current.adding = false;
                    current.input.clear();
                }
            }
            // Recalculate the compact panel height after dismissing the editor.
            reload(hwnd);
            LRESULT(0)
        }
        WM_NCHITTEST => {
            let mut point = POINT {
                x: (lp.0 as u32 & 0xffff) as i16 as i32,
                y: ((lp.0 as u32 >> 16) & 0xffff) as i16 as i32,
            };
            let _ = ScreenToClient(hwnd, &mut point);
            if point.y >= 0 && point.y < 70 {
                LRESULT(HTCAPTION as isize)
            } else {
                DefWindowProcW(hwnd, msg, wp, lp)
            }
        }
        WM_EXITSIZEMOVE => {
            if let Some(s) = state() {
                let mut rect = RECT::default();
                if unsafe { GetWindowRect(hwnd, &mut rect) }.is_ok() {
                    let position_result = {
                        let state = s.borrow();
                        state
                            .store
                            .set_setting("window_x", &rect.left.to_string())
                            .and_then(|_| {
                                state.store.set_setting("window_y", &rect.top.to_string())
                            })
                    };
                    if let Err(error) = position_result {
                        s.borrow_mut().error =
                            Some(format!("Не удалось сохранить положение: {error}"));
                    }
                }
            }
            let _ = InvalidateRect(hwnd, None, true);
            LRESULT(0)
        }
        WM_ERASEBKGND => {
            // WM_PAINT owns the complete client-area background.
            LRESULT(1)
        }
        WM_CLOSE => {
            let _ = ShowWindow(hwnd, SW_HIDE);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
fn main() {
    let store = match TaskStore::open() {
        Ok(store) => store,
        Err(error) => {
            let message = format!("Не удалось открыть базу задач TEOKY:\n{error}");
            let wide: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
            unsafe {
                let _ = MessageBoxW(
                    None,
                    PCWSTR(wide.as_ptr()),
                    w!("TEOKY — ошибка запуска"),
                    MB_ICONERROR | MB_OK,
                );
            }
            return;
        }
    };
    let (tasks, initial_error) = match store.list() {
        Ok(tasks) => (tasks, None),
        Err(error) => (
            Vec::new(),
            Some(format!("Не удалось прочитать задачи: {error}")),
        ),
    };
    STATE.with(|slot| {
        *slot.borrow_mut() = Some(Rc::new(RefCell::new(State {
            store,
            tasks,
            input: String::new(),
            adding: false,
            error: initial_error,
        })))
    });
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
        let saved_position = STATE.with(|slot| {
            let slot = slot.borrow();
            let state = slot.as_ref()?.borrow();
            Some((
                state.store.get_setting("window_x"),
                state.store.get_setting("window_y"),
            ))
        });
        let (saved_x, saved_y, position_error) = match saved_position {
            Some((Ok(x), Ok(y))) => {
                let x = x.and_then(|value| value.parse::<i32>().ok());
                let y = y.and_then(|value| value.parse::<i32>().ok());
                (x, y, None)
            }
            Some((Err(error), _)) | Some((_, Err(error))) => (
                None,
                None,
                Some(format!("Не удалось прочитать положение окна: {error}")),
            ),
            None => (
                None,
                None,
                Some("Не удалось загрузить настройки окна".to_string()),
            ),
        };
        if let Some(error) = position_error {
            if let Some(state) = state() {
                state.borrow_mut().error = Some(error);
            }
        }

        let screen_width = GetSystemMetrics(SM_CXSCREEN);
        let screen_height = GetSystemMetrics(SM_CYSCREEN);
        let initial_height = state()
            .map(|state| {
                let state = state.borrow();
                panel_height(state.tasks.len(), state.adding, state.error.is_some())
            })
            .unwrap_or(panel_height(0, false, false));
        let mut x = saved_x.unwrap_or(40);
        let mut y = saved_y.unwrap_or(80);
        x = x.clamp(0, (screen_width - WIDTH).max(0));
        y = y.clamp(0, (screen_height - initial_height).max(0));
        let hwnd = match CreateWindowExW(
            WS_EX_TOOLWINDOW,
            CLASS,
            w!("TEOKY — Сегодня"),
            WS_POPUP,
            x,
            y,
            WIDTH,
            initial_height,
            None,
            None,
            instance,
            None,
        ) {
            Ok(hwnd) => hwnd,
            Err(error) => {
                let message = format!("Не удалось создать окно TEOKY:\n{error}");
                let wide: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
                let _ = MessageBoxW(
                    None,
                    PCWSTR(wide.as_ptr()),
                    w!("TEOKY — ошибка запуска"),
                    MB_ICONERROR | MB_OK,
                );
                return;
            }
        };
        reload(hwnd);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = UpdateWindow(hwnd);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_height_tracks_visible_content() {
        assert!(panel_height(0, false, false) < panel_height(4, false, false));
        assert!(panel_height(2, true, false) > panel_height(2, false, false));
        assert!(panel_height(2, false, true) > panel_height(2, false, false));
    }

    #[test]
    fn panel_is_sized_as_a_compact_card() {
        assert_eq!(WIDTH, 340);
        assert_eq!(panel_height(4, false, false), 358);
    }
}
