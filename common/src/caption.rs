//! Tabs in the title bar, as browsers and Windows Terminal have them: the page takes the title bar's place and the three buttons at
//! the right are painted by the program, but answered as Windows' own (snap layouts, the system menu, dragging and double clicks keep
//! working). A program gives its messages to `message`, keeps `room` free right of its tabs and paints what `buttons` says.
use crate::style::mix;
use std::cell::Cell;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{InvalidateRect, ScreenToClient};
use windows_sys::Win32::UI::{HiDpi::GetSystemMetricsForDpi, Input::KeyboardAndMouse::*, WindowsAndMessaging::*};

const WIDE: i32 = 46;
const DRAG: i32 = 48; // always free beside the buttons, to hold the window by
const EDGE: i32 = 5;
const RED: u32 = 0x1C_2BC4;

thread_local! {
    /// (the button under the pointer, the one held down) as HT* codes, 0: none.
    static BTN: Cell<(u32, u32)> = const { Cell::new((0, 0)) };
    static ACTIVE: Cell<bool> = const { Cell::new(true) };
}

/// The strip with the tabs: `h` the window, `on` the window it is painted in (`h` itself or a child at its top), the rest in pixels.
#[derive(Clone, Copy)]
pub struct Strip {
    pub h: HWND,
    pub on: HWND,
    pub dpi: i32,
    pub height: i32,
    pub smallest: (i32, i32),
}

fn px(v: i32, dpi: i32) -> i32 {
    v * dpi / 96
}

fn inside(r: &RECT, (x, y): (i32, i32)) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

fn places(cx: i32, dpi: i32, height: i32) -> [(u32, RECT); 3] {
    let at = |k: i32| cx - px(WIDE, dpi) * k;
    [(HTMINBUTTON, 3), (HTMAXBUTTON, 2), (HTCLOSE, 1)].map(|(h, k)| (h, RECT { left: at(k), top: 0, right: at(k - 1), bottom: height }))
}

/// How wide the three buttons are together.
pub fn wide(dpi: i32) -> i32 {
    px(WIDE * 3, dpi)
}

/// How much of the strip's right end the tabs must leave free.
pub fn room(dpi: i32) -> i32 {
    wide(dpi) + px(DRAG, dpi)
}

/// False while the window has no title bar at all: over the full screen.
pub fn framed(h: HWND) -> bool {
    unsafe { GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION == WS_CAPTION }
}

/// Windows asks for the client area again: only then it takes the title bar's place.
pub fn attach(h: HWND) {
    unsafe { SetWindowPos(h, null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED) };
}

/// What a point that no tab covers is for Windows.
fn hit_at(at: (i32, i32), cx: i32, dpi: i32, height: i32, zoomed: bool) -> u32 {
    // the corner belongs to the cross, the rest of the top edge resizes
    if !zoomed && at.1 < px(EDGE, dpi) && at.0 < cx - px(WIDE, dpi) {
        return HTTOP;
    }
    match places(cx, dpi, height).iter().find(|(_, r)| inside(r, at)) {
        Some((h, _)) => *h,
        None if at.1 < height => HTCAPTION,
        None => HTCLIENT,
    }
}

/// One button as it is to be painted: its place, what is behind it (None: the strip shows), its sign in the icon font and the ink.
pub struct Button {
    pub place: RECT,
    pub back: Option<u32>,
    pub sign: char,
    pub ink: u32,
}

impl Strip {
    fn width(&self) -> i32 {
        let mut r = RECT::default();
        unsafe { GetClientRect(self.h, &mut r) };
        r.right
    }

    fn redraw(&self) {
        let cx = self.width();
        unsafe { InvalidateRect(self.on, &RECT { left: cx - wide(self.dpi), top: 0, right: cx, bottom: self.height }, 0) };
    }

    fn set(&self, now: (u32, u32)) {
        if BTN.replace(now) != now {
            self.redraw();
        }
    }

    /// The buttons on a strip of the colour `strip`; none over the full screen.
    pub fn buttons(&self, strip: u32, text: u32, dim: u32) -> Vec<Button> {
        if !framed(self.h) {
            return Vec::new();
        }
        let ((hot, held), zoomed) = (BTN.get(), unsafe { IsZoomed(self.h) } != 0);
        places(self.width(), self.dpi, self.height).into_iter().map(|(h, place)| {
            let (hot, held, close) = (hot == h, held == h, h == HTCLOSE);
            let much = match (close, held) { (true, false) => 1.0, (true, true) => 0.7, (_, false) => 0.12, _ => 0.07 };
            let sign = match h {
                HTMINBUTTON => '\u{E921}',
                HTMAXBUTTON if zoomed => '\u{E923}',
                HTMAXBUTTON => '\u{E922}',
                _ => '\u{E8BB}',
            };
            let ink = if hot && close { 0xFF_FFFF } else if hot || ACTIVE.get() { text } else { dim };
            Button { place, back: hot.then(|| mix(strip, if close { RED } else { text }, much)), sign, ink }
        }).collect()
    }

