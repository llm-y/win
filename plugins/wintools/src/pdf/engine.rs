//! Windows' own PDF engine (Windows.Data.Pdf), in a thread of its own. It draws pages and nothing else: it runs no script of a
//! document, starts nothing and asks nothing from the internet.
use super::{pages::affordable, picture::Picture};
use crate::gui::*;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use windows::{
    Data::Pdf::{PdfDocument, PdfPageRenderOptions},
    Storage::Streams::{DataReader, IRandomAccessStream, InMemoryRandomAccessStream},
    Win32::{
        System::{Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize, IStream, STGM_READ, STGM_SHARE_DENY_NONE}, LibraryLoader::{GetProcAddress, LoadLibraryW}},
        UI::Shell::SHCreateStreamOnFileEx,
    },
    core::{GUID, HRESULT, HSTRING, Interface, Result, s, w},
};

pub(super) const WM_OPENED: u32 = WM_APP + 40; // lparam: Box<Opened>
pub(super) const WM_DRAWN: u32 = WM_APP + 41; // lparam: Box<Drawn>

pub(super) enum Failure {
    /// A password is needed, or the given one is wrong.
    Password,
    Other(String),
}

pub(super) struct Opened {
    pub(super) id: u32,
    pub(super) sizes: std::result::Result<Vec<(f32, f32)>, Failure>,
}

pub(super) struct Drawn {
    pub(super) id: u32,
    pub(super) page: usize,
    /// The width that was asked for: tells a picture of another zoom.
    pub(super) wide: i32,
    /// None: this page cannot be drawn.
    pub(super) picture: Option<Picture>,
}

/// (page, width, height) in pixels, the most urgent first.
type Want = (usize, i32, i32);
#[derive(Default)]
struct Ask {
    list: Vec<Want>,
    closed: bool,
}

/// An open document. Dropping it ends the thread and lets go of the file.
pub(super) struct Engine(Arc<(Mutex<Ask>, Condvar)>);

impl Engine {
    pub(super) fn open(h: HWND, id: u32, path: PathBuf, password: Option<String>) -> Engine {
        let shared = Arc::new((Mutex::new(Ask::default()), Condvar::new()));
        let (mine, to) = (shared.clone(), h as isize);
        std::thread::spawn(move || {
            in_com(|| {
                let doc = Document::open(&path, password.as_deref()).and_then(|d| Ok((d.sizes()?, d)));
                let (sizes, doc) = match doc {
                    Ok((s, d)) => (Ok(s), Some(d)),
                    Err(e) => (Err(failure(&e)), None),
                };
                post(to, WM_OPENED, Opened { id, sizes });
                if let Some(doc) = doc {
                    while let Some((page, w, h)) = next(&mine) {
                        post(to, WM_DRAWN, Drawn { id, page, wide: w, picture: doc.draw(page, affordable(w, h)).ok().flatten() });
                    }
                }
            });
        });
        Engine(shared)
    }

    /// What is wanted now; what was asked before and is not on the list is forgotten.
    pub(super) fn want(&self, list: Vec<Want>) {
        self.0.0.lock().unwrap().list = list;
        self.0.1.notify_one();
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.0.0.lock().unwrap().closed = true;
        self.0.1.notify_one();
    }
}

fn next(shared: &(Mutex<Ask>, Condvar)) -> Option<Want> {
    let mut ask = shared.0.lock().unwrap();
    loop {
        if ask.closed {
            return None;
        }
        if !ask.list.is_empty() {
            return Some(ask.list.remove(0));
        }
        ask = shared.1.wait(ask).unwrap();
    }
}

fn post<T>(to: isize, msg: u32, what: T) {
    let p = Box::into_raw(Box::new(what));
    if unsafe { PostMessageW(to as HWND, msg, 0, p as isize) } == 0 {
        drop(unsafe { Box::from_raw(p) });
    }
}

/// WinRT objects must be gone before the thread leaves COM: `f` owns them all.
pub(super) fn in_com(f: impl FnOnce()) {
    unsafe {
        let ok = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        f();
        if ok {
            CoUninitialize();
        }
    }
}

fn failure(e: &windows::core::Error) -> Failure {
    const WRONG_PASSWORD: HRESULT = HRESULT(0x8007_052B_u32 as i32);
    if e.code() == WRONG_PASSWORD { Failure::Password } else { Failure::Other(e.message()) }
}

pub(super) struct Document(PdfDocument);

impl Document {
    pub(super) fn open(path: &Path, password: Option<&str>) -> Result<Document> {
        let stream = stream(path)?;
        let doc = match password {
            Some(p) => PdfDocument::LoadFromStreamWithPasswordAsync(&stream, &HSTRING::from(p))?.join()?,
            None => PdfDocument::LoadFromStreamAsync(&stream)?.join()?,
        };
        Ok(Document(doc))
    }

