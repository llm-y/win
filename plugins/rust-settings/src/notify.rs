//! The Notifications page: what may show a notification, and Windows' own tips and offers among them. The switches are the
//! values Windows' own page writes for the signed-in user.
use super::*;
use std::{
    collections::HashMap,
    sync::{Mutex, atomic::{AtomicBool, Ordering::Relaxed}},
};
use winy_common::reg;

const PUSH: &str = r"Software\Microsoft\Windows\CurrentVersion\PushNotifications";
const ALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
const TIPS: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const SETUP: &str = r"Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement";

/// The names of the programs by their id, read once in a thread (asking the shell takes a while).
static NAMES: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
static READING: AtomicBool = AtomicBool::new(false);

fn shell_name(id: &str) -> Option<String> {
    use windows::{Win32::{System::Com::CoTaskMemFree, UI::Shell::{IShellItem, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY}}, core::HSTRING};
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(format!(r"shell:AppsFolder\{id}")), None).ok()?;
        let p = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let name = p.to_string().ok();
        CoTaskMemFree(Some(p.0.cast()));
        name.filter(|n| !n.is_empty())
    }
}

/// A readable word of an id no program answers for: "Windows.SystemToast.SecurityAndMaintenance" -> "Security And Maintenance".
fn plain(id: &str) -> String {
    let id = id.split(['!', '_']).next().unwrap_or(id);
    let last = id.rsplit(['.', '\\']).find(|p| !p.is_empty()).unwrap_or(id);
    let mut out = String::new();
    let mut before = ' ';
    for c in last.chars() {
        if c.is_uppercase() && before.is_lowercase() {
            out.push(' ');
        }
        out.push(c);
        before = c;
    }
    out
}

fn name_of(id: &str) -> String {
    ["HKCU", "HKLM"]
        .into_iter()
        .find_map(|root| reg::get_text(&format!(r"{root}\Software\Classes\AppUserModelId\{id}"), "DisplayName"))
        .filter(|n| !n.is_empty() && !n.starts_with(['@', '%'])) // a resource address, not a name
        .or_else(|| shell_name(id))
        .unwrap_or_else(|| plain(id))
}

fn ids() -> Vec<String> {
    reg::subkeys(&format!(r"HKCU\{ALL}"))
}

/// The programs as (id, name) by name; None while the names are read.
fn programs() -> Option<Vec<(String, String)>> {
    let ids = ids();
    let known = NAMES.lock().unwrap().clone();
    let fresh = known.as_ref().is_none_or(|k| ids.iter().any(|i| !k.contains_key(i)));
    if fresh && !READING.swap(true, Relaxed) {
        std::thread::spawn(|| {
            unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED); }
            let map = self::ids().into_iter().map(|i| (i.clone(), name_of(&i))).collect();
            *NAMES.lock().unwrap() = Some(map);
            READING.store(false, Relaxed);
            ping();
        });
    }
    let known = known?;
    let mut v: Vec<_> = ids.into_iter().filter_map(|i| known.get(&i).cloned().map(|n| (i, n))).collect();
    v.sort_by_key(|(_, n)| n.to_lowercase());
    Some(v)
}

fn allowed(id: &str) -> bool {
    reg::get_dword(&format!(r"HKCU\{ALL}\{id}"), "Enabled") != Some(0)
}

/// A click on a program's row.
pub(super) fn flip(id: &str) {
    if !reg::set_dword(&format!(r"HKCU\{ALL}\{id}"), "Enabled", u32::from(!allowed(id))) {
        note(t!("Не удалось изменить", "Could not change it", ja: "変更できませんでした", pt: "Não foi possível alterar", zh: "无法更改", es: "No se pudo cambiar", de: "Konnte nicht geändert werden", fr: "Modification impossible", tr: "Değiştirilemedi", tw: "無法變更", uk: "Не вдалося змінити", cs: "Nelze změnit", ko: "변경할 수 없습니다").into());
    }
}

