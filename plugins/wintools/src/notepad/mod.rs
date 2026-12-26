//! Tabs of Scintilla boxes (`crate::sci`): colours for code, find and replace, macros, two panes. `commands.rs` is the way in.
mod chrome;
mod codec;
mod commands;
mod conflict;
mod editing;
mod find;
mod ids;
mod keys;
mod lang;
mod lines;
mod look;
mod macros;
mod menus;
mod prefs;
mod preview;
mod print;
mod same_file;
mod session;
mod session_store;
mod split;
mod state;
mod store;
mod tabs;
mod texts;
mod window;

pub use codec::{decode, write_atomic};
pub use look::apply as recolour;

use crate::gui::*;
use same_file::{hand_over, tab_of};
use session::{enabled as session_enabled, restore_session};
use state::{DOCS, OWNS_SESSION, RESTORING, titles};
use std::path::{Path, PathBuf};
use tabs::{new_tab, open, switch};
use window::proc;

pub fn run(path: Option<PathBuf>) {
    // the file is already open in a running notepad: that window comes forward on its tab, no second copy of it (#685)
    if path.as_deref().is_some_and(hand_over) {
        return;
    }
    let _session_lock = session::claim_session_owner();
    let owns = _session_lock.is_some();
    OWNS_SESSION.set(owns);
    let h = window("wintools-notepad", "", 980, 680, proc, MAIN, 0);
    let restored = owns && session_enabled() && restore_session();
    if !restored {
        // Keep a failed restore's session.tsv untouched until the user edits, opens or saves.
        RESTORING.set(true);
        new_tab();
        RESTORING.set(false);
    }
    if let Some(p) = path {
        // a new file named on the command line is created on first save
        if p.exists() {
            open(p);
        } else if let Some(i) = restored.then(|| tab_of(&p)).flatten() {
            switch(i);
        } else {
            if restored {
                new_tab();
            }
            DOCS.with_borrow_mut(|d| {
                let i = state::CUR.get();
                d[i].path = Some(p.clone());
            });
            look::set_lang(state::doc().edit as HWND, lang::detect(Some(Path::new(&p)), ""));
            titles();
        }
    }
    if owns {
        store::later(h);
    }
    winy_common::caption::attach(h);
    run_with(h, keys::filter);
}


#[cfg(test)]
mod tests {
    use super::codec::{Enc, decode, encode, nul_preview};
    use super::conflict::{Change, diff};
    use super::state::Doc;
    use std::path::PathBuf;
    use super::same_file::{norm_key, same_key};

    #[test]
    fn every_encoding_survives_a_round_trip() {
        for e in [Enc::Utf8, Enc::Utf8Bom, Enc::Utf16Le, Enc::Utf16Be] {
            let b = encode("a\r\nб", e).unwrap();
            assert_eq!(decode(&b), Some(("a\r\nб".to_string(), e)));
        }
        assert_eq!(decode(&[0x4d, 0x5a, 0, 0]), None);
    }

    #[test]
    fn nul_preview_accepts_text_but_not_binary() {
        for text in [b"Header.\n\0\0tail!\n".as_slice(), b"\xEF\xBB\xBFHeader.\n\0\0tail!\n"] {
            assert_eq!(nul_preview(text).as_deref(), Some("Header.\n\u{2400}\u{2400}tail!\n"));
        }
        for rejected in [b"normal text\n".as_slice(), b"MZ\0\0", b"header\nbad \0\xFF payload", b"header\nbad \0\x01 payload", b"header\nbefore trailing \0", b"Header.\n\0\0tail\n"] {
            assert_eq!(nul_preview(rejected), None);
        }
    }

    #[test]
    fn paths_compare_without_case_slash_prefix_and_trailing_slash() {
        assert_eq!(norm_key(r"C:\Users\Bob\Notes.TXT"), norm_key("c:/users/bob/notes.txt"));
        assert_eq!(norm_key(r"\\?\C:\a\b.txt"), norm_key(r"c:\A\B.txt"));
        assert_eq!(norm_key(r"\\?\UNC\srv\share\f.txt"), norm_key(r"\\SRV\Share\F.txt"));
        assert_ne!(norm_key(r"C:\a\b.txt"), norm_key(r"C:\a\bb.txt"));
    }

    #[test]
    fn one_file_has_one_key_however_it_is_spelled() {
        let p = std::env::temp_dir().join(format!("wr-notepad-key-{}.txt", std::process::id()));
        std::fs::write(&p, "x").unwrap();
        let upper = PathBuf::from(p.to_string_lossy().to_uppercase());
        assert_eq!(same_key(&p), same_key(&upper));
        assert_eq!(same_key(&p), same_key(&p.parent().unwrap().join(".").join(p.file_name().unwrap())));
        let _ = std::fs::remove_file(&p);
        assert_ne!(same_key(&p), same_key(&p.with_extension("md")));
    }

    #[test]
    fn cloning_a_tab_shares_its_disk_bytes_instead_of_copying_them() {
        let bytes = vec![b'x'; 1 << 20];
        let d = Doc { edit: 0, tab: 0, path: None, enc: Enc::Utf8, disk: Some(bytes.clone().into()), text_id: 0, base_id: 0 };
        let copy = d.clone();
        assert!(std::rc::Rc::ptr_eq(d.disk.as_ref().unwrap(), copy.disk.as_ref().unwrap()));
        assert_eq!(copy.disk.as_deref(), Some(bytes.as_slice()));
    }

    #[test]
    fn diff_marks_lines_from_each_side() {
        let show = |a: &str, b: &str| -> Vec<String> {
            diff(a, b)
                .unwrap()
                .iter()
                .map(|(k, l)| {
                    let sign = match k {
                        Change::Same => ' ',
                        Change::Disk => '-',
                        Change::Editor => '+',
                    };
                    format!("{sign} {l}")
                })
                .collect()
        };
        assert_eq!(show("a\nb\nc", "a\nB\nc\nd"), ["  a", "- b", "+ B", "  c", "+ d"]);
        assert_eq!(show("same", "same"), ["  same"]);
        assert_eq!(show("a\nb", "a"), ["  a", "- b"]);
        assert_eq!(diff(&"x\n".repeat(3000), &"y\n".repeat(3000)), None);
    }
}
