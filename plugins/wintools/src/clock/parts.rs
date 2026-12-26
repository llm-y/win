//! What stands where on each page: a list of parts made anew for every painting and every click.
use super::{state::*, texts};
use crate::sheet::{self, *};
use winy_common::{alarm::{Entry, Now}, caption};

const PRESETS: [u32; 6] = [1, 5, 10, 15, 30, 60];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) enum Id {
    #[default]
    None,
    Tab(Page),
    New,
    Alarm(usize),
    Switch(usize),
    Remove(usize),
    Digit(usize),
    Day(u8),
    Name,
    Save,
    Cancel,
    Preset(u32),
    StartTimer,
    StartStop,
    Lap,
}

#[derive(Default)]
pub(super) struct Clock {
    pub(super) page: Page,
    pub(super) list: Vec<Entry>,
    pub(super) draft: Option<Draft>,
    pub(super) dial: Option<Dial>, // the timer's: hours, minutes, seconds
    pub(super) watch: Stopwatch,
    pub(super) scroll: usize,
    pub(super) alone: bool, // no bar that would ring while the window is closed
}

type Sheet = sheet::Sheet<Id>;

/// Big numbers with colons between them, in the middle.
fn dial(p: &mut Sheet, d: &Dial, y: i32) {
    let (n, w, gap) = (d.value.len() as i32, 84, 20);
    let mut x = (p.cx - n * w - (n - 1) * gap) / 2;
    for (i, v) in d.value.iter().enumerate() {
        p.put(Id::Digit(i), (x, y, w, 76), Look::Digit(d.at == i), format!("{v:02}"));
        if i + 1 < d.value.len() {
            p.put(Id::None, (x + w, y, gap, 72), Look::Label(28, true, true), ":");
        }
        x += w + gap;
    }
}

/// The parts for a window of `size` logical pixels.
pub(super) fn parts(c: &Clock, now: Now, size: (i32, i32)) -> Vec<Part<Id>> {
    let mut p = Sheet { out: vec![], cx: size.0 };
    let wide = ((size.0 - (caption::room(96) + 8)) / 3).clamp(60, 120);
    for (i, page) in [Page::Alarms, Page::Timer, Page::Stopwatch].into_iter().enumerate() {
        p.put(Id::Tab(page), (8 + i as i32 * wide, 4, wide - 4, HEAD - 4), Look::Tab(c.page == page), texts::page(page));
    }
    match (c.page, &c.draft) {
        (Page::Alarms, Some(d)) => form(&mut p, d),
        (Page::Alarms, None) => alarms(&mut p, c, now, size),
        (Page::Timer, _) => timer(&mut p, c, now, size),
        (Page::Stopwatch, _) => stopwatch(&mut p, c, size),
    }
    p.out
}

fn alarms(p: &mut Sheet, c: &Clock, now: Now, (cx, cy): (i32, i32)) {
    let all: Vec<_> = c.list.iter().enumerate().filter(|e| matches!(e.1, Entry::Alarm { .. })).collect();
    if all.is_empty() {
        p.put(Id::None, (24, HEAD, cx - 48, cy - HEAD - 72), Look::Label(11, true, true), texts::no_alarms());
    }
    let mut y = HEAD + 12;
    for (i, e) in all.into_iter().skip(c.scroll) {
        let Entry::Alarm { on, minute, days, name } = e else { continue };
        if y + 72 > cy - if c.alone { 84 } else { 60 } {
            break;
        }
        p.put(Id::Alarm(i), (16, y, cx - 32, 68), Look::Card, "");
        p.put(Id::None, (32, y + 4, 110, 60), Look::Label(22, !on, false), format!("{:02}:{:02}", minute / 60, minute % 60));
        let when = winy_common::alarm::next(e, now.local).map(|t| texts::left((t - now.local + 59) / 60));
        let sub = [Some(texts::days(*days)), when].into_iter().flatten().collect::<Vec<_>>().join("  ·  ");
        let (title, sub) = if name.is_empty() { (sub, String::new()) } else { (name.clone(), sub) };
        let high = if sub.is_empty() { 68 } else { 34 };
        p.put(Id::None, (146, y + if sub.is_empty() { 0 } else { 6 }, cx - 146 - 122, high), Look::Label(10, !on, false), title);
        if !sub.is_empty() {
            p.put(Id::None, (146, y + 32, cx - 146 - 122, 26), Look::Label(9, true, false), sub);
        }
        p.put(Id::Switch(i), (cx - 112, y + 23, 42, 22), Look::Switch(*on), "");
        p.put(Id::Remove(i), (cx - 58, y + 18, 32, 32), Look::Sign(BIN), "");
        y += 76;
    }
    if c.alone {
        p.put(Id::None, (8, cy - 80, cx - 16, 22), Look::Label(8, true, true), texts::only_open());
    }
    p.row(cy - 52, 180, 36, vec![(Id::New, Look::Accent, texts::add().into())]);
}

