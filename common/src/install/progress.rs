//! What an update is doing, told by the updater (SYSTEM) to the windows of the signed-in user, and the one line about
//! Winy's state that the bar's menu shows.
use super::{installed_components, installed_version, parse_ver, read_update_state, stale::stale_components, update_state_file};
use crate::tf;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Download,
    Install,
    Done,
    Failed,
    /// "3/12 Phone Link": a "Remove apps" that was cut off goes on.
    Apps,
    /// The apps that did not go, "" = none.
    AppsDone,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateProgress {
    pub phase: Phase,
    pub version: String,
    /// The component being replaced, or why it failed.
    pub detail: String,
    /// Unix seconds.
    pub at: u64,
}

/// An update that has said nothing for this long was cut off: a download may take ten minutes.
const SILENT: u64 = 15 * 60;

impl UpdateProgress {
    pub fn running(&self, now: u64) -> bool {
        matches!(self.phase, Phase::Download | Phase::Install) && self.fresh(now)
    }

    pub fn fresh(&self, now: u64) -> bool {
        now.saturating_sub(self.at) < SILENT
    }

    fn text(&self) -> String {
        let phase = match self.phase {
            Phase::Download => "download",
            Phase::Install => "install",
            Phase::Done => "done",
            Phase::Failed => "failed",
            Phase::Apps => "apps",
            Phase::AppsDone => "appsdone",
        };
        format!("phase={phase}\nversion={}\nat={}\ndetail={}\n", self.version, self.at, self.detail.replace(['\r', '\n'], " "))
    }

    fn parse(text: &str) -> Option<Self> {
        let get = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)).map(str::trim);
        let phase = match get("phase=")? {
            "download" => Phase::Download,
            "install" => Phase::Install,
            "done" => Phase::Done,
            "failed" => Phase::Failed,
            "apps" => Phase::Apps,
            "appsdone" => Phase::AppsDone,
            _ => return None,
        };
        let version = get("version=").filter(|v| parse_ver(v).is_some())?.to_string();
        Some(Self { phase, version, detail: get("detail=").unwrap_or_default().to_string(), at: get("at=")?.parse().ok()? })
    }
}

pub fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Next to update-state.txt: written by the updater, readable by everybody.
fn file() -> std::path::PathBuf {
    update_state_file().with_file_name("update-progress.txt")
}

pub fn read_update_progress() -> Option<UpdateProgress> {
    UpdateProgress::parse(&std::fs::read_to_string(file()).ok()?)
}

pub fn write_update_progress(phase: Phase, version: &str, detail: &str) {
    let p = UpdateProgress { phase, version: version.into(), detail: detail.into(), at: now_secs() };
    if let Some(dir) = file().parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(file(), p.text());
}

/// Winy's state in one word, most urgent first.
#[derive(Debug, PartialEq, Eq)]
enum Status {
    Updating(String),
    Restart(usize),
    Available(String),
    Current,
    Unknown,
}

fn status(progress: Option<&UpdateProgress>, now: u64, stale: usize, installed: &str, latest: Option<&str>, checked: bool) -> Status {
    if let Some(p) = progress.filter(|p| p.running(now)) {
        return Status::Updating(p.version.clone());
    }
    if stale > 0 {
        return Status::Restart(stale);
    }
    match latest {
        Some(l) if parse_ver(l) > parse_ver(installed) => Status::Available(l.into()),
        _ if checked => Status::Current,
        _ => Status::Unknown,
    }
}

