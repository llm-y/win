//! What the progress page says, without Windows calls: tested on its own (`[[test]] install-progress`).

/// purge.exe leaves an app behind after this long (`APP_TIME` in plugins/purge/src/main.rs).
pub(crate) const APP_MINUTES: u64 = 3;
/// A component that takes longer than this gets a hint where to look.
pub(crate) const SLOW_SECONDS: u64 = 5 * 60;

/// "@step 4/37 Microsoft.YourPhone" from `purge.exe --progress`: (4, 37, "Phone Link").
pub(crate) fn app_step(line: &str) -> Option<(usize, usize, &str)> {
    let (count, name) = line.strip_prefix("@step ")?.split_once(' ')?;
    let (now, all) = count.split_once('/')?;
    Some((now.parse().ok()?, all.parse().ok()?, app_name(name.trim())))
}

/// The name people know, where the package has another one.
pub(crate) fn app_name(package: &str) -> &str {
    match package {
        "Microsoft.YourPhone" => "Phone Link",
        "Microsoft.ZuneMusic" => "Media Player",
        "Microsoft.ZuneVideo" => "Movies & TV",
        "Microsoft.549981C3F5F10" => "Cortana",
        "Microsoft.Getstarted" => "Tips",
        "Microsoft.GamingApp" => "Xbox",
        "Microsoft.WindowsAlarms" => "Clock",
        "Microsoft.MicrosoftOfficeHub" => "Microsoft 365",
        "microsoft.windowscommunicationsapps" => "Mail and Calendar",
        "MicrosoftWindows.Client.WebExperience" => "Widgets",
        _ => package.rsplit('.').next().filter(|n| !n.is_empty()).unwrap_or(package),
    }
}

/// 75 -> "1:15", 36000 -> "10:00:00".
pub(crate) fn clock(seconds: u64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

/// One line of at most `max` characters.
pub(crate) fn short(text: &str, max: usize) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= max { line } else { line.chars().take(max.saturating_sub(1)).chain(['…']).collect() }
}

/// Which of `len` lines a page of `rows` shows, `back` lines up from the end: (first, past the last, `back` within its limits).
pub(crate) fn page(len: usize, rows: usize, back: usize) -> (usize, usize, usize) {
    let back = back.min(len.saturating_sub(rows));
    let end = len - back;
    (end.saturating_sub(rows), end, back)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_steps_of_purge() {
        assert_eq!(app_step("@step 4/37 Microsoft.YourPhone"), Some((4, 37, "Phone Link")));
        assert_eq!(app_step("@step 1/2 Clipchamp.Clipchamp"), Some((1, 2, "Clipchamp")));
        for other in ["removed  app Microsoft.BingNews", "@step 4 x", "@step a/b x", "@step 1/2", ""] {
            assert_eq!(app_step(other), None, "{other}");
        }
    }

    #[test]
    fn the_limit_is_the_one_purge_uses() {
        let purge = include_str!("../../plugins/purge/src/main.rs");
        assert!(purge.contains(&format!("const APP_TIME: Duration = Duration::from_secs({APP_MINUTES} * 60);")));
        assert_eq!(SLOW_SECONDS, 300);
    }

    #[test]
    fn clock_and_short() {
        assert_eq!((clock(0), clock(75), clock(36_000)), ("0:00".into(), "1:15".into(), "10:00:00".into()));
        assert_eq!(short("sc.exe  stop\r\n WSearch", 40), "sc.exe stop WSearch");
        assert_eq!(short("日本語テキスト", 4), "日本語…");
    }

    #[test]
    fn a_page_of_lines_stays_inside() {
        assert_eq!(page(5, 10, 0), (0, 5, 0));
        assert_eq!(page(5, 10, 3), (0, 5, 0));
        assert_eq!(page(100, 10, 0), (90, 100, 0));
        assert_eq!(page(100, 10, 15), (75, 85, 15));
        assert_eq!(page(100, 10, 500), (0, 10, 90));
        assert_eq!(page(0, 10, 2), (0, 0, 0));
    }
}
