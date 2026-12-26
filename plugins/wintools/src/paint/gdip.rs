//! Drawing into the picture and the window with GDI+, and its files. Part of every Windows.
use super::picture::Picture;
use crate::gui::*;
use std::path::Path;
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::{Gdi::HDC, GdiPlus::*};
use windows_sys::core::GUID;

/// What is drawn, in the coordinates of the picture.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Shape {
    Stroke(Vec<(f32, f32)>),
    Line((f32, f32), (f32, f32)),
    Arrow((f32, f32), (f32, f32)),
    Box((f32, f32), (f32, f32)),
    Oval((f32, f32), (f32, f32)),
    /// Letters `size` pixels high from their upper left corner.
    Text((f32, f32), String, f32),
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Mark {
    pub(super) shape: Shape,
    pub(super) colour: u32, // ARGB
    pub(super) width: f32,
    /// Replaces what is there instead of lying over it: the eraser of a see-through picture.
    pub(super) instead: bool,
}

pub(super) const FORMATS: [(&str, GUID); 4] = [
    ("png", GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e)),
    ("jpg", GUID::from_u128(0x557cf401_1a04_11d3_9a73_0000f81ef32e)),
    ("jpeg", GUID::from_u128(0x557cf401_1a04_11d3_9a73_0000f81ef32e)),
    ("bmp", GUID::from_u128(0x557cf400_1a04_11d3_9a73_0000f81ef32e)),
];
const QUALITY: GUID = GUID::from_u128(0x1d5be4b5_fa4a_452d_9cdd_5db35105e7eb);
const ARGB: i32 = 0x0026_200A;
const TURN: u32 = 0x112; // the EXIF tag for the way a photo is to be held
pub(super) const MOST_PIXELS: i64 = 120_000_000;

pub(super) fn start() {
    unsafe {
        let (mut token, mut input): (usize, GdiplusStartupInput) = (0, std::mem::zeroed());
        input.GdiplusVersion = 1;
        GdiplusStartup(&mut token, &input, null_mut());
    }
}

/// A GDI+ picture over our own pixels, for as long as `f` runs.
fn over<T>(p: &mut Picture, f: impl FnOnce(*mut GpBitmap) -> T) -> Option<T> {
    unsafe {
        let mut b = null_mut();
        if GdipCreateBitmapFromScan0(p.w, p.h, p.w * 4, ARGB, p.px.as_mut_ptr().cast(), &mut b) != 0 {
            return None;
        }
        let out = f(b);
        GdipDisposeImage(b.cast());
        Some(out)
    }
}

/// Draws marks into the picture.
pub(super) fn mark(p: &mut Picture, m: &Mark) {
    over(p, |b| unsafe {
        let mut g = null_mut();
        if GdipGetImageGraphicsContext(b.cast(), &mut g) == 0 {
            draw(g, m);
            GdipDeleteGraphics(g);
        }
    });
}

/// Shows marks in the window, where the picture lies at `at` and is `zoom` times as large.
pub(super) fn show(dc: HDC, at: (f32, f32), zoom: f32, m: &Mark) {
    unsafe {
        let mut g = null_mut();
        if GdipCreateFromHDC(dc, &mut g) == 0 {
            GdipTranslateWorldTransform(g, at.0, at.1, MatrixOrderPrepend);
            GdipScaleWorldTransform(g, zoom, zoom, MatrixOrderPrepend);
            draw(g, m);
            GdipDeleteGraphics(g);
        }
    }
}

