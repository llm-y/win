use super::codec::{Enc, MAX, decode, encode, nul_preview, write_atomic};
use super::conflict::{Choice, compare_view, external_choice, read_only_view, reload};
use super::session::{clear_session, enabled as session_enabled, persist_session, schedule_save};
use super::same_file::tab_of;
use super::state::*;
use super::{find, lang, look, prefs, split};
use crate::{gui::*, sci};
use std::path::PathBuf;
use windows_sys::Win32::Graphics::Gdi::InvalidateRect;
use winy_common::{t, tf};

thread_local!(static CLOSED: std::cell::RefCell<Vec<PathBuf>> = const { std::cell::RefCell::new(Vec::new()) }); // files of closed tabs, the last one last

pub(super) fn switch(i: usize) {
    CUR.set(i);
    split::show(i);
    highlight();
    titles();
    unsafe { SetFocus(edit()) };
    find::refresh();
    schedule_save();
}

/// The current tab is painted as part of the window below it.
pub(super) fn highlight() {
    for (k, d) in DOCS.with_borrow(Clone::clone).iter().enumerate() {
        unsafe {
            SetPropW(d.tab as HWND, w("wr-active").as_ptr(), (k == CUR.get()) as usize as HANDLE);
            InvalidateRect(d.tab as HWND, std::ptr::null(), 0);
        }
    }
}

pub(super) fn new_tab() {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(200);
    let h = main_h();
    let e = sci::create(h, 1);
    look::prepare(e);
    look::set_lang(e, 0);
    sci::load(e, "");
    crate::theme::child(e);
    // 200..400, then round again: only the button's handle tells the tabs apart
    let id = 200 + NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 200;
    let tab = ctl(h, "BUTTON", "", BS_PUSHBUTTON as u32, 0, id);
    set_kind(tab, KIND_TAB);
    DOCS.with_borrow_mut(|d| d.push(Doc { edit: e as isize, tab: tab as isize, path: None, enc: Enc::Utf8, disk: None, text_id: 0, base_id: 0 }));
    layout();
    switch(DOCS.with_borrow(Vec::len) - 1);
}

/// true = the current text may be thrown away (saved, or the user said so).
pub(super) fn may_discard() -> bool {
    if !modified(&doc()) {
        return true;
    }
    let ask = tf!("Сохранить изменения в «{}»?", "Save changes to '{}'?", tw: "要儲存對「{}」所做的變更嗎？", uk: "Зберегти зміни в «{}»?", es: "¿Guardar los cambios en «{}»?", name(&doc()));
    match msg_box(main_h(), &ask, MB_YESNOCANCEL | MB_ICONQUESTION) {
        IDYES => save(false),
        IDNO => true,
        _ => false,
    }
}

pub(super) fn close_tab() {
    if !may_discard() {
        return;
    }
    if DOCS.with_borrow(Vec::len) == 1 {
        if OWNS_SESSION.get() {
            unsafe { KillTimer(main_h(), SAVE_TIMER) };
            clear_session();
        }
        unsafe { DestroyWindow(main_h()) };
        return;
    }
    let d = DOCS.with_borrow_mut(|d| d.remove(CUR.get()));
    if let Some(p) = &d.path {
        CLOSED.with_borrow_mut(|c| c.push(p.clone()));
    }
    // before the windows go: destroying the focused one sends messages that look the current tab up
    CUR.set(CUR.get().min(DOCS.with_borrow(Vec::len) - 1));
    split::forget(d.edit);
    let cur = CUR.get();
    unsafe {
        DestroyWindow(d.edit as HWND);
        DestroyWindow(d.tab as HWND);
    }
    layout();
    switch(cur);
    unsafe { KillTimer(main_h(), SAVE_TIMER) };
    persist_session();
}

/// Opens the file of the tab closed last.
pub(super) fn reopen() {
    if let Some(p) = CLOSED.with_borrow_mut(Vec::pop) {
        open(p);
    }
}

pub(super) fn save_all() {
    let back = CUR.get();
    for i in 0..DOCS.with_borrow(Vec::len) {
        if modified(&DOCS.with_borrow(|d| d[i].clone())) {
            switch(i);
            if !save(false) {
                return;
            }
        }
    }
    switch(back);
}

pub(super) fn close_all() {
    if OWNS_SESSION.get() && session_enabled() {
        unsafe { KillTimer(main_h(), SAVE_TIMER) };
        if persist_session() {
            unsafe { DestroyWindow(main_h()) };
            return;
        }
    }
    for i in 0..DOCS.with_borrow(Vec::len) {
        if modified(&DOCS.with_borrow(|d| d[i].clone())) {
            switch(i);
            if !may_discard() {
                return;
            }
        }
    }
    unsafe { DestroyWindow(main_h()) };
}

