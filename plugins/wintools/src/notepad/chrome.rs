//! The window's own frame: the tabs stand in the title bar (`winy_common::caption` does the work).
use super::state::STRIP;
use crate::{draw, gui::*, theme};
use windows_sys::Win32::Graphics::Gdi::HDC;
use winy_common::{caption::{Strip, room}, style::pal};

pub(super) fn strip(h: HWND) -> Strip {
    Strip { h, on: h, dpi: px(96), height: px(STRIP), smallest: (px(460), px(280)) }
}

/// Where the tabs and the plus must end.
pub(super) fn tabs_end(cx: i32) -> i32 {
    cx - room(px(96))
}

pub(super) fn paint(dc: HDC, h: HWND) {
    let p = pal();
    for b in strip(h).buttons(theme::strip(), p.text, p.dim) {
        if let Some(back) = b.back {
            draw::fill(dc, &b.place, back);
        }
        draw::glyph(dc, &b.sign.to_string(), b.place, b.ink, 8);
    }
}
