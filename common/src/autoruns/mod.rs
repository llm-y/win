//! Everything that starts without the user: Run and RunOnce keys, Startup folders, the sign-in programs of Windows itself,
//! services and scheduled tasks. Windows' and Winy's own are listed like any other. Reading only; nothing is changed here.
//! Limits the Settings page tells: drivers, browser add-ons and what hides from Windows are not in the list, and without
//! admin rights Windows leaves out some tasks.
use crate::known;

mod command;
mod sources;
mod tasks;

pub use command::{resolve, runs_something_else};
pub use sources::{folders, plain, run_keys};
pub use tasks::tasks;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Run,
    /// Once, at the next sign-in.
    Once,
    Folder,
    /// A program Windows starts for the sign-in itself (Winlogon, policies).
    Logon,
    Service,
    /// A task at sign-in or at the start of the PC.
    Task,
    /// A task at a time or on an event.
    Timed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub source: Source,
    pub name: String,
    pub command: String,
    /// The file that runs, as a full path; empty when it cannot be told.
    pub file: String,
    /// When a task last ran, in local time; empty when unknown.
    pub last: String,
}

/// How an entry is remembered. Numbers and ids in braces do not count: updaters and per-user tasks change them all the time.
fn id(e: &Entry) -> String {
    let mut out = format!("{:?}|", e.source);
    let mut braces = false;
    for c in format!("{}|{}", e.name, e.command).to_lowercase().chars() {
        match c {
            '{' => braces = true,
            '}' if braces => {
                braces = false;
                out.push('*');
            }
            _ if braces => {}
            '\r' | '\n' => out.push(' '),
            c if c.is_ascii_digit() => {
                if !out.ends_with('#') {
                    out.push('#');
                }
            }
            c => out.push(c),
        }
    }
    out
}

/// Entries that were not there the last time. Tasks have a list of their own: a look that cannot read them must not take stock.
pub fn first_seen(now: &[Entry]) -> Vec<Entry> {
    let (tasks, plain): (Vec<&Entry>, Vec<&Entry>) = now.iter().partition(|e| matches!(e.source, Source::Task | Source::Timed));
    let mut out = vec![];
    for (list, part) in [("autoruns-tasks.txt", tasks), ("autoruns-known.txt", plain)] {
        if !part.is_empty() {
            let ids: Vec<String> = part.iter().map(|e| id(e)).collect();
            out.extend(known::first(list, &ids).into_iter().map(|i| part[i].clone()));
        }
    }
    out
}

const NO_NOTICE: &str = "autoruns-no-notice";

pub fn warn_on() -> bool {
    known::on(NO_NOTICE)
}

pub fn set_warn(on: bool) -> bool {
    known::set_on(NO_NOTICE, on)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(source: Source, name: &str, command: &str) -> Entry {
        Entry { source, name: name.into(), command: command.into(), file: String::new(), last: String::new() }
    }

    #[test]
    fn an_update_is_no_new_entry() {
        let g = |v: &str, id: &str| id_of(&format!(r"\GoogleUpdaterTaskSystem{v}{{{id}}}"), &format!(r"C:\Google\{v}\updater.exe --wake"));
        fn id_of(n: &str, c: &str) -> String {
            id(&e(Source::Timed, n, c))
        }
        assert_eq!(g("144.0.7547.0", "A1-B2"), g("145.0.1.12", "C3-D4"));
        assert_ne!(id(&e(Source::Run, "a", r"C:\a.exe")), id(&e(Source::Run, "a", r"C:\Temp\a.exe")));
        assert_ne!(id(&e(Source::Run, "a", "cmd /c x")), id(&e(Source::Run, "a", "cmd /c y")));
        assert_ne!(id(&e(Source::Run, "a", "x")), id(&e(Source::Once, "a", "x")));
        assert!(!id(&e(Source::Run, "a\nb", "x")).contains('\n'), "one line each");
    }
}
