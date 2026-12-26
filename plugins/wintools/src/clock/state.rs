//! What the clock holds, without a window: the numbers being set, the stopwatch, the page. Tested as it is.
use std::time::{Duration, Instant};
use winy_common::alarm::Entry;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) enum Page {
    #[default]
    Alarms,
    Timer,
    Stopwatch,
}

/// Numbers side by side that the wheel, the arrows and digits change.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Dial {
    pub(super) at: usize,
    pub(super) value: Vec<u32>,
    most: Vec<u32>,
    typed: bool, // the next digit goes behind the last one
}

impl Dial {
    pub(super) fn new(value: &[u32], most: &[u32]) -> Dial {
        Dial { at: 0, value: value.to_vec(), most: most.to_vec(), typed: false }
    }

    pub(super) fn select(&mut self, at: usize) {
        (self.at, self.typed) = (at.min(self.value.len() - 1), false);
    }

    pub(super) fn step(&mut self, by: i32) {
        let n = self.most[self.at] as i32 + 1;
        self.value[self.at] = (self.value[self.at] as i32 + by).rem_euclid(n) as u32;
        self.typed = false;
    }

    /// Two digits fill a number, then the next one is up.
    pub(super) fn digit(&mut self, d: u32) {
        let i = self.at;
        let both = self.value[i] * 10 + d;
        if self.typed && both <= self.most[i] {
            self.value[i] = both;
            self.select(i + 1);
        } else {
            self.value[i] = d;
            self.typed = d * 10 <= self.most[i];
            if !self.typed {
                self.select(i + 1);
            }
        }
    }
}

/// The alarm being made or changed; `index`: its place in the list.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Draft {
    pub(super) index: Option<usize>,
    pub(super) dial: Dial,
    pub(super) days: u8,
    pub(super) name: String,
}

impl Draft {
    /// A new one stands at the next full hour.
    pub(super) fn fresh(hour: u32) -> Draft {
        Draft { index: None, dial: Dial::new(&[(hour + 1) % 24, 0], &[23, 59]), days: 0, name: String::new() }
    }

    pub(super) fn of(index: usize, e: &Entry) -> Option<Draft> {
        let Entry::Alarm { minute, days, name, .. } = e else { return None };
        Some(Draft { index: Some(index), dial: Dial::new(&[minute / 60, minute % 60], &[23, 59]), days: *days, name: name.clone() })
    }

    pub(super) fn entry(&self) -> Entry {
        Entry::Alarm { on: true, minute: self.dial.value[0] * 60 + self.dial.value[1], days: self.days, name: self.name.clone() }
    }
}

#[derive(Default)]
pub(super) struct Stopwatch {
    before: Duration,
    since: Option<Instant>,
    pub(super) laps: Vec<Duration>, // the whole time at each lap
}

impl Stopwatch {
    pub(super) fn running(&self) -> bool {
        self.since.is_some()
    }

    pub(super) fn time(&self) -> Duration {
        self.before + self.since.map_or(Duration::ZERO, |s| s.elapsed())
    }

    pub(super) fn toggle(&mut self) {
        match self.since.take() {
            Some(s) => self.before += s.elapsed(),
            None => self.since = Some(Instant::now()),
        }
    }

    /// A lap while it runs, back to zero while it stands.
    pub(super) fn lap_or_reset(&mut self) {
        if self.running() { self.laps.push(self.time()) } else { *self = Stopwatch::default() }
    }
}

/// "0:05:09"
pub(super) fn long(seconds: i64) -> String {
    let s = seconds.max(0);
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// "05:09,37", with hours only when there are some.
pub(super) fn fine(d: Duration) -> String {
    let (s, c) = (d.as_secs(), d.subsec_millis() / 10);
    let hours = if s >= 3600 { format!("{}:", s / 3600) } else { String::new() };
    format!("{hours}{:02}:{:02}.{c:02}", s / 60 % 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_fill_the_numbers() {
        let mut d = Dial::new(&[7, 0], &[23, 59]);
        for k in [1, 8, 4, 5] {
            d.digit(k);
        }
        assert_eq!((&d.value[..], d.at), (&[18, 45][..], 1));
        d.select(0);
        d.digit(9); // 9x is no hour: done with one digit
        assert_eq!((d.value[0], d.at), (9, 1));
        d.select(0);
        d.digit(2);
        d.digit(7); // 27 is none either: begins anew
        assert_eq!((d.value[0], d.at), (7, 1));
        d.value = vec![23, 0];
        d.select(1);
        d.step(-1);
        d.select(0);
        d.step(1);
        assert_eq!(d.value, [0, 59]);
    }

    #[test]
    fn an_alarm_goes_through_the_form_unchanged() {
        let e = Entry::Alarm { on: true, minute: 390, days: 31, name: "x".into() };
        assert_eq!(Draft::of(2, &e).unwrap().entry(), e);
        assert_eq!(Draft::fresh(23).dial.value, [0, 0]);
    }

    #[test]
    fn times_read_well() {
        assert_eq!((long(3909), long(-4)), ("1:05:09".into(), "0:00:00".into()));
        assert_eq!((fine(Duration::from_millis(309_379)), fine(Duration::from_secs(3661))), ("05:09.37".into(), "1:01:01.00".into()));
        let mut s = Stopwatch::default();
        s.toggle();
        s.lap_or_reset();
        s.toggle();
        assert!(!s.running() && s.laps.len() == 1);
        s.lap_or_reset();
        assert!(s.laps.is_empty() && s.time() == Duration::ZERO);
    }
}
