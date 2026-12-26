//! What the Tools menu does to lines of text, and the other pure text work of Notepad. No Windows calls.
use std::cmp::Ordering;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Op {
    Sort,
    SortDown,
    SortNumbers,
    Reverse,
    Unique,
    NoEmpty,
    Trim,
    ToSpaces(usize),
    ToTabs(usize),
}

/// The text's lines without their ends; any mix of CR LF, LF and CR.
pub(super) fn split(s: &str) -> Vec<&str> {
    let (mut out, mut rest) = (Vec::new(), s);
    while let Some(i) = rest.find(['\r', '\n']) {
        out.push(&rest[..i]);
        rest = &rest[i + if rest[i..].starts_with("\r\n") { 2 } else { 1 }..];
    }
    out.push(rest);
    out
}

/// The number a line starts with, if it does.
fn number(l: &str) -> Option<f64> {
    let l = l.trim_start();
    let end = l.char_indices().find(|&(i, c)| !(c.is_ascii_digit() || (i == 0 && matches!(c, '-' | '+')) || c == '.')).map_or(l.len(), |(i, _)| i);
    l[..end].trim_end_matches('.').parse().ok()
}

/// Lines with a number by its value, then the rest by their letters.
fn by_number(a: &str, b: &str) -> Ordering {
    match (number(a), number(b)) {
        (Some(x), Some(y)) => x.total_cmp(&y).then_with(|| a.cmp(b)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        _ => by_letters(a, b),
    }
}

fn by_letters(a: &str, b: &str) -> Ordering {
    a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b))
}

fn to_spaces(l: &str, tab: usize) -> String {
    let (mut out, mut col) = (String::with_capacity(l.len()), 0);
    for c in l.chars() {
        let n = if c == '\t' { tab - col % tab } else { 1 };
        if c == '\t' {
            out.extend(std::iter::repeat_n(' ', n));
        } else {
            out.push(c);
        }
        col += n;
    }
    out
}

/// Only the indentation becomes tabs: spaces between words stay.
fn to_tabs(l: &str, tab: usize) -> String {
    let body = l.trim_start_matches([' ', '\t']);
    let width = to_spaces(&l[..l.len() - body.len()], tab).len();
    format!("{}{}{body}", "\t".repeat(width / tab), " ".repeat(width % tab))
}

/// `s` with `op` done to its lines, which end with `eol` afterwards. A line end at the very end stays one.
pub(super) fn apply(s: &str, eol: &str, op: Op) -> String {
    let ends = s.ends_with(['\r', '\n']);
    let mut l = split(s);
    if ends {
        l.pop();
    }
    let owned: Vec<String>;
    match op {
        Op::Sort => l.sort_by(|a, b| by_letters(a, b)),
        Op::SortDown => l.sort_by(|a, b| by_letters(b, a)),
        Op::SortNumbers => l.sort_by(|a, b| by_number(a, b)),
        Op::Reverse => l.reverse(),
        Op::Unique => {
            let mut seen = std::collections::HashSet::new();
            l.retain(|x| seen.insert(*x));
        }
        Op::NoEmpty => l.retain(|x| !x.trim().is_empty()),
        Op::Trim => l.iter_mut().for_each(|x| *x = x.trim_end()),
        Op::ToSpaces(tab) | Op::ToTabs(tab) => {
            let f = if matches!(op, Op::ToSpaces(_)) { to_spaces } else { to_tabs };
            owned = l.iter().map(|x| f(x, tab.max(1))).collect();
            l = owned.iter().map(String::as_str).collect();
        }
    }
    let mut out = l.join(eol);
    if ends && !out.is_empty() {
        out.push_str(eol);
    }
    out
}

