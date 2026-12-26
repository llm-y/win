//! A drawn page: the BMP Windows writes, its header read with care, and put on the screen or on paper.
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::*;

pub(super) struct Picture {
    pub(super) w: i32,
    pub(super) h: i32,
    pub(super) down: bool, // the first row is the top one
    bits: u16,
    from: usize,
    data: Vec<u8>,
}

impl Picture {
    pub(super) fn read(data: Vec<u8>) -> Option<Picture> {
        let four = |at: usize| Some(i32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?));
        let (from, w, h) = (four(10)? as usize, four(18)?, four(22)?);
        let bits = u16::from_le_bytes(data.get(28..30)?.try_into().ok()?);
        if !data.starts_with(b"BM") || w <= 0 || h == 0 || h == i32::MIN || !matches!(bits, 24 | 32) {
            return None;
        }
        let row = (w as usize * bits as usize).div_ceil(32) * 4;
        let all = row.checked_mul(h.unsigned_abs() as usize)?.checked_add(from)?;
        (data.len() >= all).then_some(Picture { w, h: h.abs(), down: h < 0, bits, from, data })
    }

    /// A quarter turn to the right, for a wide page on upright paper.
    pub(super) fn turned(&self) -> Picture {
        let (bytes, row) = (self.bits as usize / 8, |w: i32| (w as usize * self.bits as usize).div_ceil(32) * 4);
        let (from_row, to_row) = (row(self.w), row(self.h));
        let mut data = vec![0u8; to_row * self.w as usize];
        for y in 0..self.h as usize {
            let line = if self.down { y } else { self.h as usize - 1 - y };
            for x in 0..self.w as usize {
                let a = self.from + line * from_row + x * bytes;
                let b = x * to_row + (self.h as usize - 1 - y) * bytes;
                data[b..b + bytes].copy_from_slice(&self.data[a..a + bytes]);
            }
        }
        Picture { w: self.h, h: self.w, down: true, bits: self.bits, from: 0, data }
    }

    pub(super) fn draw(&self, dc: HDC, to: RECT) {
        let head = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: self.w,
            biHeight: if self.down { -self.h } else { self.h },
            biPlanes: 1,
            biBitCount: self.bits,
            ..Default::default()
        };
        let info = BITMAPINFO { bmiHeader: head, bmiColors: [RGBQUAD::default()] };
        unsafe {
            SetStretchBltMode(dc, HALFTONE);
            SetBrushOrgEx(dc, 0, 0, std::ptr::null_mut());
            StretchDIBits(dc, to.left, to.top, to.right - to.left, to.bottom - to.top, 0, 0, self.w, self.h, self.data[self.from..].as_ptr().cast(), &info, DIB_RGB_COLORS, SRCCOPY);
        }
    }

    #[cfg(test)]
    pub(super) fn point(&self, x: usize, y: usize) -> [u8; 3] {
        let row = (self.w as usize * self.bits as usize).div_ceil(32) * 4;
        let line = if self.down { y } else { self.h as usize - 1 - y };
        let at = self.from + line * row + x * self.bits as usize / 8;
        [self.data[at], self.data[at + 1], self.data[at + 2]]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bmp(w: i32, h: i32, bits: u16, pixels: &[u8]) -> Vec<u8> {
        let mut d = b"BM".to_vec();
        for v in [0, 0, 54, 40, w, h] {
            d.extend(v.to_le_bytes());
        }
        d.extend([1, 0]);
        d.extend(bits.to_le_bytes());
        d.resize(54, 0);
        d.extend(pixels);
        d
    }

    #[test]
    fn a_page_is_read_and_turned() {
        // two points over each other three times: rows are padded to 4 bytes, the lowest comes first
        let p = Picture::read(bmp(1, 2, 24, &[1, 1, 1, 0, 9, 9, 9, 0])).unwrap();
        assert_eq!((p.point(0, 0), p.point(0, 1)), ([9; 3], [1; 3]));
        let t = p.turned();
        assert_eq!((t.w, t.h, t.point(0, 0), t.point(1, 0)), (2, 1, [1; 3], [9; 3]), "the top goes to the right");
    }

    #[test]
    fn broken_pictures_are_refused() {
        assert!(Picture::read(vec![]).is_none());
        assert!(Picture::read(bmp(4, 4, 32, &[0; 60])).is_none(), "too short");
        assert!(Picture::read(bmp(i32::MAX, i32::MIN, 32, &[0; 64])).is_none());
        assert!(Picture::read(bmp(2, 2, 8, &[0; 64])).is_none());
        assert!(Picture::read(bmp(4, -4, 32, &[0; 64])).is_some_and(|p| p.down));
    }
}
