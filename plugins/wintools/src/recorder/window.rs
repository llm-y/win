//! The recorder's window.
use super::{files, parts::*, session::{BARS, Session, WM_ENDED}, texts};
use crate::{draw, gui::*, sheet::*};
use std::cell::{Cell, RefCell};
use std::path::Path;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::Shell::{FO_DELETE, FOF_ALLOWUNDO, SHFILEOPSTRUCTW, SHFileOperationW, ShellExecuteW};
use winy_common::style::{mix, pal};

const TICK: usize = 1;

thread_local! {
    static STATE: RefCell<Recorder> = RefCell::new(Recorder::default());
    static HOT: Cell<Id> = const { Cell::new(Id::None) };
    static DOWN: Cell<Id> = const { Cell::new(Id::None) };
}

fn all(h: HWND) -> Vec<Part<Id>> {
    let (cx, cy) = client(h);
    STATE.with_borrow(|r| parts(r, (cx * 96 / px(96), cy * 96 / px(96))))
}

fn redraw(h: HWND) {
    unsafe { InvalidateRect(h, std::ptr::null(), 0) };
}

fn reload() {
    let list = files::folder().map(|d| files::list(&d)).unwrap_or_default();
    STATE.with_borrow_mut(|r| {
        r.scroll = r.scroll.min(list.len().saturating_sub(1));
        r.list = list;
    });
}

fn paint_window(dc: HDC, h: HWND) {
    paint(dc, h, &all(h), HOT.get());
    let Some((loud, paused)) = STATE.with_borrow(|r| r.now.as_ref().map(|n| (n.loud(), n.paused()))) else { return };
    let (p, r) = (pal(), wave(client(h).0));
    let (ink, middle) = (if paused { p.dim } else { p.accent }, (r.top + r.bottom) / 2);
    for i in 0..BARS {
        let v = (i + loud.len()).checked_sub(BARS).map_or(0, |k| loud[k]) as i32;
        let (x, half) = (r.left + px(i as i32 * 4), ((r.bottom - r.top) * v / 200).max(1));
        draw::fill(dc, &RECT { left: x, top: middle - half, right: x + px(2).max(1), bottom: middle + half }, if v == 0 { mix(p.bg, p.text, 0.25) } else { ink });
    }
}

fn start(h: HWND) {
    let Some(dir) = files::folder() else { return };
    let _ = std::fs::create_dir_all(&dir);
    let mut t = unsafe { std::mem::zeroed() };
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
    let name = format!("{} {}-{:02}-{:02} {:02}.{:02}", texts::recording(), t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute);
    let session = Session::start(h, files::free(&dir, &name));
    STATE.with_borrow_mut(|r| {
        r.note.clear();
        r.now = Some(session);
    });
    unsafe { SetTimer(h, TICK, 50, None) };
}

/// Ends the recording, or takes note that it ended by itself; returns when the file is whole.
fn finish(h: HWND) {
    let Some(session) = STATE.with_borrow_mut(|r| r.now.take()) else { return };
    unsafe { KillTimer(h, TICK) };
    if let Err(e) = session.end() {
        STATE.with_borrow_mut(|r| r.note = texts::failure(&e));
    }
    STATE.with_borrow_mut(|r| r.scroll = 0);
    reload();
    redraw(h);
}

/// Into the Recycle Bin; Windows asks first where it is set to.
fn remove(h: HWND, path: &Path) {
    let mut from = w(&path.to_string_lossy());
    from.push(0); // the list ends with a double NUL
    let mut op: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
    (op.hwnd, op.wFunc, op.pFrom, op.fFlags) = (h, FO_DELETE, from.as_ptr(), FOF_ALLOWUNDO as u16);
    unsafe { SHFileOperationW(&mut op) };
}

fn rename(h: HWND, old: &files::Recording) {
    let Some(name) = prompt(h, texts::name(), &old.name).and_then(|n| files::clean(&n)) else { return };
    if name == old.name {
        return;
    }
    let to = old.path.with_file_name(format!("{name}.m4a"));
    // only the case changes: the same file, not one in the way
    let to = if name.to_lowercase() == old.name.to_lowercase() { to } else { files::free(old.path.parent().unwrap_or(Path::new("")), &name) };
    if let Err(e) = std::fs::rename(&old.path, &to) {
        os_error(h, &old.name, e.raw_os_error().unwrap_or(0) as u32);
    }
}

fn act(h: HWND, id: Id) {
    let of = |i: usize| STATE.with_borrow(|r| r.list.get(i).cloned());
    match id {
        Id::None => return,
        Id::Record => start(h),
        Id::Stop => finish(h),
        Id::Pause => STATE.with_borrow(|r| r.now.iter().for_each(|n| n.toggle_pause())),
        Id::Play(i) => {
            if let (Some(f), Ok(exe)) = (of(i), std::env::current_exe()) {
                winy_common::launch::executable_args(&exe, &["player", &f.path.to_string_lossy()]);
            }
        }
        Id::Rename(i) | Id::Remove(i) => {
            let Some(f) = of(i) else { return };
            if id == Id::Rename(i) { rename(h, &f) } else { remove(h, &f.path) }
            reload();
        }
        Id::Folder => {
            if let Some(dir) = files::folder() {
                let _ = std::fs::create_dir_all(&dir);
                unsafe { ShellExecuteW(h, std::ptr::null(), w(&dir.to_string_lossy()).as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
            }
        }
    }
    redraw(h);
}

pub(super) unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if let Some(r) = unsafe { strip(h).message(msg, wp, lp) } {
        return r;
    }
    let busy = || STATE.with_borrow(|r| r.now.is_some());
    match msg {
        WM_CREATE => reload(),
        WM_SIZE => redraw(h),
        WM_ERASEBKGND => return 1,
        WM_PAINT => draw::paint(h, |dc, _| paint_window(dc, h)),
        WM_TIMER if wp == TICK => redraw(h),
        // it ended by itself: no microphone, or no more room on the disk. A message of an earlier recording finds a running one.
        WM_ENDED if STATE.with_borrow(|r| r.now.as_ref().is_some_and(|n| n.over())) => finish(h),
        WM_ACTIVATE if wp & 0xffff != 0 && !busy() => {
            reload();
            redraw(h);
        }
        WM_KEYDOWN => match wp as u16 {
            VK_RETURN => act(h, if busy() { Id::Stop } else { Id::Record }),
            VK_SPACE => act(h, if busy() { Id::Pause } else { Id::Record }),
            _ => {}
        },
        WM_MOUSEWHEEL => {
            STATE.with_borrow_mut(|r| r.scroll = if (wp >> 16) as i16 > 0 { r.scroll.saturating_sub(1) } else { (r.scroll + 1).min(r.list.len().saturating_sub(1)) });
            redraw(h);
        }
        WM_MOUSEMOVE => {
            draw::track_leave(h);
            let id = hit(&all(h), draw::point(lp));
            if HOT.replace(id) != id {
                redraw(h);
            }
        }
        WM_MOUSELEAVE => {
            HOT.set(Id::None);
            redraw(h);
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => DOWN.set(hit(&all(h), draw::point(lp))),
        WM_LBUTTONUP => {
            let id = hit(&all(h), draw::point(lp));
            if DOWN.replace(Id::None) == id {
                act(h, id);
            }
        }
        // closed or signed out in the middle of it: the file is finished first
        WM_ENDSESSION if wp != 0 => finish(h),
        WM_DESTROY => {
            finish(h);
            unsafe { PostQuitMessage(0) };
        }
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    0
}
