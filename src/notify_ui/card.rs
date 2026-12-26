//! The look both notifications share: a small toast with an icon, a title, a line or two of text, a cross, and buttons only
//! when there is something to decide. As tall as its text needs.
use super::popup::{n_round_box, n_round_fill, n_text, spx};
use crate::*;
use windows_sys::Win32::Graphics::GdiPlus::{GdipCreatePen1, GdipDeletePen, GdipDrawArc, GdipSetPenEndCap, GdipSetPenStartCap, GpPen, LineCapRound, UnitPixel};

pub(super) const W: f32 = 320.0;
const BG: u32 = rgb(32, 32, 32);
const TEXT_L: f32 = 42.0;
const BODY_T: f32 = 30.0;
const BODY_SIZE: f32 = 11.5;
const LINES: f32 = 4.0; // a longer text ends in "..."
const CLOSE: Box4 = [W - 32.0, 6.0, W - 6.0, 32.0];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Part {
    Close,
    /// The text, when it is a link.
    Body,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Icon {
    Busy,
    Done,
    Bad,
    New,
}

pub(super) struct Card {
    pub icon: Icon,
    pub title: String,
    pub body: String,
    pub link: bool,
    pub left: &'static str, // "" = no button
    pub right: &'static str,
}

impl Card {
    fn buttons(&self) -> bool {
        !self.left.is_empty() || !self.right.is_empty()
    }

    /// The height of the text at this scale, in logical px.
    unsafe fn body_h(&self, s: f32) -> f32 {
        let dc = GetDC(null_mut());
        let f = CreateFontW(-spx(s, BODY_SIZE), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide(winy_common::style::sans_face()).as_ptr());
        let of = SelectObject(dc, f);
        let mut r = RECT { left: 0, top: 0, right: spx(s, W - 14.0) - spx(s, TEXT_L), bottom: 0 };
        DrawTextW(dc, wide(&self.body).as_ptr(), -1, &mut r, DT_CALCRECT | DT_WORDBREAK | DT_EDITCONTROL | DT_NOPREFIX);
        SelectObject(dc, of);
        DeleteObject(f);
        ReleaseDC(null_mut(), dc);
        (r.bottom as f32 / s).clamp(15.0, 16.0 * LINES)
    }

    pub(super) unsafe fn height(&self, s: f32) -> f32 {
        total(self.body_h(s), self.buttons())
    }

    pub(super) fn hit(&self, lp: LPARAM, s: f32, h: f32) -> Option<Part> {
        let (x, y) = ((lp & 0xFFFF) as i16 as f32 / s, ((lp >> 16) & 0xFFFF) as i16 as f32 / s);
        part_at(x, y, h, self.link, !self.left.is_empty(), !self.right.is_empty())
    }

    pub(super) unsafe fn paint(&self, hwnd: HWND, s: f32, hover: Option<Part>) {
        let mut ps: PAINTSTRUCT = zeroed();
        let dc = BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        GetClientRect(hwnd, &mut rc);
        let mem = CreateCompatibleDC(dc);
        let bmp = CreateCompatibleBitmap(dc, rc.right.max(1), rc.bottom.max(1));
        let old = SelectObject(mem, bmp);
        let mut g = null_mut::<GpGraphics>();
        GdipCreateFromHDC(mem, &mut g);
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        let h = rc.bottom as f32 / s;
        n_round_fill(g, [-1.0, -1.0, W + 1.0, h + 1.0], 0.0, s, BG); // Windows 11 rounds the window and draws its thin edge
        let spot = [12.0, 10.0, 32.0, 30.0];
        match self.icon {
            Icon::Busy => spinner(g, spot, s),
            Icon::Done => glyph(mem, "\u{E930}", spot, s, 16.0, ACCENT),
            Icon::New => glyph(mem, "\u{E896}", spot, s, 15.0, ACCENT),
            Icon::Bad => glyph(mem, "\u{E783}", spot, s, 16.0, BAD),
        }
        n_text(mem, &self.title, [TEXT_L, 10.0, W - 36.0, 29.0], s, 13.0, 600, TEXT, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        let ink = match (self.link, hover == Some(Part::Body)) { (true, true) => TEXT, (true, false) => ACCENT, _ => rgb(180, 180, 180) };
        let bottom = h - if self.buttons() { 46.0 } else { 10.0 };
        n_text(mem, &self.body, [TEXT_L, BODY_T, W - 14.0, bottom], s, BODY_SIZE, 400, ink, DT_LEFT | DT_WORDBREAK | DT_EDITCONTROL | DT_END_ELLIPSIS);
        if hover == Some(Part::Close) {
            n_round_fill(g, CLOSE, 5.0, s, lerp(BG, TEXT, 0.10));
        }
        glyph(mem, "\u{E711}", CLOSE, s, 9.0, if hover == Some(Part::Close) { TEXT } else { DIM });
        let [l, r] = button_boxes(h);
        for (label, b, part, main) in [(self.left, l, Part::Left, false), (self.right, r, Part::Right, true)] {
            if label.is_empty() {
                continue;
            }
            let base = if main { ACCENT } else { lerp(BG, TEXT, 0.06) };
            let fill = if hover == Some(part) { lerp(base, TEXT, 0.12) } else { base };
            n_round_box(g, b, 5.0, s, fill, fill);
            n_text(mem, label, b, s, 11.5, 600, if main { rgb(18, 18, 18) } else { TEXT }, DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        }
        GdipDeleteGraphics(g);
        BitBlt(dc, 0, 0, rc.right, rc.bottom, mem, 0, 0, SRCCOPY);
        SelectObject(mem, old);
        DeleteObject(bmp);
        DeleteDC(mem);
        EndPaint(hwnd, &ps);
    }
}

fn total(body: f32, buttons: bool) -> f32 {
    BODY_T + body + if buttons { 46.0 } else { 11.0 }
}

fn button_boxes(h: f32) -> [Box4; 2] {
    let (t, b) = (h - 38.0, h - 12.0);
    [[W - 222.0, t, W - 122.0, b], [W - 114.0, t, W - 14.0, b]]
}

fn part_at(x: f32, y: f32, h: f32, link: bool, left: bool, right: bool) -> Option<Part> {
    let on = |b: Box4| x >= b[0] && x < b[2] && y >= b[1] && y < b[3];
    let [l, r] = button_boxes(h);
    if on(CLOSE) {
        Some(Part::Close)
    } else if left && on(l) {
        Some(Part::Left)
    } else if right && on(r) {
        Some(Part::Right)
    } else if link && on([TEXT_L, BODY_T, W - 14.0, h - 8.0]) {
        Some(Part::Body)
    } else {
        None
    }
}

/// One character of Windows' icon font (on Windows 10 and 11).
unsafe fn glyph(dc: HDC, c: &str, b: Box4, s: f32, size: f32, color: u32) {
    let f = CreateFontW(-spx(s, size), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide("Segoe MDL2 Assets").as_ptr());
    let of = SelectObject(dc, f);
    SetTextColor(dc, color);
    SetBkMode(dc, TRANSPARENT as i32);
    let mut r = RECT { left: spx(s, b[0]), top: spx(s, b[1]), right: spx(s, b[2]), bottom: spx(s, b[3]) };
    DrawTextW(dc, wide(c).as_ptr(), -1, &mut r, DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX);
    SelectObject(dc, of);
    DeleteObject(f);
}

unsafe fn spinner(g: *mut GpGraphics, b: Box4, s: f32) {
    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(argb(ACCENT, 255), 2.0 * s, UnitPixel, &mut pen);
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);
    let d = 14.0 * s;
    GdipDrawArc(g, pen, (b[0] + b[2]) / 2.0 * s - d / 2.0, (b[1] + b[3]) / 2.0 * s - d / 2.0, d, d, ui::clock_part(1000) * 360.0, 270.0);
    GdipDeletePen(pen);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_toast_is_as_small_as_its_text() {
        assert_eq!(total(15.0, false), 56.0);
        assert_eq!(total(30.0, true), 106.0);
    }

    #[test]
    fn only_what_is_shown_can_be_clicked() {
        let h = total(15.0, true);
        assert_eq!(part_at(W - 20.0, 20.0, h, false, false, false), Some(Part::Close));
        assert_eq!(part_at(W - 60.0, h - 20.0, h, false, true, true), Some(Part::Right));
        assert_eq!(part_at(W - 60.0, h - 20.0, h, false, true, false), None);
        assert_eq!(part_at(W - 200.0, h - 20.0, h, false, true, true), Some(Part::Left));
        assert_eq!(part_at(60.0, 35.0, 56.0, true, false, false), Some(Part::Body));
        assert_eq!(part_at(60.0, 35.0, 56.0, false, false, false), None);
    }
}
