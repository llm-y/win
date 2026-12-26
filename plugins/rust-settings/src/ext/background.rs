//! Apps of Microsoft that run all the time without being asked: Widgets, Copilot, Teams and OneDrive. Each is removed for this
//! account after a second click, and can be installed again from Microsoft. Nothing goes while OneDrive holds the only copy of a file.
use super::{App, apps};
use crate::*;
use std::os::windows::{fs::MetadataExt, process::CommandExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use winy_common::{launch, reg};

const PACKAGES: &str = r"HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";
const ONEDRIVE: &str = "OneDrive";
/// The name on the page and the packages behind it.
const APPS: [(&str, &[&str]); 3] = [
    ("Widgets", &["MicrosoftWindows.Client.WebExperience"]),
    ("Copilot", &["Microsoft.Copilot", "Microsoft.Windows.Ai.Copilot.Provider"]),
    ("Teams", &["MSTeams", "MicrosoftTeams"]),
];
static BUSY: AtomicBool = AtomicBool::new(false);

fn is_one_of(package: &str, names: &[&str]) -> bool {
    package.split('_').next().is_some_and(|n| names.contains(&n))
}

fn onedrive(list: &[App]) -> Option<&App> {
    list.iter().find(|a| a.name == "Microsoft OneDrive")
}

/// The top of the Apps page: only what is there.
pub fn rows(list: &[App]) -> Vec<Row> {
    let packages = reg::subkeys(PACKAGES);
    let mut out: Vec<Row> = APPS.iter().filter(|(_, names)| packages.iter().any(|p| is_one_of(p, names))).map(|(name, _)| row(name, String::new())).collect();
    out.extend(onedrive(list).map(|a| row(ONEDRIVE, a.uninstall.clone())));
    if !out.is_empty() {
        out.insert(0, Row::Header(t!("Работают в фоне без вашей просьбы", "Running in the background without being asked", ja: "頼んでいないのにバックグラウンドで動くアプリ", pt: "Rodam em segundo plano sem você pedir", zh: "未经请求就在后台运行", es: "Funcionan en segundo plano sin que lo pidas", de: "Laufen ungefragt im Hintergrund", fr: "Tournent en arrière-plan sans qu’on le demande", tr: "İstenmeden arka planda çalışanlar", tw: "未經要求就在背景執行", ko: "요청하지 않아도 백그라운드에서 실행되는 앱", uk: "Працюють у фоні без вашого прохання").into()));
    }
    out
}

fn row(name: &'static str, command: String) -> Row {
    Row::Item(name.into(), t!("Удалить", "Remove", ja: "削除", pt: "Remover", zh: "移除", es: "Quitar", de: "Entfernen", fr: "Retirer", tr: "Kaldır", tw: "移除", ko: "제거", uk: "Видалити").into(), Cmd::RemoveBackground(name, command))
}

pub fn remove(name: &'static str, command: String) {
    if BUSY.swap(true, SeqCst) {
        return;
    }
    note(tf!("Удаляется: {}…", "Removing {}…", ja: "{} を削除しています…", pt: "Removendo {}…", zh: "正在移除 {}…", es: "Quitando {}…", de: "{} wird entfernt …", fr: "Suppression de {}…", tr: "{} kaldırılıyor…", tw: "正在移除 {}…", ko: "{} 제거 중…", uk: "Видаляється: {}…", name));
    std::thread::spawn(move || {
        let said = if name == ONEDRIVE { remove_onedrive(&command) } else { remove_package(name) };
        BUSY.store(false, SeqCst);
        apps::read_programs(ping);
        note(said);
    });
}

fn failed(name: &str) -> String {
    tf!("Не удалось удалить: {}", "{} could not be removed", ja: "{} を削除できませんでした", pt: "Não foi possível remover {}", zh: "无法移除 {}", es: "No se pudo quitar {}", de: "{} konnte nicht entfernt werden", fr: "Impossible de supprimer {}", tr: "{} kaldırılamadı", tw: "無法移除 {}", ko: "{}을(를) 제거하지 못했습니다", uk: "Не вдалося видалити: {}", name)
}

fn remove_package(name: &str) -> String {
    const NO_WINDOW: u32 = 0x0800_0000;
    let names = APPS.iter().find(|a| a.0 == name).map_or(&[][..], |a| a.1);
    let script = format!("$ErrorActionPreference='Stop'; '{}' -split ',' | ForEach-Object {{ Get-AppxPackage -Name $_ }} | Remove-AppxPackage", names.join(","));
    let ran = std::process::Command::new(launch::system_program("powershell.exe")).args(["-NoProfile", "-NonInteractive", "-Command", &script]).creation_flags(NO_WINDOW).output();
    if ran.is_ok_and(|o| o.status.success()) {
        tf!("Удалено: {}", "{} is removed", ja: "{} を削除しました", pt: "{} foi removido", zh: "已移除 {}", es: "Se quitó {}", de: "{} ist entfernt", fr: "{} est supprimé", tr: "{} kaldırıldı", tw: "已移除 {}", ko: "{}을(를) 제거했습니다", uk: "Видалено: {}", name)
    } else {
        failed(name)
    }
}

fn below(path: &str, folder: &str) -> bool {
    let (p, f) = (path.to_lowercase(), folder.trim_end_matches('\\').to_lowercase());
    !f.is_empty() && p.strip_prefix(&f).is_some_and(|rest| rest.is_empty() || rest.starts_with('\\'))
}

/// Desktop, Documents and the like that OneDrive keeps in its own folder ("backup").
fn holds_known_folders(folder: &str) -> bool {
    const SHELL: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders";
    ["Desktop", "Personal", "My Pictures", "My Music", "My Video"].iter().filter_map(|v| reg::get_text(SHELL, v)).any(|p| below(&apps::expand(&p), folder))
}

/// A file or folder whose content is only in the cloud. What cannot be read counts: it may be one.
fn only_in_cloud(folder: &Path) -> bool {
    const REMOTE: u32 = 0x1000 | 0x0004_0000 | 0x0040_0000; // OFFLINE, RECALL_ON_OPEN, RECALL_ON_DATA_ACCESS
    let mut todo = vec![folder.to_path_buf()];
    while let Some(dir) = todo.pop() {
        let list = match std::fs::read_dir(&dir) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return true,
            Ok(l) => l,
        };
        for f in list {
            // the metadata comes with the listing: nothing is downloaded
            let Some((path, m)) = f.ok().and_then(|f| Some((f.path(), f.metadata().ok()?))) else { return true };
            if m.file_attributes() & REMOTE != 0 {
                return true;
            }
            if m.is_dir() {
                todo.push(path);
            }
        }
    }
    false
}

