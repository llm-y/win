//! Draws the window.
use super::state::{App, Mode};
use super::{APP, texts, wide};
use crate::layout::{Area, Hit, PAD, Panel};
use std::{mem::zeroed, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*, GdiPlus::*},
    UI::WindowsAndMessaging::GetClientRect,
};
use winy_common::style;
use winy_drop_net::Kind;

const NORMAL: usize = 0;
const BOLD: usize = 1;
const SMALL: usize = 2;
const ICON: usize = 3;
const LINE: u32 = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;

struct Pen<'a> {
    dc: HDC,
    app: &'a App,
}

impl Pen<'_> {
    fn px(&self, v: i32) -> i32 {
        v * self.app.dpi / 96
    }

    fn rect(&self, a: Area) -> RECT {
        RECT { left: self.px(a[0]), top: self.px(a[1]), right: self.px(a[2]), bottom: self.px(a[3]) }
    }

    unsafe fn text(&self, font: usize, s: &str, a: Area, color: u32, flags: u32) {
        let old = SelectObject(self.dc, self.app.fonts[font] as _);
        SetTextColor(self.dc, color);
        SetBkMode(self.dc, TRANSPARENT as i32);
        let mut r = self.rect(a);
        DrawTextW(self.dc, wide(s).as_ptr(), -1, &mut r, flags | DT_NOPREFIX);
        SelectObject(self.dc, old);
    }

    unsafe fn fill(&self, a: Area, color: u32, round: i32) {
        let r = self.rect(a);
        let (x, y, w, h) = (r.left as f32, r.top as f32, (r.right - r.left) as f32, (r.bottom - r.top) as f32);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        if round == 0 || style::style().square() {
            let b = CreateSolidBrush(color);
            FillRect(self.dc, &r, b);
            DeleteObject(b);
            return;
        }
        let mut g = null_mut::<GpGraphics>();
        if GdipCreateFromHDC(self.dc, &mut g) != 0 {
            return;
        }
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        let d = (self.px(round * 2) as f32).min(w).min(h);
        let mut path = null_mut::<GpPath>();
        GdipCreatePath(FillModeAlternate, &mut path);
        GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
        GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
        GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
        GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
        GdipClosePathFigure(path);
        let argb = 0xFF00_0000 | (color & 0xFF) << 16 | (color & 0xFF00) | (color >> 16 & 0xFF);
        let mut brush = null_mut::<GpSolidFill>();
        GdipCreateSolidFill(argb, &mut brush);
        GdipFillPath(g, brush as *mut GpBrush, path);
        GdipDeleteBrush(brush as *mut GpBrush);
        GdipDeletePath(path);
        GdipDeleteGraphics(g);
    }

    unsafe fn button(&self, a: Area, label: &str, hot: bool, main: bool) {
        let p = style::pal();
        let base = if main { p.accent } else { style::mix(style::card(), p.text, 0.08) };
        self.fill(a, if hot { style::mix(base, p.text, 0.12) } else { base }, 6);
        self.text(NORMAL, label, a, if main { style::on_accent() } else { p.text }, LINE | DT_CENTER);
    }
}

pub(super) unsafe fn frame(hwnd: HWND) {
    let p = style::pal();
    for (what, v) in [(20, u32::from(!style::style().light())), (35, p.bg), (36, p.text), (34, style::mix(p.bg, p.text, 0.10)), (33, if style::style().square() { 1 } else { 2 })] {
        DwmSetWindowAttribute(hwnd, what, (&v as *const u32).cast(), 4);
    }
}

pub(super) unsafe fn fonts(dpi: i32, old: [isize; 4]) -> [isize; 4] {
    for f in old.into_iter().filter(|&f| f != 0) {
        DeleteObject(f as _);
    }
    let make = |h: f32, weight: i32, face: &str| CreateFontW(-((h * dpi as f32 / 96.0).round() as i32), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, wide(face).as_ptr()) as isize;
    let (ui, icon) = (style::ui_face(), style::icon_face());
    [make(13.0, 400, ui), make(13.5, 600, ui), make(11.5, 400, ui), make(20.0, 400, icon)]
}

pub(super) unsafe fn paint(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = zeroed();
    let dc = BeginPaint(hwnd, &mut ps);
    let mut rc: RECT = zeroed();
    GetClientRect(hwnd, &mut rc);
    let mem = CreateCompatibleDC(dc);
    let bmp = CreateCompatibleBitmap(dc, rc.right.max(1), rc.bottom.max(1));
    let old = SelectObject(mem, bmp);
    let back = CreateSolidBrush(style::pal().bg);
    FillRect(mem, &rc, back);
    DeleteObject(back);
    APP.with_borrow(|a| {
        if let Some(app) = a {
            draw(&Pen { dc: mem, app }, rc.right * 96 / app.dpi, rc.bottom * 96 / app.dpi);
        }
    });
    BitBlt(dc, 0, 0, rc.right, rc.bottom, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old);
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(hwnd, &ps);
}

