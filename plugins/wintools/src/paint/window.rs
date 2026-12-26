//! Paint's window: messages in, picture out.
use super::{ask, bar::{self, Cmd, TOP}, clip, files, picture::*, screen::{self, field, room}, state::*, texts, view::View};
use crate::{draw, gui::*};
use std::cell::{Cell, RefCell};
use windows_sys::Win32::{
    Graphics::Gdi::{InvalidateRect, ScreenToClient},
    UI::Shell::{DragAcceptFiles, DragFinish, DragQueryFileW, HDROP},
};

thread_local! {
    pub(super) static PAINT: RefCell<Paint> = RefCell::new(Paint::new(Picture::new(files::PAPER.0, files::PAPER.1, WHITE), None));
    static HOT: Cell<Cmd> = const { Cell::new(Cmd::None) };
    static DOWN: Cell<Cmd> = const { Cell::new(Cmd::None) };
    /// The picture is pushed around with the middle button: where that was last.
    static PUSH: Cell<Option<(i32, i32)>> = const { Cell::new(None) };
    static TIP: Cell<isize> = const { Cell::new(0) };
}

fn redraw(h: HWND) {
    unsafe { InvalidateRect(h, std::ptr::null(), 0) };
}

/// After every change: a picture that fits keeps fitting.
pub(super) fn changed(h: HWND) {
    let room = room(h);
    PAINT.with_borrow_mut(|s| {
        let size = (s.pic.w, s.pic.h);
        if s.fitted { s.view = View::fit(size, room, px(16)) } else { s.view.settle(size, room) }
    });
    redraw(h);
}

pub(super) fn command(h: HWND, c: Cmd) {
    let with = |f: &dyn Fn(&mut Paint)| PAINT.with_borrow_mut(|s| f(s));
    let middle = (room(h).0 / 2, room(h).1 / 2);
    match c {
        Cmd::None => return,
        Cmd::New => files::new(h),
        Cmd::Open => files::ask_and_open(h),
        Cmd::Save | Cmd::SaveAs => _ = files::save(h, c == Cmd::SaveAs),
        Cmd::Undo => with(&|s| s.undo(true)),
        Cmd::Redo => with(&|s| s.undo(false)),
        Cmd::Tool(t) => with(&|s| s.take(t)),
        Cmd::Crop => with(&|s| s.crop()),
        Cmd::Turn => with(&|s| s.turn(Picture::turned)),
        Cmd::Mirror => with(&|s| s.turn(Picture::mirrored)),
        Cmd::Size => ask::resize(h),
        Cmd::Width(w) => with(&|s| s.width = w),
        Cmd::Colour(v) => with(&|s| s.colour = v),
        Cmd::OwnColour => ask::own_colour(h),
        Cmd::Copy => _ = clip::copy(h, &PAINT.with_borrow(|s| s.part())),
        Cmd::Cut => {
            if PAINT.with_borrow(|s| s.outline().is_some()) && clip::copy(h, &PAINT.with_borrow(|s| s.part())) {
                with(&|s| s.delete());
            }
        }
        Cmd::Paste => {
            if let Some(p) = clip::paste(h) {
                PAINT.with_borrow_mut(|s| {
                    let at = s.view.to_picture((px(16), px(16)));
                    s.paste(p, (at.0 as i32, at.1 as i32));
                });
            }
        }
        Cmd::All => with(&|s| {
            s.take(Tool::Select);
            s.chosen = Some(s.pic.whole());
        }),
        Cmd::Delete => with(&|s| s.delete()),
        Cmd::Zoom(closer) => zoom(h, closer, middle),
        Cmd::Fit => with(&|s| s.fitted = true),
        Cmd::Full => PAINT.with_borrow_mut(|s| {
            s.fitted = false;
            let size = (s.pic.w, s.pic.h);
            s.view.to(1.0, middle, size, room(h));
        }),
    }
    changed(h);
}

fn zoom(h: HWND, closer: bool, at: (i32, i32)) {
    PAINT.with_borrow_mut(|s| {
        s.fitted = false;
        let size = (s.pic.w, s.pic.h);
        s.view.step(closer, at, size, room(h));
    });
    redraw(h);
}

