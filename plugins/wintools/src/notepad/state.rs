use super::codec::Enc;
use super::ids::*;
use super::{chrome, find, lang::LANGS, look, prefs, preview, split};
use crate::{draw::{self, Font}, gui::*, sci, theme};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use windows_sys::Win32::Graphics::Gdi::*;
use winy_common::{style::pal, t, tf};

#[derive(Clone)]
pub(super) struct Doc {
    pub(super) edit: isize,
    pub(super) tab: isize,
    pub(super) path: Option<PathBuf>,
    pub(super) enc: Enc,
    // the file's bytes when it was last opened or saved here; shared, since titles and the status line clone the tab on every keystroke
    pub(super) disk: Option<Rc<[u8]>>,
    // Immutable session payload IDs currently persisted on disk; 0 means unwritten/dirty.
    pub(super) text_id: u64,
    pub(super) base_id: u64,
}

pub(super) const SAVE_TIMER: usize = 3;
pub(super) const WM_SESSION_SYNC: u32 = WM_APP + 22;

thread_local! {
    pub(super) static DOCS: RefCell<Vec<Doc>> = const { RefCell::new(Vec::new()) };
    pub(super) static CUR: Cell<usize> = const { Cell::new(0) };
    pub(super) static MAIN_H: Cell<isize> = const { Cell::new(0) };
    pub(super) static ZOOM: Cell<i32> = const { Cell::new(0) }; // points added to the font, as Scintilla counts it
    static PARTS: RefCell<Vec<(RECT, usize)>> = const { RefCell::new(Vec::new()) }; // the words of the status line that open a menu
    pub(super) static OWNS_SESSION: Cell<bool> = const { Cell::new(false) };
    pub(super) static RESTORING: Cell<bool> = const { Cell::new(false) };
    pub(super) static NEXT_DOC_ID: Cell<u64> = const { Cell::new(1) };
}

pub(super) fn alloc_payload_id() -> u64 {
    let mut id = NEXT_DOC_ID.get();
    loop {
        if id == 0 || id == u64::MAX {
            id = 1;
        }
        let next = if id >= u64::MAX - 1 { 1 } else { id + 1 };
        let in_use = DOCS.with_borrow(|all| all.iter().any(|d| d.text_id == id || d.base_id == id));
        if !in_use {
            NEXT_DOC_ID.set(next);
            return id;
        }
        id = next;
    }
}

pub(super) fn main_h() -> HWND {
    MAIN_H.get() as HWND
}

pub(super) fn doc() -> Doc {
    DOCS.with_borrow(|d| d[CUR.get()].clone())
}

/// The text box in use: the current tab's own, or the right pane while the keyboard is there.
pub(super) fn edit() -> HWND {
    split::focused().unwrap_or_else(|| DOCS.with_borrow(|d| d[CUR.get()].edit) as HWND)
}

pub(super) fn modified(d: &Doc) -> bool {
    sci::modified(d.edit as HWND)
}

pub(super) fn name(d: &Doc) -> String {
    d.path.as_ref().and_then(|p| p.file_name()).map_or_else(|| t!("Без имени", "Untitled", tw: "未命名", uk: "Без імені", es: "Sin título").into(), |n| n.to_string_lossy().into_owned())
}

pub(super) fn titles() {
    let docs = DOCS.with_borrow(Clone::clone);
    for d in &docs {
        let label = format!("{}{}", if modified(d) { "● " } else { "" }, name(d));
        if text(d.tab as HWND) != label {
            set_text(d.tab as HWND, &label);
        }
    }
    let d = doc();
    let title = format!("{}{} — {}", if modified(&d) { "*" } else { "" }, name(&d), "Winypad");
    // for the taskbar and Alt+Tab; not at every letter: Windows repaints the frame each time
    if text(main_h()) != title {
        set_text(main_h(), &title);
    }
    preview::changed();
    status_redraw();
}

// tabs on top, in the title bar (chrome.rs), then the menu row, the find bar when open, the text, the found places when listed, the status line
pub(super) const STRIP: i32 = 42;
pub(super) const ROW: i32 = 34;
pub(super) const STATUS: i32 = 28;
pub(super) const PLUS: usize = 90;
pub(super) const MENUS: usize = 91; // 91..=95