unsafe fn draw(p: &Pen, w: i32, h: i32) {
    let (app, pal, card) = (p.app, style::pal(), style::card());
    let v = app.view(w, h);
    // the files
    let [l, t, r, b] = v.files_card();
    p.fill([l, t, r, b], card, 8);
    p.text(ICON, if app.files.is_empty() { "\u{E8A5}" } else { "\u{E73E}" }, [l + 8, t, l + 44, b], if app.files.is_empty() { pal.dim } else { pal.accent }, LINE | DT_CENTER);
    let right = r - if v.files { 170 } else { 136 };
    match app.files.first() {
        None => p.text(NORMAL, texts::drop_here(), [l + 52, t + 6, right, b - 6], pal.dim, DT_WORDBREAK | DT_END_ELLIPSIS),
        Some(f) => {
            p.text(BOLD, &texts::chosen(app.files.len()), [l + 52, t + 12, right, t + 32], pal.text, LINE);
            p.text(SMALL, &f.file_name().unwrap_or_default().to_string_lossy(), [l + 52, t + 32, right, t + 50], pal.dim, LINE);
        }
    }
    // the devices
    p.text(BOLD, texts::devices(), [PAD, 92, w - PAD - 132, 118], pal.text, LINE);
    let list = v.list();
    if app.node.is_none() {
        p.text(NORMAL, texts::port_taken(), [list[0], list[1] + 8, list[2], list[3]], style::BAD, DT_WORDBREAK | DT_END_ELLIPSIS);
    } else if app.devices.is_empty() {
        p.text(NORMAL, texts::nobody(), [list[0], list[1] + 8, list[2], list[3]], pal.dim, DT_WORDBREAK | DT_END_ELLIPSIS);
    }
    for (hit, a) in v.spots() {
        let hot = app.hover == Some(hit);
        match hit {
            Hit::Choose => p.button(a, texts::choose(), hot, app.files.is_empty()),
            Hit::Clear => p.text(ICON, "\u{E711}", a, if hot { pal.text } else { pal.dim }, LINE | DT_CENTER),
            Hit::Search => p.text(SMALL, texts::search(), a, if hot { pal.text } else { pal.accent }, LINE | DT_RIGHT),
            Hit::Device(i) => device(p, i, a, hot),
            _ => {} // on the card
        }
    }
    if v.panel != Panel::None {
        panel(p, v.panel_card());
        for (hit, a) in v.spots() {
            let (label, main) = match hit {
                Hit::Yes => (texts::accept(), true),
                Hit::No => (texts::decline(), false),
                Hit::Stop => (texts::stop(), false),
                Hit::Open => (texts::open_folder(), true),
                Hit::Close => (texts::close(), false),
                _ => continue,
            };
            p.button(a, label, app.hover == Some(hit), main);
        }
    }
    if app.node.is_some() {
        p.text(SMALL, &texts::visible(&app.alias), v.foot(), pal.dim, LINE);
    }
}

unsafe fn device(p: &Pen, i: usize, a: Area, hot: bool) {
    let (pal, card) = (style::pal(), style::card());
    let d = &p.app.devices[i];
    let ready = !p.app.busy();
    p.fill(a, if hot && ready { style::mix(card, pal.text, 0.07) } else { card }, 8);
    let ink = if ready { pal.text } else { pal.dim };
    p.text(ICON, if d.kind == Kind::Phone { "\u{E8EA}" } else { "\u{E7F4}" }, [a[0] + 8, a[1], a[0] + 44, a[3]], ink, LINE | DT_CENTER);
    p.text(BOLD, &d.alias, [a[0] + 52, a[1] + 5, a[2] - 48, a[1] + 25], ink, LINE);
    let model = if d.model.is_empty() { d.ip.to_string() } else { format!("{} · {}", d.model, d.ip) };
    p.text(SMALL, &model, [a[0] + 52, a[1] + 24, a[2] - 48, a[1] + 41], pal.dim, LINE);
    if ready {
        p.text(ICON, "\u{E724}", [a[2] - 44, a[1], a[2] - 8, a[3]], if hot { pal.accent } else { pal.dim }, LINE | DT_CENTER);
    }
}

unsafe fn panel(p: &Pen, a: Area) {
    let pal = style::pal();
    let [l, t, r, b] = a;
    p.fill(a, style::card(), 8);
    let (glyph, ink) = match &p.app.mode {
        Mode::Asked(..) | Mode::Receiving { .. } => ("\u{E896}", pal.accent),
        Mode::Note { bad: true, .. } => ("\u{E783}", style::BAD),
        Mode::Note { .. } => ("\u{E930}", style::GOOD),
        _ => ("\u{E724}", pal.accent),
    };
    p.text(ICON, glyph, [l + 8, t + 8, l + 44, t + 38], ink, LINE | DT_CENTER);
    let (title, body, progress) = p.app.card();
    p.text(BOLD, &title, [l + 52, t + 10, r - 12, t + 30], pal.text, LINE);
    match progress {
        None => p.text(SMALL, &body, [l + 52, t + 32, r - 12, b - 46], pal.dim, DT_WORDBREAK | DT_EDITCONTROL | DT_END_ELLIPSIS),
        Some(part) => {
            p.text(SMALL, &body, [l + 52, t + 32, r - 12, t + 50], pal.dim, LINE);
            let bar = [l + 52, t + 60, r - 12, t + 66];
            p.fill(bar, style::mix(style::card(), pal.text, 0.12), 3);
            p.fill([bar[0], bar[1], bar[0] + ((bar[2] - bar[0]) as f32 * part) as i32, bar[3]], pal.accent, 3);
        }
    }
}
