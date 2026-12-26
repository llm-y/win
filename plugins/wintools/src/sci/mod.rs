//! Notepad's text box: Scintilla (`vendor/scintilla`), the editing engine that Notepad++ uses too, linked into this exe.
//! Texts are UTF-8 inside; every position and length here counts bytes.
pub mod msgs;

use crate::gui::*;
use msgs::*;
use std::ffi::c_void;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;

pub const CLASS: &str = "Scintilla";
pub const SCN_CHARADDED: u32 = 2001;
pub const SCN_SAVEPOINTREACHED: u32 = 2002;
pub const SCN_SAVEPOINTLEFT: u32 = 2003;
pub const SCN_UPDATEUI: u32 = 2007;
pub const SCN_MACRORECORD: u32 = 2009;
pub const SCN_ZOOM: u32 = 2018;
/// What `Note::updated` says of an SCN_UPDATEUI.
pub const UPDATE_SELECTION: i32 = 2;
pub const UPDATE_V_SCROLL: i32 = 4;

/// SCNotification, as far as it is read here.
#[repr(C)]
pub struct Note {
    pub hdr: NMHDR,
    pub position: isize,
    pub ch: i32,
    pub modifiers: i32,
    pub modification: i32,
    pub text: *const u8,
    pub length: isize,
    pub lines_added: isize,
    pub message: i32,
    pub wparam: usize,
    pub lparam: isize,
    pub line: isize,
    pub fold_now: i32,
    pub fold_before: i32,
    pub margin: i32,
    pub list: i32,
    pub x: i32,
    pub y: i32,
    pub token: i32,
    pub annotation_lines: isize,
    pub updated: i32,
}

unsafe extern "C" {
    fn Scintilla_RegisterClasses(module: *mut c_void) -> i32;
    fn winy_ready();
    fn winy_lexer(name: *const u8, len: usize) -> *mut c_void;
}

pub fn create(parent: HWND, id: usize) -> HWND {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| unsafe {
        winy_ready();
        Scintilla_RegisterClasses(GetModuleHandleW(std::ptr::null()));
    });
    let e = ctl(parent, CLASS, "", WS_VSCROLL | WS_HSCROLL | WS_CLIPCHILDREN, 0, id);
    send(e, SCI_SETCODEPAGE, 65001, 0);
    e
}

/// Sends text along: `lp` is its first byte, and a nul stands behind the last one.
pub fn with(e: HWND, msg: u32, wp: usize, s: &str) -> isize {
    let mut z = Vec::with_capacity(s.len() + 1);
    z.extend_from_slice(s.as_bytes());
    z.push(0);
    send(e, msg, wp, z.as_ptr() as isize)
}

/// Gives the box the lexer of that name ("" = none: plain text). False = this build has no such lexer.
pub fn set_lexer(e: HWND, name: &str) -> bool {
    let lexer = if name.is_empty() { std::ptr::null_mut() } else { unsafe { winy_lexer(name.as_ptr(), name.len()) } };
    send(e, SCI_SETILEXER, 0, lexer as isize); // the box frees it
    name.is_empty() || !lexer.is_null()
}

pub fn len(e: HWND) -> isize {
    send(e, SCI_GETLENGTH, 0, 0)
}

/// The bytes from `a` to `b`; a cut inside a letter is shown as a replacement character.
pub fn range(e: HWND, a: isize, b: isize) -> String {
    let (a, b) = (a.clamp(0, len(e)), b.clamp(0, len(e)));
    let p = send(e, SCI_GETCHARACTERPOINTER, 0, 0) as *const u8;
    if p.is_null() || a >= b {
        return String::new();
    }
    // the pointer holds until the next message to the box; nothing is sent before the copy is made
    String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(p.add(a as usize), (b - a) as usize) }).into_owned()
}

pub fn text(e: HWND) -> String {
    range(e, 0, len(e))
}

/// New contents, as just loaded: nothing to undo, nothing edited, the line ends as the text has them.
pub fn load(e: HWND, s: &str) {
    send(e, SCI_SETCHANGEHISTORY, 0, 0);
    send(e, SCI_SETUNDOCOLLECTION, 0, 0);
    send(e, SCI_CLEARALL, 0, 0);
    send(e, SCI_APPENDTEXT, s.len(), s.as_ptr() as isize);
    send(e, SCI_SETUNDOCOLLECTION, 1, 0);
    send(e, SCI_EMPTYUNDOBUFFER, 0, 0);
    set_saved(e);
    send(e, SCI_SETCHANGEHISTORY, 3, 0);
    send(e, SCI_SETEOLMODE, eol_of(s) as usize, 0);
    send(e, SCI_GOTOPOS, 0, 0);
}

