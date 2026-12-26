//! The page in the real text box of Windows: what `page.rs` writes must be understood there, not only look right as text.
use super::{page::{Sheet, link_of, render}, rich::*};
use crate::gui::*;
use windows_sys::Win32::System::LibraryLoader::LoadLibraryW;

const EM_FINDTEXTW: u32 = WM_USER + 123;
const EM_POSFROMCHAR: u32 = 0xD6;

#[repr(C)]
struct Find {
    range: Range,
    what: *const u16,
}

#[test]
fn windows_shows_the_page() {
    let sheet = Sheet { text: 0, dim: 0x777777, code: 0xEEEEEE, line: 0xCCCCCC, accent: 0xC06700, width: 9000, size: 21 };
    let (rtf, links) = render("- a\n  - b\n\n> kutip\n\n| Nama | Isi |\n|---|--:|\n| satu | [dua](https://x.id) |\n\n```\nkode\n```\n[tiga](b.md) akhir 漢", &sheet);
    let h = unsafe {
        // as in the program, where the box is loaded long after the first window: Wine locks up when both happen at once
        DestroyWindow(ctl(HWND_MESSAGE, "Static", "", 0, 0, 1));
        LoadLibraryW(w("Msftedit.dll").as_ptr());
        CreateWindowExW(0, w("RICHEDIT50W").as_ptr(), std::ptr::null(), WS_POPUP | (ES_MULTILINE | ES_READONLY) as u32, 0, 0, 800, 900, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null())
    };
    assert!(!h.is_null());
    let how = SetText { flags: 0, codepage: 65001 };
    let bytes = [rtf.as_bytes(), &[0]].concat();
    assert_ne!(send(h, EM_SETTEXTEX, &raw const how as usize, bytes.as_ptr() as isize), 0);
    // asked of the box: it counts more places in a table than the text it gives back has letters
    let at = |word: &str| {
        let word = w(word);
        let f = Find { range: Range { from: 0, to: -1 }, what: word.as_ptr() };
        send(h, EM_FINDTEXTW, 1, &raw const f as isize) as i32
    };
    let look = |i: i32| {
        let letter = Range { from: i, to: i + 1 };
        send(h, EM_EXSETSEL, 0, &raw const letter as isize);
        let mut f: Format = unsafe { std::mem::zeroed() };
        f.size = size_of::<Format>() as u32;
        send(h, EM_GETCHARFORMAT, 1, &raw mut f as isize);
        (f.effects & CFE_UNDERLINE != 0).then(|| link_of(sheet.accent, f.colour)).flatten().map(|n| links[n].as_str())
    };
    let x = |i: i32| {
        let mut p = POINT { x: 0, y: 0 };
        send(h, EM_POSFROMCHAR, &raw mut p as usize, i as isize);
        (p.x, p.y)
    };
    let (quote, head, second, row, code) = (x(at("kutip")), x(at("Nama")), x(at("Isi")), x(at("satu")), x(at("kode")));
    let places = format!("kutip {quote:?} Nama {head:?} Isi {second:?} satu {row:?} kode {code:?}");
    let found = [at("dua"), at("tiga"), at("akhir")].map(look);
    let links = found == [Some("https://x.id"), Some("b.md"), None];
    let order = head.1 > quote.1 && row.1 > head.1 && code.1 > row.1 && second.0 > head.0;
    // Wine keeps the indent of the list above in the cells
    let wine = std::env::vars_os().any(|v| v.0.to_string_lossy().starts_with("WINE"));
    let cells = wine || (head.0 - row.0).abs() < 3 && head.0 < quote.0 && second.1 == head.1;
    // one line with everything: the only thing seen of a failure on another PC
    assert!(links && order && cells && at("漢") > 0, "links {found:?} order {order} cells {cells}; {places}");
    unsafe { DestroyWindow(h) };
}
