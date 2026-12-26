//! Notepad's window: what it does with each message.
use super::{chrome, commands, editing, find, look, macros, menus, preview, split, store, texts};
use super::same_file::{WM_SHOW_ME, open_request};
use super::session::{enabled as session_enabled, on_session_sync, persist_session, schedule_save};
use super::state::*;
use super::tabs::{close_all, close_tab, new_tab, open, switch};
use crate::{draw, gui::*, sci::{Note, SCN_CHARADDED, SCN_MACRORECORD, SCN_SAVEPOINTLEFT, SCN_SAVEPOINTREACHED, SCN_UPDATEUI, SCN_ZOOM}};
use std::path::PathBuf;
use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
use windows_sys::Win32::UI::Shell::{DragAcceptFiles, DragFinish, DragQueryFileW, HDROP};

const SCEN_SETFOCUS: u32 = 512;

fn create(h: HWND) {
    MAIN_H.set(h as isize);
    set_kind(ctl(h, "BUTTON", "+", BS_PUSHBUTTON as u32, 0, PLUS), KIND_FLAT_STRIP);
    unsafe { SetPropW(h, w("wr-strip").as_ptr(), 1 as HANDLE) };
    menus::create(h);
    for (i, name) in texts::menus().into_iter().enumerate() {
        set_kind(ctl(h, "BUTTON", name, BS_PUSHBUTTON as u32, 0, MENUS + i), KIND_FLAT);
    }
    unsafe { DragAcceptFiles(h, 1) };
}

/// A word from a control: the text boxes, the find bar, the tabs and buttons.
fn control(id: usize, code: u32, from: isize) {
    match (code, id) {
        // the text of a tab changed (the right pane has the number 3 and would say the same again)
        (EN_CHANGE, 1) => {
            DOCS.with_borrow_mut(|all| if let Some(d) = all.iter_mut().find(|d| d.edit == from) { d.text_id = 0; });
            look::number_width(from as HWND);
            titles();
            schedule_save();
            find::refresh();
        }
        (EN_CHANGE, _) => _ = find::edited(id),
        (SCEN_SETFOCUS, 1 | split::ID) => split::focus(from),
        (BN_CLICKED, PLUS) => new_tab(),
        (BN_CLICKED, MENUS..=95) => {
            unsafe { SetFocus(edit()) }; // not on the button: what is typed after the menu goes into the text
            menus::drop(id - MENUS);
        }
        (BN_CLICKED, 96..=139) => {
            find::command(id);
            if unsafe { GetFocus() } == from as HWND {
                find::focus();
            }
        }
        (BN_CLICKED, _) => {
            let Some(i) = DOCS.with_borrow(|d| d.iter().position(|d| d.tab == from)) else { return };
            // the cross at the tab's right end closes it
            let mut at = POINT { x: 0, y: 0 };
            unsafe {
                GetCursorPos(&mut at);
                ScreenToClient(from as HWND, &mut at);
            }
            switch(i);
            if at.x > client(from as HWND).0 - px(30) {
                close_tab();
            }
        }
        _ => {}
    }
}

fn notice(lp: LPARAM) {
    let hdr = unsafe { &*(lp as *const NMHDR) };
    if hdr.idFrom == find::LIST {
        if hdr.code == NM_DBLCLK {
            find::activate();
        }
        return;
    }
    if hdr.idFrom == preview::ID {
        return preview::mouse(lp);
    }
    if hdr.idFrom != 1 && hdr.idFrom != split::ID {
        return;
    }
    let (e, n) = (hdr.hwndFrom, unsafe { &*(lp as *const Note) });
    match hdr.code {
        SCN_UPDATEUI => {
            editing::moved(e, n.updated);
            if n.updated & crate::sci::UPDATE_V_SCROLL != 0 && e == edit() {
                preview::follow();
            }
            if e == edit() {
                status_redraw();
            }
        }
        SCN_CHARADDED => editing::typed(e, n.ch),
        SCN_MACRORECORD => macros::message(n),
        SCN_ZOOM => commands::zoomed(e),
        SCN_SAVEPOINTREACHED | SCN_SAVEPOINTLEFT if DOCS.with_borrow(|d| CUR.get() < d.len()) => titles(),
        _ => {}
    }
}

fn dropped(drop: HDROP) {
    let mut b = vec![0u16; 32768];
    let count = unsafe { DragQueryFileW(drop, u32::MAX, std::ptr::null_mut(), 0) };
    let files: Vec<PathBuf> = (0..count)
        .filter_map(|i| (unsafe { DragQueryFileW(drop, i, b.as_mut_ptr(), b.len() as u32) } > 0).then(|| from_w(&b).into()))
        .collect();
    unsafe { DragFinish(drop) };
    files.into_iter().for_each(open);
}

pub(super) unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if let Some(r) = unsafe { chrome::strip(h).message(msg, wp, lp) } {
        return r;
    }
    match msg {
        WM_CREATE => create(h),
        WM_SIZE => layout(),
        WM_PAINT => paint(h),
        WM_NOTIFY => notice(lp),
        WM_SETFOCUS if DOCS.with_borrow(|d| !d.is_empty()) => {
            unsafe { SetFocus(edit()) };
        }
        WM_COMMAND if lp != 0 => control(wp & 0xffff, (wp >> 16) as u32, lp),
        WM_COMMAND => commands::run(wp & 0xffff),
        WM_LBUTTONUP => {
            if let Some(id) = status_hit(draw::point(lp)) {
                commands::run(id);
            }
        }
        WM_CONTEXTMENU if wp as HWND == edit() => menus::context(draw::point(lp)),
        WM_COPYDATA => return open_request(h, lp),
        WM_SHOW_ME => winy_common::fg::force_restore(h),
        WM_SESSION_SYNC => on_session_sync(wp != 0),
        find::WM_FOUND => find::finished(wp),
        WM_DROPFILES => dropped(wp as HDROP),
        WM_TIMER if wp == SAVE_TIMER => {
            unsafe { KillTimer(h, SAVE_TIMER) };
            persist_session();
        }
        WM_TIMER if wp == find::TIMER => find::timer(),
        WM_TIMER if wp == preview::TIMER => preview::refresh(),
        WM_TIMER if wp == store::TIMER => store::ask(h),
        store::WM_REMOVED => store::finished(wp != 0),
        WM_CLOSE => close_all(),
        WM_QUERYENDSESSION => {
            if OWNS_SESSION.get() && session_enabled() {
                unsafe { KillTimer(h, SAVE_TIMER) };
                if persist_session() {
                    return 1;
                }
            }
            return DOCS.with_borrow(|d| d.clone()).iter().all(|d| !modified(d)) as LRESULT;
        }
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    0
}
