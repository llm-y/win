//! The time zone. Any user may change it; the list and the names are Windows' own.
use super::*;
use windows_sys::Win32::{
    Security::{AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY},
    System::{
        Threading::{GetCurrentProcess, OpenProcessToken},
        Time::{EnumDynamicTimeZoneInformation, GetDynamicTimeZoneInformation, SetDynamicTimeZoneInformation},
    },
};

const ZONES: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Time Zones";

fn key(z: &DYNAMIC_TIME_ZONE_INFORMATION) -> String {
    let n = z.TimeZoneKeyName.iter().position(|&c| c == 0).unwrap_or(z.TimeZoneKeyName.len());
    String::from_utf16_lossy(&z.TimeZoneKeyName[..n])
}

/// "(UTC+07:00) Bangkok, Hanoi, Jakarta", or the zone's plain name.
fn shown(key: &str) -> String {
    sys::string(HKEY_LOCAL_MACHINE, &format!(r"{ZONES}\{key}"), "Display").filter(|s| !s.is_empty()).unwrap_or_else(|| key.to_string())
}

/// Every zone, from west to east.
fn all() -> Vec<(DYNAMIC_TIME_ZONE_INFORMATION, String)> {
    let mut v: Vec<_> = (0..1000)
        .map_while(|i| unsafe {
            let mut z: DYNAMIC_TIME_ZONE_INFORMATION = std::mem::zeroed();
            (EnumDynamicTimeZoneInformation(i, &mut z) == 0).then_some(z)
        })
        .map(|z| (z, shown(&key(&z))))
        .collect();
    v.sort_by(|a, b| (-a.0.Bias, &a.1).cmp(&(-b.0.Bias, &b.1)));
    v
}

fn current() -> String {
    unsafe {
        let mut z: DYNAMIC_TIME_ZONE_INFORMATION = std::mem::zeroed();
        GetDynamicTimeZoneInformation(&mut z);
        key(&z)
    }
}

pub(super) fn text() -> String {
    shown(&current())
}

pub(in crate::clock) fn list() -> (Vec<String>, Option<usize>) {
    let (v, now) = (all(), current());
    (v.iter().map(|z| z.1.clone()).collect(), v.iter().position(|z| key(&z.0) == now))
}

pub(crate) fn choices() -> (Vec<String>, Option<usize>) {
    list()
}

/// The right is there for every user but switched off until a program asks for it.
unsafe fn enable_right() {
    unsafe {
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token) == 0 {
            return;
        }
        let mut p = TOKEN_PRIVILEGES { PrivilegeCount: 1, Privileges: [LUID_AND_ATTRIBUTES { Luid: std::mem::zeroed(), Attributes: SE_PRIVILEGE_ENABLED }] };
        if LookupPrivilegeValueW(null(), wide("SeTimeZonePrivilege").as_ptr(), &mut p.Privileges[0].Luid) != 0 {
            AdjustTokenPrivileges(token, 0, &p, 0, null_mut(), null_mut());
        }
        CloseHandle(token);
    }
}

pub(crate) fn choose(i: usize) {
    let Some((z, _)) = all().into_iter().nth(i) else { return };
    if key(&z) == current() {
        return;
    }
    let done = unsafe {
        enable_right();
        SetDynamicTimeZoneInformation(&z) != 0
    };
    if !done {
        return note(failed());
    }
    // the clocks of running programs; in a thread, a hung window can hold the broadcast
    std::thread::spawn(|| unsafe {
        SendMessageTimeoutW(HWND_BROADCAST, WM_TIMECHANGE, 0, 0, SMTO_ABORTIFHUNG, 1000, null_mut());
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn windows_lists_its_zones_and_the_current_one() {
        let (names, now) = super::list();
        assert!(names.len() > 100, "{}", names.len());
        assert!(now.is_some() || super::current().is_empty());
        assert!(names.iter().all(|n| !n.is_empty()));
    }
}
