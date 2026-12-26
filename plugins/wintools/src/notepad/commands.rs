//! What each command number does. The menus, the shortcuts, the status line and macros all come through `run`.
use super::codec::{Enc, ansi_to_string, decode};
use super::lines::Op;
use super::{conflict::compare_view, editing, find, ids::*, lang::LANGS, look, macros, menus, prefs, preview, print::print, session, split, state::*, tabs::*};
use crate::{gui::*, sci::{self, msgs::*}};
use windows_sys::Win32::{
    Graphics::Gdi::*,
    UI::{Controls::Dialogs::*, Shell::ShellExecuteW},
};
use winy_common::{t, tf};

pub(super) fn run(id: usize) {
    if edits(id) {
        // the box records what it is told in its own messages; these are done around it
        macros::command(id);
        return;
    }
    match id {
        NEW => new_tab(),
        OPEN => {
            if let Some(p) = open_file(main_h(), "*.txt|*.txt|*.*|*.*|") {
                open(p);
            }
        }
        REOPEN => reopen(),
        RECENT => menus::recent(),
        SAVE => _ = save(false),
        SAVE_AS => _ = save(true),
        SAVE_ALL => save_all(),
        RELOAD => read_again(None),
        COPY_PATH => copy_path(),
        SHOW_FOLDER => show_folder(),
        PRINT => print(),
        CLOSE => close_tab(),
        EXIT => close_all(),
        NEXT_TAB | PREV_TAB => {
            let n = DOCS.with_borrow(Vec::len);
            switch((CUR.get() + if id == NEXT_TAB { 1 } else { n - 1 }) % n);
        }
        FIND => find::open(false),
        REPLACE => find::open(true),
        NEXT | PREV => find::go(id == NEXT),
        FOLDER => find::ask_folder(),
        GOTO => editing::go_to(),
        WRAP | MARKS | NUMBERS | GUIDES | SUGGEST => switch_pref(id),
        FOLD => _ = send(edit(), SCI_FOLDALL, 4, 0),
        UNFOLD => _ = send(edit(), SCI_FOLDALL, 1, 0),
        SPLIT => split::toggle(),
        PREVIEW => preview::toggle(),
        FONT => choose_font(),
        ZOOM_IN => zoom(Some(1)),
        ZOOM_OUT => zoom(Some(-1)),
        ZOOM_0 => zoom(None),
        LANGUAGE => menus::languages(),
        ENCODING => menus::encodings(),
        LINE_ENDS => menus::line_ends(),
        INDENT => menus::indentation(),
        RESTORE => session::toggle_restore_session(),
        RECORD => macros::toggle(),
        PLAY => macros::play(1, run),
        PLAY_MANY => play_many(),
        COMPARE => compare(),
        _ => picked(id),
    }
}

/// The commands that change the text or move in it, and so belong into a macro. True = it was one.
fn edits(id: usize) -> bool {
    let e = edit();
    let tab = prefs::get().tab;
    match id {
        UNDO => _ = send(e, SCI_UNDO, 0, 0),
        REDO => _ = send(e, SCI_REDO, 0, 0),
        ALL => _ = send(e, SCI_SELECTALL, 0, 0),
        CUT => _ = send(e, WM_CUT, 0, 0),
        COPY => _ = send(e, WM_COPY, 0, 0),
        PASTE => _ = send(e, WM_PASTE, 0, 0),
        DUPLICATE => _ = send(e, SCI_SELECTIONDUPLICATE, 0, 0),
        DELETE_LINE => _ = send(e, SCI_LINEDELETE, 0, 0),
        LINE_UP => _ = send(e, SCI_MOVESELECTEDLINESUP, 0, 0),
        LINE_DOWN => _ = send(e, SCI_MOVESELECTEDLINESDOWN, 0, 0),
        UPPER => _ = send(e, SCI_UPPERCASE, 0, 0),
        LOWER => _ = send(e, SCI_LOWERCASE, 0, 0),
        SAME => {
            send(e, SCI_TARGETWHOLEDOCUMENT, 0, 0);
            send(e, SCI_SETSEARCHFLAGS, 4, 0);
            send(e, SCI_MULTIPLESELECTADDNEXT, 0, 0);
        }
        JOIN => editing::join(),
        COMMENT => editing::comment(false),
        BLOCK => editing::comment(true),
        TITLE => editing::title(),
        COLUMN => editing::column(),
        BRACE => editing::brace(),
        MARK => editing::bookmark(),
        MARK_NEXT => editing::next_bookmark(true),
        MARK_PREV => editing::next_bookmark(false),
        MARK_CLEAR => _ = send(e, SCI_MARKERDELETEALL, look::BOOKMARK, 0),
        SORT => editing::line_op(Op::Sort),
        SORT_DOWN => editing::line_op(Op::SortDown),
        SORT_NUMBERS => editing::line_op(Op::SortNumbers),
        REVERSE => editing::line_op(Op::Reverse),
        UNIQUE => editing::line_op(Op::Unique),
        NO_EMPTY => editing::line_op(Op::NoEmpty),
        TRIM => editing::line_op(Op::Trim),
        TO_SPACES => editing::line_op(Op::ToSpaces(tab)),
        TO_TABS => editing::line_op(Op::ToTabs(tab)),
        _ => return false,
    }
    true
}

