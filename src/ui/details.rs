//! The working page: what is being done and for how long, the lines behind "Details", and the buttons that skip an app
//! purge.exe is stuck on. No terminal is needed to see or to end a step that hangs.
use super::*;
use windows_sys::Win32::System::{
    DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData},
    Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
};

const ID_DETAILS: usize = 18;
const ID_COPY: usize = 19;
const ID_LOG: usize = 20;
const ID_SKIP: usize = 21;
const ID_STOP: usize = 22;

const PANEL_BOX: Box4 = [20.0, 14.0, DESK_W - 20.0, SAY_T - 8.0];
const LINES_T: f32 = 54.0;
const LINE_H: f32 = 16.0;
const ROWS: usize = ((PANEL_BOX[3] - LINES_T - 8.0) / LINE_H) as usize;

thread_local! {
    static OPEN: Cell<bool> = const { Cell::new(false) };
    static BACK: Cell<usize> = const { Cell::new(0) }; // lines scrolled up from the end
}

/// "Details", right of the headline on the working and the done page.
fn toggle_box() -> Box4 {
    [DESK_W - 180.0, SAY_T, DESK_W - 20.0, SAY_T + 28.0]
}

fn copy_box() -> Box4 {
    [PANEL_BOX[2] - 330.0, 20.0, PANEL_BOX[2] - 172.0, 46.0]
}

fn log_box() -> Box4 {
    [PANEL_BOX[2] - 164.0, 20.0, PANEL_BOX[2] - 6.0, 46.0]
}

/// A new job starts with the desktop in view.
pub(crate) fn reset() {
    OPEN.set(false);
    BACK.set(0);
}

/// Some(..) when the point belongs to this module: Some(None) = on the panel, but on nothing clickable.
pub(crate) fn hit(inside: impl Fn(Box4) -> bool) -> Option<Option<usize>> {
    if !matches!(PAGE.get(), 2 | 3) {
        return None;
    }
    if inside(toggle_box()) {
        return Some(Some(ID_DETAILS));
    }
    if OPEN.get() && inside(PANEL_BOX) {
        return Some(if inside(copy_box()) { Some(ID_COPY) } else if inside(log_box()) { Some(ID_LOG) } else { None });
    }
    if PAGE.get() == 2 && purging() {
        return Some(if inside(back_box()) { Some(ID_SKIP) } else if inside(primary_box()) { Some(ID_STOP) } else { None });
    }
    None
}

/// Whether the click was for this module. These work while a job runs.
pub(crate) unsafe fn click(hwnd: HWND, id: usize) -> bool {
    match id {
        ID_DETAILS => {
            OPEN.set(!OPEN.get());
            BACK.set(0);
        }
        ID_COPY => copy(hwnd, &report()),
        ID_LOG => {
            // the installer runs elevated: explorer.exe opens the file as the desktop user
            let _ = Command::new(winy_common::launch::system_program("explorer.exe")).arg(log_file()).spawn();
        }
        ID_SKIP => tell_purge("skip"),
        ID_STOP => {
            live_now(t!("Останавливаем: остальные приложения остаются", "Stopping: the other apps stay", ja: "停止しています: 残りのアプリはそのまま残ります", pt: "Parando: os outros apps ficam", zh: "正在停止：其余应用将保留", es: "Deteniendo: las demás aplicaciones se quedan", de: "Wird angehalten: Die übrigen Apps bleiben", fr: "Arrêt : les autres applications restent", tr: "Durduruluyor: diğer uygulamalar kalıyor", tw: "正在停止：其餘應用程式會保留", uk: "Зупиняємо: решта програм залишається"));
            tell_purge("stop");
        }
        _ => return false,
    }
    InvalidateRect(hwnd, null(), 0);
    true
}

/// The mouse wheel over the lines.
pub(crate) unsafe fn wheel(hwnd: HWND, delta: i16) {
    if OPEN.get() {
        let back = if delta > 0 { BACK.get() + 3 } else { BACK.get().saturating_sub(3) };
        BACK.set(progress::page(live_lines().len(), ROWS, back).2);
        InvalidateRect(hwnd, null(), 0);
    }
}

fn log_file() -> PathBuf {
    program_data().join(r"plugin-launcher\install.log")
}

/// What "Copy" puts on the clipboard: enough to report a problem.
fn report() -> String {
    let result = MSG.lock().unwrap().0.clone();
    format!("Winy {}\r\n{}\r\n{}\r\n", update::current(), live_lines().join("\r\n"), result)
}

unsafe fn copy(hwnd: HWND, text: &str) {
    if OpenClipboard(hwnd) == 0 {
        return;
    }
    EmptyClipboard();
    let w = wide(text);
    let memory = GlobalAlloc(GMEM_MOVEABLE, w.len() * 2);
    let to = if memory.is_null() { null_mut() } else { GlobalLock(memory) as *mut u16 };
    if !to.is_null() {
        std::ptr::copy_nonoverlapping(w.as_ptr(), to, w.len());
        GlobalUnlock(memory);
        SetClipboardData(13, memory); // CF_UNICODETEXT; the clipboard owns the memory now
    }
    CloseClipboard();
}