unsafe fn draw(g: *mut GpGraphics, m: &Mark) {
    unsafe {
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
        if m.instead {
            GdipSetCompositingMode(g, CompositingModeSourceCopy);
        }
        if let Shape::Text(at, s, size) = &m.shape {
            return letters(g, *at, s, *size, m.colour);
        }
        let mut pen = null_mut();
        if GdipCreatePen1(m.colour, m.width, UnitWorld, &mut pen) != 0 {
            return;
        }
        GdipSetPenLineCap197819(pen, LineCapRound, LineCapRound, DashCapRound);
        GdipSetPenLineJoin(pen, if matches!(m.shape, Shape::Box(..)) { LineJoinMiter } else { LineJoinRound });
        let rect = |a: (f32, f32), b: (f32, f32)| (a.0.min(b.0), a.1.min(b.1), (a.0 - b.0).abs(), (a.1 - b.1).abs());
        match &m.shape {
            Shape::Stroke(points) => {
                let mut all: Vec<PointF> = points.iter().map(|p| PointF { X: p.0, Y: p.1 }).collect();
                if let [one] = all[..] {
                    all.push(PointF { X: one.X + 0.01, Y: one.Y }); // a dot
                }
                // one path: a see-through pen does not darken where it crosses itself
                let mut path = null_mut();
                GdipCreatePath(FillModeWinding, &mut path);
                GdipAddPathCurve2(path, all.as_ptr(), all.len() as i32, 0.4);
                GdipDrawPath(g, pen, path);
                GdipDeletePath(path);
            }
            Shape::Line(a, b) => _ = GdipDrawLine(g, pen, a.0, a.1, b.0, b.1),
            Shape::Arrow(a, b) => {
                let (wing, end) = head(*a, *b, m.width);
                GdipDrawLine(g, pen, a.0, a.1, end.0, end.1);
                let mut fill = null_mut();
                if GdipCreateSolidFill(m.colour, &mut fill) == 0 {
                    let all = [*b, wing[0], wing[1]].map(|p| PointF { X: p.0, Y: p.1 });
                    GdipFillPolygon2(g, fill.cast(), all.as_ptr(), 3);
                    GdipDeleteBrush(fill.cast());
                }
            }
            Shape::Box(a, b) => { let r = rect(*a, *b); GdipDrawRectangle(g, pen, r.0, r.1, r.2, r.3); }
            Shape::Oval(a, b) => { let r = rect(*a, *b); GdipDrawEllipse(g, pen, r.0, r.1, r.2, r.3); }
            Shape::Text(..) => {}
        }
        GdipDeletePen(pen);
    }
}

/// The wings of an arrow's head and where its shaft ends, so that it does not stick out in front.
fn head(a: (f32, f32), b: (f32, f32), width: f32) -> ([(f32, f32); 2], (f32, f32)) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let long = dx.hypot(dy).max(0.01);
    let (ux, uy) = (dx / long, dy / long);
    let deep = (width * 3.5 + 6.0).min(long);
    let (foot, half) = ((b.0 - ux * deep, b.1 - uy * deep), deep * 0.5);
    let wings = [(foot.0 - uy * half, foot.1 + ux * half), (foot.0 + uy * half, foot.1 - ux * half)];
    (wings, (b.0 - ux * deep * 0.8, b.1 - uy * deep * 0.8))
}

/// Calls `f` with a font `size` pixels high.
unsafe fn with_font(size: f32, f: impl FnOnce(*mut GpFont)) {
    unsafe {
        let (mut family, mut font) = (null_mut(), null_mut());
        if GdipCreateFontFamilyFromName(w("Segoe UI").as_ptr(), null_mut(), &mut family) != 0 {
            GdipGetGenericFontFamilySansSerif(&mut family);
        }
        if GdipCreateFont(family, size.max(1.0), FontStyleRegular, UnitWorld, &mut font) == 0 {
            f(font);
            GdipDeleteFont(font);
        }
        GdipDeleteFontFamily(family);
    }
}

unsafe fn letters(g: *mut GpGraphics, at: (f32, f32), s: &str, size: f32, colour: u32) {
    unsafe {
        GdipSetTextRenderingHint(g, TextRenderingHintAntiAlias);
        let mut fill = null_mut();
        if GdipCreateSolidFill(colour, &mut fill) == 0 {
            let place = RectF { X: at.0, Y: at.1, Width: 0.0, Height: 0.0 };
            with_font(size, |font| _ = GdipDrawString(g, w(s).as_ptr(), -1, font, &place, null_mut(), fill.cast()));
            GdipDeleteBrush(fill.cast());
        }
    }
}

