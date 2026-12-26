//! Where the pages stand in the window. Pure.

/// Between two pages and around them, in logical pixels.
pub(super) const GAP: i32 = 12;
const STEPS: [i32; 15] = [25, 33, 50, 67, 75, 90, 100, 110, 125, 150, 175, 200, 250, 300, 400];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Zoom {
    Width,
    Page,
    Percent(i32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Sheet {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) w: i32,
    pub(super) h: i32,
}

/// The pages under each other, in pixels from the top left of the whole document.
#[derive(Default)]
pub(super) struct Laid {
    pub(super) sheets: Vec<Sheet>,
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) percent: i32,
}

/// `sizes` in 1/96 inch; `view` and the result in pixels of a screen with `dpi`.
pub(super) fn lay(sizes: &[(f32, f32)], view: (i32, i32), zoom: Zoom, dpi: i32) -> Laid {
    let gap = GAP * dpi / 96;
    let one = dpi as f32 / 96.0;
    let widest = sizes.iter().fold(1.0f32, |m, s| m.max(s.0));
    let highest = sizes.iter().fold(1.0f32, |m, s| m.max(s.1));
    let wide = (view.0 - 2 * gap).max(1) as f32 / (widest * one);
    let scale = match zoom {
        Zoom::Width => wide,
        Zoom::Page => wide.min((view.1 - 2 * gap).max(1) as f32 / (highest * one)),
        Zoom::Percent(p) => p as f32 / 100.0,
    }
    .clamp(0.05, 4.0);
    let px = |v: f32| ((v * one * scale).round() as i32).max(1);
    let width = view.0.max(px(widest) + 2 * gap);
    let mut y = gap;
    let sheets = sizes.iter().map(|&(w, h)| {
        let s = Sheet { x: (width - px(w)) / 2, y, w: px(w), h: px(h) };
        y += s.h + gap;
        s
    }).collect();
    Laid { sheets, width, height: y, percent: (scale * 100.0).round() as i32 }
}

impl Laid {
    /// The scroll position nearest to `at` that shows no more than the document.
    pub(super) fn clamp(&self, at: (i32, i32), view: (i32, i32)) -> (i32, i32) {
        (at.0.clamp(0, (self.width - view.0).max(0)), at.1.clamp(0, (self.height - view.1).max(0)))
    }

    /// The pages any part of which is between `top` and `bottom`.
    pub(super) fn seen(&self, top: i32, bottom: i32) -> std::ops::Range<usize> {
        let a = self.sheets.partition_point(|s| s.y + s.h <= top);
        let b = self.sheets.partition_point(|s| s.y < bottom);
        a..b.max(a)
    }

    /// The page the reader is on: the one at the middle of the window.
    pub(super) fn current(&self, scroll: i32, view: i32) -> usize {
        self.sheets.partition_point(|s| s.y + s.h < scroll + view / 2).min(self.sheets.len().saturating_sub(1))
    }

    /// Where to scroll so that what is at `point` (pixels of the document as it was laid out in `old`) stays there.
    pub(super) fn follow(&self, old: &Laid, point: (i32, i32)) -> (i32, i32) {
        let i = old.sheets.partition_point(|s| s.y + s.h < point.1).min(old.sheets.len().saturating_sub(1));
        let (Some(a), Some(b)) = (old.sheets.get(i), self.sheets.get(i)) else { return (0, 0) };
        let map = |p: i32, a0: i32, a1: i32, b0: i32, b1: i32| b0 + ((p - a0) as i64 * b1 as i64 / a1.max(1) as i64) as i32;
        (map(point.0, a.x, a.w, b.x, b.w), map(point.1, a.y, a.h, b.y, b.h))
    }
}

/// The next step of the zoom up or down from `percent`.
pub(super) fn step(percent: i32, up: bool) -> i32 {
    if up {
        STEPS.into_iter().find(|&s| s > percent).unwrap_or(STEPS[STEPS.len() - 1])
    } else {
        STEPS.into_iter().rev().find(|&s| s < percent).unwrap_or(STEPS[0])
    }
}

/// A picture of `w` x `h` made smaller when it would take too much memory (24 million points are 96 MB).
pub(super) fn affordable(w: i32, h: i32) -> (u32, u32) {
    const MOST: f64 = 24_000_000.0;
    let (w, h) = (w.max(1) as f64, h.max(1) as f64);
    let k = (MOST / (w * h)).sqrt().min(1.0);
    (((w * k) as u32).max(1), ((h * k) as u32).max(1))
}

/// "7", " 12 ": a page number from 1 to `count`, as an index.
pub(super) fn page_number(s: &str, count: usize) -> Option<usize> {
    s.trim().parse::<usize>().ok().filter(|n| (1..=count).contains(n)).map(|n| n - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const A4: (f32, f32) = (794.0, 1123.0);

    #[test]
    fn pages_fill_the_width_and_stand_under_each_other() {
        let l = lay(&[A4, (1123.0, 794.0)], (1147, 700), Zoom::Width, 96);
        assert_eq!((l.percent, l.width), (100, 1147));
        assert_eq!(l.sheets[1], Sheet { x: 12, y: 12 + 1123 + 12, w: 1123, h: 794 });
        assert_eq!(l.sheets[0].x, (1147 - 794) / 2, "a narrower page stands in the middle");
        assert_eq!(l.height, 12 + 1123 + 12 + 794 + 12);
        assert_eq!(l.clamp((50, 99_999), (1147, 700)), (0, l.height - 700));
        let whole = lay(&[A4], (2000, 700), Zoom::Page, 96);
        assert!(whole.sheets[0].h <= 676 && whole.sheets[0].h > 670);
        assert_eq!(lay(&[A4], (800, 700), Zoom::Percent(200), 192).sheets[0].w, 794 * 4);
    }

    #[test]
    fn only_what_is_in_view_counts() {
        let l = lay(&[A4; 100], (818, 600), Zoom::Percent(100), 96);
        assert_eq!(l.seen(0, 600), 0..1);
        assert_eq!(l.seen(1000, 1600), 0..2);
        assert_eq!((l.current(0, 600), l.current(1000, 600), l.current(l.height, 600)), (0, 1, 99));
        let none = lay(&[], (800, 600), Zoom::Width, 96);
        assert_eq!((none.seen(0, 600), none.current(0, 600)), (0..0, 0));
    }

    #[test]
    fn zooming_keeps_the_place() {
        let (a, b) = (lay(&[A4; 9], (818, 600), Zoom::Percent(100), 96), lay(&[A4; 9], (818, 600), Zoom::Percent(200), 96));
        let p = a.sheets[4];
        assert_eq!(b.follow(&a, (p.x + p.w / 2, p.y + p.h / 2)), (b.sheets[4].x + b.sheets[4].w / 2, b.sheets[4].y + 2 * (p.h / 2)));
        assert_eq!((step(100, true), step(100, false), step(400, true), step(10, false), step(104, false)), (110, 90, 400, 25, 100));
    }

    #[test]
    fn sizes_and_numbers_have_limits() {
        assert_eq!(affordable(1000, 1000), (1000, 1000));
        let (w, h) = affordable(20_000, 30_000);
        assert!(w as u64 * h as u64 <= 24_000_000 && h > w);
        assert_eq!((page_number(" 12 ", 12), page_number("0", 12), page_number("13", 12), page_number("x", 12)), (Some(11), None, None, None));
    }
}
