//! A notice when something new starts by itself (`common::autoruns`): a Run key, a Startup folder, a service or a task. A thread
//! sleeps until Windows says that one of those places changed: no polling. Windows' and Winy's own are told like any other.
use super::*;
use std::{sync::Mutex, time::Duration};
use windows_sys::Win32::{
    Foundation::WAIT_OBJECT_0,
    Storage::FileSystem::{FILE_NOTIFY_CHANGE_FILE_NAME, FindFirstChangeNotificationW, FindNextChangeNotification},
    System::{Registry::*, Threading::{CreateEventW, INFINITE, WaitForMultipleObjects, WaitForSingleObject}},
};
use winy_common::autoruns::{self, Entry};

/// The sign-in is busy enough; what was added while the PC was off can wait this long.
const AFTER_START: Duration = Duration::from_secs(60);
/// Setups write many entries in a row: they become one notice.
const SETTLE: Duration = Duration::from_secs(4);
/// At most one look in this time, whatever Windows does with its own tasks.
const REST: Duration = Duration::from_secs(30);
const SHOWN: usize = 3;

static NEW: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

enum Place {
    /// (key, with its subkeys, what to watch)
    Key(HKEY, i32, u32),
    Folder,
}

struct Watch {
    place: Place,
    event: HANDLE,
    tasks: bool,
}

impl Watch {
    unsafe fn key(path: &str, deep: bool, what: u32, tasks: bool) -> Option<Watch> {
        let (root, sub) = path.split_once('\\')?;
        let root = if root == "HKCU" { HKEY_CURRENT_USER } else { HKEY_LOCAL_MACHINE };
        let mut k = null_mut();
        (RegOpenKeyExW(root, wide(sub).as_ptr(), 0, KEY_NOTIFY, &mut k) == 0).then(|| Watch { place: Place::Key(k, deep as i32, what), event: CreateEventW(null(), 0, 0, null()), tasks })
    }

    unsafe fn arm(&self, first: bool) {
        match self.place {
            Place::Key(k, deep, what) => _ = RegNotifyChangeKeyValue(k, deep, what, self.event, 1),
            Place::Folder if !first => _ = FindNextChangeNotification(self.event),
            Place::Folder => {}
        }
    }
}

