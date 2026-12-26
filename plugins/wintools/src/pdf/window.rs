//! Messages and painting of the reader's window.
use super::{bar, engine::{Drawn, Opened, WM_DRAWN, WM_OPENED}, view::*};
use crate::{draw, gui::*, theme};
use std::cell::Cell;
use windows_sys::Win32::{
    Graphics::Gdi::*,
    UI::Shell::{DragAcceptFiles, DragFinish, DragQueryFileW, HDROP},
};
use winy_common::{style::pal, t};

#[derive(Clone, Copy, PartialEq)]
enum Hold {
    Nothing,
    /// The page moves with the pointer: where that was last.
    Page((i32, i32)),
    /// The scroll thumb: how far below its top it was taken.
    Thumb(i32),
    Button(usize),
}

thread_local! {
    static HOT: Cell<usize> = const { Cell::new(0) };
    static HOLD: Cell<Hold> = const { Cell::new(Hold::Nothing) };
    static TIP: Cell<isize> = const { Cell::new(0) };
    static WHEEL: Cell<i32> = const { Cell::new(0) };
}

/// The scroll thumb at the right edge; None: all is in view.
fn thumb(h: HWND) -> Option<RECT> {
    let r = area(h);
    let (view, all, at) = ((r.bottom - r.top) as i64, VIEW.with_borrow(|v| v.laid.height) as i64, VIEW.with_borrow(|v| v.at.1) as i64);
    if all <= view || view <= 0 {
        return None;
    }
    let tall = (view * view / all).max(px(36) as i64).min(view);
    let top = r.top as i64 + (view - tall) * at / (all - view);
    Some(RECT { left: r.right - px(10), top: top as i32, right: r.right, bottom: (top + tall) as i32 })
}

fn thumb_to(h: HWND, top: i32) {
    let (Some(t), r) = (thumb(h), area(h)) else { return };
    let free = ((r.bottom - r.top) - (t.bottom - t.top)).max(1) as i64;
    let (all, x) = VIEW.with_borrow(|v| (v.laid.height, v.at.0));
    scroll_to(h, (x, ((top - r.top) as i64 * (all - (r.bottom - r.top)) as i64 / free) as i32));
}

