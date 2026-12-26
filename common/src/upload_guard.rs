//! Upload guard: sites where an uploaded file can be read by anyone (Scribd and the like). The bar warns before an upload, by
//! window titles alone; Settings can also block the sites through the browsers' own policy. The list belongs to the user:
//! `%APPDATA%\Winy\upload-guard.txt`, a domain per line, and "warn off" while the warning is off. No file: the usual sites.
use crate::reg;
use std::path::PathBuf;

const DEFAULT: [&str; 4] = ["scribd.com", "slideshare.net", "studocu.com", "coursehero.com"];
const BROWSERS: [(&str, &str); 2] = [("Chrome", r"HKLM\SOFTWARE\Policies\Google\Chrome"), ("Edge", r"HKLM\SOFTWARE\Policies\Microsoft\Edge")];
/// What Winy itself added to each browser's list, so that only this is taken away again.
const RECORD: &str = r"HKLM\SOFTWARE\Winy\blocked-sites";
pub const POLICY: &str = "URLBlocklist";

#[derive(Clone, PartialEq, Debug)]
pub struct List {
    pub warn: bool,
    pub sites: Vec<String>,
}

fn file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join(r"Winy\upload-guard.txt"))
}

fn parse(text: Option<&str>) -> List {
    let Some(text) = text else { return List { warn: true, sites: DEFAULT.map(String::from).to_vec() } };
    let mut sites: Vec<String> = text.lines().filter_map(domain).collect();
    let mut seen = std::collections::HashSet::new();
    sites.retain(|s| seen.insert(s.clone()));
    List { warn: !text.lines().any(|l| l.trim() == "warn off"), sites }
}

pub fn load() -> List {
    parse(file().and_then(|p| std::fs::read_to_string(p).ok()).as_deref())
}

pub fn save(list: &List) -> bool {
    let Some(p) = file() else { return false };
    let _ = p.parent().map(std::fs::create_dir_all);
    let text = format!("{}{}\n", if list.warn { "" } else { "warn off\n" }, list.sites.join("\n"));
    std::fs::write(p, text).is_ok()
}

/// "https://www.Scribd.com/upload" -> "scribd.com". None when it is no site name.
pub fn domain(typed: &str) -> Option<String> {
    let t = typed.trim().to_ascii_lowercase();
    let t = t.split_once("://").map_or(t.as_str(), |x| x.1);
    let host = t.split(['/', '?', '#', ':']).next()?;
    let host = host.strip_prefix("www.").unwrap_or(host);
    let label = |l: &str| !l.is_empty() && l.len() <= 63 && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-');
    let (rest, top) = host.rsplit_once('.')?;
    (host.len() <= 100 && rest.split('.').all(label) && top.len() >= 2 && top.bytes().all(|c| c.is_ascii_alphabetic()) && key(host).len() >= 3).then(|| host.to_string())
}

/// The part of a domain that a page's title shows: "scribd" of "id.scribd.com".
fn key(domain: &str) -> &str {
    let rest = domain.rsplit_once('.').map_or(domain, |x| x.0);
    rest.split('.').rev().max_by_key(|l| l.len()).unwrap_or(rest)
}

/// How to call a site in a sentence.
pub fn name(domain: &str) -> &str {
    match domain {
        "scribd.com" => "Scribd",
        "slideshare.net" => "SlideShare",
        "studocu.com" => "Studocu",
        "coursehero.com" => "Course Hero",
        other => other,
    }
}

fn words(s: &str) -> impl Iterator<Item = &str> + Clone {
    s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty())
}

/// Whether whole words in a row spell the key: "course hero" and "coursehero", but not "x" in "excel".
fn spells(text: &str, key: &str, whole: bool) -> bool {
    let mut from = words(text);
    loop {
        let (mut left, mut run) = (key, from.clone());
        while !left.is_empty() {
            match run.next().and_then(|w| words(left).next().and_then(|_| left.strip_prefix(w))) {
                Some(l) => left = l.trim_start_matches('-'),
                None => break,
            }
        }
        if left.is_empty() && (!whole || run.next().is_none()) {
            return true;
        }
        if whole || from.next().is_none() {
            return false;
        }
    }
}

