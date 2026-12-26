//! The find bar: one row under the menus, a second one for replacing.
use super::super::{ids, look, state::*};
use super::act::{command, go, refresh};
use super::search::Query;
use crate::{draw::{self, Font}, gui::*, sci::{self, msgs::*}, theme};
use std::cell::{Cell, RefCell};
use windows_sys::Win32::Graphics::Gdi::*;
use winy_common::{style::pal, t};

pub(super) const BOX: usize = 100;
pub(super) const WITH: usize = 101;
pub(super) const CASE: usize = 110;
pub(super) const WORD: usize = 111;
pub(super) const REGEX: usize = 112;
pub(super) const ESCAPES: usize = 113;
pub(super) const PREV: usize = 114;
pub(super) const NEXT: usize = 115;
pub(super) const LIST_ALL: usize = 116;
pub(super) const TABS: usize = 117;
pub(super) const FOLDER: usize = 118;
pub(super) const CLOSE: usize = 119;
pub(super) const ONE: usize = 120;
pub(super) const ALL: usize = 121;
pub(super) const INSIDE: usize = 122;
const ROW_H: i32 = 38;

thread_local! {
    pub(super) static OPEN: Cell<i32> = const { Cell::new(0) }; // rows: 0 closed, 1 find, 2 with replace
    pub(super) static Q: RefCell<Query> = RefCell::new(Query::default());
    pub(super) static ALL_TABS: Cell<bool> = const { Cell::new(false) };
    pub(super) static IN_SELECTION: Cell<bool> = const { Cell::new(false) };
    pub(super) static FROM: Cell<isize> = const { Cell::new(0) }; // where typing in the box starts to look
    static SAYS: RefCell<String> = const { RefCell::new(String::new()) }; // "3 / 17" beside the arrows
    static SAYS_AT: Cell<(i32, i32, i32)> = const { Cell::new((0, 0, 0)) }; // x, right, top
}

pub(super) fn query() -> Query {
    Q.with_borrow(Clone::clone)
}

pub(super) fn say(s: String) {
    SAYS.set(s);
    let (x, right, top) = SAYS_AT.get();
    unsafe { InvalidateRect(main_h(), &RECT { left: x, right, top, bottom: top + px(ROW_H) }, 0) };
}

pub(super) fn is_box(h: HWND) -> bool {
    OPEN.get() > 0 && (h == button(BOX) || h == button(WITH))
}

