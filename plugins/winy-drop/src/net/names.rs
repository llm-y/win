//! File names as another device sends them: nothing it writes may leave the folder, hide its type or be a name Windows reserves.
use std::path::{Path, PathBuf};

const LONGEST: usize = 180;
const DEEPEST: usize = 16;

/// The folders and the name `sent` ("album/one.jpg") is saved under, each safe on its own.
pub fn safe(sent: &str) -> PathBuf {
    let parts: Vec<&str> = sent.split(['/', '\\']).filter(|p| !matches!(p.trim(), "" | "." | "..")).collect();
    let from = parts.len().saturating_sub(DEEPEST);
    let out: PathBuf = parts[from..].iter().map(|p| part(p)).collect();
    if out.as_os_str().is_empty() { "file".into() } else { out }
}

fn part(p: &str) -> String {
    let shown: String = p.chars().filter(|c| !c.is_control() && !hidden(*c)).map(|c| if "<>:\"|?*".contains(c) { '_' } else { c }).collect();
    let mut name = shown.trim().trim_end_matches(['.', ' ']).to_string();
    if name.encode_utf16().count() > LONGEST {
        let (stem, ext) = split(&name);
        let ext: String = ext.chars().take(20).collect();
        let mut n = 0;
        let stem: String = stem.chars().take_while(|c| { n += c.len_utf16(); n <= LONGEST - 40 }).collect();
        name = format!("{}{ext}", stem.trim_end()).trim_end_matches(['.', ' ']).to_string();
    }
    if name.is_empty() {
        return "file".into();
    }
    if reserved(&name) { format!("_{name}") } else { name }
}

/// Invisible marks and those that turn the reading direction: "photo\u{202E}gpj.exe" reads "photoexe.jpg".
fn hidden(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}')
}

/// CON, NUL, COM1.txt: devices, whatever the ending.
fn reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().trim_end().to_ascii_uppercase();
    let numbered = |p: &str| stem.strip_prefix(p).is_some_and(|n| matches!(n, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "0" | "¹" | "²" | "³"));
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$") || numbered("COM") || numbered("LPT")
}

fn split(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(i) if i > 0 => name.split_at(i),
        _ => (name, ""),
    }
}

/// `path`, or "name (2).ext" and so on: the n-th try.
pub fn numbered(path: &Path, n: u32) -> PathBuf {
    if n < 2 {
        return path.into();
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let (stem, ext) = split(&name);
    path.with_file_name(format!("{stem} ({n}){ext}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(sent: &str) -> String {
        safe(sent).components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
    }

    #[test]
    fn a_name_cannot_leave_the_folder() {
        assert_eq!(s("../../Windows/System32/x.dll"), "Windows/System32/x.dll");
        assert_eq!(s(r"..\..\Startup\x.exe"), "Startup/x.exe");
        assert_eq!(s(r"C:\Windows\x"), "C_/Windows/x");
        assert_eq!(s("/etc/passwd"), "etc/passwd");
        assert_eq!(s(r"\\server\share\x"), "server/share/x");
        assert_eq!(s(".. /x"), "x");
        for n in ["", "/", "..", "...", " . "] {
            assert_eq!(s(n), "file", "{n:?}");
        }
        assert!(safe("a/../../b").is_relative());
    }

    #[test]
    fn a_name_is_what_it_looks_like() {
        assert_eq!(s("photo\u{202E}gpj.exe"), "photogpj.exe");
        assert_eq!(s("report.pdf.exe. . "), "report.pdf.exe");
        assert_eq!(s("a.txt:hidden.exe"), "a.txt_hidden.exe");
        assert_eq!(s("line\nbreak\0.txt"), "linebreak.txt");
        assert_eq!(s("Foto liburan (1) é 日本.jpg"), "Foto liburan (1) é 日本.jpg");
    }

    #[test]
    fn names_windows_keeps_for_itself() {
        assert_eq!(s("NUL"), "_NUL");
        assert_eq!(s("com1.txt"), "_com1.txt");
        assert_eq!(s("console.txt"), "console.txt");
        assert_eq!(s("COM10"), "COM10");
    }

    #[test]
    fn a_long_name_keeps_its_type() {
        let n = s(&format!("{}.jpeg", "é".repeat(400)));
        assert!(n.ends_with(".jpeg") && n.chars().count() <= LONGEST, "{n}");
        assert!(safe(&"a/".repeat(500)).components().count() <= DEEPEST);
    }

    #[test]
    fn a_taken_name_gets_a_number() {
        assert_eq!(numbered(Path::new("a/b.tar"), 1), Path::new("a/b.tar"));
        assert_eq!(numbered(Path::new("a/b.jpg"), 2), Path::new("a/b (2).jpg"));
        assert_eq!(numbered(Path::new("a/.env"), 3), Path::new("a/.env (3)"));
    }
}