/// Puts `mark` in front of every line that has text, or takes it away when all of them have it already.
pub(super) fn comment(s: &str, eol: &str, mark: &str) -> String {
    let bare = mark.trim_end();
    let l = split(s);
    let starts = |x: &str| x.trim_start().get(..bare.len()).is_some_and(|h| h.eq_ignore_ascii_case(bare));
    let full = || l.iter().filter(|x| !x.trim().is_empty());
    let off = full().next().is_some() && full().all(|x| starts(x));
    let indent = full().map(|x| x.len() - x.trim_start().len()).min().unwrap_or(0);
    let one = |x: &&str| {
        if x.trim().is_empty() {
            return x.to_string();
        }
        if off {
            let at = x.len() - x.trim_start().len();
            let rest = &x[at + bare.len()..];
            return format!("{}{}", &x[..at], rest.strip_prefix(' ').unwrap_or(rest));
        }
        // a cut at the shallowest line's depth; a line indented with other characters is cut at its own
        let at = if x.is_char_boundary(indent) { indent } else { 0 };
        format!("{}{bare} {}", &x[..at], &x[at..])
    };
    l.iter().map(one).collect::<Vec<_>>().join(eol)
}

/// Every Word With A Capital.
pub(super) fn title(s: &str) -> String {
    let mut start = true;
    s.chars()
        .flat_map(|c| {
            let up = start && c.is_alphabetic();
            start = !(c.is_alphanumeric() || c == '\'' || c == '’');
            if up { c.to_uppercase().collect::<Vec<_>>() } else { c.to_lowercase().collect() }
        })
        .collect()
}

/// What column editing puts into line `i`: "7" counts 7, 8, 9; "010,5" counts 010, 015, 020; anything else is repeated.
pub(super) fn sequence(input: &str, i: usize) -> String {
    let (start, step) = input.split_once(',').unwrap_or((input, "1"));
    let (Ok(from), Ok(by)) = (start.trim().parse::<i64>(), step.trim().parse::<i64>()) else { return input.to_string() };
    let n = from.saturating_add(by.saturating_mul(i as i64));
    format!("{n:0width$}", width = if start.trim().starts_with('0') { start.trim().len() } else { 0 })
}

/// "\n", "\t", "\r", "\0", "\\" and "\x41" as the characters they stand for; an unknown one stays as typed.
pub(super) fn unescape(s: &str) -> String {
    let (mut out, mut it) = (String::with_capacity(s.len()), s.chars());
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let rest = it.as_str();
        match it.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('0') => out.push('\0'),
            Some('\\') => out.push('\\'),
            Some('x') if rest.get(1..3).is_some_and(|h| h.bytes().all(|b| b.is_ascii_hexdigit())) => {
                out.push(u8::from_str_radix(&rest[1..3], 16).unwrap_or(b'?') as char);
                it = rest[3..].chars();
            }
            Some(other) => out.extend(['\\', other]),
            None => out.push('\\'),
        }
    }
    out
}

/// The words of `text` (and of `more`) that go on from `start`, sorted, without `start` itself.
pub(super) fn complete(text: &str, more: &str, start: &str, most: usize) -> Vec<String> {
    let low = start.to_lowercase();
    let fits = |x: &&str| x.len() > start.len() && x.chars().count() < 80 && !x.starts_with(|c: char| c.is_ascii_digit()) && x.to_lowercase().starts_with(&low);
    let mut out: Vec<&str> = text.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(fits).collect();
    out.extend(more.split(' ').filter(fits));
    out.sort_unstable();
    out.dedup();
    out.truncate(most);
    out.into_iter().map(str::to_string).collect()
}

/// "*" and "?" as Windows takes them in file names, the case aside.
pub(super) fn wild(mask: &str, name: &str) -> bool {
    fn go(m: &[char], n: &[char]) -> bool {
        match (m.first(), n.first()) {
            (None, None) => true,
            (Some('*'), _) => go(&m[1..], n) || (!n.is_empty() && go(m, &n[1..])),
            (Some('?'), Some(_)) => go(&m[1..], &n[1..]),
            (Some(a), Some(b)) if a == b => go(&m[1..], &n[1..]),
            _ => false,
        }
    }
    let low = |s: &str| s.to_lowercase().chars().collect::<Vec<_>>();
    mask == "*.*" || go(&low(mask), &low(name))
}

#[cfg(test)]
#[path = "lines_tests.rs"]
mod tests;
