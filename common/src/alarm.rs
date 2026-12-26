//! Alarms and timers of Winy Clock: a text file in %APPDATA%\Winy that the clock writes and the bar reads. The bar runs anyway, so an
//! alarm rings without a program of its own in the background. The rules are pure; only the ends touch Windows.
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::SystemTime;

const DAY: i64 = 86_400;
/// How late an alarm still rings: a PC that was busy or woke up a moment ago. After a night's sleep it does not.
const LATE: i64 = 10 * 60;

#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    /// `days`: bit 0 is Monday; none: it rings once and is off then.
    Alarm { on: bool, minute: u32, days: u8, name: String },
    /// `end` in seconds since 1970.
    Timer { end: i64, name: String },
}

/// The local time as seconds on the wall clock since 1970; its day 0 was a Thursday.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    pub local: i64,
    pub unix: i64,
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Entry {
    pub fn line(&self) -> String {
        match self {
            Entry::Alarm { on, minute, days, name } => format!("alarm\t{}\t{:02}:{:02}\t{days}\t{}", *on as u8, minute / 60, minute % 60, one_line(name)),
            Entry::Timer { end, name } => format!("timer\t{end}\t{}", one_line(name)),
        }
    }

    pub fn parse(line: &str) -> Option<Entry> {
        let f: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
        match f.as_slice() {
            ["alarm", on, time, days, name] => {
                let (h, m) = time.split_once(':')?;
                let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
                let days = days.parse::<u8>().ok().filter(|d| *d < 128)?;
                (h < 24 && m < 60).then(|| Entry::Alarm { on: *on == "1", minute: h * 60 + m, days, name: name.to_string() })
            }
            ["timer", end, name] => Some(Entry::Timer { end: end.parse().ok()?, name: name.to_string() }),
            _ => None,
        }
    }
}

pub fn parse(text: &str) -> Vec<Entry> {
    text.lines().filter_map(Entry::parse).collect()
}

/// 0 = Monday.
pub fn weekday(local: i64) -> u8 {
    (local.div_euclid(DAY) + 3).rem_euclid(7) as u8
}

/// When this alarm rings next after `local`, on the same clock; None while it is off.
pub fn next(e: &Entry, local: i64) -> Option<i64> {
    let Entry::Alarm { on: true, minute, days, .. } = e else { return None };
    let today = local.div_euclid(DAY) * DAY;
    (0..8).map(|d| today + d * DAY + *minute as i64 * 60).find(|&t| t > local && (*days == 0 || days >> weekday(t) & 1 == 1))
}

/// What rings now, when the last look was at `last`.
pub fn due(list: &[Entry], last: Now, now: Now) -> Vec<Entry> {
    let from = last.local.max(now.local - LATE);
    list.iter().filter(|e| match e {
        Entry::Timer { end, .. } => *end <= now.unix,
        // a clock that was set back rings nothing twice: `from` is then ahead of `now`
        alarm => next(alarm, from).is_some_and(|t| t <= now.local),
    }).cloned().collect()
}

/// The list after `rung` has rung: a timer goes, an alarm for one time is off.
pub fn after(list: Vec<Entry>, rung: &Entry) -> Vec<Entry> {
    list.into_iter().filter_map(|e| match e {
        e if e != *rung => Some(e),
        Entry::Alarm { minute, days: 0, name, .. } => Some(Entry::Alarm { on: false, minute, days: 0, name }),
        Entry::Timer { .. } => None,
        e => Some(e),
    }).collect()
}

fn file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join(r"Winy\alarms.txt"))
}

pub fn load() -> Vec<Entry> {
    file().and_then(|f| std::fs::read_to_string(f).ok()).map(|t| parse(&t)).unwrap_or_default()
}

fn save(list: &[Entry]) -> bool {
    let Some(f) = file() else { return false };
    let _ = f.parent().map(std::fs::create_dir_all);
    let text: String = list.iter().map(|e| e.line() + "\r\n").collect();
    crate::style::write_atomic_bytes(&f, text.as_bytes()).is_ok()
}

/// Changes the list as it is on the disk now. One program at a time: two alarms of the same minute ring in two of them.
pub fn edit(f: impl FnOnce(Vec<Entry>) -> Vec<Entry>) -> bool {
    use windows_sys::Win32::{Foundation::CloseHandle, System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject}};
    let name: Vec<u16> = "Local\\WinyAlarms\0".encode_utf16().collect();
    unsafe {
        let m = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        WaitForSingleObject(m, 3000);
        let saved = save(&f(load()));
        ReleaseMutex(m);
        CloseHandle(m);
        saved
    }
}