/// "Winy v0.8.15 · up to date". Looks at the running programs, so the answer is kept for a few seconds.
pub fn status_line() -> String {
    static KEPT: Mutex<Option<(Instant, String)>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap();
    if let Some((_, line)) = kept.as_ref().filter(|(at, _)| at.elapsed() < Duration::from_secs(5)) {
        return line.clone();
    }
    let version = installed_version().unwrap_or_default();
    let (checked, latest, _) = read_update_state();
    let stale = stale_components(&installed_components()).len();
    let line = match status(read_update_progress().as_ref(), now_secs(), stale, &version, latest.as_deref(), checked.is_some()) {
        Status::Updating(v) => tf!("Winy обновляется до {v}…", "Winy is updating to {v}…", ja: "Winy を {v} に更新中…", pt: "A Winy está atualizando para {v}…", zh: "Winy 正在更新到 {v}…", es: "Winy se está actualizando a {v}…", de: "Winy wird auf {v} aktualisiert …", fr: "Winy se met à jour vers {v}…", tr: "Winy {v} sürümüne güncelleniyor…", tw: "Winy 正在更新至 {v}…", uk: "Winy оновлюється до {v}…", ko: "Winy를 {v}(으)로 업데이트하는 중…"),
        Status::Restart(n) => tf!("Winy {version} · перезапустить программ: {n}", "Winy {version} · {n} to restart", ja: "Winy {version} · 再起動が必要: {n}", pt: "Winy {version} · {n} para reiniciar", zh: "Winy {version} · {n} 个需要重启", es: "Winy {version} · {n} por reiniciar", de: "Winy {version} · {n} neu zu starten", fr: "Winy {version} · {n} à redémarrer", tr: "Winy {version} · {n} yeniden başlatılacak", tw: "Winy {version} · {n} 個需要重新啟動", uk: "Winy {version} · перезапустити: {n}", ko: "Winy {version} · 다시 시작 필요: {n}"),
        Status::Available(v) => tf!("Winy {version} · доступна {v}", "Winy {version} · {v} is available", ja: "Winy {version} · {v} が利用可能", pt: "Winy {version} · {v} disponível", zh: "Winy {version} · {v} 可用", es: "Winy {version} · {v} disponible", de: "Winy {version} · {v} verfügbar", fr: "Winy {version} · {v} disponible", tr: "Winy {version} · {v} hazır", tw: "Winy {version} · {v} 已推出", uk: "Winy {version} · доступна {v}", ko: "Winy {version} · {v} 사용 가능"),
        Status::Current => tf!("Winy {version} · последняя версия", "Winy {version} · up to date", ja: "Winy {version} · 最新です", pt: "Winy {version} · atualizado", zh: "Winy {version} · 已是最新", es: "Winy {version} · al día", de: "Winy {version} · aktuell", fr: "Winy {version} · à jour", tr: "Winy {version} · güncel", tw: "Winy {version} · 已是最新版本", uk: "Winy {version} · остання версія", ko: "Winy {version} · 최신 상태"),
        Status::Unknown => format!("Winy {version}"),
    };
    let line = line.replace("  ", " ").trim().to_string();
    *kept = Some((Instant::now(), line.clone()));
    line
}

/// Whether there is an installed Winy to tell about.
pub fn has_status() -> bool {
    super::self_exe().is_file()
}

/// Opens the page about Winy's updates: in Settings, else the updater's own window (asks for administrator rights).
pub fn open_update_page() {
    if super::settings_installed() {
        let _ = crate::launch::executable_args(&super::settings_exe(), &["ms-settings:winy-updates"]);
        return;
    }
    let updater = super::updater_exe();
    let exe = if updater.is_file() { updater } else { super::self_exe() };
    let _ = crate::launch::shell_execute_args(&exe.to_string_lossy(), "--updater");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(phase: Phase, at: u64) -> UpdateProgress {
        UpdateProgress { phase, version: "v0.8.16".into(), detail: "topbar.exe".into(), at }
    }

    #[test]
    fn what_the_updater_writes_is_read_back() {
        for phase in [Phase::Download, Phase::Install, Phase::Done, Phase::Failed, Phase::Apps, Phase::AppsDone] {
            assert_eq!(UpdateProgress::parse(&at(phase, 7).text()), Some(at(phase, 7)));
        }
        let two_lines = UpdateProgress { detail: "no\r\nphase=done".into(), ..at(Phase::Failed, 7) };
        assert_eq!(UpdateProgress::parse(&two_lines.text()).unwrap().phase, Phase::Failed);
        for bad in ["", "phase=done\n", "phase=x\nversion=v1.0.0\nat=1\n", "phase=done\nversion=evil\nat=1\n"] {
            assert_eq!(UpdateProgress::parse(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_silent_update_is_not_running() {
        assert!(at(Phase::Download, 1000).running(1000 + SILENT - 1));
        assert!(!at(Phase::Download, 1000).running(1000 + SILENT));
        assert!(!at(Phase::Done, 1000).running(1000));
        assert!(!at(Phase::Apps, 1000).running(1000), "not an update");
    }

    #[test]
    fn the_most_urgent_state_is_told() {
        let (running, done) = (at(Phase::Install, 1000), at(Phase::Done, 1000));
        let of = |p, stale, latest| status(p, 1001, stale, "v0.8.15", latest, true);
        assert_eq!(of(Some(&running), 2, Some("v0.8.16")), Status::Updating("v0.8.16".into()));
        assert_eq!(of(Some(&done), 2, Some("v0.8.16")), Status::Restart(2));
        assert_eq!(of(None, 0, Some("v0.8.16")), Status::Available("v0.8.16".into()));
        assert_eq!(of(None, 0, Some("v0.8.15")), Status::Current);
        assert_eq!(of(None, 0, None), Status::Current);
        assert_eq!(status(None, 0, 0, "v0.8.15", None, false), Status::Unknown);
    }
}
