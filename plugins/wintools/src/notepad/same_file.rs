//! One file, one tab: how paths are compared, and how a second Notepad hands its file to the window that has it open.
use super::state::*;
use super::tabs::switch;
use crate::gui::*;
use std::path::Path;

/// A path as it is compared: Windows file names ignore case, and `/`, `\\?\` and a trailing slash change nothing.
pub(super) fn norm_key(s: &str) -> String {
    let s = s.replace('/', "\\");
    let s = match s.strip_prefix("\\\\?\\UNC\\") {
        Some(rest) => format!("\\\\{rest}"),
        None => s.strip_prefix("\\\\?\\").unwrap_or(&s).to_string(),
    };
    s.trim_end_matches('\\').to_lowercase()
}

/// Made absolute (and spelled as the disk spells it, when the file exists) before it is compared.
pub(super) fn same_key(p: &Path) -> String {
    norm_key(&std::fs::canonicalize(p).or_else(|_| std::path::absolute(p)).unwrap_or_else(|_| p.to_path_buf()).to_string_lossy())
}

/// The tab of this window that has `p` open.
pub(super) fn tab_of(p: &Path) -> Option<usize> {
    let key = same_key(p);
    DOCS.with_borrow(|d| d.iter().position(|d| d.path.as_deref().is_some_and(|q| same_key(q) == key)))
}

/// WM_COPYDATA's dwData: "open this file" from a notepad that was just started (#685).
pub(super) const OPEN_MAGIC: usize = 0x5752_4E50;
pub(super) const WM_SHOW_ME: u32 = WM_APP + 21; // posted to ourselves: come to the front after the sender got its answer

/// Another notepad window asks whether `p` is open here: switch to its tab and come forward (1), or say no (0).
pub(super) fn open_request(h: HWND, lp: LPARAM) -> LRESULT {
    let c = unsafe { &*(lp as *const windows_sys::Win32::System::DataExchange::COPYDATASTRUCT) };
    if c.dwData != OPEN_MAGIC || c.lpData.is_null() {
        return 0;
    }
    // a modal box ("Save changes?") is up: switching tabs under it would make its answer act on another tab
    if unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled(h) } == 0 {
        return 0;
    }
    let bytes = unsafe { std::slice::from_raw_parts(c.lpData as *const u8, c.cbData as usize) };
    let u: Vec<u16> = bytes.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
    let Some(i) = tab_of(Path::new(&from_w(&u))) else { return 0 };
    switch(i);
    unsafe { PostMessageW(h, WM_SHOW_ME, 0, 0) };
    1
}

/// Asks the running notepad windows whether one has `p` open (in any tab). true = it does and has come forward.
pub(super) fn hand_over(p: &Path) -> bool {
    use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
    let text = w(&std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf()).to_string_lossy());
    let class = w("wintools-notepad");
    let mut prev: HWND = std::ptr::null_mut();
    loop {
        unsafe {
            prev = FindWindowExW(std::ptr::null_mut(), prev, class.as_ptr(), std::ptr::null());
            if prev.is_null() {
                return false;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(prev, &mut pid);
            AllowSetForegroundWindow(pid);
            let c = COPYDATASTRUCT { dwData: OPEN_MAGIC, cbData: (text.len() * 2) as u32, lpData: text.as_ptr() as *mut _ };
            let mut r = 0usize;
            if SendMessageTimeoutW(prev, WM_COPYDATA, 0, &c as *const _ as isize, SMTO_ABORTIFHUNG, 2000, &mut r) != 0 && r == 1 {
                return true;
            }
        }
    }
}
