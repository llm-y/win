//! Winy PDF: a reader. Windows' own engine draws the pages (`engine.rs`), only those in view are kept.
mod bar;
mod engine;
mod pages;
mod paper;
mod picture;
mod view;
mod window;

use crate::gui::*;
use std::path::PathBuf;

pub fn run(path: Option<PathBuf>) {
    let h = window("wintools-pdf", "Winy PDF", 980, 860, window::proc, MAIN, 0);
    winy_common::caption::attach(h);
    if let Some(p) = path {
        view::open(h, p, None);
    }
    crate::gui::run(h, &[
        (true, b'O' as u16, bar::OPEN), (true, b'P' as u16, bar::PRINT), (true, b'G' as u16, bar::NUMBER),
        (true, VK_OEM_PLUS, bar::LARGER), (true, VK_ADD, bar::LARGER), (true, VK_OEM_MINUS, bar::SMALLER), (true, VK_SUBTRACT, bar::SMALLER),
        (true, b'0' as u16, bar::FIT), (true, VK_NUMPAD0, bar::FIT), (false, VK_F11, bar::FULL), (false, VK_ESCAPE, bar::ESCAPE),
        (false, VK_LEFT, bar::BACK), (false, VK_RIGHT, bar::NEXT), (true, b'W' as u16, bar::CLOSE),
    ]);
    paper::finish();
}
