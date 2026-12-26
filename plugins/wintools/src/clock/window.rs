//! The clock's window: it paints the parts and turns clicks and keys into changes.
use super::{parts::*, state::*, texts};
use crate::{draw, gui::*, sheet::*};
use std::cell::{Cell, RefCell};
use windows_sys::Win32::Graphics::Gdi::*;
use winy_common::{alarm::{self, Entry}, proc};

const TICK: usize = 1;

thread_local! {
    static CLOCK: RefCell<Clock> = RefCell::new(Clock::default());
    static HOT: Cell<Id> = const { Cell::new(Id::None) };
    static DOWN: Cell<Id> = const { Cell::new(Id::None) };
}

fn all(h: HWND) -> Vec<Part<Id>> {
    let (cx, cy) = client(h);
    CLOCK.with_borrow(|c| parts(c, alarm::now(), (cx * 96 / px(96), cy * 96 / px(96))))
}

fn redraw(h: HWND) {
    unsafe { InvalidateRect(h, std::ptr::null(), 0) };
}

/// The stopwatch shows hundredths; the rest changes once a second.
fn pace(h: HWND) {
    let fast = CLOCK.with_borrow(|c| c.page == Page::Stopwatch && c.watch.running());
    unsafe { SetTimer(h, TICK, if fast { 33 } else { 500 }, None) };
}

fn bar_runs() -> bool {
    !proc::pids("topbar.exe").is_empty()
}

fn reload() {
    let (list, alone) = (alarm::load(), !bar_runs());
    CLOCK.with_borrow_mut(|c| (c.list, c.alone) = (list, alone));
}

/// Changes the list as it is on the disk now: the ringing may have changed it since.
fn change(h: HWND, f: impl FnOnce(&mut Vec<Entry>)) {
    let saved = alarm::edit(|mut list| {
        f(&mut list);
        list
    });
    if !saved {
        os_error(h, "alarms.txt", unsafe { GetLastError() });
    }
    reload();
}

fn save_draft(h: HWND) {
    let Some(d) = CLOCK.with_borrow_mut(|c| Some((c.draft.take()?, c.list.clone()))) else { return };
    let (draft, seen) = d;
    change(h, |list| match draft.index.and_then(|i| list.iter().position(|e| *e == seen[i])) {
        Some(i) => list[i] = draft.entry(),
        None => list.push(draft.entry()),
    });
}

fn start_timer(h: HWND, seconds: i64) {
    if seconds > 0 {
        let end = alarm::now().unix + seconds;
        change(h, |list| list.push(Entry::Timer { end, name: long(seconds) }));
    }
}

/// The dial that the keys and the wheel turn.
fn with_dial(f: impl FnOnce(&mut Dial)) -> bool {
    CLOCK.with_borrow_mut(|c| {
        let d = match c.page {
            Page::Alarms => c.draft.as_mut().map(|d| &mut d.dial),
            Page::Timer => c.dial.as_mut(),
            Page::Stopwatch => None,
        };
        d.map(f).is_some()
    })
}

fn act(h: HWND, id: Id) {
    match id {
        Id::None => return,
        Id::Tab(p) => CLOCK.with_borrow_mut(|c| (c.page, c.draft, c.scroll) = (p, None, 0)),
        Id::New => {
            let hour = alarm::now().local.rem_euclid(86_400) as u32 / 3600;
            CLOCK.with_borrow_mut(|c| c.draft = Some(Draft::fresh(hour)));
        }
        Id::Alarm(i) => CLOCK.with_borrow_mut(|c| c.draft = c.list.get(i).and_then(|e| Draft::of(i, e))),
        Id::Switch(i) | Id::Remove(i) => {
            let Some(seen) = CLOCK.with_borrow(|c| c.list.get(i).cloned()) else { return };
            change(h, |list| {
                let Some(at) = list.iter().position(|e| *e == seen) else { return };
                match &mut list[at] {
                    Entry::Alarm { on, .. } if matches!(id, Id::Switch(_)) => *on = !*on,
                    _ => _ = list.remove(at),
                }
            });
            CLOCK.with_borrow_mut(|c| c.scroll = c.scroll.min(c.list.len().saturating_sub(1)));
        }
        Id::Digit(i) => _ = with_dial(|d| d.select(i)),
        Id::Day(i) => CLOCK.with_borrow_mut(|c| if let Some(d) = &mut c.draft { d.days ^= 1 << i }),
        Id::Name => {
            let old = CLOCK.with_borrow(|c| c.draft.as_ref().map(|d| d.name.clone()).unwrap_or_default());
            if let Some(new) = prompt(h, texts::name(), &old) {
                CLOCK.with_borrow_mut(|c| if let Some(d) = &mut c.draft { d.name = new.trim().chars().take(80).collect() });
            }
        }
        Id::Save => save_draft(h),
        Id::Cancel => CLOCK.with_borrow_mut(|c| c.draft = None),
        Id::Preset(m) => start_timer(h, m as i64 * 60),
        Id::StartTimer => {
            let s = CLOCK.with_borrow(|c| c.dial.as_ref().map_or(0, |d| d.value.iter().fold(0, |a, &v| a * 60 + v as i64)));
            start_timer(h, s);
        }
        Id::StartStop => CLOCK.with_borrow_mut(|c| c.watch.toggle()),
        Id::Lap => CLOCK.with_borrow_mut(|c| {
            c.watch.lap_or_reset();
            c.scroll = 0;
        }),
    }
    pace(h);
    redraw(h);
}

