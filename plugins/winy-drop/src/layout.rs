//! Where everything stands in the window, logical px. Pure.

pub type Area = [i32; 4]; // left, top, right, bottom

pub const PAD: i32 = 16;
pub const ROW: i32 = 52;
pub const LIST_T: i32 = 124;
const FOOT: i32 = 32;
const PANEL: i32 = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Choose,
    Clear,
    Search,
    Device(usize),
    Yes,
    No,
    Stop,
    Open,
    Close,
}

/// What the card at the bottom shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    None,
    Ask,
    Busy,
    /// `true`: with a button that opens the folder.
    Note(bool),
}

#[derive(Clone, Copy)]
pub struct View {
    pub w: i32,
    pub h: i32,
    pub files: bool,
    pub devices: usize,
    pub first: usize,
    pub panel: Panel,
}

impl View {
    pub fn files_card(&self) -> Area {
        [PAD, PAD, self.w - PAD, 80]
    }

    pub fn panel_card(&self) -> Area {
        [PAD, self.foot()[1] - PANEL, self.w - PAD, self.foot()[1]]
    }

    pub fn foot(&self) -> Area {
        [PAD, self.h - FOOT, self.w - PAD, self.h]
    }

    pub fn list(&self) -> Area {
        let b = if self.panel == Panel::None { self.foot()[1] } else { self.panel_card()[1] - 12 };
        [PAD, LIST_T, self.w - PAD, b.max(LIST_T)]
    }

    /// Whole rows that fit.
    pub fn rows(&self) -> usize {
        let [_, t, _, b] = self.list();
        ((b - t) / ROW).max(0) as usize
    }

    pub fn last_first(&self) -> usize {
        self.devices.saturating_sub(self.rows().max(1))
    }

    pub fn row(&self, i: usize) -> Option<Area> {
        let k = i.checked_sub(self.first).filter(|&k| k < self.rows() && i < self.devices)? as i32;
        let [l, t, r, _] = self.list();
        Some([l, t + k * ROW, r, t + (k + 1) * ROW - 6])
    }

    pub fn spots(&self) -> Vec<(Hit, Area)> {
        let [_, t, r, _] = self.files_card();
        let mut v = vec![(Hit::Choose, [r - 128, t + 16, r - 12, t + 48]), (Hit::Search, [self.w - PAD - 128, 92, self.w - PAD, 118])];
        if self.files {
            v.push((Hit::Clear, [r - 164, t + 16, r - 134, t + 48]));
        }
        v.extend((0..self.devices).filter_map(|i| Some((Hit::Device(i), self.row(i)?))));
        let [_, _, r, b] = self.panel_card();
        let (right, left) = ([r - 124, b - 42, r - 12, b - 12], [r - 244, b - 42, r - 132, b - 12]);
        match self.panel {
            Panel::None => {}
            Panel::Ask => v.extend([(Hit::Yes, right), (Hit::No, left)]),
            Panel::Busy => v.push((Hit::Stop, right)),
            Panel::Note(open) => {
                v.push((Hit::Close, right));
                if open {
                    v.push((Hit::Open, left));
                }
            }
        }
        v
    }

    pub fn hit(&self, x: i32, y: i32) -> Option<Hit> {
        self.spots().into_iter().find(|(_, a)| x >= a[0] && x < a[2] && y >= a[1] && y < a[3]).map(|(h, _)| h)
    }
}

/// "12.4 MB"
pub fn size(bytes: u64) -> String {
    let mut n = bytes as f64;
    for unit in ["B", "KB", "MB", "GB"] {
        if n < 1000.0 {
            return if unit == "B" || n >= 100.0 { format!("{n:.0} {unit}") } else { format!("{n:.1} {unit}") };
        }
        n /= 1024.0;
    }
    format!("{n:.1} TB")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_covers_anything_else() {
        for panel in [Panel::None, Panel::Ask, Panel::Busy, Panel::Note(true)] {
            for (w, h) in [(400, 460), (420, 540), (900, 900)] {
                let v = View { w, h, files: true, devices: 30, first: 2, panel };
                let s = v.spots();
                for (i, (n, a)) in s.iter().enumerate() {
                    assert!(a[0] >= 0 && a[1] >= 0 && a[2] <= w && a[3] <= h && a[0] < a[2] && a[1] < a[3], "{n:?} {a:?}");
                    for (m, b) in &s[i + 1..] {
                        assert!(a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1], "{n:?} covers {m:?} at {w}x{h}, {panel:?}");
                    }
                }
                assert!(v.rows() >= 3 || panel != Panel::None);
                assert!(v.rows() >= 1, "no device fits at {w}x{h}, {panel:?}");
            }
        }
    }

    #[test]
    fn a_click_finds_the_device_after_scrolling() {
        let v = View { w: 420, h: 540, files: false, devices: 20, first: 3, panel: Panel::None };
        assert_eq!(v.hit(60, LIST_T + 5), Some(Hit::Device(3)));
        assert_eq!(v.hit(60, LIST_T + ROW + 5), Some(Hit::Device(4)));
        assert_eq!(v.hit(60, LIST_T + ROW - 3), None);
        assert_eq!(v.last_first() + v.rows(), 20);
    }

    #[test]
    fn sizes() {
        assert_eq!([0, 999, 1024, 40_000_000, 5 << 30].map(size), ["0 B", "999 B", "1.0 KB", "38.1 MB", "5.0 GB"]);
    }
}
