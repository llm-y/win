//! The menus under the tabs, the small ones of the status line, and the one of the right button.
use super::{codec::Enc, ids::*, keys, lang::LANGS, look, prefs, session, split, state::*, texts};
use crate::{gui::*, sci::msgs::*, theme};
use std::cell::RefCell;
use winy_common::t;

/// 0 = a line between.
const MENU: [&[usize]; 5] = [
    &[NEW, OPEN, REOPEN, RECENT, 0, SAVE, SAVE_AS, SAVE_ALL, RELOAD, 0, COPY_PATH, SHOW_FOLDER, 0, PRINT, 0, CLOSE, EXIT],
    &[UNDO, REDO, 0, CUT, COPY, PASTE, ALL, 0, DUPLICATE, DELETE_LINE, LINE_UP, LINE_DOWN, JOIN, 0, COMMENT, BLOCK, 0, UPPER, LOWER, TITLE, 0, SAME, COLUMN],
    &[FIND, REPLACE, NEXT, PREV, FOLDER, 0, GOTO, BRACE, 0, MARK, MARK_NEXT, MARK_PREV, MARK_CLEAR],
    &[WRAP, NUMBERS, MARKS, GUIDES, SPLIT, PREVIEW, 0, FOLD, UNFOLD, 0, FONT, ZOOM_IN, ZOOM_OUT, ZOOM_0, 0, LANGUAGE, ENCODING, LINE_ENDS, INDENT, 0, SUGGEST, RESTORE],
    &[SORT, SORT_DOWN, SORT_NUMBERS, REVERSE, 0, UNIQUE, NO_EMPTY, TRIM, TO_SPACES, TO_TABS, 0, RECORD, PLAY, PLAY_MANY, 0, COMPARE],
];
const RIGHT_BUTTON: &[usize] = &[UNDO, REDO, 0, CUT, COPY, PASTE, ALL, 0, COMMENT, FIND, MARK];

thread_local!(static BARS: RefCell<Vec<isize>> = const { RefCell::new(Vec::new()) }); // the five menus, then the right button's

fn item(menu: HMENU, id: usize, label: &str, extra: u32) {
    let kind = MF_OWNERDRAW | extra | if id == 0 { MF_SEPARATOR } else { 0 };
    unsafe { AppendMenuW(menu, kind, id, theme::add_menu_label(label) as *const u16) };
}

fn build(ids: &[usize]) -> HMENU {
    let m = unsafe { CreatePopupMenu() };
    for &id in ids {
        let key = keys::label(id);
        item(m, id, &if key.is_empty() { texts::of(id).to_string() } else { format!("{}\t{key}", texts::of(id)) }, 0);
    }
    theme::mark_checkable_menu(m);
    theme::menu_bg(m);
    m
}

/// Once, with the window: Windows measures the items through it.
pub(super) fn create(h: HWND) {
    theme::hook(h);
    BARS.set(MENU.iter().copied().chain([RIGHT_BUTTON]).map(|ids| build(ids) as isize).collect());
}

fn sync(m: HMENU) {
    let p = prefs::get();
    let on = [(WRAP, p.wrap), (NUMBERS, p.numbers), (MARKS, p.marks), (GUIDES, p.guides), (SUGGEST, p.suggest), (SPLIT, split::open()), (PREVIEW, super::preview::open()), (RESTORE, session::enabled()), (RECORD, super::macros::recording())];
    for (id, on) in on {
        unsafe { CheckMenuItem(m, id as u32, MF_BYCOMMAND | if on { MF_CHECKED } else { MF_UNCHECKED }) };
    }
}

fn track(m: HMENU, flags: u32, x: i32, y: i32) {
    theme::menu_bg(m);
    unsafe { TrackPopupMenu(m, TPM_LEFTALIGN | flags, x, y, 0, main_h(), std::ptr::null()) };
}

/// Menu `i` under its button.
pub(super) fn drop(i: usize) {
    let Some(m) = BARS.with_borrow(|b| b.get(i).copied()) else { return };
    let mut r: RECT = unsafe { std::mem::zeroed() };
    unsafe { GetWindowRect(button(MENUS + i), &mut r) };
    sync(m as HMENU);
    track(m as HMENU, TPM_TOPALIGN, r.left, r.bottom + px(2));
}

