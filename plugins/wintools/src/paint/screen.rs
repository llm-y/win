//! What the window shows: the picture, what is being drawn over it, and the bars.
use super::{bar::{self, FOOT, TOP}, gdip::{self, Shape}, state::Paint, view::View, window::PAINT};
use crate::{draw, gui::*};
use std::cell::Cell;
use windows_sys::Win32::Graphics::Gdi::*;
use winy_common::style::{mix, pal};

thread_local!(static SCREEN: Cell<Option<Screen>> = const { Cell::new(None) });

/// The picture as it stands in the window. Drawing a line over a large photo would else scale the photo at every move.
#[derive(Clone, Copy)]
struct Screen {
    of: (u64, View, (i32, i32)),
    dc: HDC,
    bitmap: HBITMAP,
}

impl Screen {
    fn drop(self) {
        unsafe {
            DeleteDC(self.dc);
            DeleteObject(self.bitmap);
        }
    }
}

/// The picture's field, in window pixels.
pub(super) fn field(h: HWND) -> RECT {
    let (cx, cy) = client(h);
    RECT { left: 0, top: px(TOP), right: cx, bottom: (cy - px(FOOT)).max(px(TOP) + 1) }
}

pub(super) fn room(h: HWND) -> (i32, i32) {
    let r = field(h);
    ((r.right - r.left).max(1), r.bottom - r.top)
}

pub(super) fn forget() {
    SCREEN.take().into_iter().for_each(Screen::drop);
}

fn screen(dc: HDC, h: HWND, s: &mut Paint) -> HDC {
    let of = (s.count, s.view, room(h));
    if let Some(old) = SCREEN.take() {
        if old.of == of {
            SCREEN.set(Some(old));
            return old.dc;
        }
        old.drop();
    }
    let (w, high) = of.2;
    let new = unsafe {
        let (mem, bitmap) = (CreateCompatibleDC(dc), CreateCompatibleBitmap(dc, w, high));
        SelectObject(mem, bitmap);
        Screen { of, dc: mem, bitmap }
    };
    let p = pal();
    draw::fill(new.dc, &RECT { left: 0, top: 0, right: w, bottom: high }, mix(p.bg, p.text, 0.08));
    gdip::paint(new.dc, &mut s.pic, (s.view.x, s.view.y), s.view.zoom);
    SCREEN.set(Some(new));
    new.dc
}

pub(super) fn paint(dc: HDC, h: HWND, hot: bar::Cmd) {
    let p = pal();
    PAINT.with_borrow_mut(|s| {
        let (r, (w, high)) = (field(h), room(h));
        unsafe {
            let from = screen(dc, h, s);
            BitBlt(dc, r.left, r.top, w, high, from, 0, 0, SRCCOPY);
            // what is being drawn does not reach over the bars
            let whole = SaveDC(dc);
            IntersectClipRect(dc, r.left, r.top, r.right, r.bottom);
            let at = (s.view.x, s.view.y + r.top as f32);
            let zoom = s.view.zoom;
            if let Some((part, on)) = &mut s.loose {
                gdip::paint(dc, part, (at.0 + on.0 as f32 * zoom, at.1 + on.1 as f32 * zoom), zoom);
            }
            if let Some(mut m) = s.now() {
                if m.instead && m.colour == 0 {
                    m.colour = 0xFFD4_D4D4; // where the eraser goes, see-through parts are shown once it is done
                }
                if let Shape::Text(_, letters, _) = &mut m.shape {
                    letters.push('|');
                }
                m.instead = false;
                gdip::show(dc, at, zoom, &m);
            }
            if let Some(a) = s.outline() {
                let to = |x: i32, y: i32| ((x as f32 * zoom + at.0) as i32, (y as f32 * zoom + at.1) as i32);
                let ((l, t), (rr, b)) = (to(a.0, a.1), to(a.2, a.3));
                // two lines, one of them is seen on any picture
                for (i, colour) in [(1, p.accent), (2, 0xFF_FFFF)] {
                    let brush = CreateSolidBrush(colour);
                    FrameRect(dc, &RECT { left: l - i, top: t - i, right: rr + i, bottom: b + i }, brush);
                    DeleteObject(brush);
                }
            }
            RestoreDC(dc, whole);
        }
        bar::paint(dc, h, s, hot);
        bar::foot(dc, h, s);
    });
}
