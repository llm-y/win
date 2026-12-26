//! Markdown to the RTF that Windows' text box shows: headings, lists, tables, quotes, code. Pure. Pictures are only named: the
//! preview never fetches anything.
use super::inline::{DIM, Out, TEXT, is_web};
use super::marks::*;

/// The page around the words: its colours as 0xBBGGRR, its width in twips, the letters in half points.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Sheet {
    pub(super) text: u32,
    pub(super) dim: u32,
    pub(super) code: u32,
    pub(super) line: u32,
    pub(super) accent: u32,
    pub(super) width: i32,
    pub(super) size: i32,
}

const STEP: i32 = 360; // one level of a list or quote
const EDGE: i32 = 260; // left of everything

/// The colour of link `n`: the accent with `n` in the low bits, too little to see. That is how a click finds its address.
fn link_colour(accent: u32, n: usize) -> u32 {
    let n = n as u32;
    accent & 0xF0_F0F0 | n & 15 | (n >> 4 & 15) << 8 | (n >> 8 & 15) << 16
}

/// Which link has this colour.
pub(super) fn link_of(accent: u32, c: u32) -> Option<usize> {
    (c & 0xF0_F0F0 == accent & 0xF0_F0F0).then_some((c & 15 | (c >> 8 & 15) << 4 | (c >> 16 & 15) << 8) as usize)
}

/// The RTF of `md` and the addresses of its links.
pub(super) fn render(md: &str, sheet: &Sheet) -> (String, Vec<String>) {
    let lines: Vec<&str> = md.lines().collect();
    let mut p = Page { out: Out { rtf: String::with_capacity(md.len() * 2), links: Vec::new(), names: names(&lines) }, sheet: *sheet, bullet: None };
    let body = p.front(&lines);
    p.blocks(&lines[body..], 0, 0);
    let mut colours = String::new();
    let links = (0..p.out.links.len()).map(|n| link_colour(sheet.accent, n));
    for c in [sheet.text, sheet.dim, sheet.code, sheet.line].into_iter().chain(links) {
        colours.push_str(&format!("\\red{}\\green{}\\blue{};", c & 255, c >> 8 & 255, c >> 16 & 255));
    }
    let head = "{\\rtf1\\ansi\\ansicpg1252\\deff0\\uc1{\\fonttbl{\\f0\\fswiss Segoe UI;}{\\f1\\fmodern Consolas;}}";
    (format!("{head}{{\\colortbl;{colours}}}\\viewkind4\\plain\n{}}}", p.out.rtf), p.out.links)
}

fn names(lines: &[&str]) -> Vec<(String, String)> {
    lines.iter().filter_map(|l| definition(l)).map(|(n, to)| (n.to_lowercase(), to.into())).collect()
}

struct Page {
    out: Out,
    sheet: Sheet,
    bullet: Option<String>, // waits for the first line of its list item
}

impl Page {
    /// Notes for programs at the very top, between two lines of `---`: shown as code. The lines used.
    fn front(&mut self, lines: &[&str]) -> usize {
        if lines.first().map(|l| l.trim_end()) != Some("---") {
            return 0;
        }
        let Some(end) = lines[1..].iter().position(|l| l.trim_end() == "---").filter(|n| *n > 0 && lines[1].contains(':')) else { return 0 };
        self.code(&lines[1..=end], 0);
        end + 2
    }

    fn start(&mut self, ind: i32, before: i32, after: i32, how: &str) {
        let ind = ind + EDGE;
        match self.bullet.take() {
            Some(b) => {
                self.out.raw(&format!("\\pard\\fi-{STEP}\\li{ind}\\tx{ind}\\sb{before}\\sa{after}{how} "));
                self.out.plain(&b);
                self.out.raw("\\tab ");
            }
            None => self.out.raw(&format!("\\pard\\li{ind}\\sb{before}\\sa{after}{how} ")),
        }
    }

