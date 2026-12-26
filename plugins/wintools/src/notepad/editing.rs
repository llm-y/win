//! Commands on the text itself: lines, comments, columns, brackets, bookmarks, and what happens while typing.
use super::{lang::LANGS, lines::{self, Op}, look, prefs, state::*};
use crate::{gui::*, sci::{self, UPDATE_SELECTION, UPDATE_V_SCROLL, msgs::*}};
use winy_common::t;

/// The lines the selection touches; a selection that ends at a line's start does not touch that line.
fn touched(e: HWND) -> (isize, isize) {
    let (a, b) = sci::sel(e);
    let (first, last) = (sci::line_at(e, a), sci::line_at(e, b));
    (first, if last > first && b == sci::line_start(e, last) { last - 1 } else { last })
}

/// Puts `f` of the bytes `a..b` in their place and selects the result.
fn rewrite(e: HWND, a: isize, b: isize, f: impl FnOnce(&str) -> String) {
    let old = sci::range(e, a, b);
    let new = f(&old);
    if new != old {
        sci::replace(e, a, b, &new);
        send(e, SCI_SETSEL, a as usize, a + new.len() as isize);
    }
}

/// On the selected lines, or on the whole text when no more than one line is selected.
pub(super) fn line_op(op: Op) {
    let e = edit();
    let (first, last) = touched(e);
    let (a, b) = if first == last { (0, sci::len(e)) } else { (sci::line_start(e, first), sci::line_end(e, last)) };
    rewrite(e, a, b, |s| lines::apply(s, sci::eol(e), op));
}

pub(super) fn join() {
    let e = edit();
    let (first, last) = touched(e);
    send(e, SCI_SETTARGETRANGE, sci::line_start(e, first) as usize, sci::line_end(e, if first == last { first + 1 } else { last }));
    send(e, SCI_LINESJOIN, 0, 0);
}

pub(super) fn comment(block: bool) {
    let e = edit();
    let l = &LANGS[look::lang_of(e)];
    if l.line.is_empty() || (block && !l.block.0.is_empty()) {
        return block_comment(e, l.block);
    }
    let (first, last) = touched(e);
    rewrite(e, sci::line_start(e, first), sci::line_end(e, last), |s| lines::comment(s, sci::eol(e), l.line));
}

fn block_comment(e: HWND, (open, close): (&str, &str)) {
    if open.is_empty() {
        return;
    }
    let (mut a, mut b) = sci::sel(e);
    if a == b {
        let line = sci::line_at(e, a);
        (a, b) = (send(e, SCI_GETLINEINDENTPOSITION, line as usize, 0), sci::line_end(e, line));
    }
    rewrite(e, a, b, |s| match s.strip_prefix(open).and_then(|s| s.strip_suffix(close)) {
        Some(inner) => inner.trim_matches(' ').to_string(),
        None => format!("{open} {s} {close}"),
    });
}

pub(super) fn title() {
    let e = edit();
    let (a, b) = sci::sel(e);
    rewrite(e, a, b, lines::title);
}

/// The same text, or a running number, at every cursor; with a plain selection over several lines, in front of each.
pub(super) fn column() {
    let e = edit();
    let ask = t!("Текст или первое число (1 или 010,5)", "Text, or the first number (1 or 010,5)", ja: "テキストまたは最初の数 (1 や 010,5)", pt: "Texto ou o primeiro número (1 ou 010,5)", zh: "文本或起始数字（1 或 010,5）", es: "Texto o el primer número (1 o 010,5)", de: "Text oder die erste Zahl (1 oder 010,5)", fr: "Texte ou premier nombre (1 ou 010,5)", tr: "Metin ya da ilk sayı (1 veya 010,5)", tw: "文字或起始數字（1 或 010,5）", uk: "Текст або перше число (1 або 010,5)", cs: "Text nebo první číslo (1 nebo 010,5)", ko: "텍스트 또는 첫 숫자 (1 또는 010,5)");
    let Some(s) = prompt(main_h(), ask, "1").filter(|s| !s.is_empty()) else { return };
    let many = send(e, SCI_GETSELECTIONS, 0, 0) as usize;
    let mut at: Vec<(isize, isize)> = if many > 1 {
        (0..many).map(|i| (send(e, SCI_GETSELECTIONNSTART, i, 0), send(e, SCI_GETSELECTIONNEND, i, 0))).collect()
    } else {
        let (first, last) = touched(e);
        (first..=last).map(|l| sci::line_start(e, l)).map(|p| (p, p)).collect()
    };
    at.sort_unstable();
    // from the end, so that the places before it do not move
    sci::one_step(e, || {
        for (i, (a, b)) in at.iter().enumerate().rev() {
            sci::replace(e, *a, *b, &lines::sequence(&s, i));
        }
    });
}

