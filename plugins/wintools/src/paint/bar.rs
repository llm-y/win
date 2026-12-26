//! The three rows at the top: files (the title bar too), tools, widths and colours.
use super::{gdip::{self, Mark, Shape}, state::{Paint, Tool}, texts};
use crate::{draw, gui::*, theme};
use windows_sys::Win32::Graphics::Gdi::*;
use winy_common::{caption::{Strip, room}, style::{self, mix, pal}};

pub(super) const HEAD: i32 = 40;
/// Where the picture's field begins.
pub(super) const TOP: i32 = 124;
pub(super) const FOOT: i32 = 26;
const SMALLEST: (i32, i32) = (620, 420);

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) enum Cmd {
    #[default]
    None,
    New,
    Open,
    Save,
    SaveAs,
    Undo,
    Redo,
    Tool(Tool),
    Crop,
    Turn,
    Mirror,
    Size,
    Width(usize),
    Colour(u32),
    OwnColour,
    Copy,
    Cut,
    Paste,
    All,
    Delete,
    Zoom(bool),
    Fit,
    Full,
}

pub(super) const TOOLS: [Tool; 11] = [Tool::Select, Tool::Pen, Tool::Marker, Tool::Eraser, Tool::Line, Tool::Arrow, Tool::Box, Tool::Oval, Tool::Text, Tool::Fill, Tool::Pick];
const COLOURS: [u32; 14] = [
    0xFF00_0000, 0xFF75_7575, 0xFFFF_FFFF, 0xFFE5_3935, 0xFFFB_8C00, 0xFFFD_D835, 0xFF43_A047, 0xFF00_897B, 0xFF03_9BE5, 0xFF1E_40AF, 0xFF8E_24AA, 0xFFEC_407A, 0xFF6D_4C41, 0xFFFF_CCBC,
];

pub(super) fn strip(h: HWND) -> Strip {
    Strip { h, on: h, dpi: px(96), height: px(HEAD), smallest: (px(SMALLEST.0), px(SMALLEST.1)) }
}

/// Every button and its place.
fn places() -> Vec<(Cmd, RECT)> {
    let mut out = Vec::new();
    let mut row = |y: i32, w: i32, high: i32, x: &mut i32, all: &[Cmd]| {
        for &c in all {
            out.push((c, RECT { left: px(*x), top: px(y), right: px(*x + w), bottom: px(y + high) }));
            *x += w + 2;
        }
        *x += 12;
    };
    let mut x = 6;
    row(5, 36, 30, &mut x, &[Cmd::New, Cmd::Open, Cmd::Save]);
    row(5, 36, 30, &mut x, &[Cmd::Undo, Cmd::Redo]);
    x = 6;
    row(HEAD + 6, 36, 34, &mut x, &TOOLS.map(Cmd::Tool));
    row(HEAD + 6, 36, 34, &mut x, &[Cmd::Crop, Cmd::Turn, Cmd::Mirror, Cmd::Size]);
    x = 6;
    row(HEAD + 46, 36, 30, &mut x, &[0, 1, 2, 3].map(Cmd::Width));
    row(HEAD + 49, 24, 24, &mut x, &COLOURS.map(Cmd::Colour));
    row(HEAD + 49, 48, 24, &mut x, &[Cmd::OwnColour]);
    out
}

pub(super) fn hit(at: (i32, i32)) -> Cmd {
    places().into_iter().find(|(_, r)| draw::inside(r, at)).map_or(Cmd::None, |p| p.0)
}

/// The sign of the icon font; None: drawn by hand, no Windows has all of them.
fn sign(c: Cmd) -> Option<&'static str> {
    Some(match c {
        Cmd::New => "\u{E710}",
        Cmd::Open => "\u{E8E5}",
        Cmd::Save => "\u{E74E}",
        Cmd::Undo => "\u{E7A7}",
        Cmd::Redo => "\u{E7A6}",
        Cmd::Crop => "\u{E7A8}",
        Cmd::Turn => "\u{E7AD}",
        Cmd::Size => "\u{E740}",
        Cmd::Tool(Tool::Pen) => "\u{E70F}",
        Cmd::Tool(Tool::Marker) => "\u{E7E6}",
        Cmd::Tool(Tool::Eraser) => "\u{E75C}",
        Cmd::Tool(Tool::Text) => "\u{E8D2}",
        Cmd::Tool(Tool::Pick) => "\u{EF3C}",
        _ => return None,
    })
}

