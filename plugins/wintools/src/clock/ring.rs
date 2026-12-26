//! What rings: a small window over all others with the time and the sound, until somebody answers or two minutes have passed.
use super::{state::Page, texts};
use crate::{draw, gui::*, theme};
use std::cell::{Cell, RefCell};
use windows_sys::Win32::{
    Graphics::Gdi::*,
    Media::Audio::{PlaySoundW, SND_ASYNC, SND_FILENAME, SND_LOOP, SND_NODEFAULT},
    System::Diagnostics::Debug::MessageBeep,
};
use winy_common::{alarm::{self, Entry}, style::{mix, pal}};

const SIZE: (i32, i32) = (380, 210);
const BEEP: usize = 1;
const END: usize = 2;
const PATIENCE_MS: u32 = 2 * 60 * 1000;

thread_local! {
    static WORDS: RefCell<(String, String)> = const { RefCell::new((String::new(), String::new())) };
    static HOT: Cell<usize> = const { Cell::new(0) };
}

/// The two buttons: 1 = five more minutes, 2 = stop.
fn buttons() -> [RECT; 2] {
    [0, 1].map(|i| RECT { left: px(20 + i * 174), top: px(154), right: px(20 + i * 174 + 166), bottom: px(190) })
}

fn hit(at: (i32, i32)) -> usize {
    buttons().iter().position(|r| draw::inside(r, at)).map_or(0, |i| i + 1)
}

/// The alarm sound of Windows, over and over. Without it (some editions have none) the plain beep, once a second.
fn sound(h: HWND) {
    let file = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join(r"Media\Alarm01.wav");
    let plays = file.is_file() && unsafe { PlaySoundW(w(&file.to_string_lossy()).as_ptr(), std::ptr::null_mut(), SND_FILENAME | SND_ASYNC | SND_LOOP | SND_NODEFAULT) } != 0;
    if !plays {
        unsafe { SetTimer(h, BEEP, 1000, None) };
    }
}

pub(super) fn run(e: &Entry) {
    // first of all: whatever happens to this window, the same thing does not ring again
    alarm::edit(|list| alarm::after(list, e));
    let (head, name) = match e {
        Entry::Alarm { minute, name, .. } => (format!("{:02}:{:02}", minute / 60, minute % 60), if name.is_empty() { texts::page(Page::Alarms).to_string() } else { name.clone() }),
        Entry::Timer { name, .. } => (texts::page(Page::Timer).to_string(), name.clone()),
    };
    WORDS.set((head, name));
    let h = window("wintools-ring", "Winy", SIZE.0, SIZE.1, proc, WS_POPUP, WS_EX_TOPMOST | WS_EX_TOOLWINDOW);
    unsafe { SetTimer(h, END, PATIENCE_MS, None) };
    sound(h);
    crate::gui::run(h, &[(false, VK_ESCAPE, 2), (false, VK_RETURN, 2), (false, VK_SPACE, 2)]);
    unsafe { PlaySoundW(std::ptr::null(), std::ptr::null_mut(), 0) };
}

fn answer(h: HWND, id: usize) {
    if id == 1 {
        let name = WORDS.with_borrow(|w| w.1.clone());
        alarm::edit(|mut list| {
            list.push(Entry::Timer { end: alarm::now().unix + 5 * 60, name });
            list
        });
    }
    if id != 0 {
        unsafe { DestroyWindow(h) };
    }
}

fn paint(dc: HDC, r: RECT) {
    let p = pal();
    let back = draw::card();
    draw::fill(dc, &r, p.accent);
    draw::fill(dc, &RECT { left: 1, top: 1, right: r.right - 1, bottom: r.bottom - 1 }, back);
    let how = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS;
    WORDS.with_borrow(|(head, name)| {
        draw::text(dc, head, RECT { left: px(16), top: px(20), right: r.right - px(16), bottom: px(96) }, p.text, &draw::Font::new(theme::ui_face(), 34, 400), how);
        draw::text(dc, name, RECT { left: px(16), top: px(100), right: r.right - px(16), bottom: px(130) }, p.dim, &draw::Font::new(theme::ui_face(), 11, 400), how);
    });
    let f = draw::Font::new(theme::ui_face(), 10, 600);
    for (i, b) in buttons().iter().enumerate() {
        let (fill, ink) = if i == 1 { (p.accent, draw::on(p.accent)) } else { (mix(back, p.text, 0.08), p.text) };
        let fill = if HOT.get() == i + 1 { mix(fill, ink, 0.14) } else { fill };
        draw::round(dc, b, px(10), fill, None);
        draw::text(dc, if i == 1 { texts::stop() } else { texts::snooze() }, *b, ink, &f, how);
    }
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => return 1,
        WM_PAINT => draw::paint(h, paint),
        WM_TIMER if wp == BEEP => _ = unsafe { MessageBeep(MB_ICONEXCLAMATION) },
        WM_TIMER if wp == END => answer(h, 2),
        WM_COMMAND => answer(h, wp & 0xffff),
        WM_MOUSEMOVE => {
            draw::track_leave(h);
            let id = hit(draw::point(lp));
            if HOT.replace(id) != id {
                unsafe { InvalidateRect(h, std::ptr::null(), 0) };
            }
        }
        WM_MOUSELEAVE => {
            HOT.set(0);
            unsafe { InvalidateRect(h, std::ptr::null(), 0) };
        }
        WM_LBUTTONUP => answer(h, hit(draw::point(lp))),
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        _ => return unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
    0
}
