//! Recording what is typed and done, and doing it again.
use super::state::*;
use crate::{gui::*, sci::{self, Note, msgs::*}};
use std::cell::{Cell, RefCell};

#[derive(Clone)]
enum Step {
    /// A message of the text box; the text it came with, if it had one.
    Message(u32, usize, Option<Vec<u8>>, isize),
    /// A command of the menus that the box itself does not record.
    Command(usize),
}

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static PLAYING: Cell<bool> = const { Cell::new(false) };
    static STEPS: RefCell<Vec<Step>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn recording() -> bool {
    ON.get()
}

pub(super) fn toggle() {
    let on = !ON.get();
    if on {
        STEPS.set(Vec::new());
    }
    ON.set(on);
    for d in DOCS.with_borrow(Clone::clone) {
        send(d.edit as HWND, if on { SCI_STARTRECORD } else { SCI_STOPRECORD }, 0, 0);
    }
    status_redraw();
}

/// SCN_MACRORECORD.
pub(super) fn message(n: &Note) {
    if !ON.get() || PLAYING.get() {
        return;
    }
    let msg = n.message as u32;
    let bytes = |len: Option<usize>| {
        let p = n.lparam as *const u8;
        if p.is_null() {
            return Some(Vec::new());
        }
        let len = len.unwrap_or_else(|| unsafe { std::ffi::CStr::from_ptr(p.cast()) }.to_bytes().len());
        Some(unsafe { std::slice::from_raw_parts(p, len) }.to_vec())
    };
    let text = match msg {
        SCI_ADDTEXT | SCI_APPENDTEXT => bytes(Some(n.wparam)),
        SCI_REPLACESEL | SCI_INSERTTEXT | SCI_SEARCHNEXT | SCI_SEARCHPREV => bytes(None),
        _ => None,
    };
    STEPS.with_borrow_mut(|s| s.push(Step::Message(msg, n.wparam, text, n.lparam)));
}

/// A menu command ran while recording.
pub(super) fn command(id: usize) {
    if ON.get() && !PLAYING.get() {
        STEPS.with_borrow_mut(|s| s.push(Step::Command(id)));
    }
}

/// Plays the macro `times` times as one step for Undo; `run` does the menu commands.
pub(super) fn play(times: usize, run: impl Fn(usize)) {
    let steps = STEPS.with_borrow(Clone::clone);
    if ON.get() || steps.is_empty() || PLAYING.get() {
        return;
    }
    PLAYING.set(true);
    let e = edit();
    sci::one_step(e, || {
        for _ in 0..times {
            for s in &steps {
                match s {
                    Step::Message(m, wp, None, lp) => _ = send(e, *m, *wp, *lp),
                    Step::Message(m, wp, Some(b), _) => {
                        let z = [&b[..], &[0]].concat();
                        send(e, *m, *wp, z.as_ptr() as isize);
                    }
                    Step::Command(id) => run(*id),
                }
            }
        }
    });
    PLAYING.set(false);
}