pub fn now() -> Now {
    let unix = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let mut t = unsafe { std::mem::zeroed() };
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
    let clock = t.wHour as i64 * 3600 + t.wMinute as i64 * 60 + t.wSecond as i64;
    Now { local: days(t.wYear as i64, t.wMonth as i64, t.wDay as i64) * DAY + clock, unix }
}

/// Days since 1970 of a date (Howard Hinnant's days_from_civil).
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

struct Watch {
    last: Now,
    changed: Option<SystemTime>,
    list: Vec<Entry>,
    rung: Vec<Entry>, // until the file no longer has them
}
static WATCH: Mutex<Option<Watch>> = Mutex::new(None);

/// Once a second: what rings now. The file is read only after a change.
pub fn look() -> Vec<Entry> {
    let (now, changed) = (now(), file().and_then(|f| f.metadata().ok()?.modified().ok()));
    let mut guard = WATCH.lock().unwrap();
    let w = guard.get_or_insert_with(|| Watch { last: now, changed: None, list: vec![], rung: vec![] });
    if w.changed != changed {
        (w.changed, w.list) = (changed, load());
        w.rung.retain(|e| w.list.contains(e));
    }
    let mut out = due(&w.list, w.last, now);
    w.last = now;
    out.retain(|e| matches!(e, Entry::Alarm { .. }) || !w.rung.contains(e));
    w.rung.extend(out.iter().filter(|e| matches!(e, Entry::Timer { .. })).cloned());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alarm(minute: u32, days: u8) -> Entry {
        Entry::Alarm { on: true, minute, days, name: "a".into() }
    }
    fn at(local: i64) -> Now {
        Now { local, unix: local }
    }

    #[test]
    fn lines_are_read_back_and_nonsense_is_not() {
        let all = [alarm(390, 31), Entry::Timer { end: 5, name: "tea".into() }, Entry::Alarm { on: false, minute: 0, days: 0, name: String::new() }];
        let text: String = all.iter().map(|e| e.line() + "\r\n").collect();
        assert_eq!(parse(&text), all);
        assert_eq!(parse("alarm\t1\t24:00\t0\tx\nalarm\t1\t10:00\t200\tx\ntimer\tx\ty\n\nzzz"), []);
        assert_eq!(Entry::Timer { end: 1, name: "a\tb\nc".into() }.line(), "timer\t1\ta b c");
    }

    #[test]
    fn dates_and_weekdays() {
        assert_eq!((days(1970, 1, 1), days(2000, 3, 1), days(2026, 12, 26)), (0, 11_017, 20_813));
        assert_eq!((weekday(0), weekday(20_813 * DAY), weekday(-1)), (3, 5, 2)); // Thursday, Saturday, Wednesday
    }

    #[test]
    fn an_alarm_rings_in_its_minute_and_only_then() {
        let sat = 20_813 * DAY;
        let six = sat + 6 * 3600;
        let list = [alarm(360, 0), alarm(360, 1 << 5), alarm(360, 1 << 6)];
        assert_eq!(due(&list, at(six - 1), at(six)), list[..2]);
        assert!(due(&list, at(six), at(six + 1)).is_empty(), "not twice");
        assert_eq!(due(&list, at(six - 3600), at(six + 60)).len(), 2, "a little late after sleep");
        assert!(due(&list, at(six - 3600), at(six + 3600)).is_empty(), "an hour late is too late");
        assert!(due(&list, at(six + 60), at(six - 60)).is_empty(), "the clock was set back");
        assert_eq!(next(&list[2], six), Some(six + DAY));
        assert_eq!(next(&list[1], six), Some(six + 7 * DAY));
        assert_eq!(next(&Entry::Alarm { on: false, minute: 1, days: 0, name: String::new() }, 0), None);
    }

    #[test]
    fn what_rang_once_is_over() {
        let t = Entry::Timer { end: 100, name: String::new() };
        let one = [t.clone()];
        assert_eq!(due(&one, at(0), at(99)), []);
        assert_eq!(due(&one, at(0), at(5000)), one, "a timer rings however late");
        let list = vec![alarm(1, 0), alarm(1, 3), t.clone()];
        assert_eq!(after(after(list.clone(), &t), &alarm(1, 3)), list[..2]);
        assert!(matches!(after(list, &alarm(1, 0))[0], Entry::Alarm { on: false, .. }));
    }
}
