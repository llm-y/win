//! The list of found places, between the text and the status line.
use super::super::state::*;
use crate::{draw::{self, Font}, gui::*, sci, theme};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use windows_sys::Win32::Graphics::Gdi::*;
use winy_common::{style::pal, t, tf};

pub(in super::super) const LIST: usize = 130;
pub(super) const CLOSE: usize = 131;
const HEAD: i32 = 30;
const HEIGHT: i32 = 210;

/// One found place: in a tab (`edit`) or in a file of a folder (`path`).
pub(super) struct Hit {
    pub(super) file: String,
    pub(super) line: isize,
    pub(super) text: String,
    pub(super) at: (isize, isize),
    pub(super) path: Option<PathBuf>,
    pub(super) edit: isize,
}

impl Hit {
    /// Reads the line of the match out of the box `e`.
    pub(super) fn new(e: HWND, at: (isize, isize), file: String, path: Option<PathBuf>, edit: isize) -> Hit {
        let line = sci::line_at(e, at.0);
        let from = sci::line_start(e, line);
        // a very long line is shown around the match
        let a = if at.0 - from > 200 { at.0 - 100 } else { from };
        let text = sci::range(e, a, sci::line_end(e, line).min(a + 400));
        Hit { file, line: line + 1, text: text.trim().replace('\t', " "), at, path, edit }
    }
}

thread_local! {
    static HITS: RefCell<Vec<Hit>> = const { RefCell::new(Vec::new()) };
    static OPEN: Cell<bool> = const { Cell::new(false) };
    static SAYS: RefCell<String> = const { RefCell::new(String::new()) };
    static TOP: Cell<i32> = const { Cell::new(0) };
}

/// Opens the panel with a word in its head and no places yet.
pub(super) fn wait(says: String) {
    show(Vec::new(), 0);
    SAYS.set(says);
    unsafe { InvalidateRect(main_h(), std::ptr::null(), 0) };
}

pub(super) fn show(hits: Vec<Hit>, files: usize) {
    let h = main_h();
    if button(LIST).is_null() {
        let l = list(h, LIST, &[
            (t!("Файл", "File", ja: "ファイル", pt: "Arquivo", zh: "文件", es: "Archivo", de: "Datei", fr: "Fichier", tr: "Dosya", tw: "檔案", uk: "Файл", cs: "Soubor", ko: "파일"), 200),
            (t!("Строка", "Line", ja: "行", pt: "Linha", zh: "行", es: "Línea", de: "Zeile", fr: "Ligne", tr: "Satır", tw: "行", uk: "Рядок", cs: "Řádek", ko: "줄"), 64),
            (t!("Текст", "Text", ja: "テキスト", pt: "Texto", zh: "文本", es: "Texto", de: "Text", fr: "Texte", tr: "Metin", tw: "文字", uk: "Текст", cs: "Text", ko: "텍스트"), 700),
        ]);
        theme::child(l);
        set_kind(ctl(h, "BUTTON", "×", BS_PUSHBUTTON as u32, 0, CLOSE), KIND_FLAT);
    }
    let l = button(LIST);
    let n = hits.len();
    SAYS.set(tf!("Найдено: {n}, файлов: {files}", "{n} found, files: {files}", ja: "{files} ファイルで {n} 件", pt: "{n} encontrados em {files} arquivos", zh: "在 {files} 个文件中找到 {n} 处", es: "{n} encontrados en {files} archivos", de: "{n} Treffer in {files} Dateien", fr: "{n} résultats dans {files} fichiers", tr: "{files} dosyada {n} sonuç", tw: "在 {files} 個檔案中找到 {n} 處", uk: "Знайдено: {n}, файлів: {files}", cs: "Nalezeno {n} v {files} souborech", ko: "파일 {files}개에서 {n}개 찾음"));
    send(l, WM_SETREDRAW, 0, 0);
    clear(l);
    for x in &hits {
        row(l, &[&x.file, &x.line.to_string(), &x.text]);
    }
    send(l, WM_SETREDRAW, 1, 0);
    HITS.set(hits);
    OPEN.set(true);
    layout_all();
}

fn layout_all() {
    super::super::state::layout();
}

pub(super) fn close() -> bool {
    if !OPEN.replace(false) {
        return false;
    }
    super::folder::stop();
    clear(button(LIST));
    HITS.set(Vec::new());
    layout_all();
    unsafe { SetFocus(edit()) };
    true
}

/// Opens the place chosen in the list.
pub(in super::super) fn activate() {
    let Some(i) = selected(button(LIST)) else { return };
    let hit = HITS.with_borrow(|v| v.get(i).map(|x| Hit { file: String::new(), text: String::new(), path: x.path.clone(), ..*x }));
    if let Some(x) = hit {
        super::act::jump(&x);
    }
}

pub(super) fn key(h: HWND, vk: u16) -> bool {
    if !OPEN.get() || h != button(LIST) {
        return false;
    }
    match vk {
        VK_RETURN => activate(),
        VK_ESCAPE => _ = close(),
        _ => return false,
    }
    true
}

/// Lays the panel out above `bottom`; gives its height.
pub(in super::super) fn layout(bottom: i32, cx: i32) -> i32 {
    let l = button(LIST);
    if l.is_null() {
        return 0;
    }
    let on = OPEN.get();
    for x in [l, button(CLOSE)] {
        unsafe { ShowWindow(x, if on { SW_SHOW } else { SW_HIDE }) };
    }
    if !on {
        return 0;
    }
    let height = px(HEIGHT).min(bottom / 2);
    let top = bottom - height;
    TOP.set(top);
    place(button(CLOSE), cx - px(38), top + px(3), px(32), px(HEAD - 5));
    place(l, 0, top + px(HEAD), cx, height - px(HEAD));
    height
}

pub(super) fn paint(dc: HDC, r: &RECT) {
    if !OPEN.get() {
        return;
    }
    let (p, top) = (pal(), TOP.get());
    draw::fill(dc, &RECT { top, bottom: top + 1, ..*r }, p.line);
    let f = Font::new(theme::ui_face(), 9, 600);
    SAYS.with_borrow(|s| draw::text(dc, s, RECT { left: px(16), right: r.right - px(48), top, bottom: top + px(HEAD) }, p.text, &f, DT_SINGLELINE | DT_VCENTER | DT_LEFT | DT_END_ELLIPSIS));
}