    /// For WM_NCHITTEST of a child that paints the strip: whether the window itself is to answer for this point of the screen.
    /// `free`: no tab or button of the child is at that point of its client area.
    pub fn through(&self, lp: LPARAM, free: impl Fn(i32, i32) -> bool) -> bool {
        let at = self.point(lp);
        let hit = hit_at(at, self.width(), self.dpi, self.height, unsafe { IsZoomed(self.h) } != 0);
        framed(self.h) && match hit { HTCLIENT => false, HTCAPTION => free(at.0, at.1), _ => true }
    }

    fn point(&self, lp: LPARAM) -> (i32, i32) {
        let mut p = POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 };
        unsafe { ScreenToClient(self.h, &mut p) };
        (p.x, p.y)
    }

    /// The client area keeps Windows' side and bottom borders (they resize) and takes the title bar's place.
    unsafe fn calc_size(&self, lp: LPARAM) -> LRESULT {
        unsafe {
            let r = &mut (*(lp as *mut NCCALCSIZE_PARAMS)).rgrc[0];
            let top = r.top;
            let res = DefWindowProcW(self.h, WM_NCCALCSIZE, 1, lp);
            // a maximized window hangs over the screen's edges by its border
            let over = |m| GetSystemMetricsForDpi(m, self.dpi as u32);
            r.top = top + if IsZoomed(self.h) != 0 { over(SM_CYSIZEFRAME) + over(SM_CXPADDEDBORDER) } else { 0 };
            res
        }
    }

    /// The messages of the frame; None leaves the message to the window procedure.
    ///
    /// # Safety
    /// `wp` and `lp` are those Windows sent `self.h` with `msg`.
    pub unsafe fn message(&self, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
        if !matches!(msg, WM_NCCALCSIZE | WM_NCHITTEST | WM_GETMINMAXINFO | WM_NCACTIVATE | WM_NCMOUSEMOVE | WM_NCMOUSELEAVE | WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK | WM_NCLBUTTONUP) || !framed(self.h) {
            return None;
        }
        let button = matches!(wp as u32, HTMINBUTTON | HTMAXBUTTON | HTCLOSE);
        unsafe {
            match msg {
                WM_NCCALCSIZE if wp != 0 => Some(self.calc_size(lp)),
                WM_NCHITTEST => {
                    let def = DefWindowProcW(self.h, msg, wp, lp);
                    if def != HTCLIENT as LRESULT {
                        return Some(def);
                    }
                    Some(hit_at(self.point(lp), self.width(), self.dpi, self.height, IsZoomed(self.h) != 0) as LRESULT)
                }
                WM_GETMINMAXINFO => {
                    (*(lp as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: self.smallest.0, y: self.smallest.1 };
                    Some(0)
                }
                WM_NCACTIVATE => {
                    ACTIVE.set(wp != 0);
                    self.redraw();
                    None
                }
                WM_NCMOUSEMOVE => {
                    self.set((if button { wp as u32 } else { 0 }, BTN.get().1));
                    let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE | TME_NONCLIENT, hwndTrack: self.h, dwHoverTime: 0 };
                    TrackMouseEvent(&mut t);
                    button.then_some(0)
                }
                WM_NCMOUSELEAVE => {
                    self.set((0, 0));
                    None
                }
                // Windows' own handling would draw its old buttons over ours
                WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if button => {
                    self.set((wp as u32, wp as u32));
                    Some(0)
                }
                WM_NCLBUTTONUP if button => {
                    let held = BTN.get().1;
                    self.set((wp as u32, 0));
                    if held == wp as u32 {
                        let cmd = match held {
                            HTMINBUTTON => SC_MINIMIZE,
                            HTMAXBUTTON if IsZoomed(self.h) != 0 => SC_RESTORE,
                            HTMAXBUTTON => SC_MAXIMIZE,
                            _ => SC_CLOSE,
                        };
                        PostMessageW(self.h, WM_SYSCOMMAND, cmd as usize, 0);
                    }
                    Some(0)
                }
                _ => None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strip_drags_its_edge_resizes_and_the_buttons_are_windows_own() {
        for dpi in [96, 120, 144, 192] {
            let at = |x, y, zoomed| hit_at((px(x, dpi), px(y, dpi)), px(1000, dpi), dpi, px(42, dpi), zoomed);
            assert_eq!((at(990, 10, false), at(930, 10, false), at(880, 10, false)), (HTCLOSE, HTMAXBUTTON, HTMINBUTTON));
            assert_eq!((at(500, 1, false), at(930, 1, false), at(999, 0, false)), (HTTOP, HTTOP, HTCLOSE));
            assert_eq!((at(500, 0, true), at(930, 0, true)), (HTCAPTION, HTMAXBUTTON)); // maximized: nothing to resize
            assert_eq!((at(500, 20, false), at(500, 43, false), at(990, 43, false)), (HTCAPTION, HTCLIENT, HTCLIENT));
            assert!(places(px(1000, dpi), dpi, px(42, dpi))[0].1.left >= px(1000, dpi) - room(dpi));
        }
    }
}
