//! What a removal has not finished. The list lies next to purge.exe (administrators only) and goes when all is done, so
//! `purge --resume`, which the hourly Winy task runs, can go on after a hang, a restart or a power cut. Only apps on the
//! list are removed then: one the person installed again after it was gone is not on it.
use std::path::PathBuf;

/// In place of the names while Windows still lists the apps.
const ALL: &str = "*";
/// An app that did not go after this many runs stays.
pub(crate) const TRIES: u32 = 5;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Left {
    pub(crate) tries: u32,
    pub(crate) names: Vec<String>,
}

impl Left {
    pub(crate) fn all(tries: u32) -> Self {
        Self { tries, names: vec![ALL.into()] }
    }

    /// Which apps there were is not known.
    pub(crate) fn is_all(&self) -> bool {
        self.names.iter().any(|n| n == ALL)
    }

    pub(crate) fn wants(&self, name: &str) -> bool {
        self.is_all() || self.names.iter().any(|n| n == name)
    }

    fn text(&self) -> String {
        format!("tries={}\n{}\n", self.tries, self.names.join("\n"))
    }

    fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
        let tries = lines.next()?.strip_prefix("tries=")?.parse().ok()?;
        let names: Vec<String> = lines.map(String::from).collect();
        (!names.is_empty()).then_some(Self { tries, names })
    }

    pub(crate) fn save(&self) {
        let Some(file) = file("left.txt") else { return };
        let _ = if self.names.is_empty() { std::fs::remove_file(file) } else { std::fs::write(file, self.text()) };
    }

    pub(crate) fn load() -> Option<Self> {
        Self::parse(&std::fs::read_to_string(file("left.txt")?).ok()?)
    }
}

pub(crate) fn file(name: &str) -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.with_file_name(name))
}

/// Up to v0.8.15 nothing was noted. A run deletes the tasks after the apps and writes down both, so a log with apps, without
/// tasks, and a task that is still there mean that it was cut off.
pub(crate) fn cut_off(removed: &str, tasks: &[&str], task_left: bool) -> bool {
    let mut lines = removed.lines().filter(|l| !l.trim().is_empty()).peekable();
    task_left && lines.peek().is_some() && !lines.any(|l| tasks.iter().any(|t| l.contains(t)))
}

/// The log names this app: it was removed, so if it is there now the person wanted it back.
pub(crate) fn logged(removed: &str, name: &str) -> bool {
    removed.lines().any(|l| l.split_whitespace().next_back() == Some(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_read_back() {
        let l = Left { tries: 2, names: vec!["appx|Microsoft.YourPhone".into(), "prov|Microsoft.BingNews".into()] };
        assert_eq!(Left::parse(&l.text()), Some(l.clone()));
        assert!(l.wants("prov|Microsoft.BingNews") && !l.wants("appx|Microsoft.BingNews"));
        assert!(Left::all(1).wants("appx|Anything"));
        for bad in ["", "tries=1\n", "Microsoft.YourPhone\n", "tries=x\nMicrosoft.YourPhone\n"] {
            assert_eq!(Left::parse(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn an_old_run_that_hung_is_recognized() {
        let tasks = [r"\Microsoft\Windows\Feedback\Siuf\DmClient"];
        let apps = "app Microsoft.Windows.DevHome\napp Microsoft.BingSearch\n";
        assert!(cut_off(apps, &tasks, true));
        assert!(!cut_off(apps, &tasks, false), "no task is left: it came to the end");
        assert!(!cut_off(&format!("{apps}task {}\n", tasks[0]), &tasks, true));
        assert!(!cut_off("", &tasks, true), "it never removed anything");
        assert!(logged(apps, "Microsoft.BingSearch") && !logged(apps, "Microsoft.Bing"));
    }
}
