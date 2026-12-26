//! Where recordings are kept: Recordings in the Music folder of this account. Nothing is sent anywhere.
use super::m4a;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use windows::Win32::{System::Com::CoTaskMemFree, UI::Shell::{FOLDERID_Music, KF_FLAG_DEFAULT, SHGetKnownFolderPath}};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Recording {
    pub(super) path: PathBuf,
    pub(super) name: String,
    /// None: the file has no end, the PC went off while it was written.
    pub(super) seconds: Option<u64>,
    pub(super) bytes: u64,
    when: SystemTime,
}

pub(super) fn folder() -> Option<PathBuf> {
    let music = unsafe {
        let p = SHGetKnownFolderPath(&FOLDERID_Music, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0.cast()));
        s?
    };
    Some(Path::new(&music).join("Recordings"))
}

/// The newest first.
pub(super) fn list(dir: &Path) -> Vec<Recording> {
    let mut all: Vec<Recording> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let (path, meta) = (e.path(), e.metadata().ok()?);
        if !meta.is_file() || meta.len() == 0 || !path.extension()?.eq_ignore_ascii_case("m4a") {
            return None;
        }
        let seconds = std::fs::File::open(&path).ok().and_then(|mut f| m4a::length(&mut f));
        Some(Recording { name: path.file_stem()?.to_string_lossy().into_owned(), seconds, bytes: meta.len(), when: meta.modified().ok()?, path })
    }).collect();
    all.sort_by(|a, b| b.when.cmp(&a.when).then_with(|| b.name.cmp(&a.name)));
    all
}

/// A path in `dir` that nothing has yet: "name", "name (2)", ...
pub(super) fn free(dir: &Path, name: &str) -> PathBuf {
    let first = dir.join(format!("{name}.m4a"));
    if !first.exists() {
        return first;
    }
    (2..).map(|n| dir.join(format!("{name} ({n}).m4a"))).find(|p| !p.exists()).unwrap_or(first)
}

/// What a file may be called: no signs that Windows refuses, no dot or blank at the end.
pub(super) fn clean(name: &str) -> Option<String> {
    let s: String = name.chars().filter(|c| !c.is_control() && !r#"\/:*?"<>|"#.contains(*c)).take(120).collect();
    let s = s.trim().trim_end_matches(['.', ' ']).to_string();
    (!s.is_empty()).then_some(s)
}

#[cfg(test)]
#[test]
fn names_and_the_list() {
    assert_eq!(clean(" a/b: c?. ").as_deref(), Some("ab c"));
    assert_eq!(clean("..."), None);
    let dir = std::env::temp_dir().join(format!("winy-recordings-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert!(list(&dir).is_empty());
    assert_eq!(free(&dir, "x"), dir.join("x.m4a"));
    std::fs::write(dir.join("x.m4a"), b"cut off").unwrap();
    std::fs::write(dir.join("notes.txt"), b"").unwrap();
    assert_eq!(free(&dir, "x"), dir.join("x (2).m4a"));
    let all = list(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(all.len() == 1 && all[0].name == "x" && all[0].seconds.is_none());
}
