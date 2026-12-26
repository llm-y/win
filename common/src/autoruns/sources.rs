//! Registry, Startup folders and services.
use super::{Entry, Source, tasks::shortcut};
use crate::{reg, startup::{self, Scope}};
use std::path::PathBuf;

const CV: &str = r"Software\Microsoft\Windows\CurrentVersion";
const CV32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion";
const WINLOGON: &str = r"Software\Microsoft\Windows NT\CurrentVersion\Winlogon";
const SERVICES: &str = r"HKLM\SYSTEM\CurrentControlSet\Services";

fn windir() -> String {
    std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())
}

/// The file behind a command line.
pub(super) fn file_of(command: &str) -> String {
    super::resolve(command, &windir(), &|n| std::env::var(n).ok(), &|p| std::path::Path::new(p).is_file())
}

pub(super) fn entry(source: Source, name: String, command: String) -> Entry {
    let file = file_of(&command);
    Entry { source, name, command, file, last: String::new() }
}

/// The keys whose values start programs, for reading and for watching: (path, scope of Task Manager's switches, source).
pub fn run_keys() -> Vec<(String, Option<Scope>, Source)> {
    let mut v = vec![];
    for scope in [Scope::HkcuRun, Scope::HklmRun, Scope::HklmRun32] {
        v.extend(scope.run_path().map(|p| (p, Some(scope), Source::Run)));
    }
    for (root, cv) in [("HKCU", CV), ("HKLM", CV), ("HKLM", CV32)] {
        v.push((format!(r"{root}\{cv}\RunOnce"), None, Source::Once));
    }
    for root in ["HKCU", "HKLM"] {
        v.push((format!(r"{root}\{CV}\Policies\Explorer\Run"), None, Source::Logon));
    }
    v
}

pub fn folders() -> Vec<(PathBuf, Scope)> {
    [Scope::HkcuStartupFolder, Scope::HklmStartupFolder].into_iter().filter_map(|s| Some((s.folder_path()?, s))).collect()
}

/// Everything but the scheduled tasks. Entries that are switched off do not start, so they are left out.
pub fn plain() -> Vec<Entry> {
    let mut out = vec![];
    for (path, scope, source) in run_keys() {
        for (name, command) in startup::parse_run_values(&reg::values(&path)) {
            if scope.is_none_or(|s| startup::is_approved(s, &name)) {
                out.push(entry(source, name, command));
            }
        }
    }
    for (dir, scope) in folders() {
        for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = f.file_name().to_string_lossy().into_owned();
            if !name.eq_ignore_ascii_case("desktop.ini") && startup::is_approved(scope, &name) {
                let path = f.path().display().to_string();
                let command = shortcut(&path).unwrap_or_else(|| format!("\"{path}\""));
                out.push(entry(Source::Folder, name, command));
            }
        }
    }
    for root in ["HKLM", "HKCU"] {
        for name in ["Shell", "Userinit"] {
            let value = reg::get_text(&format!(r"{root}\{WINLOGON}"), name).unwrap_or_default();
            for part in value.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                out.push(entry(Source::Logon, name.into(), part.into()));
            }
        }
    }
    out.extend(reg::subkeys(SERVICES).into_iter().filter_map(service));
    out
}

/// A program (no driver) that starts with Windows, but not the copy Windows makes of it for each user at every sign-in.
fn starts(start: u32, kind: u32) -> bool {
    start == 2 && kind & 0x30 != 0 && kind & 0x80 == 0
}

fn service(name: String) -> Option<Entry> {
    let key = format!(r"{SERVICES}\{name}");
    if !starts(reg::get_dword(&key, "Start")?, reg::get_dword(&key, "Type")?) {
        return None;
    }
    let command = reg::get_text(&key, "ImagePath")?;
    // svchost.exe only hosts: the service is a library
    let library = command.to_ascii_lowercase().contains("svchost.exe").then(|| reg::get_text(&format!(r"{key}\Parameters"), "ServiceDll").or_else(|| reg::get_text(&key, "ServiceDll"))).flatten();
    Some(entry(Source::Service, name, library.map_or(command, |l| format!("\"{l}\""))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_programs_that_start_with_windows() {
        assert!(starts(2, 0x10) && starts(2, 0x20) && starts(2, 0x110));
        assert!(!starts(3, 0x10), "on demand");
        assert!(!starts(2, 1), "a driver");
        assert!(!starts(2, 0xE0), "a user's copy has a new name at every sign-in");
        assert!(starts(2, 0x60), "its template does not");
    }
}
