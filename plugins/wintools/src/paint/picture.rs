//! The picture being edited: rows of ARGB pixels from the top, and what can be done to it without Windows.
use std::collections::VecDeque;

pub(super) const WHITE: u32 = 0xFFFF_FFFF;

/// (left, top, right, bottom)
pub(super) type Area = (i32, i32, i32, i32);

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Picture {
    pub(super) w: i32,
    pub(super) h: i32,
    pub(super) px: Vec<u32>,
}

/// The common part of two areas; None when they do not meet.
pub(super) fn meet(a: Area, b: Area) -> Option<Area> {
    let r = (a.0.max(b.0), a.1.max(b.1), a.2.min(b.2), a.3.min(b.3));
    (r.0 < r.2 && r.1 < r.3).then_some(r)
}

/// The area between two corners, whichever way it was drawn.
pub(super) fn between(a: (i32, i32), b: (i32, i32)) -> Area {
    (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1))
}

impl Picture {
    pub(super) fn new(w: i32, h: i32, colour: u32) -> Picture {
        Picture { w, h, px: vec![colour; (w * h) as usize] }
    }

    pub(super) fn whole(&self) -> Area {
        (0, 0, self.w, self.h)
    }

    pub(super) fn get(&self, x: i32, y: i32) -> Option<u32> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| self.px[(y * self.w + x) as usize])
    }

    pub(super) fn see_through(&self) -> bool {
        self.px.iter().any(|p| p >> 24 != 255)
    }

    fn row(&self, y: i32, from: i32, to: i32) -> std::ops::Range<usize> {
        (y * self.w + from) as usize..(y * self.w + to) as usize
    }

    /// The part of the picture inside `a`.
    pub(super) fn cut(&self, a: Area) -> Option<Picture> {
        let a = meet(a, self.whole())?;
        let px = (a.1..a.3).flat_map(|y| self.px[self.row(y, a.0, a.2)].iter().copied()).collect();
        Some(Picture { w: a.2 - a.0, h: a.3 - a.1, px })
    }

    pub(super) fn clear(&mut self, a: Area, colour: u32) {
        let Some(a) = meet(a, self.whole()) else { return };
        for y in a.1..a.3 {
            let r = self.row(y, a.0, a.2);
            self.px[r].fill(colour);
        }
    }

    /// Lays `top` over the picture; its see-through parts let the picture show.
    pub(super) fn lay(&mut self, top: &Picture, (x, y): (i32, i32)) {
        let Some(a) = meet((x, y, x + top.w, y + top.h), self.whole()) else { return };
        for yy in a.1..a.3 {
            for xx in a.0..a.2 {
                let i = (yy * self.w + xx) as usize;
                self.px[i] = over(top.px[((yy - y) * top.w + xx - x) as usize], self.px[i]);
            }
        }
    }

    /// Puts `part` in, pixel for pixel.
    pub(super) fn put(&mut self, part: &Picture, (x, y): (i32, i32)) {
        for row in 0..part.h {
            let r = self.row(y + row, x, x + part.w);
            self.px[r].copy_from_slice(&part.px[(row * part.w) as usize..((row + 1) * part.w) as usize]);
        }
    }

    /// The smallest area in which two pictures of the same size differ.
    pub(super) fn changed(&self, other: &Picture) -> Option<Area> {
        let differs = |y: &i32| { let r = self.row(*y, 0, self.w); self.px[r.clone()] != other.px[r] };
        let (top, bottom) = ((0..self.h).find(differs)?, (0..self.h).rev().find(differs)?);
        let (mut left, mut right) = (self.w, 0);
        for y in top..=bottom {
            let r = self.row(y, 0, self.w);
            let (a, b) = (&self.px[r.clone()], &other.px[r]);
            if let Some(x) = (0..left as usize).find(|&x| a[x] != b[x]) {
                left = x as i32;
            }
            if let Some(x) = (right as usize..self.w as usize).rev().find(|&x| a[x] != b[x]) {
                right = x as i32 + 1;
            }
        }
        Some((left, top, right, bottom + 1))
    }

    /// A quarter turn to the right.
    pub(super) fn turned(&self) -> Picture {
        let px = (0..self.w).flat_map(|x| (0..self.h).rev().map(move |y| self.px[(y * self.w + x) as usize])).collect();
        Picture { w: self.h, h: self.w, px }
    }

    pub(super) fn mirrored(&self) -> Picture {
        let mut p = self.clone();
        p.px.chunks_mut(self.w as usize).for_each(|r| r.reverse());
        p
    }

    /// The bucket: colours the patch around a point whose colour is nearly the one there.
    pub(super) fn pour(&mut self, x: i32, y: i32, colour: u32) {
        let Some(from) = self.get(x, y) else { return };
        let like = |p: u32| (0..4).all(|i| (p >> (i * 8) & 255).abs_diff(from >> (i * 8) & 255) <= 24);
        let mut done = vec![false; self.px.len()];
        let mut todo = VecDeque::from([(x, y)]);
        while let Some((x, y)) = todo.pop_front() {
            let free = |x: i32, done: &[bool]| { let i = (y * self.w + x) as usize; !done[i] && like(self.px[i]) };
            if !free(x, &done) {
                continue;
            }
            let (mut l, mut r) = (x, x + 1);
            while l > 0 && free(l - 1, &done) { l -= 1 }
            while r < self.w && free(r, &done) { r += 1 }
            let span = self.row(y, l, r);
            done[span.clone()].fill(true);
            for yy in [y - 1, y + 1] {
                if yy < 0 || yy >= self.h {
                    continue;
                }
                let mut before = false;
                for xx in l..r {
                    let i = (yy * self.w + xx) as usize;
                    let now = !done[i] && like(self.px[i]);
                    if now && !before {
                        todo.push_back((xx, yy));
                    }
                    before = now;
                }
            }
        }
        self.px.iter_mut().zip(done).filter(|(_, d)| *d).for_each(|(p, _)| *p = colour);
    }
}

