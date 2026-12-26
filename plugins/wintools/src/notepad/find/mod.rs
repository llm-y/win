//! Search: the bar under the menus, the marks in the text, the list of found places, the search through a folder.
mod act;
mod bar;
mod folder;
mod results;
mod search;

use crate::gui::*;
use windows_sys::Win32::Graphics::Gdi::HDC;

pub(super) use act::{command, edited, go, refresh, timer, TIMER};
pub(super) use bar::{focus, layout as layout_bar, open};
pub(super) use folder::{ask as ask_folder, finished, WM_FOUND};
pub(super) use results::{activate, layout as layout_results, LIST};

/// A box of the find bar has the keyboard keys of its own: Ctrl+A and the like are for it.
pub(super) fn is_box(h: HWND) -> bool {
    bar::is_box(h)
}

/// Enter, Esc and Tab in the find boxes and the list. True = done with.
pub(super) fn key(h: HWND, vk: u16, shift: bool, ctrl: bool) -> bool {
    if ctrl {
        return false;
    }
    bar::key(h, vk, shift) || results::key(h, vk)
}

/// Esc in the text closes the list first, then the bar.
pub(super) fn close_one() -> bool {
    results::close() || bar::close()
}

pub(super) fn paint(dc: HDC, r: &RECT) {
    bar::paint(dc, r);
    results::paint(dc, r);
}