fn build() {
    let h = main_h();
    for id in [BOX, WITH] {
        send(ctl(h, "EDIT", "", WS_TABSTOP | ES_AUTOHSCROLL as u32, WS_EX_CLIENTEDGE, id), EM_SETLIMITTEXT, 0x10000, 0);
    }
    let list = t!("Списком", "List all", ja: "一覧表示", pt: "Listar", zh: "列出全部", es: "Listar todo", de: "Alle auflisten", fr: "Tout lister", tr: "Listele", tw: "列出全部", uk: "Списком", cs: "Vypsat vše", ko: "모두 나열");
    let tabs = t!("Все вкладки", "All tabs", ja: "すべてのタブ", pt: "Todas as guias", zh: "所有标签页", es: "Todas las pestañas", de: "Alle Tabs", fr: "Tous les onglets", tr: "Tüm sekmeler", tw: "所有分頁", uk: "Усі вкладки", cs: "Všechny karty", ko: "모든 탭");
    let folder = t!("Папка…", "Folder…", ja: "フォルダー…", pt: "Pasta…", zh: "文件夹…", es: "Carpeta…", de: "Ordner…", fr: "Dossier…", tr: "Klasör…", tw: "資料夾…", uk: "Папка…", cs: "Složka…", ko: "폴더…");
    let one = t!("Заменить", "Replace", ja: "置換", pt: "Substituir", zh: "替换", es: "Reemplazar", de: "Ersetzen", fr: "Remplacer", tr: "Değiştir", tw: "取代", uk: "Замінити", cs: "Nahradit", ko: "바꾸기");
    let all = t!("Заменить все", "Replace all", ja: "すべて置換", pt: "Substituir tudo", zh: "全部替换", es: "Reemplazar todo", de: "Alle ersetzen", fr: "Tout remplacer", tr: "Tümünü değiştir", tw: "全部取代", uk: "Замінити все", cs: "Nahradit vše", ko: "모두 바꾸기");
    let inside = t!("В выделенном", "In selection", ja: "選択範囲内", pt: "Na seleção", zh: "在所选内容中", es: "En la selección", de: "In der Auswahl", fr: "Dans la sélection", tr: "Seçimde", tw: "在選取範圍中", uk: "У виділеному", cs: "Ve výběru", ko: "선택 영역에서");
    for (id, s) in [(CASE, "Aa"), (WORD, "ab|"), (REGEX, ".*"), (ESCAPES, "\\n"), (PREV, "↑"), (NEXT, "↓"), (LIST_ALL, list), (TABS, tabs), (FOLDER, folder), (CLOSE, "×"), (ONE, one), (ALL, all), (INSIDE, inside)] {
        set_kind(ctl(h, "BUTTON", s, BS_PUSHBUTTON as u32, 0, id), KIND_FLAT);
    }
    for (id, s) in [
        (CASE, t!("Учитывать регистр", "Match case", ja: "大文字と小文字を区別", pt: "Diferenciar maiúsculas", zh: "区分大小写", es: "Distinguir mayúsculas", de: "Groß-/Kleinschreibung beachten", fr: "Respecter la casse", tr: "Büyük/küçük harf duyarlı", tw: "區分大小寫", uk: "Враховувати регістр", cs: "Rozlišovat velikost písmen", ko: "대/소문자 구분")),
        (WORD, t!("Слово целиком", "Whole word", ja: "単語単位", pt: "Palavra inteira", zh: "全字匹配", es: "Palabra completa", de: "Ganzes Wort", fr: "Mot entier", tr: "Tam sözcük", tw: "全字拼寫", uk: "Слово цілком", cs: "Celé slovo", ko: "단어 단위로")),
        (REGEX, t!("Регулярное выражение", "Regular expression", ja: "正規表現", pt: "Expressão regular", zh: "正则表达式", es: "Expresión regular", de: "Regulärer Ausdruck", fr: "Expression régulière", tr: "Düzenli ifade", tw: "規則運算式", uk: "Регулярний вираз", cs: "Regulární výraz", ko: "정규식")),
        (ESCAPES, t!("\\n означает конец строки", "\\n means a line end", ja: "\\n は改行の意味", pt: "\\n significa fim de linha", zh: "\\n 表示换行", es: "\\n significa fin de línea", de: "\\n bedeutet Zeilenende", fr: "\\n signifie fin de ligne", tr: "\\n satır sonu demektir", tw: "\\n 表示換行", uk: "\\n означає кінець рядка", cs: "\\n znamená konec řádku", ko: "\\n은 줄 끝을 뜻함")),
        (PREV, super::super::texts::of(ids::PREV)), (NEXT, super::super::texts::of(ids::NEXT)),
    ] {
        tip(button(id), s);
    }
    for id in (BOX..=WITH).chain(CASE..=INSIDE) {
        theme::child(button(id));
    }
}

/// Opens the bar (`replace`: with its second row) and takes over the selected word.
pub(in super::super) fn open(replace: bool) {
    if button(BOX).is_null() {
        build();
    }
    let e = edit();
    let (a, b) = sci::sel(e);
    FROM.set(a);
    if a != b && b - a < 200 && sci::line_at(e, a) == sci::line_at(e, b) {
        set_text(button(BOX), &sci::range(e, a, b)); // starts a search by itself
    }
    OPEN.set(if replace { 2 } else { OPEN.get().max(1) });
    super::super::state::layout();
    let to = button(BOX);
    unsafe { SetFocus(to) };
    send(to, EM_SETSEL, 0, -1);
    refresh();
}

/// The keyboard back into the box after a click on one of the buttons.
pub(in super::super) fn focus() {
    unsafe { SetFocus(if OPEN.get() > 0 { button(BOX) } else { edit() }) };
}