/// The picture on the window: a see-through one over grey squares.
pub(super) fn paint(dc: HDC, p: &mut Picture, at: (f32, f32), zoom: f32) {
    let small = (p.w as i64 * p.h as i64) < 4_000_000;
    let (w, h) = (p.w as f32, p.h as f32);
    over(p, |b| unsafe {
        let mut g = null_mut();
        if GdipCreateFromHDC(dc, &mut g) != 0 {
            return;
        }
        let mut squares = null_mut();
        if GdipCreateHatchBrush(HatchStyleLargeCheckerBoard, 0xFFD4_D4D4, 0xFFFF_FFFF, &mut squares) == 0 {
            GdipFillRectangle(g, squares.cast(), at.0, at.1, w * zoom, h * zoom);
            GdipDeleteBrush(squares.cast());
        }
        GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
        GdipSetInterpolationMode(g, if zoom >= 2.0 || zoom == 1.0 { InterpolationModeNearestNeighbor } else if small && zoom < 1.0 { InterpolationModeHighQualityBilinear } else { InterpolationModeBilinear });
        GdipDrawImageRectRect(g, b.cast(), at.0, at.1, w * zoom, h * zoom, 0.0, 0.0, w, h, UnitPixel, null_mut(), 0, null_mut());
        GdipDeleteGraphics(g);
    });
}

/// The same picture in another size.
pub(super) fn resized(p: &mut Picture, w: i32, h: i32) -> Option<Picture> {
    let mut out = Picture::new(w, h, 0);
    let (pw, ph) = (p.w, p.h);
    let done = over(p, |from| onto(&mut out, |g| unsafe { draw_sized(g, from.cast(), (w, h), (pw, ph)) }));
    done.flatten().filter(|ok| *ok).map(|_| out)
}

fn onto<T>(p: &mut Picture, f: impl FnOnce(*mut GpGraphics) -> T) -> Option<T> {
    over(p, |b| unsafe {
        let mut g = null_mut();
        if GdipGetImageGraphicsContext(b.cast(), &mut g) != 0 {
            return None;
        }
        let out = f(g);
        GdipDeleteGraphics(g);
        Some(out)
    }).flatten()
}

unsafe fn draw_sized(g: *mut GpGraphics, from: *mut GpImage, to: (i32, i32), size: (i32, i32)) -> bool {
    unsafe {
        GdipSetCompositingMode(g, CompositingModeSourceCopy);
        GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic);
        GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
        // mirrored edges: without them the border mixes with nothing and turns see-through
        let mut a = null_mut();
        GdipCreateImageAttributes(&mut a);
        GdipSetImageAttributesWrapMode(a, WrapModeTileFlipXY, 0, 0);
        let done = GdipDrawImageRectRectI(g, from, 0, 0, to.0, to.1, 0, 0, size.0, size.1, UnitPixel, a, 0, null_mut()) == 0;
        GdipDisposeImageAttributes(a);
        done
    }
}

/// Reads a file. None: GDI+ does not know its kind.
pub(super) fn load(path: &Path) -> Option<Picture> {
    unsafe {
        let mut i: *mut GpImage = null_mut();
        if GdipLoadImageFromFile(w(&path.to_string_lossy()).as_ptr(), &mut i) != 0 {
            return None;
        }
        let out = read(i);
        GdipDisposeImage(i);
        out
    }
}

