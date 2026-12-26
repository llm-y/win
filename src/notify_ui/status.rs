//! The small window about an update that runs by itself: downloading, installing, done or failed, with the button for
//! what the person can do next. It follows `update-progress.txt`, which the updater writes from its SYSTEM session.
use super::card::{Card, Icon, Part, W};
use super::popup::{place, popup_window};
use crate::*;
use i18n::install::{Phase, now_secs, parse_ver, read_update_progress, stale_components};
use std::time::{Duration, Instant};

const TICK: u32 = 66;

#[derive(Clone, PartialEq)]
enum Step {
    Working { version: String, detail: String, download: bool },
    /// The programs that still run their old copy.
    Done { version: String, stale: Vec<&'static str> },
    Restarting,
    Failed { version: String, why: String },
    /// A "Remove apps" that was cut off goes on: "3/12 Phone Link".
    Apps(String),
    AppsDone { left: String },
}

struct Popup {
    step: Step,
    since: Instant,
    scale: f32,
    hover: Option<Part>,
    ticks: u32,
}
thread_local! { static P: std::cell::RefCell<Option<Popup>> = const { std::cell::RefCell::new(None) }; }
static RESTARTED: Mutex<Option<Result<usize, String>>> = Mutex::new(None);

fn done(version: &str) -> Step {
    let comps = i18n::install::installed_components();
    let stale = stale_components(&comps);
    Step::Done { version: version.into(), stale: comps.iter().filter(|(id, _)| stale.contains(id)).map(|&(_, label)| label).collect() }
}

/// What the updater says now. None = it has nothing (more) to tell.
fn told() -> Option<Step> {
    let p = read_update_progress()?;
    match p.phase {
        Phase::Download | Phase::Install => p.running(now_secs()).then_some(Step::Working { version: p.version, detail: p.detail, download: p.phase == Phase::Download }),
        Phase::Done => Some(done(&p.version)),
        Phase::Failed => Some(Step::Failed { version: p.version, why: p.detail }),
        Phase::Apps => p.fresh(now_secs()).then_some(Step::Apps(p.detail)),
        Phase::AppsDone => Some(Step::AppsDone { left: p.detail }),
    }
}

/// Follows a running update to its end.
pub(super) fn follow() {
    if let Some(step) = told() {
        show(step);
    }
}

/// `version` is installed already: says so instead of offering it.
pub(super) fn installed(version: &str) -> bool {
    let newer = i18n::install::installed_version().is_none_or(|v| parse_ver(version) > parse_ver(&v));
    if !newer {
        show(told().filter(|s| matches!(s, Step::Working { .. })).unwrap_or_else(|| done(version)));
    }
    !newer
}

/// Seconds the window stays in this step.
fn stay(step: &Step) -> u64 {
    match step {
        Step::Working { .. } | Step::Apps(_) | Step::Restarting => u64::MAX,
        Step::AppsDone { .. } => 10,
        Step::Done { stale, .. } if stale.is_empty() => 8,
        Step::Done { .. } => 60,
        Step::Failed { .. } => 30,
    }
}

/// The two buttons, only where there is something to decide; "" = none.
fn labels(step: &Step) -> (&'static str, &'static str) {
    let later = || t!("Позже", "Later", ja: "後で", pt: "Depois", zh: "稍后", es: "Más tarde", de: "Später", fr: "Plus tard", tr: "Daha sonra", tw: "稍後", uk: "Пізніше", ko: "나중에");
    match step {
        Step::Done { stale, .. } if !stale.is_empty() => (later(), t!("Перезапустить", "Restart them", ja: "再起動", pt: "Reiniciar", zh: "重启它们", es: "Reiniciar", de: "Neu starten", fr: "Redémarrer", tr: "Yeniden başlat", tw: "重新啟動", uk: "Перезапустити", ko: "다시 시작")),
        Step::Failed { .. } => (later(), t!("Повторить", "Try again", ja: "再試行", pt: "Tentar de novo", zh: "重试", es: "Reintentar", de: "Erneut versuchen", fr: "Réessayer", tr: "Yeniden dene", tw: "重試", uk: "Повторити", ko: "다시 시도")),
        _ => ("", ""),
    }
}

fn card(step: &Step) -> Card {
    let ((title, body), (left, right)) = (texts(step), labels(step));
    let icon = match step {
        Step::Working { .. } | Step::Apps(_) | Step::Restarting => Icon::Busy,
        Step::Failed { .. } => Icon::Bad,
        _ => Icon::Done,
    };
    Card { icon, title, body, link: matches!(step, Step::Done { stale, .. } if stale.is_empty()), left, right }
}

fn texts(step: &Step) -> (String, String) {
    match step {
        Step::Working { version, detail, download } => (
            tf!("Winy обновляется до {version}", "Updating Winy to {version}", ja: "Winy を {version} に更新中", pt: "Atualizando a Winy para {version}", zh: "正在将 Winy 更新到 {version}", es: "Actualizando Winy a {version}", de: "Winy wird auf {version} aktualisiert", fr: "Mise à jour de Winy vers {version}", tr: "Winy {version} sürümüne güncelleniyor", tw: "正在將 Winy 更新至 {version}", uk: "Winy оновлюється до {version}", ko: "Winy를 {version}(으)로 업데이트하는 중"),
            if *download {
                t!("Загрузка. Можно продолжать работу.", "Downloading. You can keep working.", ja: "ダウンロード中です。作業を続けられます。", pt: "Baixando. Você pode continuar trabalhando.", zh: "正在下载。您可以继续工作。", es: "Descargando. Puedes seguir trabajando.", de: "Wird heruntergeladen. Sie können weiterarbeiten.", fr: "Téléchargement. Vous pouvez continuer à travailler.", tr: "İndiriliyor. Çalışmaya devam edebilirsiniz.", tw: "正在下載。您可以繼續工作。", uk: "Завантаження. Можна працювати далі.", ko: "다운로드 중입니다. 계속 작업하셔도 됩니다.").to_string()
            } else {
                tf!("Установка {detail}. Можно продолжать работу.", "Installing {detail}. You can keep working.", ja: "{detail} をインストール中です。作業を続けられます。", pt: "Instalando {detail}. Você pode continuar trabalhando.", zh: "正在安装 {detail}。您可以继续工作。", es: "Instalando {detail}. Puedes seguir trabajando.", de: "{detail} wird installiert. Sie können weiterarbeiten.", fr: "Installation de {detail}. Vous pouvez continuer à travailler.", tr: "{detail} yükleniyor. Çalışmaya devam edebilirsiniz.", tw: "正在安裝 {detail}。您可以繼續工作。", uk: "Встановлення {detail}. Можна працювати далі.", ko: "{detail} 설치 중입니다. 계속 작업하셔도 됩니다.")
            },
        ),
        Step::Done { version, stale } => (
            tf!("Winy {version} установлена", "Winy {version} is installed", ja: "Winy {version} をインストールしました", pt: "Winy {version} instalada", zh: "Winy {version} 已安装", es: "Winy {version} está instalado", de: "Winy {version} ist installiert", fr: "Winy {version} est installé", tr: "Winy {version} yüklendi", tw: "Winy {version} 已安裝", uk: "Winy {version} встановлено", ko: "Winy {version} 설치됨"),
            if stale.is_empty() {
                t!("Что нового", "What's new", ja: "新機能", pt: "Novidades", zh: "新增内容", es: "Novedades", de: "Neuerungen", fr: "Nouveautés", tr: "Yenilikler", tw: "新增內容", uk: "Що нового", ko: "새로운 기능").to_string()
            } else {
                tf!("Сохраните работу и перезапустите: {}.", "Save your work, then restart: {}.", ja: "作業を保存してから再起動してください: {}", pt: "Salve seu trabalho e reinicie: {}.", zh: "请保存工作，然后重启：{}。", es: "Guarda tu trabajo y reinicia: {}.", de: "Arbeit speichern, dann neu starten: {}.", fr: "Enregistrez votre travail, puis redémarrez : {}.", tr: "Çalışmanızı kaydedip yeniden başlatın: {}.", tw: "請先儲存工作，再重新啟動：{}。", uk: "Збережіть роботу й перезапустіть: {}.", ko: "작업을 저장한 후 다시 시작하세요: {}.", stale.join(", "))
            },
        ),
        Step::Apps(at) => (
            t!("Winy удаляет оставшиеся приложения", "Winy is removing the remaining apps", ja: "Winy が残りのアプリを削除しています", pt: "A Winy está removendo os apps restantes", zh: "Winy 正在删除剩余的应用", es: "Winy está quitando las aplicaciones restantes", de: "Winy entfernt die übrigen Apps", fr: "Winy supprime les applications restantes", tr: "Winy kalan uygulamaları kaldırıyor", tw: "Winy 正在移除其餘的應用程式", uk: "Winy видаляє решту програм", ko: "Winy가 남은 앱을 제거하는 중").into(),
            tf!("{at}. Продолжение прерванного удаления, можно работать дальше.", "{at}. This continues a removal that was cut off. You can keep working.", ja: "{at}。中断された削除の続きです。作業を続けられます。", pt: "{at}. Continuação de uma remoção interrompida. Você pode continuar trabalhando.", zh: "{at}。正在继续之前中断的删除。您可以继续工作。", es: "{at}. Continúa una eliminación interrumpida. Puedes seguir trabajando.", de: "{at}. Eine unterbrochene Entfernung wird fortgesetzt. Sie können weiterarbeiten.", fr: "{at}. Reprise d’une suppression interrompue. Vous pouvez continuer à travailler.", tr: "{at}. Yarıda kalan kaldırma sürüyor. Çalışmaya devam edebilirsiniz.", tw: "{at}。正在繼續先前中斷的移除作業。您可以繼續工作。", uk: "{at}. Продовження перерваного видалення, можна працювати далі.", ko: "{at}. 중단된 제거를 이어서 진행합니다. 계속 작업하셔도 됩니다."),
        ),
        Step::AppsDone { left } => (
            t!("Удаление приложений завершено", "Removing apps is finished", ja: "アプリの削除が終わりました", pt: "Remoção de apps concluída", zh: "应用删除已结束", es: "Eliminación de aplicaciones terminada", de: "Entfernen der Apps abgeschlossen", fr: "Suppression des applications terminée", tr: "Uygulama kaldırma bitti", tw: "應用程式移除已結束", uk: "Видалення програм завершено", ko: "앱 제거 완료").into(),
            if left.is_empty() {
                t!("Все выбранные приложения удалены.", "All the chosen apps are gone.", ja: "選択したアプリはすべて削除されました。", pt: "Todos os apps escolhidos foram removidos.", zh: "所选应用已全部删除。", es: "Se quitaron todas las aplicaciones elegidas.", de: "Alle gewählten Apps sind entfernt.", fr: "Toutes les applications choisies ont été supprimées.", tr: "Seçilen tüm uygulamalar kaldırıldı.", tw: "所選的應用程式已全部移除。", uk: "Усі вибрані програми видалено.", ko: "선택한 앱을 모두 제거했습니다.").into()
            } else {
                tf!("Windows не удалила: {left}. Winy попробует ещё несколько раз.", "Windows did not remove: {left}. Winy tries a few more times.", ja: "Windows が削除できなかったアプリ: {left}。Winy が何度か再試行します。", pt: "O Windows não removeu: {left}. A Winy tentará mais algumas vezes.", zh: "Windows 未能删除：{left}。Winy 会再尝试几次。", es: "Windows no quitó: {left}. Winy lo intentará algunas veces más.", de: "Nicht entfernt: {left}. Winy versucht es noch einige Male.", fr: "Windows n’a pas supprimé : {left}. Winy réessaiera quelques fois.", tr: "Windows kaldırmadı: {left}. Winy birkaç kez daha dener.", tw: "Windows 未能移除：{left}。Winy 會再嘗試幾次。", uk: "Windows не видалила: {left}. Winy спробує ще кілька разів.", ko: "Windows가 제거하지 못함: {left}. Winy가 몇 번 더 시도합니다.")
            },
        ),
        Step::Restarting => (t!("Перезапуск программ…", "Restarting the programs…", ja: "プログラムを再起動中…", pt: "Reiniciando os programas…", zh: "正在重启程序…", es: "Reiniciando los programas…", de: "Programme werden neu gestartet …", fr: "Redémarrage des programmes…", tr: "Programlar yeniden başlatılıyor…", tw: "正在重新啟動程式…", uk: "Перезапуск програм…", ko: "프로그램을 다시 시작하는 중…").into(), t!("Панель может исчезнуть на несколько секунд.", "The taskbar may be gone for a few seconds.", ja: "タスクバーが数秒間消えることがあります。", pt: "A barra pode sumir por alguns segundos.", zh: "任务栏可能会消失几秒钟。", es: "La barra puede desaparecer unos segundos.", de: "Die Taskleiste kann einige Sekunden verschwinden.", fr: "La barre peut disparaître quelques secondes.", tr: "Görev çubuğu birkaç saniye kaybolabilir.", tw: "工作列可能會消失幾秒鐘。", uk: "Панель може зникнути на кілька секунд.", ko: "작업 표시줄이 몇 초간 사라질 수 있습니다.").into()),
        Step::Failed { version, why } => (tf!("Winy не обновилась до {version}", "Winy was not updated to {version}", ja: "Winy を {version} に更新できませんでした", pt: "A Winy não foi atualizada para {version}", zh: "Winy 未能更新到 {version}", es: "Winy no se actualizó a {version}", de: "Winy wurde nicht auf {version} aktualisiert", fr: "Winy n’a pas été mis à jour vers {version}", tr: "Winy {version} sürümüne güncellenemedi", tw: "Winy 未能更新至 {version}", uk: "Winy не оновилася до {version}", ko: "Winy를 {version}(으)로 업데이트하지 못했습니다"), why.clone()),
    }
}

fn hit(lp: LPARAM) -> Option<Part> {
    P.with_borrow(|p| {
        let p = p.as_ref()?;
        let c = card(&p.step);
        c.hit(lp, p.scale, unsafe { c.height(p.scale) })
    })
}

fn go(step: Step) {
    if let Step::Done { version, .. } = &step {
        update::mark_notified(version); // seen: the hourly check says it only once
    }
    P.with_borrow_mut(|p| {
        if let Some(p) = p.as_mut().filter(|p| p.step != step) {
            (p.step, p.since, p.hover) = (step, Instant::now(), None);
        }
    });
}

/// Turns the spinner. Four times a second: the updater may have gone on, or the window has been up long enough.
unsafe fn tick(hwnd: HWND) {
    let turn = P.with_borrow_mut(|p| p.as_mut().map_or(0, |p| { p.ticks = p.ticks.wrapping_add(1); p.ticks }));
    if turn & 3 != 0 {
        if P.with_borrow(|p| p.as_ref().is_some_and(|p| card(&p.step).icon == Icon::Busy)) {
            InvalidateRect(hwnd, null(), 0);
        }
        return;
    }
    let Some((step, since)) = P.with_borrow(|p| p.as_ref().map(|p| (p.step.clone(), p.since))) else { return };
    match step {
        Step::Working { .. } | Step::Apps(_) => match told() {
            Some(next) => go(next),
            None => { DestroyWindow(hwnd); return }
        },
        Step::Restarting => {
            if let Some(r) = RESTARTED.lock().unwrap().take() {
                let version = update::tracked_version();
                go(match r { Ok(_) => done(&version), Err(why) => Step::Failed { version, why } });
            }
        }
        _ if since.elapsed() > Duration::from_secs(stay(&step)) => { DestroyWindow(hwnd); return }
        _ => return,
    }
    refit(hwnd);
}

/// The next step's text may need another height; the lower edge stays where it is.
unsafe fn refit(hwnd: HWND) {
    let Some((s, h)) = P.with_borrow(|p| p.as_ref().map(|p| (p.scale, card(&p.step).height(p.scale)))) else { return };
    let (x, y, w, h) = place(s, W, h);
    let mut now = RECT::default();
    GetWindowRect(hwnd, &mut now);
    if (now.left, now.top, now.bottom - now.top) != (x, y, h) {
        SetWindowPos(hwnd, null_mut(), x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
    }
    InvalidateRect(hwnd, null(), 0);
}

unsafe fn click(hwnd: HWND, part: Part) {
    let Some(step) = P.with_borrow(|p| p.as_ref().map(|p| p.step.clone())) else { return };
    match (step, part) {
        (Step::Done { stale, .. }, Part::Right) if !stale.is_empty() => {
            go(Step::Restarting);
            thread::spawn(|| {
                let r = updater_ui::restart_all_stale();
                *RESTARTED.lock().unwrap() = Some(r);
            });
            refit(hwnd);
            return;
        }
        (Step::Done { version, stale }, Part::Body) if stale.is_empty() => {
            let _ = Command::new(winy_common::launch::system_program("explorer.exe")).arg(format!("{}/tag/{version}", update::BASE)).spawn();
        }
        (Step::Failed { version, .. }, Part::Right) => super::toast::launch_update(&version),
        _ => {}
    }
    DestroyWindow(hwnd);
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            if let Some((c, s, hover)) = P.with_borrow(|p| p.as_ref().map(|p| (card(&p.step), p.scale, p.hover))) {
                c.paint(hwnd, s, hover);
            } else {
                return DefWindowProcW(hwnd, msg, wp, lp);
            }
        }
        WM_ERASEBKGND => return 1,
        WM_TIMER => tick(hwnd),
        WM_MOUSEMOVE => {
            let h = hit(lp);
            if P.with_borrow_mut(|p| p.as_mut().is_some_and(|p| {
                p.since = Instant::now(); // being read: it does not go away under the pointer
                std::mem::replace(&mut p.hover, h) != h
            })) {
                InvalidateRect(hwnd, null(), 0);
            }
        }
        WM_LBUTTONUP => {
            if let Some(b) = hit(lp) {
                click(hwnd, b);
            }
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

fn show(step: Step) {
    const CLASS: &str = "WinyUpdateStatus";
    unsafe {
        if !FindWindowW(wide(CLASS).as_ptr(), null()).is_null() {
            return; // one is up already and follows the same file
        }
        let s = ui::scale();
        P.set(Some(Popup { step: Step::Restarting, since: Instant::now(), scale: s, hover: None, ticks: 0 }));
        let h = card(&step).height(s);
        go(step);
        popup_window(CLASS, wndproc, s, W, h, |hwnd| {
            SetTimer(hwnd, 1, TICK, None);
        });
    }
}
