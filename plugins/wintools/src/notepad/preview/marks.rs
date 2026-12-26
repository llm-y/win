//! What a line of Markdown is: a heading, an item of a list, the edge of a code block, a row of a table.

/// `[name]: address`
pub(super) fn definition(l: &str) -> Option<(&str, &str)> {
    let (name, to) = l.trim_start().strip_prefix('[')?.split_once("]:")?;
    Some((name, to.split_whitespace().next()?.trim_matches(['<', '>'])))
}

pub(super) fn indent(l: &str) -> usize {
    l.chars().take_while(|c| matches!(c, ' ' | '\t')).map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

/// `l` without its first `n` columns of space.
pub(super) fn dedent(l: &str, n: usize) -> &str {
    let mut left = n;
    let mut s = l;
    while left > 0 {
        match s.as_bytes().first() {
            Some(b' ') => left -= 1,
            Some(b'\t') => left = left.saturating_sub(4),
            _ => break,
        }
        s = &s[1..];
    }
    s
}

pub(super) fn fence(l: &str) -> Option<&str> {
    let t = l.trim_start();
    let n = t.bytes().take_while(|b| *b == b'`').count().max(t.bytes().take_while(|b| *b == b'~').count());
    (n >= 3 && indent(l) < 4 && !t[n..].contains('`')).then(|| &t[..n])
}

pub(super) fn heading(l: &str) -> Option<(usize, &str)> {
    let t = l.trim();
    if let Some((tag, rest)) = t.strip_prefix("<h").and_then(|x| x.split_once('>')) {
        // <h1 align="center">words</h1> on a line of its own
        let n = tag.chars().next().and_then(|c| c.to_digit(10)).filter(|n| (1..=6).contains(n))? as usize;
        return Some((n, rest.strip_suffix(&format!("</h{n}>"))?.trim()));
    }
    let n = t.bytes().take_while(|b| *b == b'#').count();
    let words = &t[n..];
    ((1..=6).contains(&n) && indent(l) < 4 && (words.is_empty() || words.starts_with([' ', '\t']))).then(|| {
        let cut = words.trim_end_matches('#');
        (n, if cut.is_empty() || cut.ends_with(' ') { cut.trim() } else { words.trim() })
    })
}

pub(super) fn rule(l: &str) -> bool {
    let t: String = l.split_whitespace().collect();
    t.len() >= 3 && ['-', '*', '_'].iter().any(|c| t.chars().all(|x| x == *c))
}

/// The mark of a list item and the column its words start at.
pub(super) fn item(l: &str) -> Option<(&str, usize)> {
    let t = l.trim_start();
    let digits = t.bytes().take_while(u8::is_ascii_digit).count();
    let mark = if t.starts_with(['-', '*', '+']) { 1 } else if (1..=9).contains(&digits) && t[digits..].starts_with(['.', ')']) { digits + 1 } else { return None };
    let after = &t[mark..];
    if !after.is_empty() && !after.starts_with([' ', '\t']) || rule(l) {
        return None;
    }
    let space = indent(after);
    Some((&t[..mark], indent(l) + mark + if (1..=4).contains(&space) { space } else { 1 }))
}

pub(super) fn cells(l: &str) -> Vec<String> {
    let t = l.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let mut v = vec![String::new()];
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => _ = chars.next().map(|c| v.last_mut().unwrap().push(c)),
            '|' => v.push(String::new()),
            c => v.last_mut().unwrap().push(c),
        }
    }
    if v.len() > 1 && v.last().is_some_and(|c| c.trim().is_empty()) {
        v.pop();
    }
    v.iter().map(|c| c.trim().to_string()).collect()
}

/// The line under a table's head: how each column stands.
pub(super) fn columns(l: &str) -> Option<Vec<&'static str>> {
    if !l.contains('-') || !l.contains('|') {
        return None;
    }
    cells(l).iter().map(|c| {
        let bar = c.trim_matches(':');
        (!bar.is_empty() && bar.bytes().all(|b| b == b'-')).then(|| match (c.starts_with(':'), c.ends_with(':')) { (true, true) => "\\qc", (_, true) => "\\qr", _ => "\\ql" })
    }).collect()
}

/// Whether `l` ends the paragraph above it.
pub(super) fn breaks(l: &str) -> bool {
    l.trim().is_empty() || fence(l).is_some() || heading(l).is_some() || rule(l) || l.trim_start().starts_with('>') || item(l).is_some_and(|(m, _)| m.len() == 1 || m.starts_with('1'))
}