/// The lines of the signs drawn by hand, in a field of 16 x 16.
fn lines(c: Cmd) -> Vec<Shape> {
    let l = |a, b, c, d| Shape::Line((a, b), (c, d));
    match c {
        Cmd::Tool(Tool::Select) => [0.0, 5.0, 10.0].iter().flat_map(|&i| [l(1.0 + i, 2.0, 4.0 + i, 2.0), l(1.0 + i, 14.0, 4.0 + i, 14.0), l(1.0, 2.0 + i * 0.9, 1.0, 5.0 + i * 0.9), l(14.0, 2.0 + i * 0.9, 14.0, 5.0 + i * 0.9)]).collect(),
        Cmd::Tool(Tool::Line) => vec![l(2.0, 14.0, 14.0, 2.0)],
        Cmd::Tool(Tool::Arrow) => vec![l(2.0, 14.0, 14.0, 2.0), l(7.0, 2.0, 14.0, 2.0), l(14.0, 2.0, 14.0, 9.0)],
        Cmd::Tool(Tool::Box) => vec![Shape::Box((1.5, 3.0), (14.5, 13.0))],
        Cmd::Tool(Tool::Oval) => vec![Shape::Oval((1.0, 2.5), (15.0, 13.5))],
        Cmd::Tool(Tool::Fill) => vec![l(6.5, 1.5, 13.0, 8.0), l(13.0, 8.0, 7.0, 14.0), l(7.0, 14.0, 1.0, 8.0), l(1.0, 8.0, 7.5, 1.5), l(2.0, 8.0, 12.5, 8.0), l(14.8, 11.5, 14.8, 14.0)],
        Cmd::Mirror => vec![l(8.0, 1.0, 8.0, 15.0), l(5.5, 3.5, 5.5, 12.5), l(5.5, 12.5, 0.8, 12.5), l(0.8, 12.5, 5.5, 3.5), l(10.5, 3.5, 10.5, 12.5), l(10.5, 12.5, 15.2, 12.5), l(15.2, 12.5, 10.5, 3.5)],
        _ => vec![],
    }
}

/// ARGB of a colour of GDI, and back: the two bytes of red and blue change places.
pub(super) fn swapped(c: u32) -> u32 {
    (c & 0xFF) << 16 | c & 0xFF00 | c >> 16 & 0xFF
}

