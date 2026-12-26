//! Parts of a small window under a title-bar strip: a list made anew for every painting and every click, drawn in one look.
//! Used by the clock and the recorder. `I` names what a part does; its default does nothing.
use crate::{draw, gui::*, theme};
use windows_sys::Win32::Graphics::Gdi::*;
use winy_common::{caption::Strip, style::{self, mix, pal}};

/// The strip's height in logical pixels.
pub const HEAD: i32 = 40;
/// The window's smallest size in logical pixels.
pub const SMALLEST: (i32, i32) = (480, 440);
pub const BIN: &str = "\u{E74D}";

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Tab(bool),
    Accent,
    Button,
    Chip(bool),
    Digit(bool),
    Card,
    Switch(bool),
    /// A small sign of the icon font.
    Sign(&'static str),
    /// Points, dim, centred.
    Label(i32, bool, bool),
}

pub struct Part<I> {
    pub id: I,
    pub place: RECT,
    pub look: Look,
    pub text: String,
}

pub struct Sheet<I> {
    pub out: Vec<Part<I>>,
    pub cx: i32,
}

/// `x`, `y`, `w`, `h` in logical pixels, whatever the screen's scale.
impl<I: Copy> Sheet<I> {
    pub fn put(&mut self, id: I, (x, y, w, h): (i32, i32, i32, i32), look: Look, text: impl Into<String>) {
        self.out.push(Part { id, place: RECT { left: px(x), top: px(y), right: px(x + w), bottom: px(y + h) }, look, text: text.into() });
    }

    /// Buttons of the same width in a row in the middle.
    pub fn row(&mut self, y: i32, w: i32, h: i32, all: Vec<(I, Look, String)>) {
        let n = all.len() as i32;
        let x = (self.cx - n * w - (n - 1) * 8) / 2;
        for (i, (id, look, text)) in all.into_iter().enumerate() {
            self.put(id, (x + i as i32 * (w + 8), y, w, h), look, text);
        }
    }
}

/// The part under a point; what was put later lies on top.
pub fn hit<I: Copy + Default + PartialEq>(all: &[Part<I>], at: (i32, i32)) -> I {
    all.iter().rev().find(|p| p.id != I::default() && draw::inside(&p.place, at)).map_or(I::default(), |p| p.id)
}

pub fn strip(h: HWND) -> Strip {
    Strip { h, on: h, dpi: px(96), height: px(HEAD), smallest: (px(SMALLEST.0), px(SMALLEST.1)) }
}

pub fn paint<I: Copy + Default + PartialEq>(dc: HDC, h: HWND, all: &[Part<I>], hot_id: I) {
    let (p, square) = (pal(), style::style().square());
    let (cx, cy) = client(h);
    draw::fill(dc, &RECT { left: 0, top: 0, right: cx, bottom: cy }, p.bg);
    draw::fill(dc, &RECT { left: 0, top: 0, right: cx, bottom: px(HEAD) }, theme::strip());
    let middle = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS;
    let write = |s: &str, r: RECT, ink: u32, pt: i32, weight: i32, how: u32| draw::text(dc, s, r, ink, &draw::Font::new(theme::ui_face(), pt, weight), how);
    let corner = if square { 0 } else { px(10) };
    for q in all {
        let (r, hot) = (q.place, q.id != I::default() && q.id == hot_id);
        let hover = |back: u32| if hot { mix(back, p.text, 0.08) } else { back };
        match q.look {
            Look::Tab(on) => {
                if on {
                    draw::round(dc, &r, corner, p.bg, None);
                    draw::fill(dc, &RECT { top: r.bottom - px(10), ..r }, p.bg);
                } else if hot {
                    draw::round(dc, &RECT { bottom: r.bottom - px(4), ..r }, corner, p.hover, None);
                }
                write(&q.text, r, if on { p.text } else { p.dim }, 9, 400, middle);
            }
            Look::Accent => {
                draw::round(dc, &r, corner, if hot { mix(p.accent, draw::on(p.accent), 0.14) } else { p.accent }, None);
                write(&q.text, r, draw::on(p.accent), 10, 600, middle);
            }
            Look::Button => {
                draw::round(dc, &r, corner, hover(draw::card()), Some(p.line));
                write(&q.text, r, p.text, 10, 400, middle);
            }
            Look::Chip(on) => {
                draw::round(dc, &r, corner, if on { p.accent } else { hover(draw::card()) }, Some(if on { p.accent } else { p.line }));
                write(&q.text, r, if on { draw::on(p.accent) } else { p.text }, 9, 400, middle);
            }
            Look::Digit(on) => {
                draw::round(dc, &r, corner, hover(draw::card()), Some(if on { p.accent } else { p.line }));
                write(&q.text, r, if on { p.accent } else { p.text }, 34, 400, middle);
            }
            Look::Card => draw::round(dc, &r, corner, hover(draw::card()), Some(p.line)),
            Look::Switch(on) => {
                let (back, tall) = (if on { p.accent } else { mix(p.bg, p.text, 0.25) }, r.bottom - r.top);
                draw::round(dc, &r, if square { 0 } else { tall }, back, None);
                let (gap, side) = (px(3), tall - 2 * px(3));
                let x = if on { r.right - gap - side } else { r.left + gap };
                draw::round(dc, &RECT { left: x, top: r.top + gap, right: x + side, bottom: r.top + gap + side }, if square { 0 } else { side }, if on { draw::on(p.accent) } else { p.bg }, None);
            }
            Look::Sign(sign) => {
                if hot {
                    draw::round(dc, &r, corner, p.hover, None);
                }
                draw::glyph(dc, sign, r, if hot { p.text } else { p.dim }, 10);
            }
            Look::Label(pt, dim, centred) => {
                let how = if centred { middle } else { DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS };
                write(&q.text, r, if dim { p.dim } else { p.text }, pt, 400, how);
            }
        }
    }
    for b in strip(h).buttons(theme::strip(), p.text, p.dim) {
        if let Some(back) = b.back {
            draw::fill(dc, &b.place, back);
        }
        draw::glyph(dc, &b.sign.to_string(), b.place, b.ink, 8);
    }
}
