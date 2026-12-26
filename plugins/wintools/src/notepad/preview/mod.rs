//! What a Markdown file looks like, beside its text: Windows' own rich text box, loaded only when the preview is on. It shows what
//! `page.rs` makes of the text and fetches nothing. The switch is remembered; other files keep the whole window.
mod inline;
mod marks;
mod page;
mod rich;
#[cfg(test)]
mod shown;
#[cfg(test)]
mod tests;

use super::{lang::LANGS, look, prefs, split, state::*, tabs::open as open_file};
use crate::{gui::*, sci::{self, msgs::*}};
use page::{Sheet, To, link_of, render, target};
use rich::*;
use std::cell::{Cell, RefCell};
use windows_sys::Win32::System::LibraryLoader::LoadLibraryW;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use winy_common::style::{mix, pal};

pub(super) const ID: usize = 4;
pub(super) const TIMER: usize = 6;
const MOST: isize = 1 << 20; // a longer text is no page anyone reads, and making it would hold up the typing

thread_local! {
    static PANE: Cell<isize> = const { Cell::new(0) }; // 0 = not made yet
    static SHOWN: RefCell<Option<(String, Sheet)>> = const { RefCell::new(None) };
    static LINKS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn pane() -> HWND {
    PANE.get() as HWND
}

pub(super) fn is_markdown() -> bool {
    LANGS[look::lang_of(edit())].name == "Markdown"
}

/// Whether the window is divided for the preview now.
pub(super) fn open() -> bool {
    prefs::get().preview && DOCS.with_borrow(|d| CUR.get() < d.len()) && !split::open() && is_markdown() && sci::len(edit()) < MOST
}

pub(super) fn toggle() {
    if open() {
        prefs::change(|p| p.preview = false);
    } else {
        prefs::change(|p| p.preview = true);
        if split::open() {
            split::toggle();
        }
        if !is_markdown() {
            // asked for on a new or plain text: it is meant as Markdown
            let md = LANGS.iter().position(|l| l.name == "Markdown").unwrap_or(0);
            look::set_lang(edit(), md);
        }
    }
    layout();
    refresh();
}

/// The text, the tab or the colours may be others now: looks again when the typing pauses.
pub(super) fn changed() {
    if prefs::get().preview {
        unsafe { SetTimer(main_h(), TIMER, 200, None) };
    }
}

fn make() {
    unsafe {
        LoadLibraryW(w("Msftedit.dll").as_ptr());
        let h = ctl(main_h(), "RICHEDIT50W", "", WS_VSCROLL | (ES_MULTILINE | ES_READONLY | ES_NOHIDESEL) as u32, 0, ID);
        PANE.set(h as isize);
        send(h, EM_SETEVENTMASK, 0, ENM_MOUSEEVENTS);
        send(h, EM_EXLIMITTEXT, 0, 64 << 20);
    }
}

fn sheet() -> Sheet {
    let p = pal();
    // twips: 1440 to the inch, at the scale of the window; some room is left for the margins and the scroll bar
    let wide = (client(pane()).0 - px(56)).max(px(160)) * 1440 / px(96);
    Sheet { text: p.text, dim: p.dim, code: mix(p.bg, p.text, 0.08), line: mix(p.line, p.dim, 0.3), accent: p.accent, width: wide, size: (21 + 2 * ZOOM.get()).clamp(12, 96) }
}

/// Makes the page again when it is not the one shown.
pub(super) fn refresh() {
    unsafe { KillTimer(main_h(), TIMER) };
    if open() != (!pane().is_null() && unsafe { IsWindowVisible(pane()) } != 0) {
        layout();
    }
    if !open() {
        return;
    }
    let now = (sci::text(edit()), sheet());
    if SHOWN.with_borrow(|s| s.as_ref() == Some(&now)) {
        return;
    }
    let (h, (rtf, links)) = (pane(), render(&now.0, &now.1));
    let mut at = POINT { x: 0, y: 0 };
    let how = SetText { flags: 0, codepage: 65001 };
    let bytes = [rtf.as_bytes(), &[0]].concat();
    if SHOWN.with_borrow(|s| s.as_ref().map(|s| s.1) != Some(now.1)) {
        crate::theme::child(h); // the scroll bar, light or dark
    }
    send(h, WM_SETREDRAW, 0, 0);
    send(h, EM_GETSCROLLPOS, 0, &raw mut at as isize);
    send(h, EM_SETBKGNDCOLOR, 0, pal().bg as isize);
    send(h, EM_SETTEXTEX, &raw const how as usize, bytes.as_ptr() as isize);
    send(h, EM_SETSCROLLPOS, 0, &raw const at as isize);
    send(h, WM_SETREDRAW, 1, 0);
    unsafe { windows_sys::Win32::Graphics::Gdi::InvalidateRect(h, std::ptr::null(), 1) };
    LINKS.set(links);
    SHOWN.set(Some(now));
}

/// The page goes along when the text is scrolled, by the same share of the whole.
pub(super) fn follow() {
    if pane().is_null() || !open() {
        return;
    }
    let e = edit();
    let lines = send(e, SCI_VISIBLEFROMDOCLINE, send(e, SCI_GETLINECOUNT, 0, 0) as usize, 0) - send(e, SCI_LINESONSCREEN, 0, 0);
    let top = send(e, SCI_GETFIRSTVISIBLELINE, 0, 0);
    let mut s: SCROLLINFO = unsafe { std::mem::zeroed() };
    (s.cbSize, s.fMask) = (size_of::<SCROLLINFO>() as u32, SIF_RANGE | SIF_PAGE);
    if lines <= 0 || unsafe { GetScrollInfo(pane(), SB_VERT, &mut s) } == 0 {
        return;
    }
    let room = (s.nMax - s.nPage as i32).max(0) as i64;
    let at = POINT { x: 0, y: (room * top.min(lines) as i64 / lines as i64) as i32 };
    send(pane(), EM_SETSCROLLPOS, 0, &raw const at as isize);
}

/// Places the pane at `x`, or hides it.
pub(super) fn layout_at(x: i32, top: i32, bottom: i32, cx: i32) {
    if !open() {
        if !pane().is_null() {
            unsafe { ShowWindow(pane(), SW_HIDE) };
            send(pane(), WM_SETTEXT, 0, w("").as_ptr() as isize); // the memory of a page nobody sees
            SHOWN.set(None);
        }
        return;
    }
    if pane().is_null() {
        make();
    }
    place(pane(), x, top, cx - x, bottom - top);
    unsafe { ShowWindow(pane(), SW_SHOWNA) };
    changed(); // tables are as wide as the pane
}

/// A mouse message from the page: letting go over a link opens it.
pub(super) fn mouse(lp: LPARAM) {
    let m = unsafe { &*(lp as *const Filter) };
    let h = pane();
    let mut sel = Range { from: 0, to: 0 };
    send(h, EM_EXGETSEL, 0, &raw mut sel as isize);
    // words being selected are not a click
    if m.msg != WM_LBUTTONUP || sel.from != sel.to {
        return;
    }
    let at = crate::draw::point(m.lparam);
    let at = POINT { x: at.0, y: at.1 };
    let i = send(h, EM_CHARFROMPOS, 0, &raw const at as isize) as i32;
    let mut f: Format = unsafe { std::mem::zeroed() };
    f.size = size_of::<Format>() as u32;
    let letter = Range { from: i, to: i + 1 };
    send(h, EM_EXSETSEL, 0, &raw const letter as isize);
    send(h, EM_GETCHARFORMAT, 1, &raw mut f as isize);
    send(h, EM_EXSETSEL, 0, &raw const sel as isize);
    if f.effects & CFE_UNDERLINE == 0 {
        return;
    }
    let Some(link) = link_of(pal().accent, f.colour).and_then(|n| LINKS.with_borrow(|l| l.get(n).cloned())) else { return };
    match target(&link) {
        To::Web(url) => _ = unsafe { ShellExecuteW(main_h(), w("open").as_ptr(), w(url).as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOW) },
        To::File(name) => {
            // read here, never run: whatever it is, it opens as text
            let file = doc().path.and_then(|p| Some(p.parent()?.join(name.replace("%20", " ")))).filter(|f| f.is_file());
            if let Some(f) = file {
                open_file(f);
            }
        }
        To::Nowhere => {}
    }
}
