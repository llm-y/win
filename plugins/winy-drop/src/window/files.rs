//! Windows' own file dialog and folders.
use super::wide;
use std::{mem::zeroed, os::windows::ffi::OsStringExt, path::PathBuf, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::HWND,
    System::Com::CoTaskMemFree,
    UI::{Controls::Dialogs::*, Shell::*},
};

fn path(units: &[u16]) -> PathBuf {
    std::ffi::OsString::from_wide(units).into()
}

/// The files the person chooses, none if they change their mind.
pub(super) fn choose(owner: HWND) -> Vec<PathBuf> {
    let mut buf = vec![0u16; 64 * 1024];
    let title = wide(super::texts::choose());
    unsafe {
        let mut o: OPENFILENAMEW = zeroed();
        o.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        o.hwndOwner = owner;
        o.lpstrFile = buf.as_mut_ptr();
        o.nMaxFile = buf.len() as u32;
        o.lpstrTitle = title.as_ptr();
        o.Flags = OFN_ALLOWMULTISELECT | OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;
        if GetOpenFileNameW(&mut o) == 0 {
            return Vec::new();
        }
    }
    // one file: its path. Several: the folder, then each name, a NUL after every one
    let parts: Vec<PathBuf> = buf.split(|&c| c == 0).take_while(|p| !p.is_empty()).map(path).collect();
    match &parts[..] {
        [dir, names @ ..] if !names.is_empty() => names.iter().map(|n| dir.join(n)).collect(),
        one => one.to_vec(),
    }
}

/// What was dropped on the window.
pub(super) unsafe fn dropped(drop: HDROP) -> Vec<PathBuf> {
    let n = DragQueryFileW(drop, u32::MAX, null_mut(), 0);
    let list = (0..n).map(|i| {
        let mut b = vec![0u16; DragQueryFileW(drop, i, null_mut(), 0) as usize + 1];
        let len = DragQueryFileW(drop, i, b.as_mut_ptr(), b.len() as u32) as usize;
        path(&b[..len])
    }).collect();
    DragFinish(drop);
    list
}

pub(super) fn downloads() -> PathBuf {
    unsafe {
        let mut p = null_mut();
        let ok = SHGetKnownFolderPath(&FOLDERID_Downloads, 0, null_mut(), &mut p) == 0 && !p.is_null();
        let found = ok.then(|| path(std::slice::from_raw_parts(p, (0..).take_while(|&i| *p.add(i) != 0).count())));
        CoTaskMemFree(p.cast());
        found.unwrap_or_else(|| PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join("Downloads"))
    }
}
