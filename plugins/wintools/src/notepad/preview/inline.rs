//! The words inside a paragraph of Markdown: bold, italic, code, links. Pure: text in, RTF out.

/// The colours of a page and where its links lead.
pub(super) struct Out {
    pub(super) rtf: String,
    pub(super) links: Vec<String>,
    /// `[name]: address` lines of the text, names in small letters.
    pub(super) names: Vec<(String, String)>,
}

/// Entries of the colour table; the links follow, each with a colour of its own (see `super::link_colour`).
pub(super) const TEXT: usize = 1;
pub(super) const DIM: usize = 2;
pub(super) const LINK_0: usize = 5;
pub(super) const MOST_LINKS: usize = 4096;
/// Emphasis is looked for this far ahead, and nested this deep: a broken text must not make the preview crawl.
const AHEAD: usize = 4000;
const DEEP: usize = 8;

impl Out {
    pub(super) fn raw(&mut self, s: &str) {
        self.rtf.push_str(s);
    }

    pub(super) fn plain(&mut self, s: &str) {
        for c in s.chars() {
            match c {
                '\\' | '{' | '}' => self.rtf.extend(['\\', c]),
                '\n' => self.rtf.push_str("\\line "),
                '\t' => self.rtf.push_str("\\tab "),
                ' '..='~' => self.rtf.push(c),
                c if c < ' ' => {}
                c => c.encode_utf16(&mut [0; 2]).iter().for_each(|u| self.rtf.push_str(&format!("\\u{}?", *u as i16))),
            }
        }
    }

    fn group(&mut self, how: &str, f: impl FnOnce(&mut Out)) {
        self.rtf.push('{');
        self.rtf.push_str(how);
        f(self);
        self.rtf.push('}');
    }

    pub(super) fn code(&mut self, s: &str) {
        self.group("\\f1\\highlight3 ", |o| o.plain(s));
    }

    fn link(&mut self, to: &str, f: impl FnOnce(&mut Out)) {
        if to.is_empty() || self.links.len() >= MOST_LINKS {
            return f(self);
        }
        self.links.push(to.into());
        let how = format!("\\ul\\cf{} ", LINK_0 + self.links.len() - 1);
        self.group(&how, f);
    }

    pub(super) fn inline(&mut self, s: &str) {
        self.words(s, 0);
    }

    fn words(&mut self, s: &str, deep: usize) {
        if deep > DEEP {
            return self.plain(s);
        }
        let (mut i, mut from) = (0, 0); // from: where the plain text not written yet starts
        while i < s.len() {
            let rest = &s[i..];
            let before = s[..i].chars().next_back();
            let Some(done) = self.piece(s, i, from, rest, before, deep) else {
                i += rest.chars().next().map_or(1, char::len_utf8);
                continue;
            };
            i += done;
            from = i;
        }
        self.plain(&s[from..]);
    }