fn paint(dc: HDC, h: HWND) {
    let p = pal();
    let r = area(h);
    draw::fill(dc, &r, crate::anim::mix(p.bg, p.text, 0.04));
    VIEW.with_borrow(|v| {
        for i in v.laid.seen(v.at.1, v.at.1 + r.bottom - r.top) {
            let s = v.laid.sheets[i];
            let to = RECT { left: s.x - v.at.0, top: r.top + s.y - v.at.1, right: s.x - v.at.0 + s.w, bottom: r.top + s.y - v.at.1 + s.h };
            draw::fill(dc, &RECT { left: to.left - 1, top: to.top - 1, right: to.right + 1, bottom: to.bottom + 1 }, p.line);
            match v.pictures.get(&i) {
                // of another zoom: stretched until the sharp one is there
                Some((_, Some(pic))) => pic.draw(dc, to),
                other => {
                    draw::fill(dc, &to, 0xFF_FFFF);
                    if other.is_some() {
                        let f = draw::Font::new(theme::ui_face(), 10, 400);
                        draw::text(dc, t!("Эту страницу не удалось показать", "This page could not be drawn", ja: "このページを表示できませんでした", pt: "Não foi possível mostrar esta página", zh: "无法显示此页", es: "No se pudo mostrar esta página", de: "Diese Seite kann nicht angezeigt werden", fr: "Impossible d’afficher cette page", tr: "Bu sayfa gösterilemedi", tw: "無法顯示此頁", ko: "이 페이지를 표시할 수 없습니다", uk: "Не вдалося показати цю сторінку"), to, 0x60_6060, &f, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                    }
                }
            }
        }
        if v.laid.sheets.is_empty() {
            let f = draw::Font::new(theme::ui_face(), 11, 400);
            let s = if v.path.as_os_str().is_empty() { t!("Откройте PDF или перетащите его сюда", "Open a PDF or drop it here", ja: "PDF を開くか、ここにドロップしてください", pt: "Abra um PDF ou solte-o aqui", zh: "打开 PDF 或将其拖放到这里", es: "Abre un PDF o suéltalo aquí", de: "PDF öffnen oder hierher ziehen", fr: "Ouvrez un PDF ou déposez-le ici", tr: "Bir PDF açın veya buraya bırakın", tw: "開啟 PDF 或將其拖放到這裡", ko: "PDF를 열거나 여기에 끌어다 놓으세요", uk: "Відкрийте PDF або перетягніть його сюди") } else { v.note.as_str() };
            draw::text(dc, s, RECT { left: px(24), right: r.right - px(24), ..r }, p.dim, &f, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        }
    });
    if let Some(t) = thumb(h) {
        let held = matches!(HOLD.get(), Hold::Thumb(_));
        draw::round(dc, &RECT { left: t.left + px(2), top: t.top + px(2), right: t.right - px(2), bottom: t.bottom - px(2) }, px(6), if held { p.accent } else { p.dim }, None);
    }
    if VIEW.with_borrow(|v| v.full.is_none()) {
        bar::paint(dc, h, HOT.get());
    }
}

/// One tooltip for the whole strip: it asks for its words when it shows, which are those of the button under the pointer.
fn make_tip(h: HWND) {
    unsafe {
        let tip = CreateWindowExW(WS_EX_TOPMOST, TOOLTIPS_CLASSW, std::ptr::null(), WS_POPUP | TTS_NOPREFIX | TTS_ALWAYSTIP, 0, 0, 0, 0, h, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null());
        // all ones: LPSTR_TEXTCALLBACK
        let info = TTTOOLINFOW { cbSize: size_of::<TTTOOLINFOW>() as u32, uFlags: TTF_IDISHWND | TTF_SUBCLASS, hwnd: h, uId: h as usize, lpszText: usize::MAX as *mut u16, ..std::mem::zeroed() };
        send(tip, TTM_ADDTOOLW, 0, &info as *const _ as isize);
        TIP.set(tip as isize);
    }
}

fn button_at(at: (i32, i32)) -> usize {
    if VIEW.with_borrow(|v| v.full.is_some()) { 0 } else { bar::hit(at) }
}

fn hover(h: HWND, id: usize) {
    if HOT.replace(id) != id {
        send(TIP.get() as HWND, TTM_POP, 0, 0);
        unsafe { InvalidateRect(h, &RECT { left: 0, top: 0, right: client(h).0, bottom: px(bar::HEIGHT) }, 0) };
    }
}

fn wheel(h: HWND, wp: WPARAM, lp: LPARAM, sideways: bool) {
    const SHIFT: usize = 4; // MK_SHIFT
    const CTRL: usize = 8; // MK_CONTROL
    let turned = WHEEL.get() + (wp >> 16) as i16 as i32;
    if wp & CTRL != 0 && !sideways {
        WHEEL.set(turned % WHEEL_DELTA as i32);
        let mut p = POINT { x: draw::point(lp).0, y: draw::point(lp).1 };
        unsafe { ScreenToClient(h, &mut p) };
        for _ in 0..(turned / WHEEL_DELTA as i32).abs() {
            zoom_step(h, turned > 0, Some((p.x, p.y - area(h).top)));
        }
        return;
    }
    WHEEL.set(0);
    let by = turned * px(120) / WHEEL_DELTA as i32;
    let across = sideways || wp & SHIFT != 0;
    scroll_by(h, if across { if sideways { by } else { -by } } else { 0 }, if across { 0 } else { -by });
}

fn key(h: HWND, key: u16) -> bool {
    let line = px(60);
    let shift = unsafe { GetKeyState(VK_SHIFT as i32) } < 0;
    match key {
        VK_DOWN => scroll_by(h, 0, line),
        VK_UP => scroll_by(h, 0, -line),
        VK_NEXT => leaf(h, true),
        VK_PRIOR => leaf(h, false),
        VK_SPACE => leaf(h, !shift),
        VK_HOME => scroll_to(h, (VIEW.with_borrow(|v| v.at.0), 0)),
        VK_END => scroll_to(h, (VIEW.with_borrow(|v| v.at.0), i32::MAX)),
        _ => return false,
    }
    true
}

fn moved(h: HWND, at: (i32, i32)) {
    match HOLD.get() {
        Hold::Page(from) => {
            HOLD.set(Hold::Page(at));
            scroll_by(h, from.0 - at.0, from.1 - at.1);
        }
        Hold::Thumb(below) => thumb_to(h, at.1 - below),
        _ => {
            draw::track_leave(h);
            hover(h, button_at(at));
        }
    }
}

fn pressed(h: HWND, at: (i32, i32)) {
    let id = button_at(at);
    HOLD.set(if id != 0 {
        Hold::Button(id)
    } else {
        match thumb(h) {
            Some(t) if at.0 >= t.left => {
                let below = if draw::inside(&t, at) { at.1 - t.top } else { (t.bottom - t.top) / 2 };
                thumb_to(h, at.1 - below);
                Hold::Thumb(below)
            }
            _ => Hold::Page(at),
        }
    });
    unsafe { SetCapture(h) };
    redraw(h);
}

fn dropped(h: HWND, drop: HDROP) {
    let mut b = vec![0u16; 32768];
    let n = unsafe { DragQueryFileW(drop, 0, b.as_mut_ptr(), b.len() as u32) };
    unsafe { DragFinish(drop) };
    if n > 0 {
        open(h, from_w(&b).into(), None);
    }
}

pub(super) unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // the strip's own buttons are ours, the rest of it holds the window
    if msg == WM_NCHITTEST {
        let mut p = POINT { x: draw::point(lp).0, y: draw::point(lp).1 };
        unsafe { ScreenToClient(h, &mut p) };
        if button_at((p.x, p.y)) != 0 {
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
        WM_SIZE if wp != SIZE_MINIMIZED as usize => relay(h, None),
        WM_ERASEBKGND => return 1,
        WM_PAINT => draw::paint(h, |dc, _| paint(dc, h)),
        WM_OPENED => opened(h, *unsafe { Box::from_raw(lp as *mut Opened) }),
        WM_DRAWN => drawn(h, *unsafe { Box::from_raw(lp as *mut Drawn) }),
        WM_COMMAND => command(h, wp & 0xffff),
        WM_KEYDOWN if key(h, wp as u16) => {}
        WM_MOUSEWHEEL => wheel(h, wp, lp, false),
        WM_MOUSEHWHEEL => wheel(h, wp, lp, true),
        WM_MOUSEMOVE => moved(h, draw::point(lp)),
        WM_MOUSELEAVE => hover(h, 0),
        WM_LBUTTONDOWN => pressed(h, draw::point(lp)),
        WM_LBUTTONUP => {
            let held = HOLD.get();
            unsafe { ReleaseCapture() };
            if held == Hold::Button(button_at(draw::point(lp))) {
                command(h, HOT.get());
            }
        }
        WM_CAPTURECHANGED => {
            HOLD.set(Hold::Nothing);
            redraw(h);
        }
        WM_NOTIFY if unsafe { (*(lp as *const NMHDR)).code } == TTN_GETDISPINFOW => {
            let words = w(bar::hint(HOT.get()));
            let d = unsafe { &mut *(lp as *mut NMTTDISPINFOW) };
            let n = words.len().min(d.szText.len());
            d.szText[..n].copy_from_slice(&words[..n]);
            d.szText[n - 1] = 0;
            d.lpszText = d.szText.as_mut_ptr();
        }
        WM_DROPFILES => dropped(h, wp as HDROP),
        WM_DESTROY => {
            VIEW.with_borrow_mut(|v| v.close());
            unsafe { PostQuitMessage(0) };
        }
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    0
}
