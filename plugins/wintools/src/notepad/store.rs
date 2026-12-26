//! Microsoft's own Notepad, the Store app: offers once to remove it, since Winypad does its work. For this account only, which
//! needs no administrator. That app keeps unsaved notes inside itself, so its folder of tabs is copied first.
use super::{prefs, state::*};
use crate::gui::*;
use winy_common::{t, tf};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use winy_common::{proc, reg};

pub(super) const TIMER: usize = 0x570;
pub(super) const WM_REMOVED: u32 = WM_APP + 24; // wparam: 1 = gone
const PACKAGES: &str = r"HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";
const NAME: &str = "Microsoft.WindowsNotepad";

fn is_it(package: &str) -> bool {
    package.strip_prefix(NAME).is_some_and(|rest| rest.starts_with('_'))
}

fn running() -> bool {
    proc::pids("Notepad.exe").into_iter().any(|p| proc::exe_path(p).is_some_and(|f| f.to_lowercase().contains(r"\windowsapps\")))
}

/// A moment after the window is up, so that it does not start with a question over an empty frame.
pub(super) fn later(h: HWND) {
    if !prefs::get().asked_store && reg::subkeys(PACKAGES).iter().any(|p| is_it(p)) {
        unsafe { SetTimer(h, TIMER, 1200, None) };
    }
}

/// Copies the files of `from` into `to`; the number of files. Nothing there is nothing to keep.
fn keep(from: &Path, to: &Path) -> std::io::Result<usize> {
    let list = match std::fs::read_dir(from) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        l => l?,
    };
    std::fs::create_dir_all(to)?;
    let mut n = 0;
    for f in list {
        let f = f?;
        if f.file_type()?.is_file() {
            std::fs::copy(f.path(), to.join(f.file_name()))?;
            n += 1;
        }
    }
    Ok(n)
}

fn keep_tabs() -> std::io::Result<usize> {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(std::io::ErrorKind::NotFound)?);
    keep(&local.join(r"Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState"), &local.join(r"Winy\Windows Notepad tabs"))
}

pub(super) fn ask(h: HWND) {
    unsafe { KillTimer(h, TIMER) };
    let question = t!("Удалить Блокнот Windows? Winypad его заменяет.\n\nНесохранённые заметки в нём пропадут: сначала сохраните их. Вернуть его можно из Microsoft Store.", "Remove Windows' Notepad? Winypad takes its place.\n\nNotes in it that were never saved go with it: save them first. It can be installed again from the Microsoft Store.", ja: "Windows のメモ帳を削除しますか? Winypad が代わりになります。\n\n保存していないメモは失われます。先に保存してください。Microsoft Store から再インストールできます。", pt: "Remover o Bloco de Notas do Windows? O Winypad o substitui.\n\nAs notas não salvas nele serão perdidas: salve-as antes. Ele pode ser reinstalado pela Microsoft Store.", zh: "要删除 Windows 记事本吗? Winypad 会代替它。\n\n其中未保存的笔记会丢失，请先保存。以后可从 Microsoft Store 重新安装。", es: "¿Quitar el Bloc de notas de Windows? Winypad lo sustituye.\n\nLas notas sin guardar se perderán: guárdalas antes. Se puede volver a instalar desde Microsoft Store.", de: "Windows-Editor entfernen? Winypad ersetzt ihn.\n\nNicht gespeicherte Notizen darin gehen verloren: Speichern Sie sie zuerst. Er lässt sich aus dem Microsoft Store wieder installieren.", fr: "Supprimer le Bloc-notes de Windows ? Winypad le remplace.\n\nLes notes non enregistrées seront perdues : enregistrez-les d'abord. Il peut être réinstallé depuis le Microsoft Store.", tr: "Windows Not Defteri kaldırılsın mı? Yerini Winypad alıyor.\n\nKaydedilmemiş notlar kaybolur: önce kaydedin. Microsoft Store'dan yeniden yüklenebilir.", tw: "要移除 Windows 記事本嗎? Winypad 會取代它。\n\n其中未儲存的筆記會遺失，請先儲存。之後可從 Microsoft Store 重新安裝。", uk: "Видалити Блокнот Windows? Winypad його замінює.\n\nНезбережені нотатки в ньому зникнуть: спершу збережіть їх. Повернути його можна з Microsoft Store.", cs: "Odebrat Poznámkový blok Windows? Winypad ho nahrazuje.\n\nNeuložené poznámky v něm zmizí: nejdřív je uložte. Znovu ho lze nainstalovat z Microsoft Store.", ko: "Windows 메모장을 제거할까요? Winypad가 대신합니다.\n\n저장하지 않은 메모는 사라지므로 먼저 저장하세요. Microsoft Store에서 다시 설치할 수 있습니다.");
    let yes = msg_box(h, question, MB_YESNO | MB_ICONQUESTION) == IDYES;
    if yes && running() {
        // not asked for good: the question comes again at the next start
        return info(h, t!("Блокнот Windows открыт. Сохраните заметки, закройте его и откройте Winypad снова.", "Windows' Notepad is open. Save your notes, close it and start Winypad again.", ja: "Windows のメモ帳が開いています。メモを保存して閉じ、Winypad を開き直してください。", pt: "O Bloco de Notas do Windows está aberto. Salve as notas, feche-o e abra o Winypad de novo.", zh: "Windows 记事本正在运行。请保存笔记并关闭它，然后重新打开 Winypad。", es: "El Bloc de notas de Windows está abierto. Guarda tus notas, ciérralo y abre Winypad de nuevo.", de: "Der Windows-Editor ist geöffnet. Speichern Sie Ihre Notizen, schließen Sie ihn und starten Sie Winypad neu.", fr: "Le Bloc-notes de Windows est ouvert. Enregistrez vos notes, fermez-le et relancez Winypad.", tr: "Windows Not Defteri açık. Notlarınızı kaydedin, kapatın ve Winypad'i yeniden açın.", tw: "Windows 記事本正在執行。請儲存筆記並關閉它，然後重新開啟 Winypad。", uk: "Блокнот Windows відкритий. Збережіть нотатки, закрийте його та відкрийте Winypad знову.", cs: "Poznámkový blok Windows je otevřený. Uložte poznámky, zavřete ho a spusťte Winypad znovu.", ko: "Windows 메모장이 열려 있습니다. 메모를 저장하고 닫은 뒤 Winypad를 다시 여세요."));
    }
    prefs::change(|p| p.asked_store = true);
    if !yes {
        return;
    }
    if let Err(e) = keep_tabs() {
        return info(h, &tf!("Блокнот Windows не удалён: {}", "Windows' Notepad was not removed: {}", ja: "Windows のメモ帳は削除されませんでした: {}", pt: "O Bloco de Notas do Windows não foi removido: {}", zh: "未删除 Windows 记事本: {}", es: "No se quitó el Bloc de notas de Windows: {}", de: "Der Windows-Editor wurde nicht entfernt: {}", fr: "Le Bloc-notes de Windows n'a pas été supprimé : {}", tr: "Windows Not Defteri kaldırılmadı: {}", tw: "未移除 Windows 記事本: {}", uk: "Блокнот Windows не видалено: {}", cs: "Poznámkový blok Windows nebyl odebrán: {}", ko: "Windows 메모장을 제거하지 못했습니다: {}", e));
    }
    let to = h as isize;
    std::thread::spawn(move || {
        const NO_WINDOW: u32 = 0x0800_0000;
        let script = format!("$ErrorActionPreference='Stop'; Get-AppxPackage -Name {NAME} | Remove-AppxPackage");
        let done = std::process::Command::new(winy_common::launch::system_program("powershell.exe"))
            .args(["-NoProfile", "-NonInteractive", "-Command", &script]).creation_flags(NO_WINDOW).output().is_ok_and(|o| o.status.success());
        unsafe { PostMessageW(to as HWND, WM_REMOVED, done as usize, 0) };
    });
}

pub(super) fn finished(done: bool) {
    let s = if done {
        t!("Блокнот Windows удалён.", "Windows' Notepad is removed.", ja: "Windows のメモ帳を削除しました。", pt: "O Bloco de Notas do Windows foi removido.", zh: "已删除 Windows 记事本。", es: "Se quitó el Bloc de notas de Windows.", de: "Der Windows-Editor wurde entfernt.", fr: "Le Bloc-notes de Windows a été supprimé.", tr: "Windows Not Defteri kaldırıldı.", tw: "已移除 Windows 記事本。", uk: "Блокнот Windows видалено.", cs: "Poznámkový blok Windows byl odebrán.", ko: "Windows 메모장을 제거했습니다.")
    } else {
        t!("Не удалось удалить Блокнот Windows. Его можно удалить в списке приложений Winy.", "Windows' Notepad could not be removed. The Apps page of Winy Settings can do it too.", ja: "Windows のメモ帳を削除できませんでした。Winy 設定のアプリ ページからも削除できます。", pt: "Não foi possível remover o Bloco de Notas do Windows. Tente na página Aplicativos do Winy.", zh: "无法删除 Windows 记事本。也可在 Winy 设置的应用页面中删除。", es: "No se pudo quitar el Bloc de notas de Windows. También se puede en la página Aplicaciones de Winy.", de: "Der Windows-Editor konnte nicht entfernt werden. Das geht auch auf der Seite Apps der Winy-Einstellungen.", fr: "Impossible de supprimer le Bloc-notes de Windows. La page Applications de Winy le permet aussi.", tr: "Windows Not Defteri kaldırılamadı. Winy Ayarları'nın Uygulamalar sayfasından da kaldırılabilir.", tw: "無法移除 Windows 記事本。也可在 Winy 設定的應用程式頁面移除。", uk: "Не вдалося видалити Блокнот Windows. Це можна зробити на сторінці програм Winy.", cs: "Poznámkový blok Windows se nepodařilo odebrat. Jde to i na stránce Aplikace v nastavení Winy.", ko: "Windows 메모장을 제거하지 못했습니다. Winy 설정의 앱 페이지에서도 제거할 수 있습니다.")
    };
    info(main_h(), s);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_store_notepad_is_meant() {
        assert!(is_it("Microsoft.WindowsNotepad_11.2507.26.0_x64__8wekyb3d8bbwe"));
        assert!(!is_it("Microsoft.WindowsNotepadPlus_1.0_x64__8wekyb3d8bbwe") && !is_it("NotepadPlusPlus_1.0.0.0_neutral__7njy0v32s6xk6"));
    }

    #[test]
    fn its_tabs_are_copied_and_a_missing_folder_is_fine() {
        let d = std::env::temp_dir().join(format!("winypad-store-{}", std::process::id()));
        let (from, to) = (d.join("TabState"), d.join("kept"));
        assert_eq!(keep(&from, &to).unwrap(), 0);
        std::fs::create_dir_all(&from).unwrap();
        std::fs::write(from.join("a.bin"), b"NP note").unwrap();
        assert_eq!(keep(&from, &to).unwrap(), 1);
        assert_eq!(std::fs::read(to.join("a.bin")).unwrap(), b"NP note");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