fn upload_word(w: &str) -> bool {
    w.starts_with("upload") || matches!(w, "unggah" | "mengunggah" | "hochladen" | "subir" | "téléverser" | "загрузить") || ["上传", "上傳", "アップロード", "업로드"].iter().any(|x| w.contains(x))
}

/// The site to warn about for a browser window with this title. `picking`: its "choose a file" dialog is open, so the site's
/// name is enough; without one the title itself has to speak of an upload (files can also be dragged onto the page).
pub fn risky<'a>(title: &str, picking: bool, sites: &'a [String]) -> Option<&'a str> {
    let title = title.to_lowercase();
    if !picking && !words(&title).any(upload_word) {
        return None;
    }
    let first = words(&title).next().is_some_and(upload_word);
    let hit = |s: &&String| {
        let k = key(s);
        if picking || first { spells(&title, k, false) } else { title.split([' ', '\u{a0}']).collect::<Vec<_>>().split(|w| matches!(*w, "|" | "-" | "–" | "—" | "·")).any(|part| spells(&part.join(" "), k, true)) }
    };
    sites.iter().find(hit).map(String::as_str)
}

/// The browsers' exe names (lower case) the warning looks at.
pub fn is_browser(exe: &str) -> bool {
    matches!(exe.rsplit(['\\', '/']).next().unwrap_or(exe), "chrome.exe" | "msedge.exe" | "firefox.exe" | "brave.exe" | "opera.exe" | "vivaldi.exe")
}

// ---- the block ----

/// From a browser's list (value name, site), the sites Winy added and the wanted ones: which values go, which come, and what is
/// Winy's afterwards. A rule that somebody else made is neither removed nor claimed.
type Plan = (Vec<String>, Vec<(String, String)>, Vec<String>);
fn plan(now: &[(String, String)], mine: &[String], want: &[String]) -> Plan {
    let gone: Vec<String> = now.iter().filter(|(_, s)| mine.contains(s) && !want.contains(s)).map(|x| x.0.clone()).collect();
    let mut free = (1..).map(|n: u32| n.to_string()).filter(|n| !now.iter().any(|x| x.0 == *n));
    let add: Vec<_> = want.iter().filter(|w| !now.iter().any(|x| x.1 == **w)).filter_map(|w| Some((free.next()?, w.clone()))).collect();
    let ours = want.iter().filter(|w| mine.contains(w) || add.iter().any(|a| a.1 == **w)).cloned().collect();
    (gone, add, ours)
}

fn record(browser: &str) -> Vec<String> {
    reg::get_text(RECORD, browser).unwrap_or_default().split(',').filter(|s| !s.is_empty()).map(String::from).collect()
}

/// The sites Winy blocks now.
pub fn blocked() -> Vec<String> {
    let mut all: Vec<String> = BROWSERS.iter().flat_map(|b| record(b.0)).collect();
    all.sort();
    all.dedup();
    all
}

/// Every entry of this browser's list (as "a, b") was added by Winy.
pub fn only_ours(browser: &str, entries: &str) -> bool {
    let mine = record(browser);
    !mine.is_empty() && entries.split(", ").all(|e| mine.iter().any(|m| m == e))
}