pub(super) fn save(ask: bool) -> bool {
    let main = main_h();
    let mut d = doc();
    let picked = ask || d.path.is_none();
    if picked {
        let initial = d.path.as_ref().map_or(String::new(), |p| p.display().to_string());
        let Some(p) = save_file(main, &initial, "*.txt|*.txt|*.*|*.*|") else { return false };
        d.path = Some(p);
        d.disk = None;
    } else if let Some(p) = d.path.clone() {
        // the file may have changed on disk since it was opened or saved here
        if let Ok(on_disk) = std::fs::read(&p) {
            if d.disk.as_deref() != Some(on_disk.as_slice()) {
                match external_choice(main, &name(&d)) {
                    Choice::Cancel => return false,
                    Choice::Reload => {
                        let ok = reload(&mut d, on_disk);
                        if ok {
                            unsafe { KillTimer(main_h(), SAVE_TIMER) };
                            persist_session();
                        }
                        return ok;
                    }
                    Choice::Compare => {
                        if let Some((old, _)) = decode(&on_disk) {
                            let norm = |s: &str| s.replace("\r\n", "\n").replace('\r', "\n");
                            compare_view(main, &name(&d), &norm(&old), &norm(&sci::text(d.edit as HWND)));
                        } else {
                            info(main, &tf!("{}: это не текстовый файл", "{}: not a text file", tw: "{}: 這不是文字檔案", uk: "{}: це не текстовий файл", es: "{}: no es un archivo de texto", name(&d)));
                        }
                        return false;
                    }
                    Choice::SaveAs => {
                        let initial = p.display().to_string();
                        let Some(np) = save_file(main, &initial, "*.txt|*.txt|*.*|*.*|") else { return false };
                        d.path = Some(np);
                        d.disk = None;
                    }
                }
            }
        }
    }
    let s = sci::text(d.edit as HWND); // its line ends are kept as they are, mixed ones too
    let bytes = match encode(&s, d.enc) {
        Some(b) => b,
        None => {
            if !confirm(main, t!("Часть символов не помещается в кодировку ANSI. Сохранить в UTF-8?", "Some characters do not fit the ANSI code page. Save as UTF-8?", tw: "部分字元無法以 ANSI 編碼儲存。要改存為 UTF-8 嗎？", uk: "Частина символів не вміщується в кодування ANSI. Зберегти в UTF-8?", es: "Algunos caracteres no caben en la página de códigos ANSI. ¿Guardar como UTF-8?")) {
                return false;
            }
            d.enc = Enc::Utf8;
            s.into_bytes()
        }
    };
    let p = d.path.clone().unwrap();
    if let Err(e) = write_atomic(&p, &bytes) {
        info(main, &format!("{}: {e}", p.display()));
        return false;
    }
    d.disk = Some(bytes.into());
    (d.text_id, d.base_id) = (0, 0);
    let e = d.edit as HWND;
    prefs::add_recent(&p);
    if picked && look::lang_of(e) == 0 {
        look::set_lang(e, lang::detect(Some(&p), ""));
        split::mirror();
    }
    DOCS.with_borrow_mut(|all| all[CUR.get()] = d);
    sci::set_saved(e);
    titles();
    unsafe { KillTimer(main_h(), SAVE_TIMER) };
    persist_session();
    true
}

/// Into the current tab when it is new and untouched, else into a new one.
pub(super) fn open(p: PathBuf) {
    let main = main_h();
    if let Some(i) = tab_of(&p) {
        return switch(i);
    }
    let read = std::fs::metadata(&p).and_then(|m| if m.len() > MAX { Err(std::io::Error::other("> 200 MB")) } else { std::fs::read(&p) });
    let bytes = match read {
        Ok(b) => b,
        Err(e) => return info(main, &format!("{}: {e}", p.display())),
    };
    let Some((s, enc)) = decode(&bytes) else {
        if let Some(preview) = nul_preview(&bytes) {
            let file = p.file_name().unwrap_or(p.as_os_str()).to_string_lossy();
            let title = tf!("Только чтение (␀ = NUL) - {file}", "Read-only preview (␀ = NUL) - {file}", tw: "唯讀預覽（␀ = NUL） - {file}", uk: "Лише читання (␀ = NUL) - {file}", es: "Vista previa de solo lectura (␀ = NUL) - {file}");
            return read_only_view(main, &title, &preview, false);
        }
        return info(main, &tf!("{}: это не текстовый файл", "{}: not a text file", tw: "{}: 這不是文字檔案", uk: "{}: це не текстовий файл", es: "{}: no es un archivo de texto", p.display()));
    };
    let d = doc();
    if d.path.is_some() || modified(&d) || sci::len(d.edit as HWND) > 0 {
        new_tab();
    }
    let e = doc().edit as HWND;
    sci::load(e, &s);
    look::set_lang(e, lang::detect(Some(&p), &s));
    split::mirror();
    prefs::add_recent(&p);
    unsafe { KillTimer(main_h(), SAVE_TIMER) };
    DOCS.with_borrow_mut(|all| {
        let d = &mut all[CUR.get()];
        (d.path, d.enc, d.disk, d.text_id, d.base_id) = (Some(p), enc, Some(bytes.into()), 0, 0);
    });
    titles();
    find::refresh();
    persist_session();
}

