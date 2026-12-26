//! Pictures from and to the clipboard, and the kinds of files that GDI+ does not know.
use super::{gdip::MOST_PIXELS, picture::{Picture, WHITE, over}};
use crate::gui::*;
use std::path::Path;
use windows::Win32::{Graphics::Imaging::*, System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance}};
use windows_sys::Win32::{Graphics::Gdi::*, System::{DataExchange::*, Memory::*}};

const CF_BITMAP: u32 = 2;
const CF_DIB: u32 = 8;

fn head(w: i32, h: i32) -> BITMAPINFOHEADER {
    BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB, ..Default::default() }
}

/// For other programs: rows from the bottom, white where it was see-through.
pub(super) fn copy(h: HWND, p: &Picture) -> bool {
    let head = head(p.w, p.h);
    let size = size_of_val(&head) + p.px.len() * 4;
    unsafe {
        let mem = GlobalAlloc(GMEM_MOVEABLE, size);
        let to = GlobalLock(mem).cast::<u8>();
        if to.is_null() {
            return false;
        }
        std::ptr::copy_nonoverlapping((&raw const head).cast::<u8>(), to, size_of_val(&head));
        let mut at = to.add(size_of_val(&head)).cast::<u32>();
        for row in p.px.chunks(p.w as usize).rev() {
            for &c in row {
                at.write_unaligned(over(c, WHITE) & 0x00FF_FFFF);
                at = at.add(1);
            }
        }
        GlobalUnlock(mem);
        if OpenClipboard(h) == 0 {
            GlobalFree(mem);
            return false;
        }
        EmptyClipboard();
        let done = !SetClipboardData(CF_DIB, mem).is_null();
        CloseClipboard();
        if !done {
            GlobalFree(mem);
        }
        done
    }
}

pub(super) fn paste(h: HWND) -> Option<Picture> {
    unsafe {
        if IsClipboardFormatAvailable(CF_BITMAP) == 0 || OpenClipboard(h) == 0 {
            return None;
        }
        let out = from_bitmap(GetClipboardData(CF_BITMAP));
        CloseClipboard();
        out
    }
}

unsafe fn from_bitmap(b: HBITMAP) -> Option<Picture> {
    unsafe {
        let mut m: BITMAP = std::mem::zeroed();
        if b.is_null() || GetObjectW(b, size_of::<BITMAP>() as i32, (&raw mut m).cast()) == 0 || m.bmWidth <= 0 || m.bmHeight <= 0 || m.bmWidth as i64 * m.bmHeight as i64 > MOST_PIXELS {
            return None;
        }
        let mut p = Picture::new(m.bmWidth, m.bmHeight, 0);
        let mut info = BITMAPINFO { bmiHeader: head(p.w, -p.h), ..Default::default() };
        let dc = GetDC(std::ptr::null_mut());
        let rows = GetDIBits(dc, b, 0, p.h as u32, p.px.as_mut_ptr().cast(), &mut info, DIB_RGB_COLORS);
        ReleaseDC(std::ptr::null_mut(), dc);
        p.px.iter_mut().for_each(|c| *c |= 0xFF00_0000);
        (rows == p.h).then_some(p)
    }
}

/// WebP, HEIC, AVIF and whatever else this Windows can read.
pub(super) fn load(path: &Path) -> Option<Picture> {
    use windows::Win32::Foundation::GENERIC_READ;
    unsafe {
        let make: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let name = windows::core::HSTRING::from(path.as_os_str());
        let frame = make.CreateDecoderFromFilename(&name, None, GENERIC_READ, WICDecodeMetadataCacheOnDemand).ok()?.GetFrame(0).ok()?;
        let c = make.CreateFormatConverter().ok()?;
        c.Initialize(&frame, &GUID_WICPixelFormat32bppBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom).ok()?;
        let (mut w, mut h) = (0, 0);
        c.GetSize(&mut w, &mut h).ok()?;
        if w == 0 || h == 0 || w as i64 * h as i64 > MOST_PIXELS {
            return None;
        }
        let mut p = Picture::new(w as i32, h as i32, 0);
        let bytes = std::slice::from_raw_parts_mut(p.px.as_mut_ptr().cast::<u8>(), p.px.len() * 4);
        c.CopyPixels(std::ptr::null(), w * 4, bytes).ok()?;
        Some(p)
    }
}
