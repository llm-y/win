//! What the find bar does: look, count, mark, list and replace.
use super::super::{state::*, tabs::switch};
use super::bar::*;
use super::results::{self, Hit};
use super::search;
use crate::{gui::*, sci::{self, msgs::*}};
use windows_sys::Win32::Graphics::Gdi::InvalidateRect;
use winy_common::{t, tf};

/// Marks beyond this many say nothing more and only cost time.
const MOST: usize = 10_000;
pub(in super::super) const TIMER: usize = 5;

/// The text of one of the two boxes changed.
pub(in super::super) fn edited(id: usize) -> bool {
    if id != BOX && id != WITH {
        return false;
    }
    let s = text(button(id));
    Q.with_borrow_mut(|q| *if id == BOX { &mut q.text } else { &mut q.with } = s);
    if id == BOX && OPEN.get() > 0 {
        find_from(FROM.get(), true);
        refresh();
    }
    true
}

/// Counts and marks anew, a moment after the last change.
pub(in super::super) fn refresh() {
    if OPEN.get() > 0 {
        unsafe { SetTimer(main_h(), TIMER, 120, None) };
    }
}

pub(in super::super) fn timer() {
    unsafe { KillTimer(main_h(), TIMER) };
    if OPEN.get() == 0 {
        return;
    }
    let (e, q) = (edit(), query());
    unmark(e);
    let Ok(found) = search::all(e, &q, 0, sci::len(e), MOST) else {
        return say(t!("Ошибка в выражении", "Bad expression", ja: "式が正しくありません", pt: "Expressão inválida", zh: "表达式有误", es: "Expresión incorrecta", de: "Ausdruck fehlerhaft", fr: "Expression incorrecte", tr: "İfade hatalı", tw: "運算式有誤", uk: "Помилка у виразі", cs: "Chybný výraz", ko: "잘못된 식").into());
    };
    for (a, b) in &found {
        send(e, SCI_INDICATORFILLRANGE, *a as usize, b - a);
    }
    if q.text.is_empty() {
        return say(String::new());
    }
    let more = if found.len() == MOST { "+" } else { "" };
    let sel = sci::sel(e);
    say(match found.iter().position(|m| *m == sel) {
        Some(i) => format!("{} / {}{more}", i + 1, found.len()),
        None => format!("{}{more}", found.len()),
    });
}

fn find_from(at: isize, forward: bool) -> bool {
    let (e, q) = (edit(), query());
    let end = sci::len(e);
    let ways = if forward { [(at, end), (0, end)] } else { [(at, 0), (end, 0)] };
    for (a, b) in ways {
        if let Ok(Some((x, y))) = search::first(e, &q, a, b) {
            sci::select(e, x, y);
            return true;
        }
    }
    false
}

/// To the next or the previous match, round the end of the text.
pub(in super::super) fn go(forward: bool) {
    if query().text.is_empty() {
        return open(false);
    }
    let e = edit();
    let (a, b) = sci::sel(e);
    let from = if forward { b } else { a };
    if !find_from(from, forward) && OPEN.get() == 0 {
        info(main_h(), t!("Не найдено", "Not found", ja: "見つかりません", pt: "Não encontrado", zh: "未找到", es: "No encontrado", de: "Nicht gefunden", fr: "Introuvable", tr: "Bulunamadı", tw: "找不到", uk: "Не знайдено", cs: "Nenalezeno", ko: "찾을 수 없음"));
    }
    FROM.set(sci::sel(e).0);
    refresh();
}

/// A button of the bar.
pub(in super::super) fn command(id: usize) {
    let light = |id: usize, on: bool| unsafe {
        SetPropW(button(id), w("wr-active").as_ptr(), on as usize as HANDLE);
        InvalidateRect(button(id), std::ptr::null(), 0);
    };
    match id {
        CASE | WORD | REGEX | ESCAPES => {
            let on = Q.with_borrow_mut(|q| {
                let v = match id {
                    CASE => &mut q.case,
                    WORD => &mut q.word,
                    REGEX => &mut q.regex,
                    _ => &mut q.escapes,
                };
                *v = !*v;
                *v
            });
            light(id, on);
            find_from(FROM.get(), true);
            refresh();
        }
        TABS | INSIDE => {
            let cell = if id == TABS { &ALL_TABS } else { &IN_SELECTION };
            cell.set(!cell.get());
            light(id, cell.get());
        }
        PREV | NEXT => go(id == NEXT),
        LIST_ALL => list(),
        FOLDER => super::folder::ask(),
        CLOSE => _ = close(),
        ONE => {
            let (e, q) = (edit(), query());
            let (a, b) = sci::sel(e);
            if let Some(end) = search::replace_one(e, &q, a, b) {
                send(e, SCI_GOTOPOS, end as usize, 0);
            }
            go(true);
        }
        ALL => replace_all(),
        results::CLOSE => _ = results::close(),
        _ => {}
    }
}

fn boxes() -> Vec<Doc> {
    if ALL_TABS.get() { DOCS.with_borrow(Clone::clone) } else { vec![doc()] }
}

/// Every match of this tab, or of all tabs, into the list below the text.
fn list() {
    let (q, mut hits, mut files) = (query(), Vec::new(), 0);
    for d in boxes() {
        let e = d.edit as HWND;
        let Ok(found) = search::all(e, &q, 0, sci::len(e), MOST - hits.len().min(MOST)) else { return timer() };
        files += usize::from(!found.is_empty());
        hits.extend(found.into_iter().map(|(a, b)| Hit::new(e, (a, b), name(&d), None, d.edit)));
    }
    results::show(hits, files);
}

fn replace_all() {
    let (q, mut n) = (query(), 0);
    for d in boxes() {
        let e = d.edit as HWND;
        let (a, b) = if IN_SELECTION.get() && !ALL_TABS.get() { sci::sel(edit()) } else { (0, sci::len(e)) };
        let Ok(k) = search::replace_all(e, &q, a, b) else { return timer() };
        n += k;
    }
    refresh();
    timer();
    say(tf!("Заменено: {n}", "{n} replaced", ja: "{n} 件置換", pt: "{n} substituídos", zh: "已替换 {n} 处", es: "{n} reemplazados", de: "{n} ersetzt", fr: "{n} remplacés", tr: "{n} değiştirildi", tw: "已取代 {n} 處", uk: "Замінено: {n}", cs: "Nahrazeno: {n}", ko: "{n}개 바꿈"));
}

/// Opens a found place.
pub(super) fn jump(h: &Hit) {
    if let Some(p) = &h.path {
        super::super::tabs::open(p.clone());
    } else if let Some(i) = DOCS.with_borrow(|d| d.iter().position(|d| d.edit == h.edit)) {
        switch(i);
    } else {
        return; // its tab is closed
    }
    let e = edit();
    let end = sci::len(e);
    sci::select(e, h.at.0.min(end), h.at.1.min(end));
    unsafe { SetFocus(e) };
}