fn key(h: HWND, key: u16) -> bool {
    let held = |k: u16| unsafe { GetKeyState(k as i32) } < 0;
    let (ctrl, shift) = (held(VK_CONTROL), held(VK_SHIFT));
    let writing = PAINT.with_borrow(|s| s.typing.is_some());
    let c = if ctrl && !held(VK_MENU) {
        match key {
            0x4E => Cmd::New,
            0x4F => Cmd::Open,
            0x53 if shift => Cmd::SaveAs,
            0x53 => Cmd::Save,
            0x5A if shift => Cmd::Redo,
            0x5A => Cmd::Undo,
            0x59 => Cmd::Redo,
            0x43 => Cmd::Copy,
            0x58 => Cmd::Cut,
            0x56 => Cmd::Paste,
            0x41 => Cmd::All,
            0x57 => { unsafe { PostMessageW(h, WM_CLOSE, 0, 0) }; return true }
            VK_OEM_PLUS | VK_ADD => Cmd::Zoom(true),
            VK_OEM_MINUS | VK_SUBTRACT => Cmd::Zoom(false),
            0x30 | VK_NUMPAD0 => Cmd::Fit,
            0x31 | VK_NUMPAD1 => Cmd::Full,
            _ => return false,
        }
    } else if key == VK_ESCAPE {
        PAINT.with_borrow_mut(|s| s.escape());
        redraw(h);
        return true;
    } else if writing {
        return false; // letters come as WM_CHAR
    } else {
        match key {
            VK_DELETE => Cmd::Delete,
            VK_RETURN => Cmd::Crop,
            k => bar::TOOLS.into_iter().find(|t| texts::letter(*t) as u16 == k).map_or(Cmd::None, Cmd::Tool),
        }
    };
    command(h, c);
    c != Cmd::None
}

fn wheel(h: HWND, wp: WPARAM, lp: LPARAM) {
    const SHIFT: usize = 4; // MK_SHIFT
    const CTRL: usize = 8; // MK_CONTROL
    let turned = (wp >> 16) as i16 as f32 / WHEEL_DELTA as f32;
    let mut p = POINT { x: draw::point(lp).0, y: draw::point(lp).1 };
    unsafe { ScreenToClient(h, &mut p) };
    if wp & CTRL != 0 {
        return zoom(h, turned > 0.0, (p.x, p.y - px(TOP)));
    }
    let by = (turned * px(90) as f32) as i32;
    push(h, if wp & SHIFT != 0 { (by, 0) } else { (0, by) });
}

fn push(h: HWND, by: (i32, i32)) {
    PAINT.with_borrow_mut(|s| {
        (s.view.x, s.view.y) = (s.view.x + by.0 as f32, s.view.y + by.1 as f32);
        s.view.settle((s.pic.w, s.pic.h), room(h));
    });
    redraw(h);
}

fn make_tip(h: HWND) {
    unsafe {
        let tip = CreateWindowExW(WS_EX_TOPMOST, TOOLTIPS_CLASSW, std::ptr::null(), WS_POPUP | TTS_NOPREFIX | TTS_ALWAYSTIP, 0, 0, 0, 0, h, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null());
        // all ones: LPSTR_TEXTCALLBACK, it asks for the words of the button under the pointer
        let info = TTTOOLINFOW { cbSize: size_of::<TTTOOLINFOW>() as u32, uFlags: TTF_IDISHWND | TTF_SUBCLASS, hwnd: h, uId: h as usize, lpszText: usize::MAX as *mut u16, ..std::mem::zeroed() };
        send(tip, TTM_ADDTOOLW, 0, &info as *const _ as isize);
        TIP.set(tip as isize);
    }
}

fn hover(h: HWND, c: Cmd) {
    if HOT.replace(c) != c {
        send(TIP.get() as HWND, TTM_POP, 0, 0);
        redraw(h);
    }
}