pub(super) fn paint(dc: HDC, h: HWND, s: &Paint, hot: Cmd) {
    let (p, square) = (pal(), style::style().square());
    let (cx, _) = client(h);
    draw::fill(dc, &RECT { left: 0, top: 0, right: cx, bottom: px(HEAD) }, theme::strip());
    draw::fill(dc, &RECT { left: 0, top: px(HEAD), right: cx, bottom: px(TOP) }, p.bg);
    draw::fill(dc, &RECT { left: 0, top: px(TOP) - 1, right: cx, bottom: px(TOP) }, p.line);
    let corner = if square { 0 } else { px(8) };
    let (undo, redo) = s.history.can();
    let mut end = 0;
    for (c, r) in places() {
        let on = match c {
            Cmd::Tool(t) => t == s.tool,
            Cmd::Width(w) => w == s.width,
            _ => false,
        };
        let able = match c {
            Cmd::Undo => undo || s.loose.is_some() || s.typing.is_some(),
            Cmd::Redo => redo,
            Cmd::Crop => s.outline().is_some(),
            _ => true,
        };
        let (middle, half) = (((r.left + r.right) as f32 / 2.0, (r.top + r.bottom) as f32 / 2.0), px(16) as f32 / 2.0);
        if let Cmd::Colour(_) | Cmd::OwnColour = c {
            let colour = if let Cmd::Colour(v) = c { v } else { s.colour };
            let edge = if c == Cmd::OwnColour || colour == s.colour { p.accent } else { mix(p.line, p.text, if hot == c { 0.6 } else { 0.15 }) };
            let i = px(2);
            draw::round(dc, &r, corner, if edge == p.accent || hot == c { edge } else { p.bg }, None);
            draw::round(dc, &RECT { left: r.left + i, top: r.top + i, right: r.right - i, bottom: r.bottom - i }, (corner - i).max(0), swapped(colour), Some(mix(p.line, p.text, 0.15)));
            continue;
        }
        if on {
            draw::round(dc, &r, corner, mix(p.bg, p.accent, 0.25), Some(p.accent));
        } else if hot == c && able {
            draw::round(dc, &r, corner, p.hover, None);
        }
        let ink = if able { p.text } else { mix(p.bg, p.text, 0.3) };
        if let Cmd::Width(i) = c {
            let wide = px([3, 5, 8, 13][i]);
            let (x, y) = (middle.0 as i32 - wide / 2, middle.1 as i32 - wide / 2);
            draw::round(dc, &RECT { left: x, top: y, right: x + wide, bottom: y + wide }, wide, ink, None);
        } else if let Some(sign) = sign(c) {
            draw::glyph(dc, sign, r, ink, 11);
        } else {
            for shape in lines(c) {
                gdip::show(dc, (middle.0 - half, middle.1 - half), half / 8.0, &Mark { shape, colour: 0xFF00_0000 | swapped(ink), width: 1.3, instead: false });
            }
        }
        if r.bottom < px(HEAD) {
            end = r.right;
        }
    }
    let small = draw::Font::new(theme::ui_face(), 9, 400);
    let name = s.file.as_ref().and_then(|f| f.file_name()).map_or_else(|| "Winy Paint".into(), |n| n.to_string_lossy().into_owned());
    let title = RECT { left: end + px(16), top: 0, right: cx - room(px(96)), bottom: px(HEAD) };
    draw::text(dc, &format!("{}{name}", if s.history.dirty() { "● " } else { "" }), title, p.dim, &small, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    for b in strip(h).buttons(theme::strip(), p.text, p.dim) {
        if let Some(back) = b.back {
            draw::fill(dc, &b.place, back);
        }
        draw::glyph(dc, &b.sign.to_string(), b.place, b.ink, 8);
    }
}

/// The line at the bottom: what the tool does, the size and the zoom.
pub(super) fn foot(dc: HDC, h: HWND, s: &Paint) {
    let p = pal();
    let (cx, cy) = client(h);
    let r = RECT { left: 0, top: cy - px(FOOT), right: cx, bottom: cy };
    draw::fill(dc, &r, theme::strip());
    let small = draw::Font::new(theme::ui_face(), 9, 400);
    let area = s.outline().map(|a| format!("{} × {}   ·   ", a.2 - a.0, a.3 - a.1)).unwrap_or_default();
    let right = format!("{area}{} × {} px   ·   {} %", s.pic.w, s.pic.h, (s.view.zoom * 100.0).round());
    let wide = draw::width(dc, &right, &small);
    draw::text(dc, texts::help(s), RECT { left: px(12), right: cx - wide - px(32), ..r }, p.dim, &small, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw::text(dc, &right, RECT { left: cx - wide - px(12), right: cx - px(12), ..r }, p.dim, &small, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
}

#[cfg(test)]
#[test]
fn the_buttons_fit_the_smallest_window() {
    let all = places();
    assert!(all.iter().all(|(_, r)| r.right <= px(SMALLEST.0) && r.bottom <= px(TOP)));
    assert!(all.iter().filter(|(_, r)| r.bottom <= px(HEAD)).all(|(_, r)| r.right <= px(SMALLEST.0) - room(px(96))));
    for (i, (c, a)) in all.iter().enumerate() {
        assert_eq!(hit((a.left, a.top)), *c);
        assert!(all[i + 1..].iter().all(|(_, b)| a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top));
        assert!(!texts::hint(*c).is_empty(), "{c:?}");
        assert!(matches!(c, Cmd::Width(_) | Cmd::Colour(_) | Cmd::OwnColour) || sign(*c).is_some() != !lines(*c).is_empty(), "{c:?}");
    }
    assert_eq!((swapped(0xFFE5_3935), swapped(0x0035_39E5)), (0x0035_39E5, 0x00E5_3935));
}
