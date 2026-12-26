//! Search through the files of a folder, on a thread of its own with a text box of its own that nobody sees.
use super::super::{codec::decode, lines::wild, state::*};
use super::results::{self, Hit};
use super::search::{self, Query};
use crate::{gui::*, sci};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering::Relaxed}};
use winy_common::t;

pub(in super::super) const WM_FOUND: u32 = WM_APP + 23;
const MOST: usize = 5000;
/// Bigger files are data, not text anyone reads through.
const MOST_BYTES: u64 = 20 << 20;

static TURN: AtomicUsize = AtomicUsize::new(0); // a search stops when it is not the newest

type Answer = Arc<Mutex<(Vec<Hit>, usize)>>;
thread_local!(static ANSWER: RefCell<Option<Answer>> = const { RefCell::new(None) });

pub(super) fn stop() {
    TURN.fetch_add(1, Relaxed);
}

/// "D:\notes\*.txt" as the folder and the masks; no mask = every file.
fn parts(s: &str) -> (PathBuf, Vec<String>) {
    let s = s.trim().trim_matches('"');
    let cut = s.rfind(['\\', '/']).map_or(0, |i| i + 1);
    if s[cut..].contains(['*', '?']) {
        (PathBuf::from(&s[..cut]), s[cut..].split(';').map(|m| m.trim().to_string()).filter(|m| !m.is_empty()).collect())
    } else {
        (PathBuf::from(s), vec!["*".into()])
    }
}

pub(in super::super) fn ask() {
    let q = super::bar::query();
    if q.text.is_empty() {
        return super::bar::open(false);
    }
    let here = doc().path.as_deref().and_then(Path::parent).map(Path::to_path_buf).or_else(|| std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join("Documents"))).unwrap_or_default();
    let title = t!("Искать в папке (например D:\\заметки\\*.txt;*.md)", "Search in folder (for example D:\\notes\\*.txt;*.md)", ja: "検索するフォルダー (例: D:\\notes\\*.txt;*.md)", pt: "Pesquisar na pasta (ex.: D:\\notas\\*.txt;*.md)", zh: "在文件夹中搜索（例如 D:\\notes\\*.txt;*.md）", es: "Buscar en la carpeta (p. ej. D:\\notas\\*.txt;*.md)", de: "Im Ordner suchen (z. B. D:\\Notizen\\*.txt;*.md)", fr: "Rechercher dans le dossier (ex. D:\\notes\\*.txt;*.md)", tr: "Klasörde ara (örn. D:\\notlar\\*.txt;*.md)", tw: "在資料夾中搜尋（例如 D:\\notes\\*.txt;*.md）", uk: "Шукати в папці (наприклад D:\\нотатки\\*.txt;*.md)", cs: "Hledat ve složce (např. D:\\poznámky\\*.txt;*.md)", ko: "폴더에서 검색 (예: D:\\notes\\*.txt;*.md)");
    let Some(s) = prompt(main_h(), title, &here.join("*.*").to_string_lossy()) else { return };
    let (root, masks) = parts(&s);
    if !root.is_dir() {
        return info(main_h(), t!("Такой папки нет", "There is no such folder", ja: "フォルダーがありません", pt: "Essa pasta não existe", zh: "没有这个文件夹", es: "No existe esa carpeta", de: "Diesen Ordner gibt es nicht", fr: "Ce dossier n'existe pas", tr: "Böyle bir klasör yok", tw: "沒有這個資料夾", uk: "Такої папки немає", cs: "Taková složka není", ko: "그런 폴더가 없습니다"));
    }
    let turn = TURN.fetch_add(1, Relaxed) + 1;
    let answer = Answer::default();
    ANSWER.set(Some(answer.clone()));
    results::wait(t!("Идёт поиск…", "Searching…", ja: "検索中…", pt: "Pesquisando…", zh: "正在搜索…", es: "Buscando…", de: "Suche läuft…", fr: "Recherche…", tr: "Aranıyor…", tw: "正在搜尋…", uk: "Триває пошук…", cs: "Hledám…", ko: "검색 중…").into());
    let main = main_h() as isize;
    std::thread::spawn(move || {
        let found = walk(&root, &masks, &q, &|| TURN.load(Relaxed) == turn);
        if let Ok(mut a) = answer.lock() {
            *a = found;
        }
        unsafe { PostMessageW(main as HWND, WM_FOUND, turn, 0) };
    });
}