fn mouse(h: HWND, msg: u32, wp: WPARAM, at: (i32, i32)) {
    let on = PAINT.with_borrow(|s| s.view.to_picture((at.0, at.1 - px(TOP))));
    match msg {
        WM_LBUTTONDOWN => {
            let c = bar::hit(at);
            DOWN.set(c);
            unsafe { SetCapture(h) };
            if c == Cmd::None && draw::inside(&field(h), at) {
                PAINT.with_borrow_mut(|s| s.press(on));
                changed(h);
            }
        }
        WM_MBUTTONDOWN => {
            PUSH.set(Some(at));
            unsafe { SetCapture(h) };
        }
        WM_MOUSEMOVE => {
            if let Some(from) = PUSH.get() {
                PUSH.set(Some(at));
                return push(h, (at.0 - from.0, at.1 - from.1));
            }
            if PAINT.with_borrow(|s| !matches!(s.drag, Drag::None)) {
                PAINT.with_borrow_mut(|s| s.moved(on, wp & 4 != 0)); // MK_SHIFT
                return redraw(h);
            }
            draw::track_leave(h);
            hover(h, bar::hit(at));
        }
        _ => {
            PUSH.set(None);
            PAINT.with_borrow_mut(|s| s.release());
            unsafe { ReleaseCapture() };
            let c = DOWN.replace(Cmd::None);
            if c != Cmd::None && c == bar::hit(at) {
                command(h, c);
            }
            changed(h);
        }
    }
}

fn dropped(h: HWND, drop: HDROP) {
    let mut b = vec![0u16; 32768];
    let n = unsafe { DragQueryFileW(drop, 0, b.as_mut_ptr(), b.len() as u32) };
    unsafe { DragFinish(drop) };
    if n > 0 {
        files::open(h, from_w(&b).into());
    }
}

pub(super) unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // the strip's own buttons are ours, the rest of it holds the window
    if msg == WM_NCHITTEST {
        let mut p = POINT { x: draw::point(lp).0, y: draw::point(lp).1 };
        unsafe { ScreenToClient(h, &mut p) };
        if bar::hit((p.x, p.y)) != Cmd::None {
            return HTCLIENT as LRESULT;
        }
    }
    if let Some(r) = unsafe { bar::strip(h).message(msg, wp, lp) } {
        return r;
    }
    match msg {
        WM_CREATE => {
            make_tip(h);
            unsafe { DragAcceptFiles(h, 1) };
        }
        WM_SIZE if wp != SIZE_MINIMIZED as usize => changed(h),
        WM_ERASEBKGND => return 1,
        WM_PAINT => draw::paint(h, |dc, _| screen::paint(dc, h, HOT.get())),
        WM_KEYDOWN if key(h, wp as u16) => {}
        WM_CHAR if wp >= 32 || wp == 8 || wp == 13 => {
            let c = char::from_u32(wp as u32).unwrap_or('\u{FFFD}');
            if PAINT.with_borrow_mut(|s| s.letter(c)) {
                redraw(h);
            }
        }
        WM_MOUSEWHEEL => wheel(h, wp, lp),
        WM_LBUTTONDOWN | WM_MBUTTONDOWN | WM_MOUSEMOVE | WM_LBUTTONUP | WM_MBUTTONUP => mouse(h, msg, wp, draw::point(lp)),
        WM_CAPTURECHANGED => PUSH.set(None),
        WM_MOUSELEAVE => hover(h, Cmd::None),
        WM_SETCURSOR if (lp & 0xffff) as u32 == HTCLIENT => {
            let mut p = POINT { x: 0, y: 0 };
            unsafe {
                GetCursorPos(&mut p);
                ScreenToClient(h, &mut p);
            }
            let writes = PAINT.with_borrow(|s| s.tool == Tool::Text);
            let shape = if !draw::inside(&field(h), (p.x, p.y)) { IDC_ARROW } else if writes { IDC_IBEAM } else { IDC_CROSS };
            unsafe { SetCursor(LoadCursorW(std::ptr::null_mut(), shape)) };
            return 1;
        }
        WM_NOTIFY if unsafe { (*(lp as *const NMHDR)).code } == TTN_GETDISPINFOW => {
            let words = w(&texts::hint(HOT.get()).chars().take(78).collect::<String>());
            let d = unsafe { &mut *(lp as *mut NMTTDISPINFOW) };
            d.szText[..words.len()].copy_from_slice(&words);
            d.lpszText = d.szText.as_mut_ptr();
        }
        WM_DROPFILES => dropped(h, wp as HDROP),
        WM_CLOSE if !files::leave(h) => {}
        WM_DESTROY => {
            screen::forget();
            unsafe { PostQuitMessage(0) };
        }
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    0
}