pub(super) fn button(i: usize) -> HWND {
    unsafe { GetDlgItem(main_h(), i as i32) }
}

pub(super) fn layout() {
    let h = main_h();
    let (cx, cy) = client(h);
    let docs = DOCS.with_borrow(Clone::clone);
    let (strip, row, status) = (px(STRIP), px(ROW), px(STATUS));
    let plus = px(36);
    let width = ((chrome::tabs_end(cx) - plus - px(16)) / docs.len().max(1) as i32).min(px(220));
    for (i, d) in docs.iter().enumerate() {
        place(d.tab as HWND, px(8) + i as i32 * width, px(8), width - px(2), strip - px(8));
    }
    place(button(PLUS), px(10) + docs.len() as i32 * width, px(10), plus - px(4), strip - px(14));
    let mut x = px(6);
    for i in 0..5 {
        let b = button(MENUS + i);
        let wide = text_width(&text(b)) + px(24);
        place(b, x, strip + px(3), wide, row - px(6));
        x += wide + px(2);
    }
    let top = strip + row + 1;
    let top = top + find::layout_bar(top, cx);
    let bottom = cy - status - find::layout_results(cy - status, cx);
    split::layout(top, bottom, cx);
    unsafe { InvalidateRect(h, std::ptr::null(), 0) };
}

/// How wide a caption is in the interface font.
pub(super) fn text_width(s: &str) -> i32 {
    unsafe {
        let dc = GetDC(main_h());
        let old = SelectObject(dc, theme::ui_font());
        let (w, _) = winy_common::dwrite::measure_text(dc, s, 0, DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(dc, old);
        ReleaseDC(main_h(), dc);
        w
    }
}

/// The status line: (text, the command a click runs; 0 = none). The first two stand left, the rest right.
fn status_parts() -> Option<Vec<(String, usize)>> {
    let d = DOCS.with_borrow(|v| v.get(CUR.get()).cloned())?;
    let e = edit();
    let at = send(e, sci::msgs::SCI_GETCURRENTPOS, 0, 0);
    let (line, (a, b)) = (sci::line_at(e, at), sci::sel(e));
    let col = send(e, sci::msgs::SCI_COUNTCHARACTERS, sci::line_start(e, line) as usize, at) + 1;
    // counting goes through the whole text, at every step of the caret
    let size = sci::len(e);
    let big = size >= look::BIG;
    let n = if big { size } else { send(e, sci::msgs::SCI_COUNTCHARACTERS, 0, size) };
    let carets = send(e, sci::msgs::SCI_GETSELECTIONS, 0, 0);
    let count = if carets > 1 {
        tf!("Курсоров: {carets}", "{carets} cursors", ja: "カーソル {carets} 個", pt: "{carets} cursores", zh: "{carets} 个光标", es: "{carets} cursores", de: "{carets} Cursor", fr: "{carets} curseurs", tr: "{carets} imleç", tw: "{carets} 個游標", uk: "Курсорів: {carets}", cs: "Kurzorů: {carets}", ko: "커서 {carets}개")
    } else if big {
        format!("{:.1} MB", size as f64 / 1_048_576.0)
    } else if a != b {
        let some = send(e, sci::msgs::SCI_COUNTCHARACTERS, a as usize, b);
        tf!("Выделено: {some} из {n}", "{some} of {n} selected", ja: "{n} 文字中 {some} 文字を選択", pt: "{some} de {n} selecionados", zh: "已选 {some}/{n}", es: "{some} de {n} seleccionados", de: "{some} von {n} markiert", fr: "{some} sur {n} sélectionnés", tr: "{some}/{n} seçili", tw: "已選取 {some}/{n}", uk: "Виділено: {some} з {n}", cs: "Vybráno {some} z {n}", ko: "{n}자 중 {some}자 선택")
    } else {
        tf!("Символов: {n}", "{n} characters", ja: "{n} 文字", pt: "{n} caracteres", zh: "{n} 个字符", es: "{n} caracteres", de: "{n} Zeichen", fr: "{n} caractères", tr: "{n} karakter", tw: "{n} 個字元", uk: "Символів: {n}", cs: "Znaků: {n}", ko: "{n}자")
    };
    let font = prefs::get().size as i32;
    let zoom = format!("{}%", (font + ZOOM.get() * 100) * 100 / font.max(1));
    let eol = ["Windows (CRLF)", "Mac (CR)", "Unix (LF)"][send(e, sci::msgs::SCI_GETEOLMODE, 0, 0).clamp(0, 2) as usize];
    let lang = match LANGS[look::lang_of(e)].name {
        "" => plain_text(),
        n => n,
    };
    let mut parts = vec![(place_text(line + 1, col), GOTO), (count, 0)];
    if super::macros::recording() {
        parts.push((format!("● {}", t!("запись", "recording", ja: "記録中", pt: "gravando", zh: "正在录制", es: "grabando", de: "Aufnahme", fr: "enregistrement", tr: "kaydediliyor", tw: "錄製中", uk: "запис", cs: "nahrávání", ko: "기록 중")), RECORD));
    }
    if lang == "Markdown" && !preview::open() {
        parts.push((t!("Просмотр", "Preview", ja: "プレビュー", pt: "Visualizar", zh: "预览", es: "Vista previa", de: "Vorschau", fr: "Aperçu", tr: "Önizleme", tw: "預覽", uk: "Перегляд", cs: "Náhled", ko: "미리 보기").into(), PREVIEW));
    }
    let left = parts.len();
    parts.extend([(d.enc.name().to_string(), ENCODING), (eol.into(), LINE_ENDS), (lang.into(), LANGUAGE), (zoom, ZOOM_0)]);
    parts.push((String::new(), left)); // where the right side starts
    Some(parts)
}

fn place_text(line: isize, col: isize) -> String {
    tf!("Стр {}, стлб {}", "Ln {}, Col {}", tw: "第 {} 行，第 {} 欄", uk: "Ряд {}, стп {}", es: "Lín {}, Col {}", line, col)
}

pub(super) fn plain_text() -> &'static str {
    t!("Простой текст", "Plain text", ja: "プレーンテキスト", pt: "Texto simples", zh: "纯文本", es: "Texto sin formato", de: "Nur Text", fr: "Texte brut", tr: "Düz metin", tw: "純文字", uk: "Простий текст", cs: "Prostý text", ko: "일반 텍스트")
}

