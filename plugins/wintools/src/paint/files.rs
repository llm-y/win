//! Opening, saving, and the question before a drawing is lost.
use super::{clip, gdip::{self, FORMATS}, picture::{Picture, WHITE}, texts, window::{PAINT, changed}};
use crate::gui::*;
use std::path::{Path, PathBuf};

pub(super) const PAPER: (i32, i32) = (1280, 720);

pub(super) fn open(h: HWND, path: PathBuf) {
    if !leave(h) {
        return;
    }
    match gdip::load(&path).or_else(|| clip::load(&path)) {
        Some(p) => PAINT.with_borrow_mut(|s| s.open(p, Some(path))),
        None => return info(h, &texts::unreadable(&path.file_name().unwrap_or_default().to_string_lossy())),
    }
    changed(h);
}

pub(super) fn ask_and_open(h: HWND) {
    if let Some(p) = open_file(h, "PNG, JPG, BMP, GIF, TIFF, WebP|*.png;*.jpg;*.jpeg;*.bmp;*.gif;*.tif;*.tiff;*.webp;*.heic;*.avif|") {
        open(h, p);
    }
}

pub(super) fn new(h: HWND) {
    if leave(h) {
        PAINT.with_borrow_mut(|s| s.open(Picture::new(PAPER.0, PAPER.1, WHITE), None));
        changed(h);
    }
}

fn writable(p: &Path) -> bool {
    p.extension().is_some_and(|e| FORMATS.iter().any(|f| e.eq_ignore_ascii_case(f.0)))
}

/// True when the picture is in a file now. `other`: ask for a name even if it has one.
pub(super) fn save(h: HWND, other: bool) -> bool {
    PAINT.with_borrow_mut(|s| s.settle());
    let had = PAINT.with_borrow(|s| s.file.clone());
    let path = match had {
        Some(p) if !other && writable(&p) => p,
        had => {
            let name = had.map_or_else(|| "Winy Paint.png".into(), |p| if writable(&p) { p } else { p.with_extension("png") }.to_string_lossy().into_owned());
            let Some(p) = save_file(h, &name, "PNG|*.png|JPG|*.jpg;*.jpeg|BMP|*.bmp|") else { return false };
            if writable(&p) { p } else { PathBuf::from(format!("{}.png", p.display())) }
        }
    };
    let done = PAINT.with_borrow(|s| gdip::save(&s.pic, &path));
    match done {
        Ok(()) => PAINT.with_borrow_mut(|s| {
            s.history.saved();
            s.file = Some(path);
        }),
        Err(e) => info(h, &format!("{}: {e}", path.display())),
    }
    changed(h);
    PAINT.with_borrow(|s| !s.history.dirty())
}

/// Whether the picture may go: saved, unchanged, or not wanted.
pub(super) fn leave(h: HWND) -> bool {
    PAINT.with_borrow_mut(|s| s.settle());
    let (dirty, name) = PAINT.with_borrow(|s| (s.history.dirty(), s.file.as_ref().and_then(|f| f.file_name()).map(|n| n.to_string_lossy().into_owned())));
    if !dirty {
        return true;
    }
    match msg_box(h, &texts::keep(name.as_deref().unwrap_or("Winy Paint")), MB_YESNOCANCEL | MB_ICONQUESTION) {
        IDYES => save(h, false),
        IDNO => true,
        _ => false,
    }
}