/// An entry of one of the small menus.
fn picked(id: usize) {
    let e = edit();
    match id {
        ENC_0..=144 => {
            let enc = Enc::ALL[id - ENC_0];
            if enc != doc().enc {
                DOCS.with_borrow_mut(|d| (d[CUR.get()].enc, d[CUR.get()].text_id) = (enc, 0));
                sci::set_dirty(doc().edit as HWND);
                titles();
                session::schedule_save();
            }
        }
        READ_ANSI => read_again(Some(Enc::Ansi)),
        READ_UTF8 => read_again(Some(Enc::Utf8)),
        EOL_0..=152 => {
            send(e, SCI_CONVERTEOLS, id - EOL_0, 0);
            send(e, SCI_SETEOLMODE, id - EOL_0, 0);
            status_redraw();
        }
        USE_SPACES => {
            prefs::change(|p| p.spaces = !p.spaces);
            relook();
        }
        TAB_0..=168 => {
            prefs::change(|p| p.tab = (id - TAB_0).max(1));
            relook();
        }
        RECENT_0..=199 => {
            if let Some(p) = prefs::get().recent.get(id - RECENT_0) {
                open(p.clone());
            }
        }
        LANG_0.. if id - LANG_0 < LANGS.len() => {
            look::set_lang(doc().edit as HWND, id - LANG_0);
            split::mirror();
            status_redraw();
        }
        _ => {}
    }
}

/// The settings changed: every box takes them.
fn relook() {
    for d in DOCS.with_borrow(Clone::clone) {
        look::apply(d.edit as HWND);
    }
    split::mirror();
    status_redraw();
}

fn switch_pref(id: usize) {
    prefs::change(|p| {
        let v = match id {
            WRAP => &mut p.wrap,
            MARKS => &mut p.marks,
            NUMBERS => &mut p.numbers,
            GUIDES => &mut p.guides,
            _ => &mut p.suggest,
        };
        *v = !*v;
    });
    relook();
}

/// One step bigger or smaller; None = as the font is. The box tells back, and the others follow (`zoomed`).
fn zoom(step: Option<i32>) {
    let to = step.map_or(0, |s| (ZOOM.get() + s).clamp(-8, 40));
    send(edit(), SCI_SETZOOM, to as usize, 0);
}

pub(super) fn zoomed(e: HWND) {
    let now = send(e, SCI_GETZOOM, 0, 0) as i32;
    look::number_width(e);
    if now != ZOOM.replace(now) {
        for d in DOCS.with_borrow(Clone::clone) {
            send(d.edit as HWND, SCI_SETZOOM, now as usize, 0);
        }
        split::mirror();
        status_redraw();
    }
}

fn choose_font() {
    let p = prefs::get();
    let mut lf: LOGFONTW = unsafe { std::mem::zeroed() };
    lf.lfHeight = -px(p.size as i32 * 96 / 7200);
    (lf.lfWeight, lf.lfItalic) = (if p.bold { 700 } else { 400 }, p.italic as u8);
    for (to, c) in lf.lfFaceName[..31].iter_mut().zip(p.face.encode_utf16()) {
        *to = c;
    }
    let mut c: CHOOSEFONTW = unsafe { std::mem::zeroed() };
    c.lStructSize = size_of::<CHOOSEFONTW>() as u32;
    c.hwndOwner = main_h();
    c.lpLogFont = &mut lf;
    c.Flags = CF_SCREENFONTS | CF_INITTOLOGFONTSTRUCT;
    if unsafe { ChooseFontW(&mut c) } != 0 {
        prefs::change(|p| {
            p.face = from_w(&lf.lfFaceName);
            p.size = (c.iPointSize.max(40) * 10) as u32;
            (p.bold, p.italic) = (lf.lfWeight >= 600, lf.lfItalic != 0);
        });
        relook();
    }
}

