//! What stands where in the recorder's window.
use super::{files::Recording, session::{BARS, Session}, texts};
use crate::{gui::*, sheet::*};
use winy_common::caption;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) enum Id {
    #[default]
    None,
    Record,
    Stop,
    Pause,
    Play(usize),
    Rename(usize),
    Remove(usize),
    Folder,
}

#[derive(Default)]
pub(super) struct Recorder {
    pub(super) list: Vec<Recording>,
    pub(super) now: Option<Session>,
    pub(super) scroll: usize,
    /// What went wrong the last time.
    pub(super) note: String,
}

/// The place of the loudness bars.
pub(super) fn wave(cx: i32) -> RECT {
    RECT { left: (cx - px(BARS as i32 * 4)) / 2, top: px(HEAD + 100), right: (cx + px(BARS as i32 * 4)) / 2, bottom: px(HEAD + 148) }
}

pub(super) fn clock(seconds: i64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
}

/// The parts for a window of `size` logical pixels.
pub(super) fn parts(r: &Recorder, (cx, cy): (i32, i32)) -> Vec<Part<Id>> {
    let mut p = Sheet { out: vec![], cx };
    p.put(Id::None, (16, 0, cx - caption::room(96) - 24, HEAD), Look::Label(9, false, false), texts::title());
    p.put(Id::None, (16, HEAD + 20, cx - 32, 72), Look::Label(36, r.now.is_none(), true), clock(r.now.as_ref().map_or(0, |n| n.seconds())));
    match &r.now {
        Some(n) => {
            let pause = if n.paused() { texts::resume() } else { texts::pause() };
            p.row(HEAD + 164, 160, 40, vec![(Id::Pause, Look::Button, pause.into()), (Id::Stop, Look::Accent, texts::stop().into())]);
        }
        None => {
            let note = if r.note.is_empty() { texts::quiet() } else { &r.note };
            p.put(Id::None, (16, HEAD + 100, cx - 32, 48), Look::Label(9, r.note.is_empty(), true), note);
            p.row(HEAD + 164, 200, 40, vec![(Id::Record, Look::Accent, texts::record().into())]);
        }
    }
    let mut y = HEAD + 224;
    for (i, f) in r.list.iter().enumerate().skip(r.scroll) {
        if y + 56 > cy - 52 {
            break;
        }
        p.put(Id::Play(i), (16, y, cx - 32, 52), Look::Card, "");
        p.put(Id::None, (32, y + 5, cx - 32 - 116, 24), Look::Label(10, false, false), f.name.clone());
        let long = f.seconds.map_or_else(|| texts::broken().to_string(), |s| clock(s as i64));
        p.put(Id::None, (32, y + 26, cx - 32 - 116, 20), Look::Label(8, true, false), format!("{long}  ·  {}", crate::disks::size_text(f.bytes)));
        p.put(Id::Rename(i), (cx - 96, y + 10, 32, 32), Look::Sign("\u{E70F}"), "");
        p.put(Id::Remove(i), (cx - 58, y + 10, 32, 32), Look::Sign(BIN), "");
        y += 58;
    }
    p.row(cy - 44, 200, 34, vec![(Id::Folder, Look::Button, texts::folder().into())]);
    p.out
}

#[cfg(test)]
#[test]
fn the_smallest_window_holds_it() {
    assert_eq!((clock(65), clock(3661)), ("01:05".into(), "1:01:01".into()));
    let all = parts(&Recorder::default(), SMALLEST);
    assert!(all.iter().all(|p| p.place.left >= 0 && p.place.right <= px(SMALLEST.0) && p.place.bottom <= px(SMALLEST.1)));
    let w = wave(px(SMALLEST.0));
    assert!(w.left > 0 && w.bottom < px(HEAD + 164));
}