/// `top` over `under`, both with straight alpha.
pub(super) fn over(top: u32, under: u32) -> u32 {
    let (a, b) = (top >> 24, under >> 24);
    if a == 255 || b == 0 {
        return top;
    }
    if a == 0 {
        return under;
    }
    let sum = a * 255 + b * (255 - a); // the new alpha, times 255
    let mix = |s: u32| ((top >> s & 255) * a * 255 + (under >> s & 255) * b * (255 - a) + sum / 2) / sum;
    ((sum + 127) / 255) << 24 | mix(16) << 16 | mix(8) << 8 | mix(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbered(w: i32, h: i32) -> Picture {
        Picture { w, h, px: (0..(w * h) as u32).map(|i| 0xFF00_0000 | i).collect() }
    }

    #[test]
    fn parts_are_cut_and_put_back() {
        let p = numbered(5, 4);
        let part = p.cut((3, 2, 9, 9)).unwrap();
        assert_eq!((part.w, part.h, part.px[0] & 255, part.px[3] & 255), (2, 2, 13, 19));
        assert!(p.cut((5, 0, 9, 9)).is_none());
        let mut q = p.clone();
        q.clear((3, 2, 9, 9), WHITE);
        assert_eq!(q.changed(&p), Some((3, 2, 5, 4)));
        q.put(&part, (3, 2));
        assert!(q == p && q.changed(&p).is_none());
        q.lay(&numbered(2, 2), (-1, 3)); // partly outside
        assert_eq!(q.changed(&p), Some((0, 3, 1, 4)));
        assert_eq!(between((5, 1), (2, 7)), (2, 1, 5, 7));
    }

    #[test]
    fn turns_and_mirrors() {
        let p = numbered(3, 2);
        let t = p.turned();
        assert_eq!((t.w, t.h, t.px[0] & 255, t.px[1] & 255), (2, 3, 3, 0));
        assert_eq!(p.turned().turned().turned().turned(), p);
        assert_eq!(p.mirrored().px[0] & 255, 2);
        assert_eq!(p.mirrored().mirrored(), p);
    }

    #[test]
    fn the_bucket_stays_inside_the_line() {
        let mut p = Picture::new(9, 9, WHITE);
        for i in 0..9 {
            p.px[(i * 9 + 4) as usize] = 0xFF00_0000; // a wall
        }
        p.px[0] = 0xFFF8_F8F8; // nearly white: goes along
        p.pour(2, 2, 0xFFFF_0000);
        assert!(p.get(0, 0) == Some(0xFFFF_0000) && p.get(3, 8) == Some(0xFFFF_0000) && p.get(5, 5) == Some(WHITE));
        p.pour(2, 2, 0xFFFF_0000); // the same colour again ends too
        p.pour(-1, 0, 0);
        assert_eq!(p.get(4, 4), Some(0xFF00_0000));
    }

    #[test]
    fn colours_lie_over_each_other() {
        assert_eq!(over(0xFF12_3456, WHITE), 0xFF12_3456);
        assert_eq!(over(0x0012_3456, WHITE), WHITE);
        assert_eq!(over(0x8000_0000, WHITE), 0xFF7F_7F7F);
        assert_eq!(over(0x80FF_0000, 0), 0x80FF_0000);
    }
}
