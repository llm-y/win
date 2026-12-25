//! What the running job does right now, for the window: the current action, the lines behind its Details button, and the
//! talk with purge.exe, whose apps can be skipped.
use crate::*;
use std::io::{BufRead, BufReader};
use std::process::{ChildStdin, Stdio};
use std::time::Instant;

struct Live {
    lines: Vec<String>,
    now: String,
    now_since: Option<Instant>,
    step_since: Option<Instant>,
    job_since: Option<Instant>,
}
static LIVE: Mutex<Live> = Mutex::new(Live { lines: Vec::new(), now: String::new(), now_since: None, step_since: None, job_since: None });
/// Open while purge.exe removes apps.
static PURGE: Mutex<Option<ChildStdin>> = Mutex::new(None);
const MAX_LINES: usize = 4000;

/// A new job of the window starts: the lines of the last one go.
pub(crate) fn live_begin() {
    let t = Some(Instant::now());
    *LIVE.lock().unwrap() = Live { lines: Vec::new(), now: String::new(), now_since: t, step_since: t, job_since: t };
}

/// The next component.
pub(crate) fn live_step(title: &str) {
    {
        let mut l = LIVE.lock().unwrap();
        l.step_since = Some(Instant::now());
        l.now_since = l.step_since;
        l.now.clear();
    }
    live_line(&format!("== {title}"));
}

/// The current action, shown under the headline and kept as a line.
pub(crate) fn live_now(text: &str) {
    {
        let mut l = LIVE.lock().unwrap();
        l.now = text.to_string();
        l.now_since = Some(Instant::now());
    }
    live_line(text);
}

pub(crate) fn live_line(text: &str) {
    let mut l = LIVE.lock().unwrap();
    let at = progress::clock(l.job_since.map_or(0, |t| t.elapsed().as_secs()));
    if l.lines.len() >= MAX_LINES {
        l.lines.drain(..MAX_LINES / 4);
    }
    l.lines.push(format!("{at:>7}  {}", progress::short(text, 400)));
}

/// A program is started by `out`. Reading the registry changes nothing and would bury the rest.
pub(crate) fn live_command(prog: &str, args: &[String]) {
    if prog != "reg" || args.first().is_none_or(|a| a != "query") {
        live_now(&format!("{prog} {}", args.join(" ")));
    }
}

/// (current action, its seconds, the component's seconds)
pub(crate) fn live_state() -> (String, u64, u64) {
    let l = LIVE.lock().unwrap();
    let seconds = |t: Option<Instant>| t.map_or(0, |t| t.elapsed().as_secs());
    (l.now.clone(), seconds(l.now_since), seconds(l.step_since))
}

pub(crate) fn live_lines() -> Vec<String> {
    LIVE.lock().unwrap().lines.clone()
}

/// Whether apps are being removed now: "Skip" and "Stop" have something to act on.
pub(crate) fn purging() -> bool {
    PURGE.lock().unwrap().is_some()
}

/// "skip" = leave the app that is being removed now, "stop" = leave all the others too.
pub(crate) fn tell_purge(order: &str) {
    if let Some(pipe) = PURGE.lock().unwrap().as_mut() {
        let _ = writeln!(pipe, "{order}");
        let _ = pipe.flush();
    }
}

/// Runs `purge.exe --apply` and passes on what it says while it works. It gives every app a time limit itself.
pub(crate) fn purge_apps(exe: &Path) -> Result<(), String> {
    live_now(t!("Поиск приложений для удаления", "Looking for the apps to remove", ja: "削除するアプリを探しています", pt: "Procurando os apps a remover", zh: "正在查找要移除的应用", es: "Buscando las aplicaciones que se quitarán", de: "Zu entfernende Apps werden gesucht", fr: "Recherche des applications à supprimer", tr: "Kaldırılacak uygulamalar aranıyor", tw: "正在尋找要移除的應用程式", uk: "Пошук програм для видалення"));
    let mut child = Command::new(exe).args(["--apply", "--progress"]).creation_flags(0x0800_0000).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("purge.exe: {e}"))?;
    *PURGE.lock().unwrap() = child.stdin.take();
    if let Some(pipe) = child.stdout.take() {
        let (mut reader, mut raw) = (BufReader::new(pipe), Vec::new());
        while reader.read_until(b'\n', &mut raw).is_ok_and(|n| n > 0) {
            let line = String::from_utf8_lossy(&raw).trim_end().to_string();
            raw.clear();
            match progress::app_step(&line) {
                Some((k, n, app)) => live_now(&tf!("Удаление приложения {k} из {n}: {app}", "Removing app {k} of {n}: {app}", ja: "アプリを削除中 {k}/{n}: {app}", pt: "Removendo o app {k} de {n}: {app}", zh: "正在移除第 {k} 个应用（共 {n} 个）：{app}", es: "Quitando la aplicación {k} de {n}: {app}", de: "App {k} von {n} wird entfernt: {app}", fr: "Suppression de l’application {k} sur {n} : {app}", tr: "Uygulama kaldırılıyor {k}/{n}: {app}", tw: "正在移除第 {k} 個應用程式（共 {n} 個）：{app}", uk: "Видалення програми {k} з {n}: {app}")),
                None if line.trim().is_empty() => {}
                None => log(&format!("purge: {}", line.trim_end())),
            }
        }
    }
    *PURGE.lock().unwrap() = None;
    let o = child.wait_with_output().map_err(|e| format!("purge.exe: {e}"))?;
    if o.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stderr).trim().to_string()) }
}