fn form(p: &mut Sheet, d: &Draft) {
    dial(p, &d.dial, HEAD + 32);
    p.row(HEAD + 136, 48, 34, (0..7).map(|i| (Id::Day(i), Look::Chip(d.days >> i & 1 == 1), texts::day(i))).collect());
    p.put(Id::None, (24, HEAD + 176, p.cx - 48, 24), Look::Label(9, true, true), texts::days(d.days));
    let name = if d.name.is_empty() { texts::name().to_string() } else { d.name.clone() };
    p.row(HEAD + 210, 260, 36, vec![(Id::Name, Look::Button, name)]);
    p.row(HEAD + 274, 150, 36, vec![(Id::Cancel, Look::Button, texts::cancel().into()), (Id::Save, Look::Accent, texts::save().into())]);
}

fn timer(p: &mut Sheet, c: &Clock, now: Now, (cx, cy): (i32, i32)) {
    if let Some(d) = &c.dial {
        dial(p, d, HEAD + 32);
    }
    p.row(HEAD + 128, 52, 32, PRESETS.map(|m| (Id::Preset(m), Look::Button, m.to_string())).into());
    p.put(Id::None, (24, HEAD + 162, cx - 48, 22), Look::Label(9, true, true), texts::minutes());
    p.row(HEAD + 194, 180, 36, vec![(Id::StartTimer, Look::Accent, texts::start().into())]);
    let mut y = HEAD + 250;
    for (i, e) in c.list.iter().enumerate() {
        let Entry::Timer { end, name } = e else { continue };
        if y + 48 > cy - if c.alone { 30 } else { 8 } {
            break;
        }
        p.put(Id::None, (16, y, cx - 32, 44), Look::Card, "");
        p.put(Id::None, (32, y, 120, 44), Look::Label(14, false, false), long(end - now.unix));
        p.put(Id::None, (156, y, cx - 156 - 64, 44), Look::Label(9, true, false), name.clone());
        p.put(Id::Remove(i), (cx - 58, y + 6, 32, 32), Look::Sign(BIN), "");
        y += 50;
    }
    if c.alone {
        p.put(Id::None, (8, cy - 26, cx - 16, 22), Look::Label(8, true, true), texts::only_open());
    }
}

fn stopwatch(p: &mut Sheet, c: &Clock, (cx, cy): (i32, i32)) {
    let (on, time) = (c.watch.running(), c.watch.time());
    p.put(Id::None, (16, HEAD + 28, cx - 32, 84), Look::Label(40, false, true), fine(time));
    let second = if on { texts::lap() } else { texts::reset() };
    p.row(HEAD + 132, 150, 36, vec![(Id::Lap, Look::Button, second.into()), (Id::StartStop, Look::Accent, if on { texts::stop() } else { texts::start() }.into())]);
    let mut y = HEAD + 190;
    let laps = &c.watch.laps;
    for (i, t) in laps.iter().enumerate().rev().skip(c.scroll) {
        if y + 28 > cy - 8 {
            break;
        }
        let own = *t - if i > 0 { laps[i - 1] } else { Default::default() };
        let third = (cx - 80) / 3;
        for (k, (s, dim)) in [((i + 1).to_string(), true), (fine(own), false), (fine(*t), true)].into_iter().enumerate() {
            p.put(Id::None, (40 + k as i32 * third, y, third, 28), Look::Label(10, dim, true), s);
        }
        y += 28;
    }
}

#[cfg(test)]
#[test]
fn every_page_fits_the_smallest_window() {
    use crate::gui::px;
    let alarm = |on| Entry::Alarm { on, minute: 390, days: 31, name: "x".into() };
    let mut c = Clock { list: vec![alarm(true), alarm(false), Entry::Timer { end: 90, name: String::new() }], dial: Some(Dial::new(&[0, 5, 0], &[99, 59, 59])), ..Clock::default() };
    c.watch.laps = vec![Default::default(); 40];
    let (size, now) = (SMALLEST, Now { local: 0, unix: 0 });
    let right = px(size.0) - caption::room(px(96));
    for page in [Page::Alarms, Page::Timer, Page::Stopwatch] {
        c.page = page;
        for draft in [None, Some(Draft::fresh(5))] {
            c.draft = draft;
            let all = parts(&c, now, size);
            assert!(all.iter().all(|p| p.place.left >= 0 && p.place.right <= px(size.0) && p.place.bottom <= px(size.1)));
            assert!(all.iter().filter(|p| matches!(p.id, Id::Tab(_))).all(|p| p.place.right <= right));
        }
    }
    (c.page, c.draft) = (Page::Alarms, None);
    let all = parts(&c, now, size);
    let of = |id| all.iter().find(|p| p.id == id).unwrap().place;
    let switch = of(Id::Switch(1));
    assert_eq!(hit(&all, (switch.left + 1, switch.top + 1)), Id::Switch(1), "the switch lies on the card");
    assert_eq!(hit(&all, (of(Id::Alarm(0)).left + 1, of(Id::Alarm(0)).top + 1)), Id::Alarm(0));
}
