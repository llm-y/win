use winy_common::{Lang, tables};

/// (Russian name, English name, tool); the position + 1 is the icon in wintools.exe.
pub(crate) const WT_LINKS: [(&str, &str, &str); 9] = [
    ("Winypad", "Winypad", "notepad"),
    ("Калькулятор Winy", "Winy Calculator", "calc"),
    ("Редактор реестра Winy", "Winy Registry Editor", "regedit"),
    ("Просмотр событий Winy", "Winy Event Viewer", "events"),
    ("Диспетчер устройств Winy", "Winy Device Manager", "devices"),
    ("Управление дисками Winy", "Winy Disk Management", "disks"),
    ("Плеер Winy", "Winy Player", "player"),
    ("Уведомления Winy", "Winy Notifications", "notify"),
    ("Winy PDF", "Winy PDF", "pdf"),
];

/// What the shortcut of Winypad was called up to v0.8.25, in each language.
pub(crate) const OLD_NOTEPAD: [&str; 13] = ["Winy Notepad", "Блокнот Winy", "Winy メモ帳", "Winy Bloco de Notas", "Winy 记事本", "Winy 記事本", "Winy Bloc de notas",
    "Winy Editor", "Winy Bloc-notes", "Winy Not Defteri", "Winy Блокнот", "Winy Poznámkový blok", "Winy 메모장"];

pub(crate) fn names(ru: &'static str, en: &'static str) -> Vec<&'static str> {
    // A pin may use an earlier UI language. Keep the two original names and
    // follow the installer's language cycle, including future additions.
    let mut names = if ru == en { vec![en] } else { vec![ru, en] };
    let mut lang = Lang::En;
    loop {
        if let Some(name) = tables::text(lang, en) {
            if !names.contains(&name) { names.push(name); }
        }
        lang = lang.next();
        if lang == Lang::En { break; }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_a_known_shortcut_for_each_tool() {
        let mut all = std::collections::HashSet::new();
        for (ru, en, tool) in WT_LINKS {
            let candidates = names(ru, en);
            let mut lang = Lang::En;
            loop {
                let fallback = if lang == Lang::Ru { ru } else { en };
                let name = tables::text(lang, en).unwrap_or(fallback);
                assert!(candidates.contains(&name), "{tool}: {lang:?} {name}");
                assert!(name.contains("Winy") && !name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']));
                if !matches!(lang, Lang::Ru | Lang::En) && !["Winypad", "Winy PDF"].contains(&en) { // a name of its own, the same everywhere
                    assert!(tables::text(lang, en).is_some(), "{tool}: {lang:?} missing");
                }
                lang = lang.next();
                if lang == Lang::En { break; }
            }
            assert!(candidates.contains(&en) && candidates.contains(&ru));
            for name in candidates {
                assert!(!OLD_NOTEPAD.contains(&name), "an old name comes back: {name}");
                assert!(all.insert(name.to_lowercase()), "duplicate shortcut: {name}");
            }
        }
    }
}