unsafe fn read(i: *mut GpImage) -> Option<Picture> {
    unsafe {
        let mut size = 0;
        if GdipGetPropertyItemSize(i, TURN, &mut size) == 0 && size > 0 {
            let mut room = vec![0u64; size as usize / 8 + 1];
            if GdipGetPropertyItem(i, TURN, size, room.as_mut_ptr().cast()) == 0 {
                let item = &*room.as_ptr().cast::<PropertyItem>();
                let way = if item.length >= 2 { *item.value.cast::<u16>() } else { 1 };
                let turn = [0, 0, 4, 2, 6, 5, 1, 7, 3]; // RotateFlipType for each EXIF value
                GdipImageRotateFlip(i, turn.get(way as usize).copied().unwrap_or(0));
            }
        }
        let (mut w, mut h) = (0, 0);
        GdipGetImageWidth(i, &mut w);
        GdipGetImageHeight(i, &mut h);
        if w == 0 || h == 0 || w as i64 * h as i64 > MOST_PIXELS {
            return None;
        }
        let mut p = Picture::new(w as i32, h as i32, 0);
        let done = onto(&mut p, |g| {
            GdipSetCompositingMode(g, CompositingModeSourceCopy);
            GdipSetInterpolationMode(g, InterpolationModeNearestNeighbor);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
            GdipDrawImageRectRectI(g, i, 0, 0, w as i32, h as i32, 0, 0, w as i32, h as i32, UnitPixel, null_mut(), 0, null_mut()) == 0
        });
        done.filter(|ok| *ok).map(|_| p)
    }
}

/// Writes the file beside the old one first, which stays whole when the disk is full. JPEG and BMP know nothing see-through: white there.
pub(super) fn save(p: &Picture, path: &Path) -> std::io::Result<()> {
    let bad = || std::io::Error::from_raw_os_error(unsafe { GetLastError() } as i32);
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let (_, id) = FORMATS.into_iter().find(|f| f.0 == ext).ok_or(std::io::ErrorKind::Unsupported)?;
    let mut p = p.clone();
    if ext != "png" {
        p.px.iter_mut().for_each(|c| *c = super::picture::over(*c, super::picture::WHITE));
    }
    let new = path.with_extension(format!("winy-{}.tmp", std::process::id()));
    let quality = 92u32;
    let how = EncoderParameters { Count: 1, Parameter: [EncoderParameter { Guid: QUALITY, NumberOfValues: 1, Type: 4, Value: (&raw const quality).cast_mut().cast() }] };
    let how = if ext.starts_with("jp") { &raw const how } else { null_mut() };
    let done = over(&mut p, |b| unsafe { GdipSaveImageToFile(b.cast(), w(&new.to_string_lossy()).as_ptr(), &id, how) });
    if done != Some(0) {
        let e = bad();
        let _ = std::fs::remove_file(&new);
        return Err(e);
    }
    std::fs::rename(&new, path).inspect_err(|_| _ = std::fs::remove_file(&new))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::picture::WHITE;

    #[test]
    fn marks_and_files() {
        start();
        let mut p = Picture::new(60, 40, WHITE);
        mark(&mut p, &Mark { shape: Shape::Line((10.0, 20.0), (50.0, 20.0)), colour: 0xFFFF_0000, width: 6.0, instead: false });
        assert_eq!((p.get(30, 20), p.get(30, 5)), (Some(0xFFFF_0000), Some(WHITE)));
        mark(&mut p, &Mark { shape: Shape::Stroke(vec![(30.0, 20.0)]), colour: 0, width: 4.0, instead: true });
        assert_eq!(p.get(30, 20).map(|c| c >> 24), Some(0), "erased");
        let half = resized(&mut p, 30, 20).unwrap();
        assert_eq!((half.w, half.h, half.get(0, 0)), (30, 20, Some(WHITE)));
        for ext in ["png", "bmp", "jpg"] {
            let path = std::env::temp_dir().join(format!("winy-paint-{}.{ext}", std::process::id()));
            save(&p, &path).unwrap();
            let back = load(&path);
            let _ = std::fs::remove_file(&path);
            let back = back.unwrap();
            assert_eq!((back.w, back.h, back.see_through()), (60, 40, ext == "png"), "{ext}");
            assert!(ext != "png" || back == p);
        }
        assert!(save(&p, Path::new("x.xyz")).is_err() && load(Path::new("none.png")).is_none());
    }

    #[test]
    fn an_arrow_ends_at_its_point() {
        let (wings, end) = head((0.0, 0.0), (100.0, 0.0), 4.0);
        assert!(wings[0].0 == 80.0 && wings[0].1 == 10.0 && wings[1].1 == -10.0 && end.0 < 100.0);
        assert!(head((5.0, 5.0), (5.0, 5.0), 4.0).1.0.is_finite());
    }
}