unsafe fn places() -> Vec<Watch> {
    let mut v: Vec<Watch> = autoruns::run_keys().iter().filter_map(|(p, ..)| Watch::key(p, false, REG_NOTIFY_CHANGE_LAST_SET, false)).collect();
    v.extend(Watch::key(r"HKLM\SYSTEM\CurrentControlSet\Services", false, REG_NOTIFY_CHANGE_NAME, false));
    v.extend(Watch::key(r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Schedule\TaskCache\Tree", true, REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET, true));
    for (dir, _) in autoruns::folders() {
        let h = FindFirstChangeNotificationW(wide(&dir.to_string_lossy()).as_ptr(), 0, FILE_NOTIFY_CHANGE_FILE_NAME);
        if !h.is_null() && h != INVALID_HANDLE_VALUE {
            v.push(Watch { place: Place::Folder, event: h, tasks: false });
        }
    }
    v
}

/// Waits for changes for as long as the bar runs.
pub(crate) fn start(bar: HWND) {
    let bar = bar as usize;
    shared::spawn(move || unsafe {
        std::thread::sleep(AFTER_START);
        watch(bar as HWND);
    });
}

unsafe fn watch(bar: HWND) {
    let on = places();
    on.iter().for_each(|w| w.arm(true)); // before the first look, so that nothing is missed in between
    look(bar, true, true);
    let events: Vec<HANDLE> = on.iter().map(|w| w.event).collect();
    while !events.is_empty() {
        let hit = WaitForMultipleObjects(events.len() as u32, events.as_ptr(), 0, INFINITE).wrapping_sub(WAIT_OBJECT_0) as usize;
        if hit >= on.len() {
            return;
        }
        std::thread::sleep(SETTLE);
        let (mut plain, mut tasks) = (false, false);
        for (i, w) in on.iter().enumerate() {
            if i == hit || WaitForSingleObject(w.event, 0) == WAIT_OBJECT_0 {
                w.arm(false);
                (plain, tasks) = (plain || !w.tasks, tasks || w.tasks);
            }
        }
        look(bar, plain, tasks);
        std::thread::sleep(REST);
    }
}

unsafe fn look(bar: HWND, plain: bool, tasks: bool) {
    let mut now = if plain { autoruns::plain() } else { vec![] };
    if tasks {
        now.extend(autoruns::tasks().unwrap_or_default());
    }
    let new = autoruns::first_seen(&now);
    if !new.is_empty() {
        NEW.lock().unwrap().extend(new);
    }
    if !NEW.lock().unwrap().is_empty() {
        PostMessageW(bar, AUTORUNS, 0, 0);
    }
}

/// One line: the entry and its file. A task's folders say nothing to a person.
fn line(name: &str, file: &str) -> String {
    let last = |s: &str| s.rsplit('\\').next().unwrap_or(s).chars().take(48).collect::<String>();
    let (name, file) = (last(name), last(file));
    if file.is_empty() || name.eq_ignore_ascii_case(&file) { name } else { format!("{name} ({file})") }
}

/// AUTORUNS: told now, or with the next change when nothing may pop up.
pub(crate) unsafe fn notice(bar: HWND) {
    if !autoruns::warn_on() {
        NEW.lock().unwrap().clear();
        return;
    }
    let new = NEW.lock().unwrap().clone();
    if new.is_empty() || quiet::on() {
        return;
    }
    let head = t!("Теперь запускается само", "Now starts by itself", ja: "自動で起動するようになりました", pt: "Agora inicia sozinho", zh: "现在会自行启动", es: "Ahora se inicia solo", de: "Startet jetzt von selbst", fr: "Démarre maintenant tout seul", tr: "Artık kendiliğinden başlıyor", tw: "現在會自行啟動", ko: "이제 스스로 시작됨", uk: "Тепер запускається саме");
    let hint = t!("Вы этого не ставили? Настройки Winy, «Безопасность», «Что запускается само»", "Did you not install this? See Winy Settings, Security, What starts by itself", ja: "心当たりがない場合は、Winy 設定の「セキュリティ」→「自動で起動するもの」を確認してください", pt: "Não instalou isto? Veja Configurações do Winy, Segurança, O que inicia sozinho", zh: "不是您安装的？请查看 Winy 设置中的“安全”→“自行启动的项目”", es: "¿No lo instalaste? Mira Configuración de Winy, Seguridad, Lo que se inicia solo", de: "Nicht von Ihnen installiert? Siehe Winy-Einstellungen, Sicherheit, Was von selbst startet", fr: "Vous ne l’avez pas installé ? Voir Paramètres Winy, Sécurité, Ce qui démarre tout seul", tr: "Bunu siz kurmadınız mı? Winy Ayarları, Güvenlik, Kendiliğinden başlayanlar", tw: "不是您安裝的？請查看 Winy 設定中的「安全性」→「自行啟動的項目」", ko: "직접 설치하지 않았나요? Winy 설정의 보안, 스스로 시작되는 항목을 확인하세요", uk: "Ви цього не встановлювали? Налаштування Winy, «Безпека», «Що запускається саме»");
    let mut lines: Vec<String> = new.iter().take(SHOWN).map(|e| line(&e.name, &e.file)).collect();
    if new.len() > SHOWN {
        lines.push(format!("+ {}", new.len() - SHOWN));
    }
    if sensors::tell(bar, format!("{head}\n{}\n\n{hint}", lines.join("\n"))) {
        NEW.lock().unwrap().retain(|e| !new.contains(e));
    }
}

#[cfg(test)]
mod tests {
    use super::line;

    #[test]
    fn a_line_names_the_entry_and_its_file() {
        assert_eq!(line(r"\Vendor\Updater", r"C:\Vendor\up.exe"), "Updater (up.exe)");
        assert_eq!(line("up.exe", r"C:\Vendor\UP.exe"), "up.exe");
        assert_eq!(line("Thing", ""), "Thing");
    }
}
