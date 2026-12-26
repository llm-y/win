//! Which programs used the camera, the microphone and the location, from the record Windows keeps for its own privacy pages
//! (ConsentStore). Nothing is opened here: only that record is read. It has limits that the Settings page tells: Windows
//! writes it, and a driver or a program with admin rights can use a device without an entry.
use crate::{proc, reg};
use std::path::PathBuf;

const STORE: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";
const DAY: u64 = 864_000_000_000; // in 100 ns, as Windows counts

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Camera,
    Mic,
    Location,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Camera, Kind::Mic, Kind::Location];
    fn key(self) -> &'static str {
        match self {
            Kind::Camera => "webcam",
            Kind::Mic => "microphone",
            Kind::Location => "location",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Use {
    pub kind: Kind,
    /// "Zoom.exe", or a Store app's package name with its publisher left out.
    pub name: String,
    /// Where a desktop program is; empty for a Store app.
    pub path: String,
    pub start: u64,
    pub live: bool,
}

/// The registry keys to watch for a change.
pub fn keys() -> [String; 2] {
    ["HKCU", "HKLM"].map(|root| format!(r"{root}\{STORE}"))
}

/// A key of the store as (name, path): `C:#Dir#a.exe` below NonPackaged, else `Name_publisherhash`.
fn who(sub: &str, desktop: bool) -> (String, String) {
    if desktop {
        let path = sub.replace('#', "\\");
        (path.rsplit('\\').next().unwrap_or(&path).to_string(), path)
    } else {
        (sub.rsplit_once('_').map_or(sub, |x| x.0).to_string(), String::new())
    }
}

/// In use: started and not stopped. A start from before this boot was cut off by a crash or a power cut.
fn in_use(start: u64, stop: u64, boot: u64) -> bool {
    start > boot && stop == 0
}

fn qword(values: &[(String, u32, Vec<u8>)], name: &str) -> u64 {
    values.iter().find(|v| v.0 == name).and_then(|v| Some(u64::from_le_bytes(v.2.get(..8)?.try_into().ok()?))).unwrap_or(0)
}

fn boot_time() -> u64 {
    use windows_sys::Win32::System::SystemInformation::{GetSystemTimeAsFileTime, GetTickCount64};
    let mut t = windows_sys::Win32::Foundation::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let up = unsafe {
        GetSystemTimeAsFileTime(&mut t);
        GetTickCount64() * 10_000
    };
    ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64).saturating_sub(up)
}

/// Every program that ever used this device: in use first, then the latest.
pub fn uses(kind: Kind) -> Vec<Use> {
    let boot = boot_time();
    let mut out: Vec<Use> = vec![];
    for root in keys() {
        let base = format!(r"{root}\{}", kind.key());
        let desktop = format!(r"{base}\NonPackaged");
        let apps = reg::subkeys(&base).into_iter().filter(|s| s != "NonPackaged").map(|s| (format!(r"{base}\{s}"), s, false));
        for (key, sub, desk) in apps.chain(reg::subkeys(&desktop).into_iter().map(|s| (format!(r"{desktop}\{s}"), s, true))) {
            let v = reg::values(&key);
            let (start, stop) = (qword(&v, "LastUsedTimeStart"), qword(&v, "LastUsedTimeStop"));
            if start == 0 {
                continue; // asked, never used
            }
            let (name, path) = who(&sub, desk);
            // a desktop program that is gone cannot use anything, whatever the record says
            let live = in_use(start, stop, boot) && (!desk || !proc::pids(&name).is_empty());
            match out.iter_mut().find(|u| u.name == name && u.path == path) {
                Some(u) => (u.start, u.live) = (u.start.max(start), u.live || live),
                None => out.push(Use { kind, name, path, start, live }),
            }
        }
    }
    out.sort_by_key(|u| (!u.live, std::cmp::Reverse(u.start)));
    out
}

// ---- first use ----

/// How a program is remembered. Folders named after a version ("app-1.0.9034") count as one: else each update were a new program.
fn id(u: &Use) -> String {
    let what = if u.path.is_empty() { u.name.to_lowercase() } else { u.path.to_lowercase() };
    let versioned = |s: &&str| {
        let n = s.trim_start_matches("app-").trim_start_matches('v');
        n.contains('.') && n.bytes().all(|c| c.is_ascii_digit() || c == b'.')
    };
    let parts: Vec<&str> = what.split('\\').map(|s| if versioned(&s) { "*" } else { s }).collect();
    format!("{}|{}", u.kind.key(), parts.join("\\"))
}

/// The programs not remembered yet, and what to remember afterwards. The first look (no file) only takes stock.
fn fresh(known: Option<&str>, now: &[Use]) -> (Vec<Use>, Option<String>) {
    let mut text = known.unwrap_or_default().to_string();
    let mut new = vec![];
    for u in now {
        let id = id(u);
        if !text.lines().any(|l| l == id) {
            text += &id;
            text.push('\n');
            new.push(u.clone());
        }
    }
    let write = known.is_none() || !new.is_empty();
    (if known.is_none() { vec![] } else { new }, write.then_some(text))
}

