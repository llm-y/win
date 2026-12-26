use crate::{app::*, single};
use native_windows_gui as nwg;
use std::rc::Rc;
use winapi::um::winuser::*;

fn sync_hotkey(hwnd: winapi::shared::windef::HWND) {
    use winy_common::shortcuts::{get, Action};
    unsafe { UnregisterHotKey(hwnd, 1) };
    let s = get(Action::TaskmgrToggle);
    if !s.is_none() {
        unsafe { RegisterHotKey(hwnd, 1, s.mods | 0x4000 /* MOD_NOREPEAT */, s.vk) };
    }
}

fn xy(l: isize) -> (i32, i32) {
    ((l & 0xFFFF) as i16 as i32, ((l >> 16) & 0xFFFF) as i16 as i32)
}


/// The header moves into the title bar's place. The client area is as high as before: its size is what the settings keep, and a
/// window that gained the title bar's height would be higher at every start.
fn take_title_bar(hwnd: winapi::shared::windef::HWND) {
    unsafe {
        let (mut before, mut after, mut whole) = (std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        GetClientRect(hwnd, &mut before);
        winy_common::caption::attach(hwnd as _);
        GetClientRect(hwnd, &mut after);
        GetWindowRect(hwnd, &mut whole);
        let more = after.bottom - before.bottom;
        if more > 0 && IsZoomed(hwnd) == 0 {
            SetWindowPos(hwnd, std::ptr::null_mut(), 0, 0, whole.right - whole.left, whole.bottom - whole.top - more, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
}

pub(crate) fn run_loop(app: Rc<App>) {
    // global hotkey (default Ctrl+Alt+T), changeable in rust-shortcuts
    let hwnd = app.win.handle.hwnd().unwrap();
    sync_hotkey(hwnd);
    winy_common::shortcuts::allow_broadcast(hwnd as _); // this window may be elevated

    // второй запуск присылает это сообщение: показать окно вместо второго диспетчера задач
    let activate_msg = single::activate_message();

    let a = app.clone();
    let _raw = nwg::bind_raw_event_handler(&app.win.handle, 0x10000, move |hwnd, msg, w, l| -> Option<isize> {
        if let Some(r) = unsafe { a.strip(hwnd).message(msg, w, l) } {
            if msg == WM_NCHITTEST && r == HTCAPTION {
                let (x, y) = xy(l);
                let mut at = winapi::shared::windef::POINT { x, y };
                unsafe { ScreenToClient(hwnd, &mut at) };
                return Some(if a.grab_at(at.x, at.y) { HTCAPTION } else { HTCLIENT });
            }
            return Some(r);
        }
        match msg {
            WM_PAINT => {
                a.paint(hwnd);
                Some(0)
            }
            WM_SETTINGCHANGE | WM_THEMECHANGED => {
                a.refresh_system_theme();
                None
            }
            m if m == winy_common::style::msg() => {
                winy_common::style::reload();
                a.apply_theme();
                None
            }
            WM_ERASEBKGND => Some(1),
            WM_DISPLAYCHANGE => {
                single::ensure_on_screen(hwnd);
                None
            }
            WM_SIZE => {
                if w == SIZE_RESTORED {
                    single::ensure_on_screen(hwnd);
                }
                a.invalidate();
                None
            }
            WM_MOUSEMOVE => {
                let (x, y) = xy(l);
                a.on_mouse_move(hwnd, x, y);
                None
            }
            WM_MOUSELEAVE => {
                a.on_mouse_leave();
                None
            }
            WM_LBUTTONDOWN => {
                let (x, y) = xy(l);
                a.on_lbutton_down(hwnd, x, y);
                Some(0)
            }
            WM_LBUTTONUP => {
                a.on_lbutton_up();
                None
            }
            WM_RBUTTONUP => {
                let (x, y) = xy(l);
                a.on_rbutton_up(hwnd, x, y);
                Some(0)
            }
            WM_MOUSEWHEEL => {
                a.on_wheel(((w >> 16) & 0xFFFF) as i16);
                Some(0)
            }
            winy_common::touch::WM_GESTURENOTIFY => unsafe {
                winy_common::touch::allow_vertical_pan(hwnd as _);
                None
            },
            winy_common::touch::WM_GESTURE => unsafe {
                if let Some(steps) = winy_common::touch::vertical_pan_steps(hwnd as _, l, 24) {
                    if steps != 0 {
                        a.on_wheel((-steps).saturating_mul(120).clamp(i16::MIN as i32, i16::MAX as i32) as i16);
                    }
                    Some(0)
                } else {
                    None
                }
            },
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                a.on_key(hwnd, w as u32);
                None
            }
            GATHERED => {
                a.on_gathered();
                Some(0)
            }
            WM_TIMER if w == REPAINT_TIMER => unsafe {
                KillTimer(hwnd, w);
                InvalidateRect(hwnd, std::ptr::null(), 0);
                Some(0)
            },
            WM_TIMER if w == 77 => {
                a.on_tip_timer(hwnd);
                Some(0)
            }
            WM_CTLCOLOREDIT => unsafe {
                // поле поиска: цвета как у плашки в шапке
                let th = a.ui.borrow().th;
                winapi::um::wingdi::SetTextColor(w as _, th.text.c());
                winapi::um::wingdi::SetBkColor(w as _, th.panel.c());
                Some(a.edit_brush.get())
            },
            m if m == winy_common::shortcuts::msg() => {
                winy_common::shortcuts::reload();
                sync_hotkey(hwnd);
                a.invalidate();
                Some(0)
            }
            WM_HOTKEY if w == 1 => {
                a.show_window();
                Some(0)
            }
            m if activate_msg != 0 && m == activate_msg => {
                a.show_window();
                Some(0)
            }
            WM_SETCURSOR => {
                // над границей колонки — курсор «тянуть влево-вправо», иначе обычная стрелка от nwg
                let over = matches!(a.ui.try_borrow().map(|u| u.hit), Ok(Hit::ColResize(_)));
                if over {
                    unsafe { SetCursor(LoadCursorW(std::ptr::null_mut(), IDC_SIZEWE)) };
                    Some(1)
                } else {
                    None
                }
            }
            _ => None,
        }
    })
    .unwrap();

    take_title_bar(hwnd);

    let a = app.clone();
    let _h = nwg::full_bind_event_handler(&app.win.handle, move |evt, data, handle| {
        use nwg::Event as E;
        match evt {
            E::OnWindowClose => {
                if let nwg::EventData::OnWindowClose(d) = data {
                    let (asked, to_tray) = { let c = &a.data.borrow().cfg; (c.tray_asked, c.to_tray) };
                    let to_tray = if asked { Some(to_tray) } else { a.ask_tray() };
                    if to_tray.is_none() {
                        d.close(false); // "Cancel": the window stays
                    } else if to_tray == Some(true) {
                        d.close(false);
                        a.save_settings();
                        a.win.set_visible(false);
                    } else {
                        a.quit();
                    }
                }
            }
            E::OnTimerTick => a.on_timer(),
            E::OnTextInput if handle == a.search.handle => a.on_search_changed(),
            E::OnMousePress(nwg::MousePressEvent::MousePressLeftUp) if handle == a.tray.handle => a.show_window(),
            E::OnContextMenu if handle == a.tray.handle => {
                let (x, y) = nwg::GlobalCursor::position();
                let items = a.tray_menu();
                if let Some(h) = a.win.handle.hwnd() {
                    if let Some(act) = a.show_menu(h, &items, x, y) {
                        a.do_act(act);
                    }
                }
            }
            _ => {}
        }
    });
    // started by a hotkey or another process: Windows may keep it behind the app in front (#272)
    if app.win.visible() {
        if let Some(h) = app.win.handle.hwnd() {
            winy_common::fg::force(h as _);
        }
    }

    // Enter — запустить, Esc — закрыть: клавиши приходят в поле ввода, до окна они не доходят
    let a = app.clone();
    let _run_keys = nwg::bind_raw_event_handler(&app.run_input.handle, 0x10001, move |_hwnd, msg, w, _l| -> Option<isize> {
        if msg != WM_KEYDOWN {
            return None;
        }
        match w as u32 {
            13 => {
                a.run_command();
                Some(0)
            }
            27 => {
                a.close_run_dialog();
                Some(0)
            }
            _ => None,
        }
    })
    .unwrap();
    nwg::dispatch_thread_events();
}
