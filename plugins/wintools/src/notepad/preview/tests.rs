use super::page::{Sheet, To, link_of, render, target};

const SHEET: Sheet = Sheet { text: 0, dim: 0x777777, code: 0xEEEEEE, line: 0xCCCCCC, accent: 0xC06700, width: 9000, size: 21 };

/// The words of the page: the RTF after its head without the control words, `|` between cells.
fn words(md: &str) -> String {
    let rtf = render(md, &SHEET).0;
    let body = &rtf[rtf.find("\\viewkind4").unwrap() + 10..];
    let (mut out, mut c) = (String::new(), body.chars().peekable());
    while let Some(x) = c.next() {
        match x {
            '\\' if c.peek().is_some_and(char::is_ascii_alphabetic) => {
                let mut w = String::new();
                while let Some(y) = c.next_if(|y| y.is_ascii_alphanumeric() || *y == '-') {
                    w.push(y);
                }
                match w.as_str() {
                    "par" | "row" | "line" => out.push('\n'),
                    "cell" => out.push('|'),
                    "tab" => out.push(' '),
                    _ if w.starts_with('u') && w.len() > 2 => out.extend(char::from_u32(w[1..].parse::<i32>().map_or(63, |n| n as u16 as u32))),
                    _ => {}
                }
                c.next_if(|y| *y == ' ' || *y == '?');
            }
            '\\' => out.extend(c.next()),
            '{' | '}' | '\n' => {}
            _ => out.push(x),
        }
    }
    out
}

fn rtf(md: &str) -> String {
    render(md, &SHEET).0
}

#[test]
fn words_come_out_without_their_marks() {
    assert_eq!(words("# Judul #\n\nsatu\ndua  \ntiga"), "Judul\nsatu dua\ntiga\n");
    assert_eq!(words("a **b** *c* ~~d~~ `e*f*` \\*g\\* snake_case_name 2 * 3 * 4"), "a b c d e*f* *g* snake_case_name 2 * 3 * 4\n");
    assert_eq!(words("***x*** **a *b* c** __d__ _e_ **open"), "x a b c d e **open\n");
    assert_eq!(words("Judul\n=====\nisi\n---\nlagi & &amp; &lt;b&gt;<br>x <b>y</b>"), "Judul\nisi\nlagi & & <b>\nx y\n");
    assert_eq!(words("{x} \\ 漢字 😀 é").trim_end().chars().take(9).collect::<String>(), "{x} \\ 漢字 ");
}

#[test]
fn styles_are_groups_that_end() {
    assert!(rtf("**b**").contains("{\\b b}") && rtf("*i*").contains("{\\i i}") && !rtf("|a|\n|-|\n\nb").contains("\\b a\\cell") && rtf("~~s~~").contains("{\\strike s}"));
    assert!(rtf("# H").contains("\\fs42") && rtf("### H").contains("\\fs27"));
    for md in ["**a *b", "> - [ ] **x**\n> ```\n> {", "|a|b|\n|-|-|\n|{|}|", "[a](b", "`"] {
        let r = rtf(md).replace("\\\\", "").replace("\\{", "").replace("\\}", "");
        assert_eq!(r.matches('{').count(), r.matches('}').count(), "{md}");
    }
}

#[test]
fn lists_quotes_code_and_tables() {
    assert_eq!(words("- a\n  - b\n    lanjut\n- [x] c\n- [ ] d\n\n3. e\n4) f"), "• a\n◦ b lanjut\n☑ c\n☐ d\n3. e\n4) f\n");
    assert_eq!(words("> kutip\nlanjut\n\nluar"), "kutip lanjut\nluar\n");
    assert_eq!(words("```rs\nlet a = **1**;\n\n  x\n```\nz"), "let a = **1**;\n\n  x|\n\nz\n");
    assert_eq!(words("| A | B |\n|---|:-:|\n| 1 | a\\|b |\n| 2 |\n"), "A|B|\n1|a|b|\n2||\n\n");
    assert_eq!(words("---\ntitle: x\n---\n<!-- catatan\nx -->\nisi"), "title: x|\n\nisi\n");
    assert_eq!(words("a\n\n    kode *x*\n\nb"), "a\nkode *x*|\n\nb\n");
}

#[test]
fn a_link_is_found_by_its_colour() {
    let (r, links) = render("[a **b**](https://x.id/a_(b) \"t\") https://y.id/q. <https://z.id> ![foto](p.png) [n][Ref] [Ref] [tak]\n\n[ref]: lain.md", &SHEET);
    assert_eq!(links, ["https://x.id/a_(b)", "https://y.id/q", "https://z.id", "lain.md", "lain.md"]);
    assert!(r.contains("\\ul\\cf5 a {\\b b}") && !r.contains("p.png"));
    let colours: Vec<u32> = r[r.find("colortbl;").unwrap() + 9..r.find(";}\\view").unwrap()].split(';').map(|c| {
        let n: Vec<u32> = c.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect();
        n[0] | n[1] << 8 | n[2] << 16
    }).collect();
    assert_eq!(colours[4..].iter().map(|c| link_of(SHEET.accent, *c)).collect::<Vec<_>>(), (0..5).map(Some).collect::<Vec<_>>());
    assert_eq!(link_of(SHEET.accent, SHEET.dim), None);
}

#[test]
fn a_click_opens_pages_and_neighbours_only() {
    assert_eq!(target("https://a.id/x#y"), To::Web("https://a.id/x#y"));
    assert_eq!(target("docs/a.md#bagian"), To::File("docs/a.md"));
    for bad in ["#atas", "file:///C:/x.exe", "javascript:x", r"\\server\x", "/etc", "C:\\x.exe", ""] {
        assert_eq!(target(bad), To::Nowhere, "{bad}");
    }
}

#[test]
fn a_few_tags_do_what_they_say() {
    let (r, links) = render("<h1 align=\"center\">Winy</h1>\n<p><b>Unduh</b> <a href=\"a.md\"><i>di sini</i></a> <img src=\"x\" alt=\"logo\"><kbd>F1</kbd> <a>x</p>", &SHEET);
    assert!(r.contains("\\fs42") && r.contains("{\\b Unduh}") && r.contains("\\cf5 {\\i di sini}") && r.contains("[logo]") && r.contains("highlight3 F1}"));
    assert_eq!(links, ["a.md"]);
}

/// Any jumble of marks gives a page, and soon.
#[test]
fn nonsense_is_shown_not_feared() {
    let bits = ["*", "**", "_", "`", "```", "\n", "\n\n", "[", "](", ")", "]", "|", "|-|-|", "- ", "> ", "    ", "1. ", "# ", "<", ">", "&", ";", "\\", "é", "😀", "a", " ", "~~", "---", "!", "[ ]", "\t", "<b>", "</b>", "<a href=\"", "<h1>", "http://"];
    let mut n = 1u32;
    for _ in 0..3000 {
        let mut s = String::new();
        for _ in 0..30 {
            n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            s.push_str(bits[(n >> 16) as usize % bits.len()]);
        }
        render(&s, &SHEET);
    }
    render(&"> - ".repeat(5000), &SHEET);
    render(&"*a [".repeat(20_000), &SHEET);
}