fn file(name: &str) -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Winy").join(name))
}

pub fn warn_on() -> bool {
    file("sensors-no-warning").is_none_or(|p| !p.exists())
}

pub fn set_warn(on: bool) -> bool {
    let Some(p) = file("sensors-no-warning") else { return false };
    let _ = p.parent().map(std::fs::create_dir_all);
    if on { std::fs::remove_file(p).is_ok() } else { std::fs::write(p, b"").is_ok() }
}

/// Programs that used the camera or microphone for the first time since the last call. They are remembered at once.
pub fn first_uses(now: &[Use]) -> Vec<Use> {
    let Some(p) = file("sensors-known.txt") else { return vec![] };
    let known = match std::fs::read_to_string(&p) {
        Ok(t) => Some(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => return vec![],
    };
    let (new, write) = fresh(known.as_deref(), now);
    if let Some(text) = write {
        let _ = p.parent().map(std::fs::create_dir_all);
        if std::fs::write(&p, text).is_err() {
            return vec![]; // else the same warning came with every change
        }
    }
    new
}

// ---- time ----

/// "2026-12-26 14:03" of a local time in 100 ns since 1601.
fn stamp(t: u64) -> String {
    // days since 0000-03-01 (Howard Hinnant's civil_from_days)
    let z = t / DAY + 584_694;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + u64::from(m <= 2);
    let min = t % DAY / 600_000_000;
    format!("{y}-{m:02}-{d:02} {:02}:{:02}", min / 60, min % 60)
}

impl Use {
    /// When it was last switched on, in local time.
    pub fn when(&self) -> String {
        use windows_sys::Win32::{Foundation::FILETIME, Storage::FileSystem::FileTimeToLocalFileTime};
        let utc = FILETIME { dwLowDateTime: self.start as u32, dwHighDateTime: (self.start >> 32) as u32 };
        let mut t = utc;
        if unsafe { FileTimeToLocalFileTime(&utc, &mut t) } == 0 {
            t = utc;
        }
        stamp((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(kind: Kind, name: &str, path: &str) -> Use {
        Use { kind, name: name.into(), path: path.into(), start: 1, live: false }
    }

    #[test]
    fn names_from_the_record() {
        assert_eq!(who(r"C:#Program Files#Zoom#bin#Zoom.exe", true), ("Zoom.exe".into(), r"C:\Program Files\Zoom\bin\Zoom.exe".into()));
        assert_eq!(who("Microsoft.WindowsCamera_8wekyb3d8bbwe", false), ("Microsoft.WindowsCamera".into(), String::new()));
    }

    #[test]
    fn in_use_is_started_since_boot_and_not_stopped() {
        assert!(in_use(20, 0, 10));
        assert!(!in_use(20, 30, 10));
        assert!(!in_use(5, 0, 10), "left over from a crash");
        assert!(!in_use(0, 0, 10));
    }

    #[test]
    fn times_read_as_dates() {
        assert_eq!(stamp(0), "1601-01-01 00:00");
        // 1970-01-01, a leap day, and the last minute of a year
        let unix = |s: u64| stamp((s + 11_644_473_600) * 10_000_000);
        assert_eq!(unix(0), "1970-01-01 00:00");
        assert_eq!(unix(1_709_210_100), "2024-02-29 12:35");
        assert_eq!(unix(1_798_761_599), "2026-12-31 23:59");
    }

    #[test]
    fn the_first_look_takes_stock_and_later_ones_tell() {
        let zoom = u(Kind::Mic, "Zoom.exe", r"C:\Zoom\Zoom.exe");
        let (new, text) = fresh(None, std::slice::from_ref(&zoom));
        assert!(new.is_empty());
        let text = text.unwrap();
        assert_eq!(fresh(Some(&text), std::slice::from_ref(&zoom)), (vec![], None));
        // the same program with another device, and Microsoft's own, are told like any other
        let more = [zoom.clone(), u(Kind::Camera, "Zoom.exe", r"C:\Zoom\Zoom.exe"), u(Kind::Mic, "Microsoft.Copilot", "")];
        let (new, text) = fresh(Some(&text), &more);
        assert_eq!(new, more[1..]);
        assert_eq!(fresh(text.as_deref(), &more), (vec![], None));
        assert_eq!(fresh(Some(""), std::slice::from_ref(&zoom)).0.len(), 1, "an empty file is not a missing one");
    }

    #[test]
    fn an_update_is_no_new_program() {
        let d = |v: &str| id(&u(Kind::Mic, "Discord.exe", &format!(r"C:\Users\a\Discord\{v}\Discord.exe")));
        assert_eq!(d("app-1.0.9034"), d("app-1.0.9035"));
        assert_ne!(d("app-1.0.9034"), d("evil"));
        assert_ne!(id(&u(Kind::Mic, "a.exe", r"C:\a.exe")), id(&u(Kind::Mic, "a.exe", r"C:\Temp\a.exe")));
    }
}
