//! Printing: every page as a picture as fine as the printer, in a thread, so that the window stays alive.
use super::{engine::{Document, in_com}, pages::affordable};
use crate::gui::*;
use std::cell::RefCell;
use std::path::PathBuf;
use windows_sys::Win32::{
    Graphics::Gdi::*,
    Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage},
    UI::Controls::Dialogs::*,
};
use winy_common::{t, tf};

const FINEST: i32 = 300; // dots per inch: more only makes the printer slower

thread_local! {
    static RUNNING: RefCell<Vec<std::thread::JoinHandle<()>>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn print(h: HWND, path: PathBuf, password: Option<String>, pages: usize) {
    let mut pd: PRINTDLGW = unsafe { std::mem::zeroed() };
    pd.lStructSize = size_of::<PRINTDLGW>() as u32;
    pd.hwndOwner = h;
    pd.Flags = PD_RETURNDC | PD_NOSELECTION | PD_USEDEVMODECOPIESANDCOLLATE;
    let last = pages.min(u16::MAX as usize) as u16;
    (pd.nMinPage, pd.nMaxPage, pd.nFromPage, pd.nToPage) = (1, last, 1, last);
    if unsafe { PrintDlgW(&mut pd) } == 0 {
        return;
    }
    let list = if pd.Flags & PD_PAGENUMS != 0 { pd.nFromPage.max(1) as usize - 1..(pd.nToPage as usize).min(pages) } else { 0..pages };
    let (dc, to) = (pd.hDC as isize, h as isize);
    let work = std::thread::spawn(move || {
        in_com(|| {
            let done = Document::open(&path, password.as_deref()).map_err(|e| e.message()).and_then(|d| unsafe { put(dc as HDC, &d, &path, list) });
            if let Err(e) = done {
                info(to as HWND, &tf!("Не удалось напечатать: {}", "Could not print: {}", ja: "印刷できませんでした: {}", pt: "Não foi possível imprimir: {}", zh: "无法打印：{}", es: "No se pudo imprimir: {}", de: "Drucken nicht möglich: {}", fr: "Impression impossible : {}", tr: "Yazdırılamadı: {}", tw: "無法列印：{}", ko: "인쇄할 수 없습니다: {}", uk: "Не вдалося надрукувати: {}", e));
            }
        });
        unsafe { DeleteDC(dc as HDC) };
    });
    RUNNING.with_borrow_mut(|r| {
        r.retain(|t| !t.is_finished());
        r.push(work);
    });
}

/// The window is closed: what is on its way to the printer still gets there.
pub(super) fn finish() {
    for work in RUNNING.take() {
        let _ = work.join();
    }
}

/// The largest place of a page of `w` x `h` on `paper`, in its middle.
fn fit((w, h): (f32, f32), paper: (i32, i32)) -> RECT {
    let k = (paper.0 as f32 / w.max(1.0)).min(paper.1 as f32 / h.max(1.0));
    let (pw, ph) = ((w * k) as i32, (h * k) as i32);
    let (x, y) = ((paper.0 - pw) / 2, (paper.1 - ph) / 2);
    RECT { left: x, top: y, right: x + pw, bottom: y + ph }
}

unsafe fn put(dc: HDC, doc: &Document, path: &std::path::Path, list: std::ops::Range<usize>) -> Result<(), String> {
    let sizes = doc.sizes().map_err(|e| e.message())?;
    let title = w(&path.file_name().unwrap_or_default().to_string_lossy());
    let cap = |i| unsafe { GetDeviceCaps(dc, i as i32) };
    let (paper, dpi) = ((cap(HORZRES), cap(VERTRES)), cap(LOGPIXELSX).max(1));
    let di = DOCINFOW { cbSize: size_of::<DOCINFOW>() as i32, lpszDocName: title.as_ptr(), ..Default::default() };
    if unsafe { StartDocW(dc, &di) } <= 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    for i in list {
        let Some(&(w, h)) = sizes.get(i) else { break };
        let turn = (w > h) != (paper.0 > paper.1);
        let place = fit(if turn { (h, w) } else { (w, h) }, paper);
        let fine = |v: i32| (v as i64 * dpi.min(FINEST) as i64 / dpi as i64) as i32;
        let (pw, ph) = (fine(place.right - place.left), fine(place.bottom - place.top));
        let picture = doc.draw(i, affordable(if turn { ph } else { pw }, if turn { pw } else { ph })).ok().flatten();
        let Some(picture) = picture else {
            unsafe { AbortDoc(dc) };
            return Err(tf!("страница {}", "page {}", ja: "{} ページ", pt: "página {}", zh: "第 {} 页", es: "página {}", de: "Seite {}", fr: "page {}", tr: "sayfa {}", tw: "第 {} 頁", ko: "{}페이지", uk: "сторінка {}", i + 1));
        };
        unsafe {
            if StartPage(dc) <= 0 {
                AbortDoc(dc);
                return Err(t!("принтер не отвечает", "the printer does not answer", ja: "プリンターが応答しません", pt: "a impressora não responde", zh: "打印机没有响应", es: "la impresora no responde", de: "der Drucker antwortet nicht", fr: "l’imprimante ne répond pas", tr: "yazıcı yanıt vermiyor", tw: "印表機沒有回應", ko: "프린터가 응답하지 않습니다", uk: "принтер не відповідає").into());
            }
            if turn { picture.turned().draw(dc, place) } else { picture.draw(dc, place) }
            EndPage(dc);
        }
    }
    unsafe { EndDoc(dc) };
    Ok(())
}

#[cfg(test)]
#[test]
fn a_page_stands_in_the_middle_of_the_paper() {
    let r = fit((100.0, 100.0), (200, 400));
    assert_eq!((r.left, r.top, r.right, r.bottom), (0, 100, 200, 300));
    assert_eq!(fit((0.0, 0.0), (10, 10)).right, 5);
}