/// The right button in the text; `at` is on the screen, (-1, -1) = from the keyboard.
pub(super) fn context(at: (i32, i32)) {
    let Some(m) = BARS.with_borrow(|b| b.last().copied()) else { return };
    let at = if at == (-1, -1) { cursor() } else { at };
    track(m as HMENU, TPM_TOPALIGN, at.0, at.1);
}

fn cursor() -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

/// A menu made for once: (command, words, checked). Long ones stand in columns.
fn small(items: &[(usize, String, bool)]) {
    if items.is_empty() {
        return;
    }
    let m = unsafe { CreatePopupMenu() };
    for (i, (id, label, on)) in items.iter().enumerate() {
        let column = if i > 0 && i % 19 == 0 { MF_MENUBARBREAK } else { 0 };
        item(m, *id, label, column | if *on { MF_CHECKED } else { MF_UNCHECKED });
    }
    theme::mark_checkable_menu(m);
    let (x, y) = cursor();
    track(m, TPM_BOTTOMALIGN, x, y);
    unsafe { DestroyMenu(m) };
}

pub(super) fn languages() {
    let now = look::lang_of(edit());
    let items: Vec<_> = LANGS.iter().enumerate().map(|(i, l)| (LANG_0 + i, if i == 0 { plain_text().to_string() } else { l.name.to_string() }, i == now)).collect();
    small(&items);
}

pub(super) fn encodings() {
    let d = doc();
    let mut items: Vec<_> = Enc::ALL.iter().enumerate().map(|(i, e)| (ENC_0 + i, e.name().to_string(), *e == d.enc)).collect();
    if d.path.is_some() {
        let read = t!("Прочитать заново как", "Read again as", ja: "次の文字コードで再読み込み:", pt: "Ler de novo como", zh: "重新读取为", es: "Leer de nuevo como", de: "Neu lesen als", fr: "Relire en", tr: "Şu kodlamayla yeniden oku:", tw: "重新讀取為", uk: "Прочитати знову як", cs: "Načíst znovu jako", ko: "다음으로 다시 읽기:");
        items.push((0, String::new(), false));
        items.push((READ_ANSI, format!("{read} ANSI"), false));
        items.push((READ_UTF8, format!("{read} UTF-8"), false));
    }
    small(&items);
}

pub(super) fn line_ends() {
    let now = send(edit(), SCI_GETEOLMODE, 0, 0) as usize;
    let items = ["Windows (CRLF)", "Mac (CR)", "Unix (LF)"].iter().enumerate().map(|(i, s)| (EOL_0 + i, s.to_string(), i == now)).collect::<Vec<_>>();
    small(&items);
}

pub(super) fn indentation() {
    let p = prefs::get();
    let width = t!("Ширина", "Width", ja: "幅", pt: "Largura", zh: "宽度", es: "Ancho", de: "Breite", fr: "Largeur", tr: "Genişlik", tw: "寬度", uk: "Ширина", cs: "Šířka", ko: "너비");
    let mut items: Vec<_> = [2, 3, 4, 8].map(|n| (TAB_0 + n, format!("{width}: {n}"), n == p.tab)).to_vec();
    items.push((0, String::new(), false));
    items.push((USE_SPACES, t!("Клавиша Tab ставит пробелы", "The Tab key types spaces", ja: "Tab キーで空白を入力", pt: "A tecla Tab insere espaços", zh: "Tab 键输入空格", es: "La tecla Tab escribe espacios", de: "Tab-Taste schreibt Leerzeichen", fr: "La touche Tab insère des espaces", tr: "Tab tuşu boşluk yazar", tw: "Tab 鍵輸入空格", uk: "Клавіша Tab ставить пробіли", cs: "Klávesa Tab píše mezery", ko: "Tab 키로 공백 입력").to_string(), p.spaces));
    small(&items);
}

pub(super) fn recent() {
    let items: Vec<_> = prefs::get().recent.iter().enumerate().map(|(i, p)| (RECENT_0 + i, p.display().to_string(), false)).collect();
    small(&items);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_has_words_and_stands_in_one_place() {
        let mut all: Vec<usize> = MENU.iter().flat_map(|m| m.iter().copied()).filter(|&id| id != 0).collect();
        assert!(all.iter().chain(RIGHT_BUTTON).all(|&id| id == 0 || !texts::of(id).is_empty()));
        all.sort_unstable();
        let n = all.len();
        all.dedup();
        assert_eq!(all.len(), n);
        assert!(prefs::MOST_RECENT <= 30 && all.last() < Some(&ENC_0));
    }
}
