//! One way to search for all of them: the bar, the list and the folder all let Scintilla match.
use super::super::lines::unescape;
use crate::gui::send;
use crate::sci::{self, msgs::*};
use windows_sys::Win32::Foundation::HWND;

#[derive(Clone, Default, PartialEq, Debug)]
pub(super) struct Query {
    pub(super) text: String,
    pub(super) with: String,
    pub(super) case: bool,
    pub(super) word: bool,
    pub(super) regex: bool,
    /// "\n" and "\t" stand for a line end and a tab.
    pub(super) escapes: bool,
}

impl Query {
    fn needle(&self) -> String {
        if self.escapes && !self.regex { unescape(&self.text) } else { self.text.clone() }
    }

    fn flags(&self) -> usize {
        let whole = self.word && !self.regex;
        [(self.case, 4), (whole, 2), (self.regex, 0x0020_0000 | 0x0080_0000)].iter().filter(|f| f.0).map(|f| f.1).sum()
    }
}

/// The first match between `from` and `to`; `to` before `from` searches backwards. Err = the expression makes no sense.
pub(super) fn first(e: HWND, q: &Query, from: isize, to: isize) -> Result<Option<(isize, isize)>, ()> {
    let needle = q.needle();
    if needle.is_empty() {
        return Ok(None);
    }
    send(e, SCI_SETSEARCHFLAGS, q.flags(), 0);
    send(e, SCI_SETTARGETRANGE, from as usize, to);
    let at = sci::with(e, SCI_SEARCHINTARGET, needle.len(), &needle);
    if at < 0 && send(e, SCI_GETSTATUS, 0, 0) != 0 {
        send(e, SCI_SETSTATUS, 0, 0);
        return Err(());
    }
    Ok((at >= 0).then(|| (at, send(e, SCI_GETTARGETEND, 0, 0))))
}

/// All matches from `a` to `b`, `most` of them.
pub(super) fn all(e: HWND, q: &Query, a: isize, b: isize, most: usize) -> Result<Vec<(isize, isize)>, ()> {
    let (mut out, mut at) = (Vec::new(), a);
    while out.len() < most && at <= b {
        let Some((x, y)) = first(e, q, at, b)? else { break };
        if y > x {
            out.push((x, y)); // "^" and "x*" also match nothing at all: that is no place to show
        }
        at = if y > x { y } else { send(e, SCI_POSITIONAFTER, y as usize, 0).max(y + 1) };
    }
    Ok(out)
}

/// Replaces the match the target stands on; gives where it ends now.
fn put(e: HWND, q: &Query) -> isize {
    let with = if q.escapes || q.regex { unescape_kept(&q.with, q.regex) } else { q.with.clone() };
    let msg = if q.regex { SCI_REPLACETARGETRE } else { SCI_REPLACETARGET };
    sci::with(e, msg, with.len(), &with);
    send(e, SCI_GETTARGETEND, 0, 0)
}

/// In an expression "\1" is a group and "\\" is Scintilla's to read; only line ends and tabs are put in here.
fn unescape_kept(s: &str, regex: bool) -> String {
    if !regex {
        return unescape(s);
    }
    let (mut out, mut it) = (String::new(), s.chars());
    while let Some(c) = it.next() {
        match (c, if c == '\\' { it.next() } else { None }) {
            ('\\', Some('n')) => out.push('\n'),
            ('\\', Some('r')) => out.push('\r'),
            ('\\', Some('t')) => out.push('\t'),
            ('\\', Some(other)) => out.extend(['\\', other]),
            _ => out.push(c),
        }
    }
    out
}

/// Replaces the match `a..b` when it still is one.
pub(super) fn replace_one(e: HWND, q: &Query, a: isize, b: isize) -> Option<isize> {
    (first(e, q, a, b) == Ok(Some((a, b)))).then(|| put(e, q))
}

/// Replaces every match from `a` to `b` in one step for Undo.
pub(super) fn replace_all(e: HWND, q: &Query, a: isize, b: isize) -> Result<usize, ()> {
    let (mut at, mut end, mut n, mut wrong) = (a, b, 0, false);
    sci::one_step(e, || {
        while at <= end {
            let (x, y) = match first(e, q, at, end) {
                Ok(Some(m)) => m,
                Ok(None) => break,
                Err(()) => {
                    wrong = true;
                    break;
                }
            };
            let to = put(e, q);
            end += to - y;
            n += 1;
            at = if y > x { to } else { send(e, SCI_POSITIONAFTER, to as usize, 0).max(to + 1) };
        }
    });
    if wrong { Err(()) } else { Ok(n) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::{DestroyWindow, HWND_MESSAGE};

    fn q(text: &str, with: &str) -> Query {
        Query { text: text.into(), with: with.into(), ..Query::default() }
    }

    /// The text after replacing everything, and how many there were.
    fn run(text: &str, q: &Query) -> Result<(String, usize), ()> {
        let e = sci::create(HWND_MESSAGE, 1);
        sci::load(e, text);
        let n = replace_all(e, q, 0, sci::len(e));
        let now = sci::text(e);
        if n.is_ok_and(|n| n > 0) {
            send(e, SCI_UNDO, 0, 0);
            assert_eq!(sci::text(e), text, "one step back undoes all");
        }
        unsafe { DestroyWindow(e) };
        n.map(|n| (now, n))
    }

    #[test]
    fn plain_words_in_any_case_and_script() {
        assert_eq!(run("Да да дА!", &q("да", "нет")), Ok(("нет нет нет!".into(), 3)));
        assert_eq!(run("aaa", &q("aa", "b")), Ok(("ba".into(), 1)));
        assert_eq!(run("abc", &q("", "x")), Ok(("abc".into(), 0)));
        assert_eq!(run("Cat cat", &Query { case: true, ..q("cat", "dog") }), Ok(("Cat dog".into(), 1)));
        assert_eq!(run("cat concat", &Query { word: true, ..q("cat", "dog") }), Ok(("dog concat".into(), 1)));
        assert_eq!(run("a.b", &q(".", r"\n")), Ok((r"a\nb".into(), 1)));
    }

    #[test]
    fn escapes_and_expressions() {
        assert_eq!(run("a\nb\n", &Query { escapes: true, ..q(r"\n", ";") }), Ok(("a;b;".into(), 2)));
        assert_eq!(run("k1=v1 k2=v2", &Query { regex: true, ..q(r"(\w+)=(\w+)", r"\2=\1") }), Ok(("v1=k1 v2=k2".into(), 2)));
        assert_eq!(run("a\nb", &Query { regex: true, ..q("^", "> ") }), Ok(("> a\n> b".into(), 2)));
        assert_eq!(run("a", &Query { regex: true, ..q("(", "") }), Err(()));
    }

    #[test]
    fn places_are_listed_up_to_the_limit() {
        let e = sci::create(HWND_MESSAGE, 1);
        sci::load(e, "x x x x");
        assert_eq!(all(e, &q("x", ""), 0, 7, 3), Ok(vec![(0, 1), (2, 3), (4, 5)]));
        assert_eq!(first(e, &q("x", ""), 7, 0), Ok(Some((6, 7))), "backwards");
        assert_eq!(all(e, &Query { regex: true, ..q("y*", "") }, 0, 7, 9), Ok(vec![]));
        unsafe { DestroyWindow(e) };
    }
}