pub(super) fn close() -> bool {
    if OPEN.replace(0) == 0 {
        return false;
    }
    for d in DOCS.with_borrow(Clone::clone) {
        unmark(d.edit as HWND);
    }
    super::super::state::layout();
    unsafe { SetFocus(edit()) };
    true
}

pub(super) fn unmark(e: HWND) {
    send(e, SCI_SETINDICATORCURRENT, look::FOUND, 0);
    send(e, SCI_INDICATORCLEARRANGE, 0, sci::len(e));
}

pub(super) fn key(h: HWND, vk: u16, shift: bool) -> bool {
    if !is_box(h) {
        return false;
    }
    match vk {
        VK_RETURN if h == button(WITH) => command(ONE),
        VK_RETURN => go(!shift),
        VK_ESCAPE => _ = close(),
        VK_TAB => {
            let other = if h == button(BOX) && OPEN.get() == 2 { button(WITH) } else if h == button(WITH) { button(BOX) } else { edit() };
            unsafe { SetFocus(other) };
            send(other, EM_SETSEL, 0, if other == edit() { 0 } else { -1 });
        }
        _ => return false,
    }
    true
}

/// Lays the rows out from `top` down; gives their height.
pub(in super::super) fn layout(top: i32, cx: i32) -> i32 {
    let rows = OPEN.get();
    if button(BOX).is_null() {
        return 0;
    }
    for id in (BOX..=WITH).chain(CASE..=INSIDE) {
        let shown = rows == 2 || (rows == 1 && !matches!(id, WITH | ONE | ALL | INSIDE));
        unsafe { ShowWindow(button(id), if shown { SW_SHOW } else { SW_HIDE }) };
    }
    if rows == 0 {
        return 0;
    }
    let (y, h, gap) = (top + px(5), px(28), px(4));
    let wide = |id: usize| match id {
        CASE | WORD | REGEX | ESCAPES | PREV | NEXT | CLOSE => px(32),
        _ => text_width(&text(button(id))) + px(20),
    };
    let left = [CASE, WORD, REGEX, ESCAPES, PREV, NEXT];
    let right = [CLOSE, FOLDER, TABS, LIST_ALL];
    let taken: i32 = left.iter().chain(&right).map(|&id| wide(id) + gap).sum::<i32>() + px(16);
    let says = px(84);
    let box_w = (cx - taken - says).clamp(px(120), px(340));
    place(button(BOX), px(10), y + px(1), box_w, h - px(2));
    let mut x = px(10) + box_w + px(6);
    for id in left {
        place(button(id), x, y, wide(id), h);
        x += wide(id) + gap;
    }
    let mut r = cx - px(6);
    for id in right {
        r -= wide(id);
        place(button(id), r.max(x), y, wide(id), h);
        r -= gap;
    }
    SAYS_AT.set((x + px(4), r, top));
    if rows == 2 {
        let y = y + px(ROW_H - 4);
        place(button(WITH), px(10), y + px(1), box_w, h - px(2));
        let mut x = px(10) + box_w + px(6);
        for id in [ONE, ALL, INSIDE] {
            place(button(id), x, y, wide(id), h);
            x += wide(id) + gap;
        }
    }
    px(if rows == 2 { ROW_H * 2 - 4 } else { ROW_H }) + 1
}

pub(super) fn paint(dc: HDC, r: &RECT) {
    let rows = OPEN.get();
    if rows == 0 {
        return;
    }
    let (x, right, top) = SAYS_AT.get();
    let p = pal();
    let bottom = top + px(if rows == 2 { ROW_H * 2 - 4 } else { ROW_H });
    draw::fill(dc, &RECT { top: bottom, bottom: bottom + 1, ..*r }, p.line);
    let f = Font::new(theme::ui_face(), 9, 400);
    SAYS.with_borrow(|s| draw::text(dc, s, RECT { left: x, right, top, bottom: top + px(ROW_H) }, p.dim, &f, DT_SINGLELINE | DT_VCENTER | DT_LEFT | DT_END_ELLIPSIS));
}
