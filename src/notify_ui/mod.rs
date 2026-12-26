//! Fullscreen-safe update notifications:
//! - When `topbar` is NOT installed: uses the native Windows 10/11 Toast notification system (Action Center)
//!   with "Not now" and "Update now" buttons (no PowerShell, pure WinRT COM).
//! - When `topbar` IS installed (or if native Windows toasts fail/are disabled): shows a custom dark bottom-right
//!   popup anchored above `topbar` / the taskbar.
//! Both paths respect `SHQueryUserNotificationState` so nothing pops up over fullscreen games or apps.
use crate::*;


mod card;
mod popup;
mod status;
mod toast;

pub(crate) use toast::{
    launch_update, parse_apply_uri, refresh_toast_if_registered, unregister_toast,
};
use popup::show_custom_popup;
use toast::show_windows_toast;

/// `--notify <version>` (a new version to offer, or one just installed) and `--update-status` (an update is running now):
/// the exit code, None = other arguments.
pub(crate) fn from_args(args: &[String]) -> Option<i32> {
    let force = cfg!(debug_assertions) && args.iter().any(|a| a == "--force");
    match args.first()?.as_str() {
        "--notify" => Some(if show(args.get(1).map_or("latest", String::as_str), force) { 0 } else { NOTIFY_SUPPRESSED as i32 }),
        "--update-status" if !force && i18n::install::is_fullscreen_or_busy() => Some(NOTIFY_SUPPRESSED as i32),
        "--update-status" => {
            status::follow();
            Some(0)
        }
        _ => None,
    }
}

/// Shows an update notification unless a fullscreen game/app/presentation is active (unless `ignore_fullscreen` is true).
/// - If `topbar` is NOT installed: uses the native Windows 10/11 Toast notification system (falling back to the custom popup if unavailable).
/// - If `topbar` IS installed: shows the custom Winy popup anchored above `topbar`.
/// Returns `false` if suppressed due to fullscreen/busy mode.
pub(crate) fn show(version: &str, ignore_fullscreen: bool) -> bool {
    if !ignore_fullscreen && i18n::install::is_fullscreen_or_busy() {
        return false;
    }
    if status::installed(version) {
        return true;
    }
    if !bar_dir().join("topbar.exe").is_file() {
        if show_windows_toast(version).is_ok() {
            return true;
        }
    }
    show_custom_popup(version);
    true
}