/// "120" or "120:15".
pub(super) fn go_to() {
    let e = edit();
    let count = send(e, SCI_GETLINECOUNT, 0, 0);
    let title = format!("{} (1–{count})", t!("Перейти к строке", "Go to line", ja: "行へ移動", pt: "Ir para a linha", zh: "转到行", es: "Ir a la línea", de: "Gehe zu Zeile", fr: "Aller à la ligne", tr: "Satıra git", tw: "移至行", uk: "Перейти до рядка", cs: "Přejít na řádek", ko: "줄로 이동"));
    let here = sci::line_at(e, sci::sel(e).0) + 1;
    let Some(s) = prompt(main_h(), &title, &here.to_string()) else { return };
    let (line, col) = s.split_once([':', ',']).unwrap_or((&s, "1"));
    let (Ok(line), col) = (line.trim().parse::<isize>(), col.trim().parse::<isize>().unwrap_or(1)) else { return };
    let line = line.clamp(1, count) - 1;
    let at = (sci::line_start(e, line) + (col - 1).max(0)).min(sci::line_end(e, line));
    sci::select(e, at, at);
    // near the middle, not at the edge of the window
    let shown = send(e, SCI_LINESONSCREEN, 0, 0);
    send(e, SCI_SETFIRSTVISIBLELINE, (send(e, 2220 /* SCI_VISIBLEFROMDOCLINE */, line as usize, 0) - shown / 2).max(0) as usize, 0);
}

/// The bracket at the caret and its other half; (-1, -1) = none there.
fn brackets(e: HWND) -> (isize, isize) {
    let at = send(e, SCI_GETCURRENTPOS, 0, 0);
    for p in [at - 1, at] {
        if p >= 0 && b"()[]{}".contains(&(send(e, SCI_GETCHARAT, p as usize, 0) as u8)) {
            return (p, send(e, SCI_BRACEMATCH, p as usize, 0));
        }
    }
    (-1, -1)
}

pub(super) fn brace() {
    let e = edit();
    let (_, other) = brackets(e);
    if other >= 0 {
        sci::select(e, other, other);
    }
}

pub(super) fn bookmark() {
    let e = edit();
    let line = sci::line_at(e, send(e, SCI_GETCURRENTPOS, 0, 0)) as usize;
    let has = send(e, SCI_MARKERGET, line, 0) & (1 << look::BOOKMARK) != 0;
    send(e, if has { SCI_MARKERDELETE } else { SCI_MARKERADD }, line, look::BOOKMARK as isize);
}

pub(super) fn next_bookmark(forward: bool) {
    let e = edit();
    let line = sci::line_at(e, send(e, SCI_GETCURRENTPOS, 0, 0));
    let last = send(e, SCI_GETLINECOUNT, 0, 0) - 1;
    let (msg, ways) = if forward { (SCI_MARKERNEXT, [line + 1, 0]) } else { (SCI_MARKERPREVIOUS, [line - 1, last]) };
    let to = ways.iter().filter(|&&l| l >= 0).map(|&l| send(e, msg, l as usize, 1 << look::BOOKMARK)).find(|&l| l >= 0);
    if let Some(l) = to {
        let at = sci::line_start(e, l);
        sci::select(e, at, at);
    }
}

