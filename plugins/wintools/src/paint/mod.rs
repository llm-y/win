//! Winy Paint: draw, write, cut out, resize and save a picture. GDI+ of Windows does the drawing.
mod ask;
mod bar;
mod chosen;
mod clip;
mod files;
mod gdip;
mod history;
mod picture;
mod screen;
mod state;
mod texts;
mod view;
mod window;

use crate::gui::*;
use std::path::PathBuf;

pub fn run(path: Option<PathBuf>) {
    unsafe { _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED) };
    gdip::start();
    let h = window("wintools-paint", "Winy Paint", 1100, 800, window::proc, MAIN, 0);
    winy_common::caption::attach(h);
    if let Some(p) = path {
        files::open(h, p);
    }
    crate::gui::run(h, &[]);
}
