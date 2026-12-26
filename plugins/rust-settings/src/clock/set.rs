//! Setting the clock: by the internet (Windows' own time service) or by hand. The writes run in the elevated helper.
use super::*;
use std::os::windows::process::CommandExt;
use winy_common::{reg, svc};

const TIME: &str = r"HKLM\SYSTEM\CurrentControlSet\Services\W32Time\Parameters";

/// None: the time comes from a domain.
pub(super) fn auto() -> Option<bool> {
    match reg::get_text(TIME, "Type").as_deref() {
        Some("NTP") => Some(true),
        Some("NoSync") | None => Some(false),
        _ => None,
    }
}

/// Tells the running service, or asks it for the time: `w32tm /config /update` or `w32tm /resync`.
fn w32tm(args: &[&str]) -> bool {
    let exe = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join(r"System32\w32tm.exe");
    std::process::Command::new(exe).args(args).creation_flags(0x0800_0000).status().is_ok_and(|s| s.success())
}

pub(crate) fn apply_auto(on: bool) -> bool {
    if auto().is_none() || !reg::set_text(TIME, "Type", if on { "NTP" } else { "NoSync" }) {
        return false;
    }
    if on {
        sync_now(); // offline it follows later by itself
    } else {
        w32tm(&["/config", "/update"]); // fails when the service does not run: then it reads the value at its start
    }
    true
}

pub(crate) fn sync_now() -> bool {
    if svc::start_mode("w32time") == Some("disabled") && !svc::set_start("w32time", "demand") {
        return false;
    }
    svc::start("w32time") && {
        w32tm(&["/config", "/update"]);
        w32tm(&["/resync"])
    }
}

/// "2026-12-26 18:05" as year, month, day, hour, minute.
pub(crate) fn parse_time(s: &str) -> Option<[u16; 5]> {
    let (date, time) = s.trim().split_once(' ')?;
    let nums = |s: &str, sep: char| s.trim().split(sep).map(|p| p.parse::<u16>().ok().filter(|_| p.bytes().all(|b| b.is_ascii_digit()))).collect::<Option<Vec<_>>>();
    let (&[y, m, d], &[h, min]) = (nums(date, '-')?.as_slice(), nums(time, ':')?.as_slice()) else { return None };
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = match m {
        2 => 28 + u16::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    ((2000..2100).contains(&y) && (1..=days).contains(&d) && h < 24 && min < 60).then_some([y, m, d, h, min])
}

pub(crate) fn apply_time(s: &str) -> bool {
    let Some([y, m, d, h, min]) = parse_time(s) else { return false };
    let t = SYSTEMTIME { wYear: y, wMonth: m, wDay: d, wHour: h, wMinute: min, wDayOfWeek: 0, wSecond: 0, wMilliseconds: 0 };
    unsafe { SetLocalTime(&t) != 0 }
}

#[cfg(test)]
mod tests {
    use super::parse_time;

    #[test]
    fn a_typed_time_is_checked() {
        assert_eq!(parse_time(" 2026-12-26 18:05 "), Some([2026, 12, 26, 18, 5]));
        assert_eq!(parse_time("2028-02-29 0:00"), Some([2028, 2, 29, 0, 0]));
        for bad in ["", "2026-12-26", "2026-02-29 10:00", "2026-13-01 10:00", "2026-04-31 10:00", "2026-12-26 24:00", "2026-12-26 10:60", "26-12-26 10:00", "2026-12-+6 10:00", "2026-12-26 10:00:00"] {
            assert_eq!(parse_time(bad), None, "{bad}");
        }
    }
}
