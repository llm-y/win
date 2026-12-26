//! Where the picture lies in the window: zoom, scrolling, corners and sizes, in numbers only.
use super::{gdip::MOST_PIXELS, picture::{Area, between}};

/// A point of the picture.
pub(super) type Dot = (f32, f32);
pub(super) const ZOOMS: [f32; 14] = [0.05, 0.1, 0.17, 0.25, 0.33, 0.5, 0.67, 1.0, 1.5, 2.0, 3.0, 4.0, 8.0, 16.0];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct View {
    pub(super) zoom: f32,
    /// The upper left corner of the picture in the canvas, in screen pixels.
    pub(super) x: f32,
    pub(super) y: f32,
}

impl View {
    /// The whole picture in the middle; a small one is not blown up.
    pub(super) fn fit(pic: (i32, i32), room: (i32, i32), margin: i32) -> View {
        let part = |r: i32, p: i32| (r - 2 * margin).max(1) as f32 / p as f32;
        let mut v = View { zoom: part(room.0, pic.0).min(part(room.1, pic.1)).clamp(0.02, 1.0), x: 0.0, y: 0.0 };
        v.settle(pic, room);
        v
    }

    pub(super) fn to_picture(self, (x, y): (i32, i32)) -> (f32, f32) {
        ((x as f32 - self.x) / self.zoom, (y as f32 - self.y) / self.zoom)
    }

    /// Smaller than the room: in its middle. Larger: at least half of the room stays covered.
    pub(super) fn settle(&mut self, pic: (i32, i32), room: (i32, i32)) {
        let one = |at: f32, long: f32, room: f32| if long <= room { ((room - long) / 2.0).round() } else { at.clamp(room / 2.0 - long, room / 2.0).round() };
        self.x = one(self.x, pic.0 as f32 * self.zoom, room.0 as f32);
        self.y = one(self.y, pic.1 as f32 * self.zoom, room.1 as f32);
    }

    /// The next step of zoom, with the point under the mouse staying where it is.
    pub(super) fn step(&mut self, closer: bool, at: (i32, i32), pic: (i32, i32), room: (i32, i32)) {
        let next = if closer { ZOOMS.iter().find(|z| **z > self.zoom * 1.01) } else { ZOOMS.iter().rev().find(|z| **z < self.zoom * 0.99) };
        if let Some(&z) = next {
            self.to(z, at, pic, room);
        }
    }

    pub(super) fn to(&mut self, zoom: f32, at: (i32, i32), pic: (i32, i32), room: (i32, i32)) {
        let p = self.to_picture(at);
        self.zoom = zoom;
        (self.x, self.y) = (at.0 as f32 - p.0 * zoom, at.1 as f32 - p.1 * zoom);
        self.settle(pic, room);
    }
}

/// The whole pixels an area touches.
pub(super) fn pixels(a: Dot, b: Dot) -> Area {
    let r = |d: Dot| (d.0.round() as i32, d.1.round() as i32);
    between(r(a), r(b))
}

/// A square's corner, or the end of a line in steps of 45 degrees.
pub(super) fn evened(from: Dot, to: Dot, line: bool) -> Dot {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    if line {
        let step = std::f32::consts::FRAC_PI_4;
        let (angle, long) = ((dy.atan2(dx) / step).round() * step, dx.hypot(dy));
        return (from.0 + long * angle.cos(), from.1 + long * angle.sin());
    }
    let side = dx.abs().max(dy.abs());
    (from.0 + side.copysign(dx), from.1 + side.copysign(dy))
}

/// "800 x 600", "800" (the height follows) or "50%".
pub(super) fn size(s: &str, (w, h): (i32, i32)) -> Option<(i32, i32)> {
    let s = s.trim().to_lowercase().replace(['×', '*', ','], "x");
    let part = |v: f64| (v.round() as i32).max(1);
    let out = if let Some(p) = s.strip_suffix('%') {
        let f = p.trim().parse::<f64>().ok().filter(|f| *f > 0.0 && *f <= 10_000.0)? / 100.0;
        (part(w as f64 * f), part(h as f64 * f))
    } else if let Some((a, b)) = s.split_once('x') {
        (a.trim().parse().ok()?, b.trim().parse().ok()?)
    } else {
        let a: i32 = s.parse().ok()?;
        (a, part(h as f64 * a as f64 / w as f64))
    };
    (out.0 > 0 && out.1 > 0 && out.0 as i64 * out.1 as i64 <= MOST_PIXELS).then_some(out)
}

#[cfg(test)]
#[test]
fn zooming_keeps_the_point_under_the_mouse() {
    let (pic, room) = ((4000, 3000), (1000, 800));
    let mut v = View::fit(pic, room, 20);
    assert!(v.zoom < 0.25 && v.x >= 20.0 && v.y > 20.0);
    v.to(1.0, (500, 400), pic, room);
    let p = v.to_picture((300, 200));
    v.step(true, (300, 200), pic, room);
    let q = v.to_picture((300, 200));
    assert!(v.zoom == 1.5 && (p.0 - q.0).abs() < 1.0 && (p.1 - q.1).abs() < 1.0);
    let small = View::fit((10, 10), room, 20);
    assert_eq!((small.zoom, small.x, small.y), (1.0, 495.0, 395.0));
}

#[cfg(test)]
#[test]
fn sizes_are_understood() {
    let of = |s| size(s, (200, 100));
    assert_eq!((of("50%"), of("80"), of(" 30 X 40 "), of("30×40")), (Some((100, 50)), Some((80, 40)), Some((30, 40)), Some((30, 40))));
    assert!(evened((0.0, 0.0), (10.0, 1.0), true).1.abs() < 0.001);
    assert!([of(""), of("0"), of("-5x9"), of("99999x99999"), of("x")].iter().all(Option::is_none));
}