pub(super) fn rows() -> Vec<Row> {
    let mut out = vec![
        Row::Header(title().into()),
        toggle_row(t!("Показывать уведомления", "Show notifications", ja: "通知を表示する", pt: "Mostrar notificações", zh: "显示通知", es: "Mostrar notificaciones", de: "Benachrichtigungen anzeigen", fr: "Afficher les notifications", tr: "Bildirimleri göster", tw: "顯示通知", uk: "Показувати сповіщення", cs: "Zobrazovat oznámení", ko: "알림 표시"), PUSH, "ToastEnabled", 1, 1),
        toggle_row(t!("Звук уведомлений", "Notification sound", ja: "通知音", pt: "Som das notificações", zh: "通知声音", es: "Sonido de las notificaciones", de: "Benachrichtigungston", fr: "Son des notifications", tr: "Bildirim sesi", tw: "通知音效", uk: "Звук сповіщень", cs: "Zvuk oznámení", ko: "알림 소리"), ALL, "NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND", 1, 1),
        toggle_row(t!("Показывать на экране блокировки", "Show on the lock screen", ja: "ロック画面に表示する", pt: "Mostrar na tela de bloqueio", zh: "在锁屏上显示", es: "Mostrar en la pantalla de bloqueo", de: "Auf dem Sperrbildschirm anzeigen", fr: "Afficher sur l’écran de verrouillage", tr: "Kilit ekranında göster", tw: "在鎖定畫面顯示", uk: "Показувати на екрані блокування", cs: "Zobrazit na zamykací obrazovce", ko: "잠금 화면에 표시"), ALL, "NOC_GLOBAL_SETTING_ALLOW_TOASTS_ABOVE_LOCK", 1, 1),
        Row::Info(t!("Когда подействует", "Takes effect", ja: "反映のタイミング", pt: "Entra em vigor", zh: "生效时间", es: "Se aplica", de: "Wirksam", fr: "Prise d’effet", tr: "Ne zaman geçerli olur", tw: "生效時間", uk: "Коли подіє", cs: "Kdy se projeví", ko: "적용 시점").into(), t!("сразу или после следующего входа", "at once, or after you sign in again", ja: "すぐに、または次回のサインイン後", pt: "na hora ou após entrar novamente", zh: "立即，或重新登录后", es: "al momento o al volver a iniciar sesión", de: "sofort oder nach der nächsten Anmeldung", fr: "tout de suite ou à la prochaine connexion", tr: "hemen veya yeniden oturum açınca", tw: "立即，或重新登入後", uk: "одразу або після наступного входу", cs: "hned nebo po dalším přihlášení", ko: "즉시 또는 다시 로그인한 후").into()),
        Row::Header(t!("Советы и реклама Windows", "Tips and offers from Windows", ja: "Windows のヒントと広告", pt: "Dicas e ofertas do Windows", zh: "Windows 提示和推广", es: "Consejos y ofertas de Windows", de: "Tipps und Angebote von Windows", fr: "Conseils et offres de Windows", tr: "Windows ipuçları ve teklifleri", tw: "Windows 提示與推廣", uk: "Поради та реклама Windows", cs: "Tipy a nabídky Windows", ko: "Windows 팁 및 광고").into()),
        toggle_row(t!("Советы и предложения", "Tips and suggestions", ja: "ヒントと提案", pt: "Dicas e sugestões", zh: "提示和建议", es: "Consejos y sugerencias", de: "Tipps und Vorschläge", fr: "Conseils et suggestions", tr: "İpuçları ve öneriler", tw: "提示與建議", uk: "Поради та пропозиції", cs: "Tipy a návrhy", ko: "팁 및 제안"), TIPS, "SubscribedContent-338389Enabled", 1, 1),
        toggle_row(t!("Экран «Что нового» после обновлений", "Welcome screen after updates", ja: "更新後のようこそ画面", pt: "Tela de boas-vindas após atualizações", zh: "更新后的欢迎页面", es: "Pantalla de bienvenida tras actualizar", de: "Willkommensseite nach Updates", fr: "Écran d’accueil après les mises à jour", tr: "Güncellemelerden sonra karşılama ekranı", tw: "更新後的歡迎畫面", uk: "Екран привітання після оновлень", cs: "Uvítací obrazovka po aktualizacích", ko: "업데이트 후 시작 화면"), TIPS, "SubscribedContent-310093Enabled", 1, 1),
        toggle_row(t!("Напоминания завершить настройку", "Reminders to finish setting up", ja: "セットアップ完了のリマインダー", pt: "Lembretes para concluir a configuração", zh: "完成设置的提醒", es: "Recordatorios para terminar la configuración", de: "Erinnerungen, die Einrichtung abzuschließen", fr: "Rappels pour terminer la configuration", tr: "Kurulumu tamamlama hatırlatmaları", tw: "完成設定的提醒", uk: "Нагадування завершити налаштування", cs: "Připomínky dokončení nastavení", ko: "설정 완료 알림"), SETUP, "ScoobeSystemSettingEnabled", 1, 1),
    ];
    let Some(list) = programs() else {
        out.push(Row::Header(t!("Загрузка…", "Loading…", ja: "読み込み中…", pt: "Carregando…", zh: "正在加载…", es: "Cargando…", de: "Wird geladen…", fr: "Chargement…", tr: "Yükleniyor…", tw: "正在載入…", uk: "Завантаження…", cs: "Načítání…", ko: "로드 중…").into()));
        return out;
    };
    if !list.is_empty() {
        out.push(Row::Header(t!("Программы: нажмите, чтобы включить или выключить", "Programs: click to turn on or off", ja: "プログラム: クリックでオン/オフ", pt: "Programas: clique para ativar ou desativar", zh: "程序：单击以打开或关闭", es: "Programas: haz clic para activar o desactivar", de: "Programme: zum Ein- oder Ausschalten klicken", fr: "Programmes : cliquez pour activer ou désactiver", tr: "Programlar: açmak veya kapatmak için tıklayın", tw: "程式：按一下以開啟或關閉", uk: "Програми: натисніть, щоб увімкнути або вимкнути", cs: "Programy: kliknutím zapnete nebo vypnete", ko: "프로그램: 클릭하여 켜기 또는 끄기").into()));
        out.extend(list.into_iter().map(|(id, name)| Row::Item(name, security::on_label(allowed(&id)), Cmd::NotifyApp(id))));
    }
    out
}

pub(super) fn title() -> &'static str {
    t!("Уведомления", "Notifications", ja: "通知", pt: "Notificações", zh: "通知", es: "Notificaciones", de: "Benachrichtigungen", fr: "Notifications", tr: "Bildirimler", tw: "通知", uk: "Сповіщення", cs: "Oznámení", ko: "알림")
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_id_without_a_name_stays_readable() {
        assert_eq!(super::plain("Windows.SystemToast.SecurityAndMaintenance"), "Security And Maintenance");
        assert_eq!(super::plain("Microsoft.WindowsStore_8wekyb3d8bbwe!App"), "Windows Store");
        assert_eq!(super::plain("Chrome"), "Chrome");
    }
}