/// The thread is done: its places go into the list, unless a newer search began or the list was closed.
pub(in super::super) fn finished(turn: usize) {
    if turn != TURN.load(Relaxed) {
        return;
    }
    if let Some((hits, files)) = ANSWER.take().and_then(|a| a.lock().ok().map(|mut v| std::mem::take(&mut *v))) {
        results::show(hits, files);
    }
}

fn walk(root: &Path, masks: &[String], q: &Query, go_on: &dyn Fn() -> bool) -> (Vec<Hit>, usize) {
    let e = sci::create(HWND_MESSAGE, 1);
    let (mut hits, mut files, mut dirs) = (Vec::new(), 0, vec![root.to_path_buf()]);
    'all: while let Some(dir) = dirs.pop() {
        let Ok(list) = std::fs::read_dir(&dir) else { continue };
        let mut list: Vec<_> = list.flatten().collect();
        list.sort_by_key(std::fs::DirEntry::file_name);
        for x in list {
            if !go_on() || hits.len() >= MOST {
                break 'all;
            }
            let (name, Ok(kind)) = (x.file_name().to_string_lossy().into_owned(), x.file_type()) else { continue };
            if kind.is_dir() {
                // what git keeps is not what anyone wrote
                if name != ".git" {
                    dirs.push(x.path());
                }
                continue;
            }
            // links lead elsewhere, or round in a circle
            if !kind.is_file() || !masks.iter().any(|m| wild(m, &name)) || x.metadata().map_or(true, |m| m.len() > MOST_BYTES) {
                continue;
            }
            let path = x.path();
            let Some((s, _)) = std::fs::read(&path).ok().and_then(|b| decode(&b)) else { continue };
            sci::load(e, &s);
            let found = search::all(e, q, 0, sci::len(e), MOST - hits.len()).unwrap_or_default();
            files += usize::from(!found.is_empty());
            let shown = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().into_owned();
            hits.extend(found.into_iter().map(|at| Hit::new(e, at, shown.clone(), Some(path.clone()), 0)));
        }
    }
    unsafe { DestroyWindow(e) };
    (hits, files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_masks_are_cut_off_the_folder() {
        let p = |s: &str| {
            let (d, m) = parts(s);
            (d.to_string_lossy().into_owned(), m.join("|"))
        };
        assert_eq!(p(r"D:\a\*.txt; *.md"), (r"D:\a\".into(), "*.txt|*.md".into()));
        assert_eq!(p(r#""D:\a b""#), (r"D:\a b".into(), "*".into()));
    }

    #[test]
    fn a_folder_is_searched_with_its_subfolders() {
        let root = std::env::temp_dir().join(format!("wr-notepad-find-{}", std::process::id()));
        std::fs::create_dir_all(root.join("sub")).unwrap();
        std::fs::write(root.join("a.txt"), "one\r\ntwo Needle\r\n").unwrap();
        std::fs::write(root.join("sub").join("b.txt"), [&[0xFF, 0xFE][..], &"needle".encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>()].concat()).unwrap();
        std::fs::write(root.join("c.bin"), [0u8, 1, 2]).unwrap();
        let q = Query { text: "needle".into(), ..Query::default() };
        let (hits, files) = walk(&root, &["*.*".into()], &q, &|| true);
        let short: Vec<_> = hits.iter().map(|h| (h.line, h.text.as_str(), h.at)).collect();
        assert_eq!((short, files), (vec![(2, "two Needle", (9, 15)), (1, "needle", (0, 6))], 2));
        assert_eq!(walk(&root, &["*.md".into()], &q, &|| true).1, 0);
        assert_eq!(walk(&root, &["*".into()], &q, &|| false).1, 0, "stopped");
        let _ = std::fs::remove_dir_all(&root);
    }
}
