//! The few messages of Windows' rich text box (richedit.h) that the preview sends: windows-sys does not have them.
use crate::gui::*;

pub(super) const EM_EXGETSEL: u32 = WM_USER + 52;
pub(super) const EM_EXLIMITTEXT: u32 = WM_USER + 53;
pub(super) const EM_EXSETSEL: u32 = WM_USER + 55;
pub(super) const EM_GETCHARFORMAT: u32 = WM_USER + 58; // wparam 1 = of the selection
pub(super) const EM_SETBKGNDCOLOR: u32 = WM_USER + 67;
pub(super) const EM_SETEVENTMASK: u32 = WM_USER + 69;
pub(super) const EM_SETTEXTEX: u32 = WM_USER + 97;
pub(super) const EM_GETSCROLLPOS: u32 = WM_USER + 221;
pub(super) const EM_SETSCROLLPOS: u32 = WM_USER + 222;
pub(super) const ENM_MOUSEEVENTS: isize = 0x2_0000;
pub(super) const CFE_UNDERLINE: u32 = 4;

#[repr(C)]
pub(super) struct Range {
    pub(super) from: i32,
    pub(super) to: i32,
}

/// SETTEXTEX: replaces everything, `codepage` is the one of the bytes.
#[repr(C)]
pub(super) struct SetText {
    pub(super) flags: u32,
    pub(super) codepage: u32,
}

/// CHARFORMATW.
#[repr(C)]
pub(super) struct Format {
    pub(super) size: u32,
    pub(super) mask: u32,
    pub(super) effects: u32,
    pub(super) height: i32,
    pub(super) offset: i32,
    pub(super) colour: u32,
    pub(super) charset: u8,
    pub(super) pitch: u8,
    pub(super) face: [u16; 32],
}

/// MSGFILTER: richedit.h packs its structures to four bytes, so what it holds is read unaligned.
#[repr(C, packed(4))]
pub(super) struct Filter {
    pub(super) from: [usize; 2],
    pub(super) code: [u32; 2],
    pub(super) msg: u32,
    pub(super) wparam: usize,
    pub(super) lparam: isize,
}

#[cfg(test)]
#[test]
fn sizes_are_those_of_windows() {
    assert_eq!((size_of::<Format>(), size_of::<Filter>(), std::mem::offset_of!(Filter, lparam)), (92, 44, 36));
}