pub(super) fn status_redraw() {
    let h = main_h();
    let (cx, cy) = client(h);
    unsafe { InvalidateRect(h, &RECT { left: 0, top: cy - px(STATUS), right: cx, bottom: cy }, 0) };
}

/// The command of the status line's word under the mouse.
pub(super) fn status_hit(at: (i32, i32)) -> Option<usize> {
    PARTS.with_borrow(|v| v.iter().find(|(r, id)| *id != 0 && draw::inside(r, at)).map(|p| p.1))
}

pub(super) fn paint(h: HWND) {
    let mut parts = status_parts().unwrap_or_default();
    let left = parts.pop().map_or(0, |p| p.1);
    let mut hits = Vec::new();
    draw::paint(h, |dc, r| {
        let p = pal();
        draw::fill(dc, &r, p.bg);
        draw::fill(dc, &RECT { bottom: px(STRIP), ..r }, theme::strip());
        chrome::paint(dc, r.right);
        let y = px(STRIP) + px(ROW);
        draw::fill(dc, &RECT { top: y, bottom: y + 1, ..r }, p.line);
        find::paint(dc, &r);
        split::paint(dc);
        let s = RECT { top: r.bottom - px(STATUS), ..r };
        draw::fill(dc, &RECT { bottom: s.top + 1, ..s }, p.line);
        let f = Font::new(theme::ui_face(), 9, 400);
        let one = DT_SINGLELINE | DT_VCENTER;
        let (mut from, mut to) = (px(16), s.right - px(16));
        for (i, (part, id)) in parts.iter().enumerate() {
            let w = draw::width(dc, part, &f) + px(2);
            let at = if i < left { from } else { to - w };
            if i < left {
                from += w + px(28);
            } else {
                to -= w + px(28);
            }
            let cell = RECT { left: at, right: at + w, ..s };
            draw::text(dc, part, cell, p.dim, &f, DT_LEFT | one);
            hits.push((RECT { left: at - px(10), right: at + w + px(10), ..s }, *id));
        }
    });
    PARTS.set(hits);
}
