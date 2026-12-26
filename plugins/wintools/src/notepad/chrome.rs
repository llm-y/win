//! The window's own frame: the tabs stand in the title bar, as in Windows Terminal. The three buttons at the right are drawn here and
//! answered as Windows' own (snap layouts, the system menu, dragging and double clicks keep working). Settings does the same.
use super::state::{STRIP, main_h};
use crate::{draw, gui::*, theme};
use std::cell::Cell;
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::Gdi::{HDC, InvalidateRect, ScreenToClient};
use winy_common::style::pal;

const WIDE: i32 = 46;
const DRAG: i32 = 48; // always left free beside the buttons, to hold the window by
const MIN: (i32, i32) = (460, 280);
const RED: u32 = 0x1C_2BC4;

thread_local! {
    /// (the button under the pointer, the one held down) as HT* codes, 0: none.
    static BTN: Cell<(u32, u32)> = const { Cell::new((0, 0)) };
    static ACTIVE: Cell<bool> = const { Cell::new(true) };
}

fn buttons(cx: i32) -> [(u32, RECT); 3] {
    [(HTMINBUTTON, 3), (HTMAXBUTTON, 2), (HTCLOSE, 1)].map(|(h, k)| (h, RECT { left: cx - px(WIDE) * k, top: 0, right: cx - px(WIDE) * (k - 1), bottom: px(STRIP) - px(6) }))
}

/// Where the tabs and the plus must end.
pub(super) fn tabs_end(cx: i32) -> i32 {
    cx - px(WIDE) * 3 - px(DRAG)
}

/// Windows asks for the client area again: only then it takes the title bar's place.
pub(super) fn attach(h: HWND) {
    unsafe { SetWindowPos(h, null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED) };
}

/// The client area keeps Windows' side and bottom borders (they resize) and takes the title bar's place.
unsafe fn calc_size(h: HWND, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if wp == 0 {
            return DefWindowProcW(h, WM_NCCALCSIZE, wp, lp);
        }
        let r = &mut (*(lp as *mut NCCALCSIZE_PARAMS)).rgrc[0];
        let top = r.top;
        let res = DefWindowProcW(h, WM_NCCALCSIZE, wp, lp);
        // a maximized window hangs over the screen's edges by its border
        r.top = top + if IsZoomed(h) != 0 { GetSystemMetrics(SM_CYSIZEFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER) } else { 0 };
        res
    }
}

/// What a point of the window that no tab or button covers is for Windows.
fn hit_at((x, y): (i32, i32), cx: i32, zoomed: bool) -> u32 {
    // the corner belongs to the cross, the rest of the top edge resizes
    if !zoomed && y < px(5) && x < cx - px(WIDE) {
        return HTTOP;
    }
    match buttons(cx).iter().find(|(_, r)| draw::inside(r, (x, y))) {
        Some((h, _)) => *h,
        None if y < px(STRIP) => HTCAPTION,
        None => HTCLIENT,
    }
}

fn redraw() {
    let h = main_h();
    let cx = client(h).0;
    unsafe { InvalidateRect(h, &RECT { left: cx - px(WIDE) * 3, top: 0, right: cx, bottom: px(STRIP) }, 0) };
}

fn set(now: (u32, u32)) {
    if BTN.replace(now) != now {
        redraw();
    }
}

/// The messages of the frame; None leaves the message to the window procedure.
pub(super) unsafe fn message(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    let button = matches!(wp as u32, HTMINBUTTON | HTMAXBUTTON | HTCLOSE);
    unsafe {
        match msg {
            WM_NCCALCSIZE => Some(calc_size(h, wp, lp)),
            WM_NCHITTEST => {
                let def = DefWindowProcW(h, msg, wp, lp);
                if def != HTCLIENT as LRESULT {
                    return Some(def);
                }
                let (x, y) = draw::point(lp);
                let mut at = POINT { x, y };
                ScreenToClient(h, &mut at);
                Some(hit_at((at.x, at.y), client(h).0, IsZoomed(h) != 0) as LRESULT)
            }
            WM_GETMINMAXINFO => {
                (*(lp as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: px(MIN.0), y: px(MIN.1) };
                Some(0)
            }
            WM_NCACTIVATE => {
                ACTIVE.set(wp != 0);
                redraw();
                None
            }
            WM_NCMOUSEMOVE => {
                set((if button { wp as u32 } else { 0 }, BTN.get().1));
                let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE | TME_NONCLIENT, hwndTrack: h, dwHoverTime: 0 };
                TrackMouseEvent(&mut t);
                button.then_some(0)
            }
            WM_NCMOUSELEAVE => {
                set((0, 0));
                None
            }
            // Windows' own handling would draw its old buttons over ours
            WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if button => {
                set((wp as u32, wp as u32));
                Some(0)
            }
            WM_NCLBUTTONUP if button => {
                let held = BTN.get().1;
                set((wp as u32, 0));
                if held == wp as u32 {
                    let cmd = match held {
                        HTMINBUTTON => SC_MINIMIZE,
                        HTMAXBUTTON if IsZoomed(h) != 0 => SC_RESTORE,
                        HTMAXBUTTON => SC_MAXIMIZE,
                        _ => SC_CLOSE,
                    };
                    PostMessageW(h, WM_SYSCOMMAND, cmd as usize, 0);
                }
                Some(0)
            }
            _ => None,
        }
    }
}

pub(super) fn paint(dc: HDC, cx: i32) {
    let ((hot, held), p) = (BTN.get(), pal());
    let zoomed = unsafe { IsZoomed(main_h()) } != 0;
    for (h, r) in buttons(cx) {
        let (hot, held) = (hot == h, held == h);
        if hot {
            let to = if h == HTCLOSE { RED } else { p.text };
            let much = match (h == HTCLOSE, held) { (true, false) => 1.0, (true, true) => 0.7, (_, false) => 0.12, _ => 0.07 };
            draw::fill(dc, &r, crate::anim::mix(theme::strip(), to, much));
        }
        let sign = match h {
            HTMINBUTTON => "\u{E921}",
            HTMAXBUTTON if zoomed => "\u{E923}",
            HTMAXBUTTON => "\u{E922}",
            _ => "\u{E8BB}",
        };
        let ink = if hot && h == HTCLOSE { 0xFF_FFFF } else if hot || ACTIVE.get() { p.text } else { p.dim };
        draw::glyph(dc, sign, r, ink, 8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strip_drags_its_edge_resizes_and_the_buttons_are_windows_own() {
        let cx = px(1000);
        let at = |x, y, zoomed| hit_at((px(x), px(y)), cx, zoomed);
        assert_eq!((at(990, 10, false), at(930, 10, false), at(880, 10, false)), (HTCLOSE, HTMAXBUTTON, HTMINBUTTON));
        assert_eq!((at(500, 1, false), at(930, 1, false), at(999, 0, false)), (HTTOP, HTTOP, HTCLOSE));
        assert_eq!((at(500, 0, true), at(930, 0, true)), (HTCAPTION, HTMAXBUTTON)); // maximized: nothing to resize
        assert_eq!((at(500, 20, false), at(500, STRIP + 1, false), at(990, STRIP + 1, false)), (HTCAPTION, HTCLIENT, HTCLIENT));
        assert!(tabs_end(px(MIN.0)) > px(150), "room for a tab in the smallest window");
    }
}