/// The caret or the view moved: light the brackets and the other places of a selected word.
pub(super) fn moved(e: HWND, updated: i32) {
    if updated & (UPDATE_SELECTION | UPDATE_V_SCROLL) == 0 {
        return;
    }
    let (here, other) = brackets(e);
    if here >= 0 && other < 0 {
        send(e, SCI_BRACEBADLIGHT, here as usize, 0);
    } else {
        send(e, SCI_BRACEHIGHLIGHT, here as usize, other);
    }
    // only what is on the screen: long texts stay fast
    let top = send(e, SCI_GETFIRSTVISIBLELINE, 0, 0);
    let line = |shown: isize| send(e, SCI_DOCLINEFROMVISIBLE, shown.max(0) as usize, 0);
    let (from, to) = (sci::line_start(e, line(top)), sci::line_end(e, line(top + send(e, SCI_LINESONSCREEN, 0, 0) + 1)));
    send(e, SCI_SETINDICATORCURRENT, look::SAME, 0);
    send(e, SCI_INDICATORCLEARRANGE, 0, sci::len(e));
    let (a, b) = sci::sel(e);
    let word = b > a && b - a <= 100 && send(e, SCI_WORDSTARTPOSITION, b as usize, 1) == a && send(e, SCI_WORDENDPOSITION, a as usize, 1) == b;
    if !word {
        return;
    }
    let s = sci::range(e, a, b);
    send(e, SCI_SETSEARCHFLAGS, 6, 0); // whole word, same case
    let mut at = from;
    while at < to {
        send(e, SCI_SETTARGETRANGE, at as usize, to);
        let x = sci::with(e, SCI_SEARCHINTARGET, s.len(), &s);
        if x < 0 {
            break;
        }
        at = send(e, SCI_GETTARGETEND, 0, 0);
        if x != a {
            send(e, SCI_INDICATORFILLRANGE, x as usize, at - x);
        }
    }
}

/// After a typed character: the new line takes the indentation over, and in code the word at hand is offered whole.
pub(super) fn typed(e: HWND, ch: i32) {
    let at = send(e, SCI_GETCURRENTPOS, 0, 0);
    let l = &LANGS[look::lang_of(e)];
    // the last character of a line end: LF, or CR where lines end with it alone
    if ch == if sci::eol(e) == "\r" { 13 } else { 10 } {
        let line = sci::line_at(e, at);
        if line == 0 || send(e, SCI_GETSELECTIONS, 0, 0) > 1 {
            return;
        }
        let above = sci::range(e, sci::line_start(e, line - 1), sci::line_end(e, line - 1));
        let deeper = above.trim_end().ends_with(['{', '(', '[']) || (l.lexer == "python" && above.trim_end().ends_with(':'));
        let step = if deeper && !l.lexer.is_empty() { prefs::get().tab as isize } else { 0 };
        let indent = send(e, SCI_GETLINEINDENTATION, line as usize - 1, 0) + step;
        if indent > 0 {
            send(e, SCI_SETLINEINDENTATION, line as usize, indent);
            send(e, SCI_GOTOPOS, send(e, SCI_GETLINEINDENTPOSITION, line as usize, 0) as usize, 0);
        }
        return;
    }
    let quiet = l.lexer.is_empty() || l.lexer == "markdown" || !prefs::get().suggest || sci::len(e) > 1 << 20;
    if quiet || send(e, SCI_AUTOCACTIVE, 0, 0) != 0 || send(e, SCI_GETSELECTIONS, 0, 0) > 1 {
        return;
    }
    let from = send(e, SCI_WORDSTARTPOSITION, at as usize, 1);
    let start = sci::range(e, from, at);
    if start.chars().count() < 3 || start.starts_with(|c: char| c.is_ascii_digit()) {
        return;
    }
    let known = l.words.iter().map(|w| w.1).collect::<Vec<_>>().join(" ");
    let words = lines::complete(&sci::text(e), &known, &start, 40);
    if !words.is_empty() {
        sci::with(e, SCI_AUTOCSHOW, start.len(), &words.join(" "));
    }
}