fn folders() -> Vec<String> {
    const ACCOUNTS: &str = r"HKCU\Software\Microsoft\OneDrive\Accounts";
    let mut all: Vec<String> = reg::subkeys(ACCOUNTS).iter().filter_map(|a| reg::get_text(&format!(r"{ACCOUNTS}\{a}"), "UserFolder")).collect();
    all.extend(std::env::var("OneDrive"));
    all.retain(|f| !f.trim().is_empty());
    all.sort();
    all.dedup();
    all
}

fn remove_onedrive(command: &str) -> String {
    let folders = folders();
    if folders.iter().any(|f| holds_known_folders(f)) {
        return t!("OneDrive хранит ваш рабочий стол или документы. Сначала отключите резервное копирование в его параметрах.", "OneDrive holds your Desktop or Documents. Turn off its backup in its settings first.", ja: "OneDrive がデスクトップやドキュメントを保管しています。先に OneDrive の設定でバックアップをオフにしてください。", pt: "O OneDrive guarda sua Área de Trabalho ou seus Documentos. Desative antes o backup nas configurações dele.", zh: "OneDrive 保存着你的桌面或文档。请先在其设置中关闭备份。", es: "OneDrive guarda tu Escritorio o tus Documentos. Desactiva antes la copia de seguridad en su configuración.", de: "OneDrive enthält Ihren Desktop oder Ihre Dokumente. Schalten Sie zuerst dort die Sicherung aus.", fr: "OneDrive contient votre Bureau ou vos Documents. Désactivez d’abord la sauvegarde dans ses paramètres.", tr: "OneDrive Masaüstünüzü veya Belgelerinizi tutuyor. Önce ayarlarından yedeklemeyi kapatın.", tw: "OneDrive 保存著您的桌面或文件。請先在其設定中關閉備份。", ko: "OneDrive에 바탕 화면이나 문서가 있습니다. 먼저 OneDrive 설정에서 백업을 끄세요.", uk: "OneDrive зберігає ваш робочий стіл або документи. Спершу вимкніть резервне копіювання в його параметрах.").into();
    }
    if folders.iter().any(|f| only_in_cloud(&PathBuf::from(f))) {
        return t!("Часть файлов есть только в облаке OneDrive. Сначала сохраните их на этом компьютере.", "Some files are only in OneDrive's cloud. Keep them on this PC first.", ja: "一部のファイルは OneDrive のクラウドにしかありません。先にこの PC に保存してください。", pt: "Alguns arquivos estão só na nuvem do OneDrive. Guarde-os antes neste PC.", zh: "部分文件只存在于 OneDrive 云端。请先将它们保留在此电脑上。", es: "Algunos archivos están solo en la nube de OneDrive. Guárdalos antes en este PC.", de: "Einige Dateien liegen nur in der OneDrive-Cloud. Behalten Sie sie zuerst auf diesem PC.", fr: "Certains fichiers ne sont que dans le nuage OneDrive. Conservez-les d’abord sur ce PC.", tr: "Bazı dosyalar yalnızca OneDrive bulutunda. Önce bu bilgisayarda saklayın.", tw: "部分檔案只存在於 OneDrive 雲端。請先將它們保留在此電腦上。", ko: "일부 파일은 OneDrive 클라우드에만 있습니다. 먼저 이 PC에 보관하세요.", uk: "Деякі файли є лише в хмарі OneDrive. Спершу збережіть їх на цьому комп’ютері.").into();
    }
    if !apps::uninstall(command) {
        return failed(ONEDRIVE);
    }
    t!("OneDrive удаляется. Файлы остаются в своей папке.", "OneDrive is being removed. Your files stay in their folder.", ja: "OneDrive を削除しています。ファイルは元のフォルダーに残ります。", pt: "O OneDrive está sendo removido. Seus arquivos ficam na pasta.", zh: "正在移除 OneDrive。文件会留在原文件夹中。", es: "Se está quitando OneDrive. Tus archivos se quedan en su carpeta.", de: "OneDrive wird entfernt. Ihre Dateien bleiben in ihrem Ordner.", fr: "OneDrive est en cours de suppression. Vos fichiers restent dans leur dossier.", tr: "OneDrive kaldırılıyor. Dosyalarınız klasöründe kalır.", tw: "正在移除 OneDrive。檔案會留在原資料夾中。", ko: "OneDrive를 제거하는 중입니다. 파일은 폴더에 그대로 남습니다.", uk: "OneDrive видаляється. Файли залишаються у своїй папці.").into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_named_packages_are_meant() {
        assert!(is_one_of("MSTeams_25017.203_x64__8wekyb3d8bbwe", APPS[2].1));
        assert!(!is_one_of("Microsoft.CopilotPlus_1.0_x64__x", APPS[1].1) && !is_one_of("", APPS[0].1));
    }

    #[test]
    fn a_folder_inside_onedrive_is_seen() {
        let one = r"C:\Users\A\OneDrive";
        assert!(below(r"c:\users\a\onedrive\Desktop", one) && below(one, r"C:\Users\A\OneDrive\"));
        assert!(!below(r"C:\Users\A\OneDrive - Work\Desktop", one) && !below(r"C:\Users\A\Desktop", one) && !below(r"C:\x", ""));
    }

    #[test]
    fn files_on_this_pc_do_not_hold_the_removal_back() {
        let d = std::env::temp_dir().join(format!("winy-cloud-{}", std::process::id()));
        assert!(!only_in_cloud(&d), "no folder, no files");
        std::fs::create_dir_all(d.join("sub")).unwrap();
        std::fs::write(d.join(r"sub\a.txt"), b"a").unwrap();
        assert!(!only_in_cloud(&d));
        std::process::Command::new("attrib").arg("+O").arg(d.join(r"sub\a.txt")).status().unwrap();
        let offline = std::fs::metadata(d.join(r"sub\a.txt")).unwrap().file_attributes() & 0x1000 != 0;
        assert_eq!(only_in_cloud(&d), offline);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