    pub(super) fn sizes(&self) -> Result<Vec<(f32, f32)>> {
        (0..self.0.PageCount()?).map(|i| {
            let s = self.0.GetPage(i)?.Size()?;
            Ok((s.Width, s.Height))
        }).collect()
    }

    /// The page as a picture; Ok(None): one that cannot be read.
    pub(super) fn draw(&self, page: usize, (w, h): (u32, u32)) -> Result<Option<Picture>> {
        const BMP: GUID = GUID::from_u128(0x69be8bb4_d66d_47c8_865a_ed1589433782);
        let how = PdfPageRenderOptions::new()?;
        how.SetDestinationWidth(w)?;
        how.SetDestinationHeight(h)?;
        how.SetBitmapEncoderId(BMP)?;
        how.SetIsIgnoringHighContrast(true)?;
        let out = InMemoryRandomAccessStream::new()?;
        self.0.GetPage(page as u32)?.RenderWithOptionsToStreamAsync(&out, &how)?.join()?;
        let size = out.Size()? as u32;
        let reader = DataReader::CreateDataReader(&out.GetInputStreamAt(0)?)?;
        reader.LoadAsync(size)?.join()?;
        let mut data = vec![0u8; size as usize];
        reader.ReadBytes(&mut data)?;
        Ok(Picture::read(data))
    }
}

/// The file as WinRT wants it, read piece by piece from the disk; others may write to it meanwhile (LaTeX does).
fn stream(path: &Path) -> Result<IRandomAccessStream> {
    type Over = unsafe extern "system" fn(*mut std::ffi::c_void, i32, *const GUID, *mut *mut std::ffi::c_void) -> HRESULT;
    unsafe {
        let file: IStream = SHCreateStreamOnFileEx(&HSTRING::from(path), (STGM_READ | STGM_SHARE_DENY_NONE).0, 0, false, None)?;
        // looked up, not linked: the other tools must start on a Windows without it
        let dll = LoadLibraryW(w!("shcore.dll"))?;
        let over: Over = std::mem::transmute(GetProcAddress(dll, s!("CreateRandomAccessStreamOverStream")).ok_or_else(windows::core::Error::from_thread)?);
        let mut out = std::ptr::null_mut();
        over(file.as_raw(), 0, &IRandomAccessStream::IID, &mut out).ok()?;
        Ok(IRandomAccessStream::from_raw(out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One page of 200 x 100 points with a red box in its left lower quarter.
    fn sample() -> Vec<u8> {
        let draw = "1 0 0 rg 0 0 100 50 re f";
        let objects = [
            "<</Type/Catalog/Pages 2 0 R>>".to_string(),
            "<</Type/Pages/Kids[3 0 R]/Count 1>>".to_string(),
            "<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]/Contents 4 0 R/Resources<<>>>>".to_string(),
            format!("<</Length {}>>\nstream\n{draw}\nendstream", draw.len()),
        ];
        let (mut out, mut places) = (String::from("%PDF-1.4\n"), vec![]);
        for (i, o) in objects.iter().enumerate() {
            places.push(out.len());
            out += &format!("{} 0 obj\n{o}\nendobj\n", i + 1);
        }
        let at = out.len();
        out += "xref\n0 5\n0000000000 65535 f \n";
        for p in places {
            out += &format!("{p:010} 00000 n \n");
        }
        out += &format!("trailer\n<</Size 5/Root 1 0 R>>\nstartxref\n{at}\n%%EOF\n");
        out.into_bytes()
    }

    #[test]
    fn windows_draws_a_page() {
        // Wine and Windows without the media parts have no engine
        if windows::core::factory::<PdfDocument, windows::core::IInspectable>().is_err() {
            assert!(std::env::var_os("GITHUB_ACTIONS").is_none(), "no PDF engine");
            return;
        }
        let file = std::env::temp_dir().join(format!("winy-{}.pdf", std::process::id()));
        std::fs::write(&file, sample()).unwrap();
        in_com(|| {
            let doc = Document::open(&file, None).unwrap();
            let sizes = doc.sizes().unwrap();
            assert_eq!(sizes.len(), 1);
            assert!((sizes[0].0 / sizes[0].1 - 2.0).abs() < 0.01, "{sizes:?}");
            let p = doc.draw(0, (400, 200)).unwrap().expect("a picture");
            assert_eq!((p.w, p.h), (400, 200));
            assert_eq!(p.point(50, 150), [0, 0, 255], "red, as blue-green-red");
            assert_eq!((p.point(50, 50), p.point(350, 150)), ([255; 3], [255; 3]));
        });
        std::fs::write(&file, b"no document").unwrap();
        in_com(|| assert!(Document::open(&file, None).is_err()));
        std::fs::remove_file(&file).unwrap();
    }
}
