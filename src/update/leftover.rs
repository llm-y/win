//! Goes on with a "Remove apps" that hung or was cut off by a restart: the hourly task runs `purge.exe --resume`, which knows
//! what is left and does nothing when that is nothing. The status window shows it.
use super::*;
use crate::ui::progress;
use i18n::install::{Phase, write_update_progress};
use std::io::{BufRead, BufReader};
use std::process::Stdio;

pub(super) fn finish_removing_apps() {
    let exe = pu_dir().join("purge.exe");
    if !exe.is_file() {
        return;
    }
    // never `--apply` here: a purge.exe from before `--resume` would start from the beginning
    let Ok(mut child) = Command::new(&exe).arg("--resume").creation_flags(0x0800_0000).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return };
    let (mut shown, mut left) = (false, String::new());
    if let Some(pipe) = child.stdout.take() {
        let (mut reader, mut raw) = (BufReader::new(pipe), Vec::new());
        while reader.read_until(b'\n', &mut raw).is_ok_and(|n| n > 0) {
            let line = String::from_utf8_lossy(&raw).trim_end().to_string();
            raw.clear();
            if let Some((k, n, app)) = progress::app_step(&line) {
                write_update_progress(Phase::Apps, current(), &format!("{k}/{n} {app}"));
                if !shown {
                    open_status_window();
                }
                shown = true;
            } else if let Some(names) = line.strip_prefix("@left ") {
                left = names.to_string();
            } else if shown && !line.trim().is_empty() {
                log(&format!("purge: {line}"));
            }
        }
    }
    let _ = child.wait();
    if shown {
        write_update_progress(Phase::AppsDone, current(), &left);
    }
}