/// Blocks exactly these sites in Chrome and Edge (none: the block is lifted). Needs admin rights.
pub fn set_block(want: &[String]) -> bool {
    let mut ok = true;
    for (browser, key) in BROWSERS {
        let path = format!(r"{key}\{POLICY}");
        let now: Vec<_> = reg::values(&path).into_iter().filter_map(|(n, ty, d)| Some((n, reg::text(ty, &d)?))).collect();
        let mine = record(browser);
        let (gone, add, ours) = plan(&now, &mine, want);
        // the record first: a rule without one could never be taken away again
        let mut both = mine;
        both.extend(add.iter().map(|a| a.1.clone()));
        if !add.is_empty() && !reg::set_text(RECORD, browser, &both.join(",")) {
            ok = false;
            continue;
        }
        let done = gone.iter().all(|n| reg::delete_value(&path, n)) && add.iter().all(|(n, s)| reg::set_text(&path, n, s));
        ok &= done;
        if done {
            ok &= if ours.is_empty() { reg::delete_value(RECORD, browser) } else { reg::set_text(RECORD, browser, &ours.join(",")) };
        }
        // an empty key would still be there for the next program that looks for rules
        if reg::delete_empty_key(&path) {
            reg::delete_empty_key(key);
        }
    }
    reg::delete_empty_key(RECORD);
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: &[&str]) -> Vec<String> {
        x.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn what_people_type_becomes_a_domain() {
        for (typed, want) in [("scribd.com", "scribd.com"), (" https://www.Scribd.com/upload-document?x=1 ", "scribd.com"), ("id.scribd.com", "id.scribd.com"), ("my-site.co.id:443", "my-site.co.id")] {
            assert_eq!(domain(typed).as_deref(), Some(want), "{typed}");
        }
        for bad in ["", "scribd", "a b.com", "x.com", "*", "*.com", "scribd.com,evil", "-a.com", "foo..com", "1.2.3.4", "warn off", "# note", r"a\b.com"] {
            assert_eq!(domain(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_file_is_the_users() {
        assert_eq!(parse(None), List { warn: true, sites: v(&DEFAULT) });
        assert_eq!(parse(Some("warn off\nscribd.com\nscribd.com\nrubbish\n")), List { warn: false, sites: v(&["scribd.com"]) });
        assert_eq!(parse(Some("\n")), List { warn: true, sites: vec![] }, "an emptied list stays empty");
    }

    #[test]
    fn choosing_a_file_on_a_listed_site_warns() {
        let l = v(&DEFAULT);
        assert_eq!(risky("Nilai mahasiswa | Scribd - Google Chrome", true, &l), Some("scribd.com"));
        assert_eq!(risky("Share your notes - Course Hero and 3 more pages - Personal - Microsoft\u{200b} Edge", true, &l), Some("coursehero.com"));
        assert_eq!(risky("Inbox (3) - Gmail - Google Chrome", true, &l), None);
        assert_eq!(risky("Course: heroes of Rome - Moodle", true, &l), None);
        assert_eq!(risky("Excel", true, &v(&["cel.com"])), None, "whole words only");
        assert_eq!(risky("Drive - My-Site", true, &v(&["my-site.co.id"])), Some("my-site.co.id"));
        assert_eq!(risky("", true, &l), None);
    }

    #[test]
    fn without_a_dialog_the_title_must_speak_of_an_upload() {
        let l = v(&DEFAULT);
        for t in ["Upload a Document | Scribd - Google Chrome", "Upload to Scribd - Brave", "Unggah dokumen | Scribd", "Share and upload – SlideShare — Mozilla Firefox"] {
            assert!(risky(t, false, &l).is_some(), "{t}");
        }
        for t in ["Laporan keuangan | Scribd - Google Chrome", "How to upload files to Scribd - YouTube - Google Chrome", "Upload - Google Drive"] {
            assert_eq!(risky(t, false, &l), None, "{t}");
        }
    }

    #[test]
    fn a_title_costs_next_to_nothing() {
        let l = v(&DEFAULT);
        let t = std::time::Instant::now();
        for _ in 0..20_000 {
            std::hint::black_box(risky(std::hint::black_box("Laporan keuangan tahunan 2026 | Scribd and 12 more pages - Google Chrome"), false, &l));
        }
        let each = t.elapsed() / 20_000;
        println!("per title: {each:?}");
        assert!(each.as_micros() < 200, "{each:?}");
    }

    #[test]
    fn the_block_leaves_other_peoples_rules_alone() {
        let now = [("1".to_string(), "school-rule.org".to_string()), ("3".into(), "scribd.com".into())];
        // scribd.com was blocked by somebody else: neither claimed nor, later, removed
        let (gone, add, ours) = plan(&now, &[], &v(&["scribd.com", "studocu.com"]));
        assert_eq!((gone.len(), add, ours), (0, vec![("2".into(), "studocu.com".into())], v(&["studocu.com"])));
        // ours goes, theirs stays
        assert_eq!(plan(&now, &v(&["scribd.com"]), &[]), (v(&["3"]), vec![], vec![]));
        // the same list again changes nothing
        assert_eq!(plan(&now, &v(&["scribd.com"]), &v(&["scribd.com"])), (vec![], vec![], v(&["scribd.com"])));
    }
}