    fn blocks(&mut self, lines: &[&str], ind: i32, deep: usize) {
        let size = self.sheet.size;
        let mut i = 0;
        while i < lines.len() {
            let l = lines[i];
            if l.trim().is_empty() || definition(l).is_some() {
                i += 1;
            } else if let Some(mark) = fence(l) {
                let n = lines[i + 1..].iter().position(|x| x.trim().starts_with(mark) && x.trim().trim_matches(['`', '~']).is_empty()).unwrap_or(lines.len() - i - 1);
                let cut: Vec<&str> = lines[i + 1..i + 1 + n].iter().map(|x| dedent(x, indent(l))).collect();
                self.code(&cut, ind);
                i += n + 2;
            } else if let Some((n, words)) = heading(l) {
                self.heading(n, words, ind);
                i += 1;
            } else if rule(l) {
                self.row(ind, &[self.sheet.width - ind], "\\clbrdrb\\brdrs\\brdrw10\\brdrcf4", |o, _| o.raw("\\fs8 "));
                i += 1;
            } else if l.trim_start().starts_with("<!--") {
                i += lines[i..].iter().position(|x| x.contains("-->")).map_or(lines.len(), |n| n + 1);
            } else if l.trim_start().starts_with('>') && deep < 8 {
                let n = lines[i..].iter().position(|x| breaks(x) && !x.trim_start().starts_with('>')).unwrap_or(lines.len() - i);
                let inner: Vec<&str> = lines[i..i + n].iter().map(|x| x.trim_start().strip_prefix('>').map_or(*x, |r| r.strip_prefix(' ').unwrap_or(r))).collect();
                self.out.raw("{\\i");
                self.blocks(&inner, ind + STEP, deep + 1);
                self.out.raw("}");
                i += n;
            } else if let Some((mark, col)) = item(l).filter(|_| deep < 8) {
                i += self.item(&lines[i..], mark, col, ind, deep);
            } else if let Some(how) = lines.get(i + 1).filter(|_| l.contains('|')).and_then(|x| columns(x)).filter(|h| h.len() == cells(l).len()) {
                let n = lines[i + 2..].iter().position(|x| !x.contains('|')).unwrap_or(lines.len() - i - 2);
                self.table(cells(l), &how, &lines[i + 2..i + 2 + n], ind);
                i += n + 2;
            } else if indent(l) >= 4 {
                let n = lines[i..].iter().position(|x| indent(x) < 4 && !x.trim().is_empty()).unwrap_or(lines.len() - i);
                let end = lines[i..i + n].iter().rposition(|x| !x.trim().is_empty()).map_or(0, |e| e + 1);
                let cut: Vec<&str> = lines[i..i + end].iter().map(|x| dedent(x, 4)).collect();
                self.code(&cut, ind);
                i += n;
            } else {
                let mut n = 1;
                let under = |x: &str, c: char| !x.trim().is_empty() && x.trim().chars().all(|y| y == c);
                while i + n < lines.len() && !breaks(lines[i + n]) && !under(lines[i + n], '=') {
                    n += 1;
                }
                let words = lines[i..i + n].iter().map(|x| x.trim_start()).collect::<Vec<_>>().join("\n");
                let level = lines.get(i + n).and_then(|x| if under(x, '=') { Some(1) } else if under(x, '-') { Some(2) } else { None });
                match level {
                    Some(level) => self.heading(level, words.trim(), ind),
                    None => {
                        self.start(ind, 0, 140, &format!("\\sl276\\slmult1\\f0\\fs{size}\\cf{TEXT}"));
                        self.out.inline(words.trim_end());
                        self.out.raw("\\par\n");
                    }
                }
                i += n + usize::from(level.is_some());
            }
        }
    }

    /// One item of a list with everything indented under it; the lines used.
    fn item(&mut self, lines: &[&str], mark: &str, col: usize, ind: i32, deep: usize) -> usize {
        let mut n = 1;
        while n < lines.len() {
            let x = lines[n];
            let inside = indent(x) >= col.min(indent(lines[0]) + 2);
            if x.trim().is_empty() {
                // an empty line belongs to the item only when more of it follows
                if lines[n..].iter().find(|y| !y.trim().is_empty()).is_none_or(|y| indent(y) < col.min(indent(lines[0]) + 2)) {
                    break;
                }
            } else if !inside && (breaks(x) || item(x).is_some() || lines[n - 1].trim().is_empty()) {
                break;
            }
            n += 1;
        }
        let mut own: Vec<&str> = vec![dedent(lines[0].trim_start().strip_prefix(mark).unwrap_or(""), 1)];
        own.extend(lines[1..n].iter().map(|x| dedent(x, col)));
        let task = own[0].trim_start();
        let boxed = [("[ ]", "☐"), ("[x]", "☑"), ("[X]", "☑")].iter().find(|b| task.starts_with(b.0));
        self.bullet = Some(boxed.map_or_else(|| if mark.len() == 1 { ["•", "◦", "▪"][(ind / STEP) as usize % 3].into() } else { mark.into() }, |b| b.1.into()));
        if boxed.is_some() {
            own[0] = task[3..].trim_start();
        }
        self.blocks(&own, ind + STEP, deep + 1);
        if self.bullet.is_some() {
            self.start(ind + STEP, 0, 60, "");
            self.out.raw("\\par\n");
        }
        n
    }

