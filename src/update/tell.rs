//! Tells the signed-in user what a background update does: the phase goes to `update-progress.txt`, and the first one opens
//! the status window in the user's session. An update the user started has its own window, so nothing is opened for it.
use super::*;
use i18n::install::{Phase, now_secs, read_update_progress, write_update_progress};

static TOLD: AtomicBool = AtomicBool::new(false);
/// After a failure the hourly tries stay quiet about the same version for this long.
const QUIET: u64 = 24 * 3600;

/// "v0.8.16" of ".../download/v0.8.16/Winy.exe"; None for the manifest of the latest release.
pub(super) fn version_in(url: &str) -> Option<&str> {
    let v = url.split_once("/download/")?.1.split_once('/')?.0;
    ver(v).map(|_| v)
}

pub(super) fn tell(phase: Phase, version: &str, detail: &str) {
    let first = !TOLD.swap(true, Relaxed);
    // the old Winy.exe has opened the window for this version already (the new one goes on with it), or it failed not long ago
    let quiet = first && read_update_progress().is_some_and(|p| {
        p.version == version && (p.running(now_secs()) || p.phase == Phase::Failed && now_secs().saturating_sub(p.at) < QUIET)
    });
    write_update_progress(phase, version, detail);
    if first && !quiet {
        open_status_window();
    }
}

/// The end, when this process has told of a beginning.
pub(super) fn tell_end(version: &str, outcome: &Result<String, String>) {
    if TOLD.load(Relaxed) {
        match outcome {
            Ok(_) => write_update_progress(Phase::Done, version, ""),
            Err(e) => write_update_progress(Phase::Failed, version, &i18n::install::friendly_update_error(e)),
        }
    }
}