fn key(h: HWND, key: u16) -> bool {
    let (page, form) = CLOCK.with_borrow(|c| (c.page, c.draft.is_some()));
    let digit = match key {
        0x30..=0x39 => Some(key - 0x30),
        VK_NUMPAD0..=VK_NUMPAD9 => Some(key - VK_NUMPAD0),
        _ => None,
    };
    let done = match (key, digit) {
        (_, Some(d)) => with_dial(|x| x.digit(d as u32)),
        (VK_UP, _) => with_dial(|d| d.step(1)),
        (VK_DOWN, _) => with_dial(|d| d.step(-1)),
        (VK_LEFT, _) => with_dial(|d| d.select(d.at.saturating_sub(1))),
        (VK_RIGHT, _) => with_dial(|d| d.select(d.at + 1)),
        (VK_TAB, _) => {
            let next = match page { Page::Alarms => Page::Timer, Page::Timer => Page::Stopwatch, Page::Stopwatch => Page::Alarms };
            act(h, Id::Tab(next));
            true
        }
        (VK_ESCAPE, _) if form => {
            act(h, Id::Cancel);
            true
        }
        (VK_RETURN | VK_SPACE, _) => {
            act(h, match page {
                Page::Alarms if form => Id::Save,
                Page::Alarms => Id::New,
                Page::Timer => Id::StartTimer,
                Page::Stopwatch => Id::StartStop,
            });
            true
        }
        _ => false,
    };
    if done {
        redraw(h);
    }
    done
}

fn wheel(h: HWND, wp: WPARAM, lp: LPARAM) {
    let up = (wp >> 16) as i16 > 0;
    let mut p = POINT { x: draw::point(lp).0, y: draw::point(lp).1 };
    unsafe { ScreenToClient(h, &mut p) };
    if let Id::Digit(i) = hit(&all(h), (p.x, p.y)) {
        with_dial(|d| {
            d.select(i);
            d.step(if up { 1 } else { -1 });
        });
    } else {
        CLOCK.with_borrow_mut(|c| {
            let most = match c.page {
                Page::Alarms => c.list.iter().filter(|e| matches!(e, Entry::Alarm { .. })).count(),
                Page::Timer => 0,
                Page::Stopwatch => c.watch.laps.len(),
            };
            c.scroll = if up { c.scroll.saturating_sub(1) } else { (c.scroll + 1).min(most.saturating_sub(1)) };
        });
    }
    redraw(h);
}

/// Without the bar the open window rings itself.
fn tick(h: HWND) {
    let rings = alarm::look();
    if !rings.is_empty() && !bar_runs() {
        if let Ok(exe) = std::env::current_exe() {
            for e in rings {
                winy_common::launch::executable_args(&exe, &["clock", "--ring", &e.line()]);
            }
        }
    }
    let list = alarm::load();
    CLOCK.with_borrow_mut(|c| if c.draft.is_none() { c.list = list });
    redraw(h);
}

pub(super) unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_NCHITTEST {
        let mut p = POINT { x: draw::point(lp).0, y: draw::point(lp).1 };
        unsafe { ScreenToClient(h, &mut p) };
        if hit(&all(h), (p.x, p.y)) != Id::None {
            return HTCLIENT as LRESULT;
        }
    }
    if let Some(r) = unsafe { strip(h).message(msg, wp, lp) } {
        return r;
    }
    match msg {
        WM_CREATE => {
            CLOCK.with_borrow_mut(|c| c.dial = Some(Dial::new(&[0, 5, 0], &[99, 59, 59])));
            reload();
            pace(h);
        }
        WM_SIZE => redraw(h),
        WM_ERASEBKGND => return 1,
        WM_PAINT => draw::paint(h, |dc, _| paint(dc, h, &all(h), HOT.get())),
        WM_TIMER if wp == TICK => {
            if CLOCK.with_borrow(|c| c.page == Page::Stopwatch && c.watch.running()) {
                redraw(h);
                static LAST: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
                let now = alarm::now().unix;
                if LAST.swap(now, std::sync::atomic::Ordering::Relaxed) == now {
                    return 0;
                }
            }
            tick(h);
        }
        WM_KEYDOWN if key(h, wp as u16) => {}
        WM_MOUSEWHEEL => wheel(h, wp, lp),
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
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    0
}
