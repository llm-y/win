use super::state::*;
use crate::{gui::*, sci::{len, msgs::*, sel}};
use windows_sys::Win32::{
    Graphics::Gdi::*,
    Storage::Xps::{DOCINFOW, EndDoc, EndPage, StartDocW, StartPage},
    UI::Controls::Dialogs::*,
};

/// Sci_RangeToFormatFull
#[repr(C)]
struct Page {
    dc: HDC,
    measure: HDC,
    text: RECT,
    paper: RECT,
    from: isize,
    to: isize,
}

pub(super) fn print() {
    let e = edit();
    let mut pd: PRINTDLGW = unsafe { std::mem::zeroed() };
    pd.lStructSize = size_of::<PRINTDLGW>() as u32;
    pd.hwndOwner = main_h();
    pd.Flags = PD_RETURNDC | PD_NOPAGENUMS | if sel(e).0 == sel(e).1 { PD_NOSELECTION } else { 0 };
    if unsafe { PrintDlgW(&mut pd) } == 0 {
        return;
    }
    let part = if pd.Flags & PD_SELECTION != 0 { sel(e) } else { (0, len(e)) };
    let title = w(&name(&doc()));
    unsafe {
        let dc = pd.hDC;
        let mut di: DOCINFOW = std::mem::zeroed();
        di.cbSize = size_of::<DOCINFOW>() as i32;
        di.lpszDocName = title.as_ptr();
        let cap = |i| GetDeviceCaps(dc, i as i32);
        // 2 cm of white around the text
        let (mx, my) = (cap(LOGPIXELSX) * 79 / 100, cap(LOGPIXELSY) * 79 / 100);
        let area = RECT { left: mx, top: my, right: cap(HORZRES) - mx, bottom: cap(VERTRES) - my };
        if StartDocW(dc, &di) > 0 {
            print_pages(e, dc, area, part);
            EndDoc(dc);
        }
        DeleteDC(dc);
    }
}

/// Paper is white whatever the style on the screen: a light style keeps its colours, from a dark one the text goes black.
fn print_pages(e: HWND, dc: HDC, area: RECT, (mut at, end): (isize, isize)) {
    let light = winy_common::style::style().light();
    send(e, SCI_SETPRINTCOLOURMODE, if light { 3 } else { 2 }, 0);
    while at < end {
        let page = Page { dc, measure: dc, text: area, paper: area, from: at, to: end };
        unsafe { StartPage(dc) };
        let next = send(e, SCI_FORMATRANGEFULL, 1, &page as *const Page as isize);
        unsafe { EndPage(dc) };
        if next <= at {
            break;
        }
        at = next;
    }
    send(e, SCI_FORMATRANGEFULL, 0, 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sci::{create, load, modified};

    /// "Prints" onto a white picture in memory: no printer, and the box belongs to no visible window.
    #[test]
    fn every_style_prints_dark_text_on_white_paper() {
        const SIDE: i32 = 300;
        unsafe {
            let e = create(HWND_MESSAGE, 1);
            super::super::look::prepare(e);
            super::super::look::set_lang(e, 0);
            load(e, "MMMM MMMM");
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: SIDE, biHeight: -SIDE, biPlanes: 1, biBitCount: 32, ..bi.bmiHeader };
            let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            let old = SelectObject(dc, bmp);
            let paper = std::slice::from_raw_parts_mut(bits as *mut u32, (SIDE * SIDE) as usize);
            paper.fill(0x00FF_FFFF);
            print_pages(e, dc, RECT { left: 0, top: 0, right: SIDE, bottom: SIDE }, (0, len(e)));
            GdiFlush();
            assert_eq!(paper[paper.len() - 1] & 0xFF_FFFF, 0xFF_FFFF, "the paper stays white");
            let dark = paper.iter().filter(|&&p| p.to_le_bytes()[..3].iter().all(|&c| c < 0x80)).count();
            assert!(dark > 0, "no dark pixel on the page");
            assert!(!modified(e));
            SelectObject(dc, old);
            DeleteObject(bmp);
            DeleteDC(dc);
            DestroyWindow(e);
        }
    }
}