fn play_many() {
    let ask = t!("Сколько раз?", "How many times?", ja: "何回?", pt: "Quantas vezes?", zh: "多少次？", es: "¿Cuántas veces?", de: "Wie oft?", fr: "Combien de fois ?", tr: "Kaç kez?", tw: "多少次？", uk: "Скільки разів?", cs: "Kolikrát?", ko: "몇 번?");
    if let Some(n) = prompt(main_h(), ask, "10").and_then(|s| s.trim().parse::<usize>().ok()) {
        macros::play(n.min(10_000), run);
    }
}

/// The file once more, in its own encoding or in the one told.
fn read_again(enc: Option<Enc>) {
    let mut d = doc();
    let Some(p) = d.path.clone() else { return };
    if modified(&d) && !confirm(main_h(), t!("Несохранённые правки пропадут. Загрузить заново?", "Unsaved edits will be lost. Load again?", ja: "保存していない編集は失われます。再読み込みしますか?", pt: "As edições não salvas serão perdidas. Recarregar?", zh: "未保存的修改将丢失。重新加载？", es: "Se perderán los cambios sin guardar. ¿Recargar?", de: "Nicht gespeicherte Änderungen gehen verloren. Neu laden?", fr: "Les modifications non enregistrées seront perdues. Recharger ?", tr: "Kaydedilmemiş değişiklikler kaybolacak. Yeniden yüklensin mi?", tw: "未儲存的修改將會遺失。要重新載入嗎？", uk: "Незбережені зміни зникнуть. Завантажити знову?", cs: "Neuložené úpravy se ztratí. Načíst znovu?", ko: "저장하지 않은 편집 내용이 사라집니다. 다시 읽을까요?")) {
        return;
    }
    let bytes = match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) => return info(main_h(), &format!("{}: {e}", p.display())),
    };
    let text = match enc {
        None => decode(&bytes),
        Some(Enc::Ansi) => Some((ansi_to_string(&bytes), Enc::Ansi)),
        Some(_) => Some((String::from_utf8_lossy(&bytes).into_owned(), Enc::Utf8)),
    };
    super::conflict::put_in(&mut d, text, bytes);
}

fn copy_path() {
    if let Some(p) = doc().path {
        let s = p.display().to_string();
        sci::with(edit(), 2420 /* SCI_COPYTEXT */, s.len(), &s);
    }
}

fn show_folder() {
    let Some(p) = doc().path else { return };
    // the shell's own way to a file: its folder opens with the file selected, in the file manager set as the default
    let args = w(&format!("/select,\"{}\"", p.display()));
    unsafe { ShellExecuteW(main_h(), std::ptr::null(), w("explorer.exe").as_ptr(), args.as_ptr(), std::ptr::null(), SW_SHOW) };
}

/// The current text against any file, line by line.
fn compare() {
    let Some(p) = open_file(main_h(), "*.*|*.*|") else { return };
    let Some((other, _)) = std::fs::read(&p).ok().and_then(|b| decode(&b)) else {
        return info(main_h(), &tf!("{}: это не текстовый файл", "{}: not a text file", ja: "{}: テキストファイルではありません", pt: "{}: não é um arquivo de texto", zh: "{}：不是文本文件", es: "{}: no es un archivo de texto", de: "{}: keine Textdatei", fr: "{} : pas un fichier texte", tr: "{}: metin dosyası değil", tw: "{}：不是文字檔", uk: "{}: це не текстовий файл", cs: "{}: není textový soubor", ko: "{}: 텍스트 파일이 아님", p.display()));
    };
    let flat = |s: &str| s.replace("\r\n", "\n").replace('\r', "\n");
    compare_view(main_h(), &name(&doc()), &flat(&other), &flat(&sci::text(edit())));
}
