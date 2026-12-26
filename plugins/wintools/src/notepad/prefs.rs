//! What Notepad remembers between starts: font, view switches, indentation, recent files. One small text file.
use std::cell::RefCell;
use std::path::PathBuf;

pub(super) const MOST_RECENT: usize = 15;

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Prefs {
    pub(super) face: String,
    /// Hundredths of a point.
    pub(super) size: u32,
    pub(super) bold: bool,
    pub(super) italic: bool,
    pub(super) wrap: bool,
    pub(super) numbers: bool,
    pub(super) marks: bool,
    pub(super) guides: bool,
    pub(super) suggest: bool,
    pub(super) spaces: bool,
    pub(super) tab: usize,
    pub(super) preview: bool,
    /// Whether removing Microsoft's Notepad was offered (store.rs).
    pub(super) asked_store: bool,
    pub(super) recent: Vec<PathBuf>,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            face: "Consolas".into(), size: 1100, bold: false, italic: false, wrap: true, numbers: true, marks: false, guides: true, suggest: true,
            spaces: false, tab: 4, preview: false, asked_store: false, recent: Vec::new(),
        }
    }
}

impl Prefs {
    fn parse(s: &str) -> Prefs {
        let mut p = Prefs::default();
        for (key, v) in s.lines().filter_map(|l| l.split_once('=')) {
            let on = v == "1";
            match key {
                "face" if !v.is_empty() => p.face = v.into(),
                "size" => p.size = v.parse().unwrap_or(p.size).clamp(400, 9600),
                "bold" => p.bold = on,
                "italic" => p.italic = on,
                "wrap" => p.wrap = on,
                "numbers" => p.numbers = on,
                "marks" => p.marks = on,
                "guides" => p.guides = on,
                "suggest" => p.suggest = on,
                "preview" => p.preview = on,
                "asked_store" => p.asked_store = on,
                "spaces" => p.spaces = on,
                "tab" => p.tab = v.parse().unwrap_or(p.tab).clamp(1, 16),
                "recent" if p.recent.len() < MOST_RECENT => p.recent.push(v.into()),
                _ => {}
            }
        }
        p
    }

    fn write(&self) -> String {
        let b = |v: bool| u8::from(v);
        let mut s = format!(
            "face={}\nsize={}\nbold={}\nitalic={}\nwrap={}\nnumbers={}\nmarks={}\nguides={}\nsuggest={}\nspaces={}\ntab={}\npreview={}\nasked_store={}\n",
            self.face, self.size, b(self.bold), b(self.italic), b(self.wrap), b(self.numbers), b(self.marks), b(self.guides), b(self.suggest), b(self.spaces), self.tab, b(self.preview), b(self.asked_store)
        );
        for r in &self.recent {
            s.push_str(&format!("recent={}\n", r.display()));
        }
        s
    }
}

thread_local!(static PREFS: RefCell<Option<Prefs>> = const { RefCell::new(None) });

fn file() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Winy").join("notepad.ini"))
}

fn read() -> Prefs {
    // a test must not depend on what this computer's own Notepad remembers
    let s = if cfg!(test) { None } else { file().and_then(|f| std::fs::read_to_string(f).ok()) };
    Prefs::parse(&s.unwrap_or_default())
}

pub(super) fn get() -> Prefs {
    PREFS.with_borrow_mut(|p| p.get_or_insert_with(read).clone())
}

/// Changes and saves. The file is read again first: another Notepad window may have written it.
pub(super) fn change(f: impl FnOnce(&mut Prefs)) {
    let mut p = read();
    f(&mut p);
    if !cfg!(test) {
        if let Some(to) = file() {
            let _ = to.parent().map(std::fs::create_dir_all);
            let _ = super::codec::write_atomic(&to, p.write().as_bytes()); // not remembered is no reason to stop the work
        }
    }
    PREFS.set(Some(p));
}

/// `p` goes to the top of the recent files.
pub(super) fn add_recent(p: &std::path::Path) {
    let key = super::same_file::norm_key(&p.to_string_lossy());
    if get().recent.first().is_some_and(|r| super::same_file::norm_key(&r.to_string_lossy()) == key) {
        return;
    }
    change(|x| {
        x.recent.retain(|r| super::same_file::norm_key(&r.to_string_lossy()) != key);
        x.recent.insert(0, p.to_path_buf());
        x.recent.truncate(MOST_RECENT);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_survives_the_file_and_nonsense_is_passed_over() {
        let p = Prefs { face: "Cascadia Mono".into(), size: 1250, bold: true, wrap: false, tab: 2, spaces: true, preview: true, asked_store: true, recent: vec![r"C:\a=b.txt".into(), "D:\\ж.rs".into()], ..Prefs::default() };
        assert_eq!(Prefs::parse(&p.write()), p);
        assert_eq!(Prefs::parse("size=many\ntab=0\nwhat\nwrap=1"), Prefs { tab: 1, ..Prefs::default() });
    }
}