    fn heading(&mut self, n: usize, words: &str, ind: i32) {
        let size = self.sheet.size * [200, 160, 130, 112, 100, 100][n - 1] / 100;
        self.start(ind, 260, 120, &format!("\\keepn\\f0\\fs{size}\\cf{}\\b", if n == 6 { DIM } else { TEXT }));
        self.out.inline(words);
        self.out.raw("\\b0\\par\n");
    }

    /// A row of a table; `edge` are the borders and the colour of each cell.
    fn row(&mut self, ind: i32, widths: &[i32], edge: &str, cell: impl Fn(&mut Out, usize)) {
        self.bullet = None;
        let ind = ind + EDGE;
        self.out.raw(&format!("\\pard\\trowd\\trgaph110\\trleft{ind}"));
        let mut x = ind;
        for w in widths {
            x += w;
            self.out.raw(&format!("{edge}\\cellx{x}"));
        }
        for i in 0..widths.len() {
            self.out.raw("\\pard\\intbl\\li0\\fi0 ");
            cell(&mut self.out, i);
            self.out.raw("\\cell");
        }
        self.out.raw("\\row\n");
    }

    fn gap(&mut self) {
        self.out.raw("\\pard\\fs10\\par\n");
    }

    fn code(&mut self, lines: &[&str], ind: i32) {
        let size = self.sheet.size - 1;
        let text = lines.join("\n");
        self.row(ind, &[(self.sheet.width - ind).max(1000)], "\\clcbpat3", |o, _| {
            o.raw(&format!("\\f1\\fs{size}\\cf{TEXT} "));
            o.plain(&text);
        });
        self.gap();
    }

    fn table(&mut self, head: Vec<String>, how: &[&str], lines: &[&str], ind: i32) {
        let rows: Vec<Vec<String>> = lines.iter().map(|l| cells(l)).collect();
        // as wide as what stands in them, but no column is squeezed to nothing
        let long = |i: usize| rows.iter().chain([&head]).filter_map(|r| r.get(i)).map(|c| c.chars().count().clamp(4, 40) as i32).max().unwrap_or(4);
        let mut widths: Vec<i32> = (0..how.len()).map(|i| long(i) * self.sheet.size * 7 + 300).collect();
        let (all, room) = (widths.iter().sum::<i32>(), (self.sheet.width - ind).max(1000));
        if all > room {
            widths.iter_mut().for_each(|w| *w = (*w as i64 * room as i64 / all as i64) as i32);
        }
        let edge = ["t", "l", "b", "r"].map(|s| format!("\\clbrdr{s}\\brdrs\\brdrw10\\brdrcf4")).concat();
        let size = self.sheet.size;
        for (n, r) in [&head].into_iter().chain(&rows).enumerate() {
            let shade = if n == 0 { "\\clcbpat3" } else { "" };
            self.row(ind, &widths, &format!("{edge}{shade}"), |o, i| {
                o.raw(&format!("{}{{\\f0\\fs{size}\\cf{TEXT}{} ", how[i], if n == 0 { "\\b" } else { "" }));
                o.inline(r.get(i).map_or("", String::as_str));
                o.raw("}");
            });
        }
        self.gap();
    }
}

/// What a click on a link may do: a web page or a mail opens, `file.md` is a file next to this one; anything else does nothing.
#[derive(PartialEq, Debug)]
pub(super) enum To<'a> {
    Web(&'a str),
    File(&'a str),
    Nowhere,
}

pub(super) fn target(link: &str) -> To<'_> {
    let file = link.split(['#', '?']).next().unwrap_or("");
    if is_web(link) || link.starts_with("mailto:") {
        To::Web(link)
    } else if !file.is_empty() && !link.contains(':') && !link.starts_with(['/', '\\']) {
        To::File(file)
    } else {
        To::Nowhere
    }
}
