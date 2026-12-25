//! Runs a program with a time limit: Windows can keep a removal waiting forever (Phone Link did, for ten hours). The
//! installer's buttons arrive as lines on stdin: "skip" gives up the program that runs now, "stop" everything after it too.
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

static SKIP: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);

#[derive(Debug, PartialEq)]
pub(crate) enum End {
    /// Whether it succeeded, and its output.
    Done(bool, String),
    Late,
    Skipped,
}

pub(crate) fn stopped() -> bool {
    STOP.load(Relaxed)
}

/// What one line from the installer asks for.
fn order(line: &str) {
    match line.trim() {
        "skip" => SKIP.store(true, Relaxed),
        "stop" => STOP.store(true, Relaxed),
        _ => {}
    }
}

pub(crate) fn listen() {
    std::thread::spawn(|| std::io::stdin().lines().map_while(Result::ok).for_each(|l| order(&l)));
}

pub(crate) fn run(prog: &str, args: &[&str], limit: Duration) -> End {
    SKIP.store(false, Relaxed); // a click that came too late is not for this program
    let mut child = match Command::new(prog).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() {
        Ok(c) => c,
        Err(e) => return End::Done(false, e.to_string()),
    };
    // read while it runs: a long list would fill the pipe and stall the program
    let reader = child.stdout.take().map(|mut pipe| {
        std::thread::spawn(move || {
            let mut out = Vec::new();
            let _ = pipe.read_to_end(&mut out);
            out
        })
    });
    let start = Instant::now();
    let end = loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let out = reader.and_then(|r| r.join().ok()).unwrap_or_default();
                return End::Done(status.success(), String::from_utf8_lossy(&out).into_owned());
            }
            Ok(None) if stopped() || SKIP.swap(false, Relaxed) => break End::Skipped,
            Ok(None) if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(50)),
            _ => break End::Late,
        }
    };
    let _ = child.kill();
    let _ = child.wait();
    end // the reader is left alone: a program started by this one could still hold the pipe
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slow(limit: Duration) -> End {
        if cfg!(windows) { run("ping", &["-n", "30", "127.0.0.1"], limit) } else { run("sleep", &["30"], limit) }
    }

    // one test: the orders are shared by the whole process
    #[test]
    fn a_stuck_program_is_left_behind() {
        let start = Instant::now();
        assert_eq!(slow(Duration::from_millis(300)), End::Late);
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(300));
            order("skip\r\n");
        });
        assert_eq!(slow(Duration::from_secs(20)), End::Skipped);
        assert!(!stopped());
        assert!(matches!(run("no-such-program-here", &[], Duration::from_secs(1)), End::Done(false, _)));
        let (shell, flag) = if cfg!(windows) { ("cmd", "/c") } else { ("sh", "-c") };
        assert!(matches!(run(shell, &[flag, "echo hello"], Duration::from_secs(20)), End::Done(true, out) if out.trim() == "hello"));
        order("stop");
        assert_eq!(slow(Duration::from_secs(20)), End::Skipped);
        assert!(stopped() && start.elapsed() < Duration::from_secs(15));
    }
}
