//! File types and Windows programs that Winy registers as handlers and redirects: shared by the installer (wintools and
//! Photo Viewer) and by the Default apps page of rust-settings, so the lists cannot drift apart.

/// Windows' programs that wintools stands in for. mmc.exe: only eventvwr/devmgmt/diskmgmt.msc, the rest passes through.
pub const WT_REPLACES: [&str; 5] = ["notepad.exe", "calc.exe", "regedit.exe", "mmc.exe", "wmplayer.exe"];

/// (ProgID, name in "Open with" and RegisteredApplications, wintools command, what it is, extensions).
pub const WT_TYPES: [(&str, &str, &str, &str, &[&str]); 4] = [
    ("WinyText", "Winypad", "notepad", "Text file", &["txt", "log", "ini", "cfg", "md", "env"]),
    ("WinyMedia", "Winy Player", "player", "Media file", &["mp3", "wav", "wma", "m4a", "aac", "flac", "ogg", "opus", "mp4", "m4v", "mkv", "avi", "wmv", "mov", "webm", "3gp"]),
    ("WinyPdf", "Winy PDF", "pdf", "PDF document", &["pdf"]),
    ("WinyPaint", "Winy Paint", "paint", "Picture", &["png", "jpg", "jpeg", "bmp", "gif", "tif", "tiff", "webp"]),
];

/// Photo Viewer's types, in step with photoview's EXTS.
pub const PV_EXTS: [&str; 11] = ["jpg", "jpeg", "jfif", "png", "bmp", "gif", "tif", "tiff", "webp", "heic", "avif"];
pub const PV_PROG: &str = "WinyPhoto";
pub const PV_APP: &str = "Winy Photo Viewer";

/// "Edit in Notepad" of the right-click menu: a shell extension of Microsoft's Store app, which starts that app itself, past
/// the redirect of notepad.exe.
pub const STORE_NOTEPAD_MENU: &str = "{CA6CC9F1-867A-481E-951E-A28C5E4F01EA}";

/// What stands in its place, in Windows' menu and in the one of Winy Explorer.
pub fn edit_label() -> &'static str {
    crate::t!("Изменить в Winypad", "Edit in Winypad", ja: "Winypad で編集", pt: "Editar no Winypad", zh: "用 Winypad 编辑", es: "Editar en Winypad", de: "In Winypad bearbeiten", fr: "Modifier dans Winypad", tr: "Winypad'de düzenle", tw: "用 Winypad 編輯", uk: "Редагувати у Winypad", cs: "Upravit ve Winypad", ko: "Winypad에서 편집")
}

/// Whether the right-click menu offers Winypad for a file: not for what is plainly no text. Told by the name alone, since
/// a look inside would fetch a file that is only in the cloud.
pub fn may_be_text(path: &std::path::Path) -> bool {
    const NO_TEXT: [&str; 46] = ["exe", "dll", "sys", "msi", "msix", "appx", "cab", "iso", "img", "vhd", "vhdx", "lnk", "url", "zip", "7z", "rar",
        "gz", "xz", "bz2", "zst", "tar", "jar", "apk", "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp", "epub", "ttf", "otf",
        "ico", "psd", "db", "sqlite", "pst", "ost", "bin", "dat", "woff", "woff2"];
    let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let ext = ext.as_str();
    !NO_TEXT.contains(&ext) && !PV_EXTS.contains(&ext) && !WT_TYPES[1].4.contains(&ext)
}

#[cfg(test)]
#[test]
fn notepad_is_offered_for_text_only() {
    let text = |n: &str| may_be_text(std::path::Path::new(n));
    assert!(text("a.txt") && text("b.RS") && text("Makefile") && text(".gitignore"));
    assert!(!text("a.EXE") && !text("b.jpg") && !text("c.mp4") && !text("d.docx") && !text("e.lnk"));
}