/// The line ends of a text: 0 = CR LF, 1 = CR, 2 = LF. The first one decides; a text of one line gets Windows' own.
pub fn eol_of(s: &str) -> i32 {
    match s.find(['\r', '\n']) {
        Some(i) if s.as_bytes()[i] == b'\n' => 2,
        Some(i) if s.as_bytes().get(i + 1) != Some(&b'\n') => 1,
        _ => 0,
    }
}

pub fn eol(e: HWND) -> &'static str {
    ["\r\n", "\r", "\n"][send(e, SCI_GETEOLMODE, 0, 0).clamp(0, 2) as usize]
}

/// The main selection, start before end.
pub fn sel(e: HWND) -> (isize, isize) {
    (send(e, SCI_GETSELECTIONSTART, 0, 0), send(e, SCI_GETSELECTIONEND, 0, 0))
}

/// Selects and brings into view, unfolding what hides it.
pub fn select(e: HWND, a: isize, b: isize) {
    for at in [a, b] {
        send(e, SCI_ENSUREVISIBLEENFORCEPOLICY, line_at(e, at) as usize, 0);
    }
    send(e, SCI_SETSEL, a as usize, b);
    send(e, SCI_SCROLLRANGE, b as usize, a);
}

pub fn line_at(e: HWND, at: isize) -> isize {
    send(e, SCI_LINEFROMPOSITION, at as usize, 0)
}

pub fn line_start(e: HWND, line: isize) -> isize {
    send(e, SCI_POSITIONFROMLINE, line as usize, 0)
}

pub fn line_end(e: HWND, line: isize) -> isize {
    send(e, SCI_GETLINEENDPOSITION, line as usize, 0)
}

/// Puts `s` in the place of the bytes from `a` to `b`.
pub fn replace(e: HWND, a: isize, b: isize, s: &str) {
    send(e, SCI_SETTARGETRANGE, a as usize, b);
    send(e, SCI_REPLACETARGET, s.len(), s.as_ptr() as isize);
}

/// Everything `f` does is one step for Undo.
pub fn one_step(e: HWND, f: impl FnOnce()) {
    send(e, SCI_BEGINUNDOACTION, 0, 0);
    f();
    send(e, SCI_ENDUNDOACTION, 0, 0);
}

fn dirty() -> Vec<u16> {
    w("wr-dirty")
}

/// Edited since it was saved: the text itself, or something the text does not show (its encoding, a restored draft).
pub fn modified(e: HWND) -> bool {
    send(e, SCI_GETMODIFY, 0, 0) != 0 || !unsafe { GetPropW(e, dirty().as_ptr()) }.is_null()
}

pub fn set_saved(e: HWND) {
    unsafe { RemovePropW(e, dirty().as_ptr()) };
    send(e, SCI_SETSAVEPOINT, 0, 0);
}

pub fn set_dirty(e: HWND) {
    unsafe { SetPropW(e, dirty().as_ptr(), 1 as HANDLE) };
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The search in folders has a box in a thread of its own.
    #[test]
    fn boxes_in_several_threads_look_up_letter_cases_at_once() {
        let work = || {
            let e = create(HWND_MESSAGE, 1);
            load(e, &"Ж ä Σ ".repeat(200));
            send(e, SCI_SETSEL, 0, len(e));
            send(e, SCI_UPPERCASE, 0, 0);
            assert!(text(e).starts_with("Ж Ä Σ"));
            unsafe { DestroyWindow(e) };
        };
        std::thread::scope(|s| (0..8).for_each(|_| _ = s.spawn(work)));
    }

    #[test]
    fn line_ends_follow_the_first_one() {
        assert_eq!(["", "a", "a\r\nb\n", "a\nb\r\n", "a\rb", "a\r"].map(eol_of), [0, 0, 0, 2, 1, 1]);
    }

    #[test]
    fn a_text_goes_in_and_comes_out_byte_for_byte() {
        let e = create(HWND_MESSAGE, 1);
        assert!(!e.is_null());
        for s in ["", "один\r\ntwo\n三\r", "nul \0 inside"] {
            load(e, s);
            assert_eq!(text(e), s);
            assert!(!modified(e) && send(e, SCI_CANUNDO, 0, 0) == 0);
        }
        load(e, "abc");
        replace(e, 1, 2, "вв");
        assert_eq!((text(e).as_str(), modified(e)), ("aввc", true));
        send(e, SCI_UNDO, 0, 0);
        assert_eq!((text(e).as_str(), modified(e)), ("abc", false));
        set_dirty(e);
        assert!(modified(e));
        set_saved(e);
        assert!(!modified(e));
        unsafe { DestroyWindow(e) };
    }
}
