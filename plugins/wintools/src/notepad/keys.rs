//! The window's shortcuts, as Notepad++ and Windows' own Notepad have them. The menus show the same table.
use super::find;
use super::ids::*;
use super::state::*;
use crate::{gui::*, sci};

const C: u8 = 1;
const S: u8 = 2;
const A: u8 = 4;

const KEYS: &[(u8, u16, usize)] = &[
    (C, b'N' as u16, NEW), (C, b'O' as u16, OPEN), (C | S, b'T' as u16, REOPEN), (C, b'S' as u16, SAVE), (C | S, b'S' as u16, SAVE_AS),
    (C, b'P' as u16, PRINT), (C, b'W' as u16, CLOSE), (C, VK_TAB, NEXT_TAB), (C | S, VK_TAB, PREV_TAB),
    (C, b'Z' as u16, UNDO), (C, b'Y' as u16, REDO), (C | S, b'Z' as u16, REDO), (C, b'A' as u16, ALL), (C, b'D' as u16, DUPLICATE),
    (C | S, b'L' as u16, DELETE_LINE), (C | S, VK_UP, LINE_UP), (C | S, VK_DOWN, LINE_DOWN), (C, b'J' as u16, JOIN), (C, b'Q' as u16, COMMENT),
    (C | S, b'Q' as u16, BLOCK), (C | S, b'U' as u16, UPPER), (C, b'U' as u16, LOWER), (A, b'J' as u16, SAME), (A, b'C' as u16, COLUMN),
    (C, b'F' as u16, FIND), (0, VK_F3, NEXT), (S, VK_F3, PREV), (C, b'H' as u16, REPLACE), (C | S, b'F' as u16, FOLDER), (C, b'G' as u16, GOTO),
    (C, b'B' as u16, BRACE), (C, VK_F2, MARK), (0, VK_F2, MARK_NEXT), (S, VK_F2, MARK_PREV),
    (A, b'Z' as u16, WRAP), (A, b'0' as u16, FOLD), (A | S, b'0' as u16, UNFOLD), (C, VK_OEM_5, SPLIT), (C | S, b'V' as u16, PREVIEW),
    (C, VK_OEM_PLUS, ZOOM_IN), (C, VK_ADD, ZOOM_IN), (C, VK_OEM_MINUS, ZOOM_OUT), (C, VK_SUBTRACT, ZOOM_OUT), (C, b'0' as u16, ZOOM_0),
    (C | S, b'R' as u16, RECORD), (C | S, b'P' as u16, PLAY),
];

/// These also work while a find box has the keyboard; the rest there is typing (Ctrl+A, Ctrl+Z, Ctrl+Left…).
const IN_BOXES: [usize; 12] = [NEW, OPEN, SAVE, CLOSE, NEXT_TAB, PREV_TAB, FIND, REPLACE, NEXT, PREV, FOLDER, GOTO];

/// "Ctrl+Shift+S" for the menus; "" when the command has no keys.
pub(super) fn label(id: usize) -> String {
    match id {
        CUT => return "Ctrl+X".into(),
        COPY => return "Ctrl+C".into(),
        PASTE => return "Ctrl+V".into(), // the text box and the find boxes know these three themselves
        _ => {}
    }
    let Some(&(mods, vk, _)) = KEYS.iter().find(|k| k.2 == id) else { return String::new() };
    let key = match vk {
        VK_F2 => "F2".into(),
        VK_F3 => "F3".into(),
        VK_TAB => "Tab".into(),
        VK_UP => "↑".into(),
        VK_DOWN => "↓".into(),
        VK_OEM_5 => "\\".into(),
        VK_OEM_PLUS => "+".into(),
        VK_OEM_MINUS => "-".into(),
        _ => (vk as u8 as char).to_string(),
    };
    let held = [(C, "Ctrl+"), (A, "Alt+"), (S, "Shift+")].map(|(m, s)| if mods & m != 0 { s } else { "" }).concat();
    held + &key
}

fn command_of(mods: u8, vk: u16) -> Option<usize> {
    KEYS.iter().find(|k| k.0 == mods && k.1 == vk).map(|k| k.2)
}

fn held() -> u8 {
    let down = |k: u16| unsafe { GetKeyState(k as i32) } < 0;
    [(VK_CONTROL, C), (VK_SHIFT, S), (VK_MENU, A)].iter().filter(|k| down(k.0)).map(|k| k.1).sum()
}

/// True = the message was a shortcut and is done with.
pub(super) fn filter(m: &MSG) -> bool {
    if !matches!(m.message, WM_KEYDOWN | WM_SYSKEYDOWN) {
        return false;
    }
    let (vk, mods) = (m.wParam as u16, held());
    let in_box = find::is_box(m.hwnd);
    if mods & A == 0 && find::key(m.hwnd, vk, mods & S != 0, mods & C != 0) {
        return true;
    }
    if vk == VK_ESCAPE && mods == 0 && m.hwnd == edit() {
        // the box needs Esc itself for its word list and for several carets
        let e = edit();
        if send(e, sci::msgs::SCI_AUTOCACTIVE, 0, 0) == 0 && send(e, sci::msgs::SCI_GETSELECTIONS, 0, 0) < 2 {
            return find::close_one();
        }
        return false;
    }
    let Some(id) = command_of(mods, vk) else { return false };
    if in_box && !IN_BOXES.contains(&id) {
        return false;
    }
    send(main_h(), WM_COMMAND, id, 0);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_keys_mean_two_things_and_none_steals_altgr() {
        for (i, k) in KEYS.iter().enumerate() {
            assert!(KEYS[..i].iter().all(|o| (o.0, o.1) != (k.0, k.1)), "{}", label(k.2));
            assert!(k.0 & (C | A) != C | A, "AltGr types letters: {}", label(k.2));
        }
    }

    #[test]
    fn labels_read_like_windows() {
        assert_eq!([SAVE_AS, UNFOLD, PREV, ZOOM_IN, EXIT].map(label), ["Ctrl+Shift+S", "Alt+Shift+0", "Shift+F3", "Ctrl++", ""]);
    }
}