    /// Writes what starts at `rest`, after the plain text before it; its length. None = nothing special here.
    fn piece(&mut self, s: &str, i: usize, from: usize, rest: &str, before: Option<char>, deep: usize) -> Option<usize> {
        let first = rest.as_bytes()[0];
        let lead = &s[from..i];
        match first {
            b'\\' => {
                let c = rest[1..].chars().next().filter(|c| c.is_ascii_punctuation() || *c == '\n')?;
                self.plain(lead);
                self.plain(c.encode_utf8(&mut [0; 4]));
                Some(2)
            }
            b'\n' => {
                self.plain(lead.trim_end_matches(' '));
                self.raw(if lead.ends_with("  ") { "\\line " } else { " " });
                Some(1)
            }
            b'`' => {
                let n = run(rest, b'`');
                let (end, close) = (closing_ticks(&rest[n..], n)?, n);
                self.plain(lead);
                let code = rest[n..n + end].replace('\n', " ");
                let code = code.strip_prefix(' ').and_then(|c| c.strip_suffix(' ')).filter(|c| !c.trim().is_empty()).unwrap_or(&code).to_string();
                self.code(&code);
                Some(n + end + close)
            }
            b'!' if rest[1..].starts_with('[') => {
                let (alt, _, len) = self.bracket(&rest[1..])?;
                self.plain(lead);
                let alt = alt.to_string();
                self.group(&format!("\\i\\cf{DIM} "), |o| o.plain(&format!("[{}]", if alt.is_empty() { "…" } else { &alt })));
                Some(1 + len)
            }
            b'[' => {
                let (words, to, len) = self.bracket(rest)?;
                self.plain(lead);
                let words = words.to_string();
                self.link(&to, |o| o.words(&words, deep + 1));
                Some(len)
            }
            b'<' => self.angle(lead, rest, deep),
            b'&' => {
                let end = rest.bytes().take(10).position(|b| b == b';')?;
                let c = match &rest[1..end] {
                    "amp" => "&", "lt" => "<", "gt" => ">", "quot" => "\"", "apos" => "'", "nbsp" => "\u{a0}", "copy" => "©", "mdash" => "—", "ndash" => "–", "hellip" => "…",
                    _ => return None,
                };
                self.plain(lead);
                self.plain(c);
                Some(end + 1)
            }
            b'*' | b'_' | b'~' => {
                let n = run(rest, first);
                if first == b'_' && before.is_some_and(char::is_alphanumeric) || first == b'~' && n != 2 || n > 3 {
                    // the whole run is text: half of it must not be taken for a mark
                    self.plain(lead);
                    self.plain(&rest[..n]);
                    return Some(n);
                }
                let Some(end) = closing(rest, first, n) else {
                    self.plain(lead);
                    self.plain(&rest[..n]);
                    return Some(n);
                };
                self.plain(lead);
                let how = match (first, n) { (b'~', _) => "\\strike ", (_, 1) => "\\i ", (_, 2) => "\\b ", _ => "\\b\\i " };
                self.group(how, |o| o.words(&rest[n..end], deep + 1));
                Some(end + n)
            }
            b'h' if !before.is_some_and(char::is_alphanumeric) && is_web(rest) => {
                let end = rest.find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '`')).unwrap_or(rest.len());
                let mut url = rest[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', '*', '_', '\'']);
                if url.ends_with(')') && !url.contains('(') {
                    url = &url[..url.len() - 1];
                }
                self.plain(lead);
                self.link(url, |o| o.plain(url));
                Some(url.len())
            }
            _ => None,
        }
    }

    /// `[words](address "title")`, `[words][name]` or `[name]`: the words, the address, the length of it all.
    fn bracket<'a>(&self, s: &'a str) -> Option<(&'a str, String, usize)> {
        let mut depth = 0;
        let close = s.bytes().take(AHEAD).enumerate().find_map(|(i, b)| {
            match b { b'[' => depth += 1, b']' => depth -= 1, _ => {} }
            (depth == 0).then_some(i)
        })?;
        let (words, after) = (&s[1..close], &s[close + 1..]);
        if after.starts_with('(') {
            let mut depth = 0;
            let end = after.bytes().take(AHEAD).enumerate().find_map(|(i, b)| {
                match b { b'(' => depth += 1, b')' => depth -= 1, _ => {} }
                (depth == 0).then_some(i)
            })?;
            let inside = after[1..end].trim();
            let to = match inside.strip_prefix('<').and_then(|x| x.split_once('>')) {
                Some((to, _)) => to,
                None => inside.split_whitespace().next().unwrap_or(""),
            };
            return Some((words, to.into(), close + 1 + end + 1));
        }
        let named = |n: &str| self.names.iter().find(|x| x.0 == n.to_lowercase()).map(|x| x.1.clone());
        if let Some(end) = after.strip_prefix('[').and_then(|a| a.find(']')) {
            let name = &after[1..=end];
            return Some((words, named(if name.is_empty() { words } else { name })?, close + 1 + end + 2));
        }
        Some((words, named(words)?, close + 1))
    }

    /// `<https://…>` is a link, `<br>` a new line; the few tags people write into Markdown do what they say, any other is left out.
    fn angle(&mut self, lead: &str, rest: &str, deep: usize) -> Option<usize> {
        let end = rest.bytes().take(AHEAD).position(|b| b == b'>')?;
        let inside = &rest[1..end];
        if is_web(inside) || inside.starts_with("mailto:") {
            self.plain(lead);
            self.link(inside, |o| o.plain(inside));
            return Some(end + 1);
        }
        let name = inside.trim_start_matches('/');
        if !name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '!') {
            return None;
        }
        self.plain(lead);
        let tag = name.split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or("").to_ascii_lowercase();
        let how = match tag.as_str() {
            "br" => {
                self.raw("\\line ");
                return Some(end + 1);
            }
            "img" => {
                self.group(&format!("\\i\\cf{DIM} "), |o| o.plain(&format!("[{}]", attribute(inside, "alt").unwrap_or("…"))));
                return Some(end + 1);
            }
            "b" | "strong" => "\\b ",
            "i" | "em" => "\\i ",
            "code" | "kbd" => "\\f1\\highlight3 ",
            "a" => "",
            _ => return Some(end + 1),
        };
        let close = format!("</{tag}>");
        let Some(n) = rest[end + 1..].find(&close).filter(|n| !inside.starts_with('/') && *n < AHEAD) else { return Some(end + 1) };
        let words = &rest[end + 1..end + 1 + n];
        if tag == "a" {
            self.link(attribute(inside, "href").unwrap_or(""), |o| o.words(words, deep + 1));
        } else {
            self.group(how, |o| o.words(words, deep + 1));
        }
        Some(end + 1 + n + close.len())
    }
}

/// `name="value"` of a tag.
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let after = tag.split_once(&format!("{name}=\""))?.1;
    after.split_once('"').map(|x| x.0).filter(|v| !v.is_empty())
}

pub(super) fn is_web(s: &str) -> bool {
    s.starts_with("https://") || s.starts_with("http://")
}

fn run(s: &str, b: u8) -> usize {
    s.bytes().take_while(|x| *x == b).count()
}

/// Where a run of exactly `n` backticks starts.
fn closing_ticks(s: &str, n: usize) -> Option<usize> {
    let mut i = 0;
    while let Some(at) = s[i..].find('`') {
        let k = run(&s[i + at..], b'`');
        if k == n {
            return Some(i + at);
        }
        i += at + k;
    }
    None
}

/// Where the run of `n` marks that ends the one at the start of `s` begins. Marks stand close to their words.
fn closing(s: &str, mark: u8, n: usize) -> Option<usize> {
    let b = s.as_bytes();
    if b.get(n).is_none_or(u8::is_ascii_whitespace) {
        return None;
    }
    let mut i = n;
    while i < b.len().min(AHEAD) {
        match b[i] {
            b'\\' => i += 2,
            b'`' => i += closing_ticks(&s[i + run(&s[i..], b'`')..], run(&s[i..], b'`')).map_or(0, |e| e + run(&s[i..], b'`')) + run(&s[i..], b'`'),
            x if x == mark => {
                let k = run(&s[i..], mark);
                let word_after = s[i + k..].chars().next().is_some_and(char::is_alphanumeric);
                if (k == n || k == 3 && n < 3) && !b[i - 1].is_ascii_whitespace() && !(mark == b'_' && word_after) {
                    return Some(i + k - n);
                }
                i += k;
            }
            _ => i += 1,
        }
    }
    None
}
