//! Two panes side by side. The left one shows a tab's own box; the right one is a second view on the text of any tab
//! (Scintilla shares the document: what is typed in one appears in the other). The tab strip follows the pane in use.
use super::{look, preview, state::*, tabs::highlight};
use crate::{draw, gui::*, sci::{self, msgs::*}};
use std::cell::Cell;
use windows_sys::Win32::Graphics::Gdi::HDC;
use winy_common::style::pal;

thread_local! {
    static LEFT: Cell<isize> = const { Cell::new(0) }; // the tab's box shown left
    static RIGHT: Cell<isize> = const { Cell::new(0) }; // the right box, 0 = one pane
    static RIGHT_OF: Cell<isize> = const { Cell::new(0) }; // the box of the tab whose text the right pane shows
    static ON_RIGHT: Cell<bool> = const { Cell::new(false) };
    static LINE: Cell<(i32, i32, i32)> = const { Cell::new((0, 0, 0)) }; // the border between them: x, top, bottom
}

pub(super) const ID: usize = 3;

pub(super) fn open() -> bool {
    RIGHT.get() != 0
}

/// The right box while it is the one in use.
pub(super) fn focused() -> Option<HWND> {
    (open() && ON_RIGHT.get()).then(|| RIGHT.get() as HWND)
}

fn tab_of(edit: isize) -> Option<usize> {
    DOCS.with_borrow(|d| d.iter().position(|d| d.edit == edit))
}

/// Tab `i` into the pane in use.
pub(super) fn show(i: usize) {
    let docs = DOCS.with_borrow(Clone::clone);
    let Some(d) = docs.get(i) else { return };
    if focused().is_some() {
        return point_right(d.edit);
    }
    LEFT.set(d.edit);
    for d in &docs {
        unsafe { ShowWindow(d.edit as HWND, if d.edit == LEFT.get() { SW_SHOW } else { SW_HIDE }) };
    }
}

fn point_right(of: isize) {
    let r = RIGHT.get() as HWND;
    RIGHT_OF.set(of);
    send(r, SCI_SETDOCPOINTER, 0, send(of as HWND, SCI_GETDOCPOINTER, 0, 0));
    look::adopt(r, look::lang_of(of as HWND));
}

/// After the language or the text of the tab on the right changed.
pub(super) fn mirror() {
    if open() {
        look::adopt(RIGHT.get() as HWND, look::lang_of(RIGHT_OF.get() as HWND));
    }
}

pub(super) fn toggle() {
    if open() {
        close();
        let left = tab_of(LEFT.get()).unwrap_or(0);
        super::tabs::switch(left);
    } else {
        let r = sci::create(main_h(), ID);
        look::prepare(r);
        crate::theme::child(r);
        RIGHT.set(r as isize);
        point_right(doc().edit);
    }
    super::state::layout();
}

fn close() {
    ON_RIGHT.set(false);
    let r = RIGHT.replace(0);
    RIGHT_OF.set(0);
    unsafe { DestroyWindow(r as HWND) };
}

/// A tab was taken off the list and its box is about to go.
pub(super) fn forget(edit: isize) {
    if open() && RIGHT_OF.get() == edit {
        let was = ON_RIGHT.get();
        close();
        if was {
            if let Some(i) = tab_of(LEFT.get()) {
                CUR.set(i);
            }
        }
    }
}

/// The keyboard went into box `e`: its tab becomes the current one.
pub(super) fn focus(e: isize) {
    if !open() {
        return;
    }
    let right = e == RIGHT.get();
    if right == ON_RIGHT.get() && tab_of(if right { RIGHT_OF.get() } else { e }) == Some(CUR.get()) {
        return;
    }
    if let Some(i) = tab_of(if right { RIGHT_OF.get() } else { e }) {
        ON_RIGHT.set(right);
        CUR.set(i);
        highlight();
        titles();
        super::find::refresh();
    }
}

pub(super) fn layout(top: i32, bottom: i32, cx: i32) {
    let mid = if open() || preview::open() { cx / 2 } else { cx };
    for d in DOCS.with_borrow(Clone::clone) {
        place(d.edit as HWND, 0, top, mid, bottom - top);
    }
    if open() {
        place(RIGHT.get() as HWND, mid + 1, top, cx - mid - 1, bottom - top);
    }
    preview::layout_at(mid + 1, top, bottom, cx);
    LINE.set((mid, top, bottom));
}

pub(super) fn paint(dc: HDC) {
    let (x, top, bottom) = LINE.get();
    if open() || preview::open() {
        draw::fill(dc, &RECT { left: x, right: x + 1, top, bottom }, pal().line);
    }
}