/// The lines under the headline while a job runs: the component, its current action, what to do.
pub(crate) fn status(s: &State, all: bool) -> String {
    let (now, now_for, step_for) = live_state();
    let step = match s.steps.iter().position(|&(i, _)| i == s.job) {
        _ if all => t!("Возвращаются стандартные части Windows…", "Bringing the stock Windows parts back…", ja: "Windows 標準の部品を戻しています…", pt: "Trazendo de volta as partes originais do Windows…", zh: "正在恢复系统自带的 Windows 部件…", es: "Devolviendo las partes originales de Windows…", de: "Die Standardteile von Windows werden wiederhergestellt …", fr: "Restauration des composants Windows d’origine…", tr: "Windows'un kendi bileşenleri geri getiriliyor…", tw: "正在還原 Windows 原廠元件…", uk: "Повертаються стандартні компоненти Windows…").to_string(),
        Some(q) => format!("{}: {}  ({} / {})", if s.steps[q].1 { t!("Устанавливается", "Installing", ja: "インストール中", pt: "Instalando", zh: "正在安装", es: "Instalando", de: "Wird installiert", fr: "Installation en cours", tr: "Yükleniyor", tw: "正在安裝", uk: "Встановлюється") } else { t!("Удаляется", "Removing", ja: "削除中", pt: "Removendo", zh: "正在移除", es: "Quitando", de: "Wird entfernt", fr: "Suppression", tr: "Kaldırılıyor", tw: "正在移除", uk: "Видаляється") }, PLUGINS[s.job].title.get(), q + 1, s.steps.len()),
        None => t!("Подготовка и точка восстановления…", "Preparing and making a restore point…", ja: "準備と復元ポイントの作成中…", pt: "Preparando e criando um ponto de restauração…", zh: "正在准备并创建还原点…", es: "Preparando y creando un punto de restauración…", de: "Vorbereitung und Erstellen eines Wiederherstellungspunkts …", fr: "Préparation et création d’un point de restauration…", tr: "Hazırlanıyor ve geri yükleme noktası oluşturuluyor…", tw: "正在準備並建立還原點…", uk: "Підготовка й створення точки відновлення…").to_string(),
    };
    let action = if now.is_empty() { String::new() } else { format!("{} · {}", progress::short(&now, 105), progress::clock(now_for)) };
    let hint = if purging() {
        tf!("Приложение, которое не удаляется за {} мин, пропускается само. Установленное уже работает.", "An app that takes more than {} min is skipped by itself. What is installed already works.", ja: "{} 分以上かかるアプリは自動でスキップされます。インストール済みのものはもう使えます。", pt: "Um app que leva mais de {} min é pulado sozinho. O que já foi instalado funciona.", zh: "超过 {} 分钟的应用会自动跳过。已安装的部分可以正常使用。", es: "Una aplicación que tarda más de {} min se omite sola. Lo ya instalado funciona.", de: "Eine App, die länger als {} Min. braucht, wird übersprungen. Das Installierte läuft bereits.", fr: "Une application qui prend plus de {} min est ignorée automatiquement. Ce qui est installé fonctionne déjà.", tr: "{} dakikadan uzun süren uygulama kendiliğinden atlanır. Yüklenenler zaten çalışıyor.", tw: "超過 {} 分鐘的應用程式會自動略過。已安裝的部分可以正常使用。", uk: "Програма, що не видаляється за {} хв, пропускається сама. Встановлене вже працює.", progress::APP_MINUTES)
    } else if step_for > progress::SLOW_SECONDS {
        t!("Этот шаг идёт необычно долго. «Подробности» показывают, чего он ждёт.", "This step takes unusually long. Details shows what it is waiting for.", ja: "この手順に通常より時間がかかっています。[詳細] で何を待っているか確認できます。", pt: "Esta etapa está demorando mais que o normal. Detalhes mostra o que ela espera.", zh: "此步骤耗时异常。“详细信息”会显示它在等待什么。", es: "Este paso tarda más de lo normal. Detalles muestra qué está esperando.", de: "Dieser Schritt dauert ungewöhnlich lange. Details zeigt, worauf er wartet.", fr: "Cette étape est anormalement longue. Détails montre ce qu’elle attend.", tr: "Bu adım alışılmadık derecede uzun sürüyor. Ayrıntılar neyi beklediğini gösterir.", tw: "此步驟耗時異常。「詳細資料」會顯示它在等待什麼。", uk: "Цей крок триває незвично довго. «Подробиці» показують, чого він чекає.").to_string()
    } else {
        t!("Не закрывайте окно до конца. Экран может мигнуть, пока меняются части Windows.", "Keep the window open until it finishes. The screen may flicker while Windows parts are swapped.", ja: "完了するまでウィンドウを閉じないでください。Windows の部品を入れ替える間、画面がちらつくことがあります。", pt: "Mantenha a janela aberta até terminar. A tela pode piscar enquanto partes do Windows são trocadas.", zh: "完成之前请不要关闭窗口。替换 Windows 部件时屏幕可能会闪烁。", es: "Deja la ventana abierta hasta que termine. La pantalla puede parpadear mientras se cambian partes de Windows.", de: "Lassen Sie das Fenster geöffnet, bis der Vorgang abgeschlossen ist. Der Bildschirm kann flackern, während Windows-Teile ausgetauscht werden.", fr: "Gardez cette fenêtre ouverte jusqu’à la fin. L’écran peut clignoter pendant le remplacement des composants Windows.", tr: "İşlem bitene kadar pencereyi açık tut. Windows bileşenleri değişirken ekran titreyebilir.", tw: "完成前請勿關閉此視窗。取代 Windows 元件時，螢幕可能會閃爍。", uk: "Не закривайте вікно до завершення. Екран може блимнути, поки замінюються компоненти Windows.").to_string()
    };
    format!("{step} · {}\n{action}\n{hint}", progress::clock(step_for))
}

/// The Details button, and its panel over the desktop.
pub(crate) unsafe fn paint(ui: &Ui, s: &State, hover: Option<usize>) {
    if !matches!(s.page, 2 | 3) {
        return;
    }
    let hot = |id: usize| hover == Some(id);
    let label = if OPEN.get() { t!("Скрыть подробности", "Hide details", ja: "詳細を隠す", pt: "Ocultar detalhes", zh: "隐藏详细信息", es: "Ocultar detalles", de: "Details ausblenden", fr: "Masquer les détails", tr: "Ayrıntıları gizle", tw: "隱藏詳細資料", uk: "Сховати подробиці") } else { t!("Подробности", "Details", ja: "詳細", pt: "Detalhes", zh: "详细信息", es: "Detalles", de: "Details", fr: "Détails", tr: "Ayrıntılar", tw: "詳細資料", uk: "Подробиці") };
    button(ui, toggle_box(), label, 1, hot(ID_DETAILS));
    if !OPEN.get() {
        return;
    }
    ui.round(PANEL_BOX, 6.0, rgb(18, 22, 27), rgb(82, 98, 116));
    let left = DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
    ui.text(&log_file().display().to_string(), [PANEL_BOX[0] + 14.0, 20.0, copy_box()[0] - 10.0, 46.0], 12.0, 400, DIM, left);
    button(ui, copy_box(), t!("Копировать", "Copy", ja: "コピー", pt: "Copiar", zh: "复制", es: "Copiar", de: "Kopieren", fr: "Copier", tr: "Kopyala", tw: "複製", uk: "Копіювати"), 1, hot(ID_COPY));
    button(ui, log_box(), t!("Открыть журнал", "Open the log", ja: "ログを開く", pt: "Abrir o registro", zh: "打开日志", es: "Abrir el registro", de: "Protokoll öffnen", fr: "Ouvrir le journal", tr: "Günlüğü aç", tw: "開啟記錄檔", uk: "Відкрити журнал"), 1, hot(ID_LOG));
    let lines = live_lines();
    let (from, to, _) = progress::page(lines.len(), ROWS, BACK.get());
    for (k, line) in lines[from..to].iter().enumerate() {
        let y = LINES_T + k as f32 * LINE_H;
        let color = if line.contains("  == ") { LIT } else { SOFT };
        ui.text_in(line, [PANEL_BOX[0] + 14.0, y, PANEL_BOX[2] - 14.0, y + LINE_H], 11.5, 400, color, left, "Consolas");
    }
}

/// "Skip this app" and "Stop removing", in the footer while purge.exe works.
pub(crate) unsafe fn buttons(ui: &Ui, hover: Option<usize>) {
    if purging() {
        button(ui, back_box(), t!("Пропустить", "Skip this app", ja: "このアプリをスキップ", pt: "Pular este app", zh: "跳过此应用", es: "Omitir esta", de: "App überspringen", fr: "Ignorer celle-ci", tr: "Bunu atla", tw: "略過此應用程式", uk: "Пропустити"), 1, hover == Some(ID_SKIP));
        button(ui, primary_box(), t!("Остановить удаление", "Stop removing apps", ja: "アプリの削除を停止", pt: "Parar a remoção", zh: "停止移除应用", es: "Detener la eliminación", de: "Entfernen anhalten", fr: "Arrêter la suppression", tr: "Kaldırmayı durdur", tw: "停止移除應用程式", uk: "Зупинити видалення"), 2, hover == Some(ID_STOP));
    }
}
