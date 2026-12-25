//! The small window about an update that runs by itself: downloading, installing, done or failed, with the button for
//! what the person can do next. It follows `update-progress.txt`, which the updater writes from its SYSTEM session.
use super::popup::{n_round_box, n_round_fill, n_text, popup_window};
use crate::*;
use i18n::install::{Phase, now_secs, parse_ver, read_update_progress, stale_components};
use std::time::{Duration, Instant};

const W: f32 = 400.0;
const H: f32 = 158.0;
const LEFT: usize = 1;
const RIGHT: usize = 2;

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
    hover: Option<usize>,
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
        Step::AppsDone { .. } => 30,
        Step::Done { stale, .. } if stale.is_empty() => 20,
        Step::Done { .. } => 120,
        Step::Failed { .. } => 60,
    }
}

/// The two buttons; an empty label = no button.
fn labels(step: &Step) -> (&'static str, &'static str) {
    let later = || t!("Позже", "Later", ja: "後で", pt: "Depois", zh: "稍后", es: "Más tarde", de: "Später", fr: "Plus tard", tr: "Daha sonra", tw: "稍後", uk: "Пізніше", ko: "나중에");
    match step {
        Step::AppsDone { .. } => ("", "OK"),
        Step::Working { .. } | Step::Apps(_) => ("", t!("Скрыть", "Hide", ja: "隠す", pt: "Ocultar", zh: "隐藏", es: "Ocultar", de: "Ausblenden", fr: "Masquer", tr: "Gizle", tw: "隱藏", uk: "Сховати", ko: "숨기기")),
        Step::Restarting => ("", ""),
        Step::Done { stale, .. } if stale.is_empty() => (t!("Что нового", "What's new", ja: "新機能", pt: "Novidades", zh: "新增内容", es: "Novedades", de: "Neuerungen", fr: "Nouveautés", tr: "Yenilikler", tw: "新增內容", uk: "Що нового", ko: "새로운 기능"), "OK"),
        Step::Done { .. } => (later(), t!("Перезапустить", "Restart them", ja: "再起動", pt: "Reiniciar", zh: "重启它们", es: "Reiniciar", de: "Neu starten", fr: "Redémarrer", tr: "Yeniden başlat", tw: "重新啟動", uk: "Перезапустити", ko: "다시 시작")),
        Step::Failed { .. } => (later(), t!("Повторить", "Try again", ja: "再試行", pt: "Tentar de novo", zh: "重试", es: "Reintentar", de: "Erneut versuchen", fr: "Réessayer", tr: "Yeniden dene", tw: "重試", uk: "Повторити", ko: "다시 시도")),
    }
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
                t!("Всё уже работает на новой версии. Winy обновляется сама.", "Everything runs the new version. Winy updates by itself.", ja: "すべて新しいバージョンで動いています。Winy は自動で更新されます。", pt: "Tudo já usa a nova versão. A Winy se atualiza sozinha.", zh: "全部已使用新版本。Winy 会自动更新。", es: "Todo usa ya la nueva versión. Winy se actualiza solo.", de: "Alles läuft in der neuen Version. Winy aktualisiert sich selbst.", fr: "Tout utilise la nouvelle version. Winy se met à jour tout seul.", tr: "Her şey yeni sürümle çalışıyor. Winy kendini günceller.", tw: "全部已使用新版本。Winy 會自動更新。", uk: "Усе вже працює на новій версії. Winy оновлюється сама.", ko: "모두 새 버전으로 실행 중입니다. Winy는 스스로 업데이트됩니다.").to_string()
            } else {
                tf!("Ещё старая версия: {}. Сохраните в них работу и перезапустите, или это случится при следующем входе.", "Still the old version: {}. Save your work in them and restart them, or it happens at the next sign-in.", ja: "まだ旧バージョン: {}。作業を保存して再起動してください。次回のサインイン時にも切り替わります。", pt: "Ainda na versão antiga: {}. Salve seu trabalho e reinicie, ou isso ocorre no próximo login.", zh: "仍为旧版本：{}。请保存工作后重启它们，否则将在下次登录时切换。", es: "Aún en la versión anterior: {}. Guarda tu trabajo y reinícialos, o se hará al volver a iniciar sesión.", de: "Noch alte Version: {}. Speichern Sie Ihre Arbeit und starten Sie neu, sonst geschieht es bei der nächsten Anmeldung.", fr: "Encore l’ancienne version : {}. Enregistrez votre travail et redémarrez-les, sinon ce sera fait à la prochaine connexion.", tr: "Hâlâ eski sürüm: {}. Çalışmanızı kaydedip yeniden başlatın; yoksa sonraki oturumda olur.", tw: "仍為舊版本：{}。請儲存工作後重新啟動，否則將在下次登入時切換。", uk: "Ще стара версія: {}. Збережіть роботу й перезапустіть, або це станеться під час наступного входу.", ko: "아직 이전 버전: {}. 작업을 저장하고 다시 시작하세요. 다음 로그인 때 자동으로 바뀝니다.", stale.join(", "))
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

fn buttons() -> [Box4; 2] {
    [[W - 266.0, H - 44.0, W - 144.0, H - 14.0], [W - 136.0, H - 44.0, W - 14.0, H - 14.0]]
}

fn hit(lp: LPARAM) -> Option<usize> {
    P.with_borrow(|p| {
        let p = p.as_ref()?;
        let (x, y) = ((lp & 0xFFFF) as i16 as f32 / p.scale, ((lp >> 16) & 0xFFFF) as i16 as f32 / p.scale);
        let (left, right) = labels(&p.step);
        let on = |b: Box4| x >= b[0] && x < b[2] && y >= b[1] && y < b[3];
        let [l, r] = buttons();
        if !left.is_empty() && on(l) { Some(LEFT) } else if !right.is_empty() && on(r) { Some(RIGHT) } else { None }
    })
}

unsafe fn paint(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = zeroed();
    let dc = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let mem = CreateCompatibleDC(dc);
    let bmp = CreateCompatibleBitmap(dc, rc.right.max(1), rc.bottom.max(1));
    let old = SelectObject(mem, bmp);
    let mut g = null_mut::<GpGraphics>();
    GdipCreateFromHDC(mem, &mut g);
    GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
    P.with_borrow(|p| {
        let Some(p) = p.as_ref() else { return };
        let s = p.scale;
        n_round_fill(g, [0.0, 0.0, W, H], 0.0, s, BORDER);
        n_round_fill(g, [1.0, 1.0, W - 1.0, H - 1.0], 0.0, s, rgb(26, 26, 26));
        let color = if matches!(p.step, Step::Failed { .. }) { BAD } else { ACCENT };
        // the line at the top: a sweep while something happens
        let busy = matches!(p.step, Step::Working { .. } | Step::Apps(_) | Step::Restarting);
        let (a, b) = if busy { let c = desk_clock(); ((-0.3 + 1.3 * c).max(0.0), (1.3 * c).min(1.0)) } else { (0.0, 1.0) };
        n_round_fill(g, [0.0, 0.0, W, 4.0], 0.0, s, rgb(62, 62, 62));
        n_round_fill(g, [W * a, 0.0, W * b, 4.0], 0.0, s, color);
        n_round_fill(g, [16.0, 21.0, 26.0, 31.0], 5.0, s, color);
        let (title, body) = texts(&p.step);
        n_text(mem, &title, [34.0, 14.0, W - 16.0, 38.0], s, 14.0, 600, TEXT, DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        n_text(mem, &body, [16.0, 44.0, W - 16.0, H - 50.0], s, 12.0, 400, rgb(200, 200, 200), DT_LEFT | DT_WORDBREAK | DT_EDITCONTROL | DT_END_ELLIPSIS);
        let (left, right) = labels(&p.step);
        let [l, r] = buttons();
        if !left.is_empty() {
            n_round_box(g, l, 6.0, s, if p.hover == Some(LEFT) { lerp(PANEL, TEXT, 0.10) } else { PANEL }, BORDER);
            n_text(mem, left, l, s, 12.0, 600, TEXT, DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        }
        if !right.is_empty() {
            let fill = if p.hover == Some(RIGHT) { lerp(ACCENT, TEXT, 0.14) } else { ACCENT };
            n_round_box(g, r, 6.0, s, fill, fill);
            n_text(mem, right, r, s, 12.0, 600, rgb(18, 18, 18), DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS);
        }
    });
    GdipDeleteGraphics(g);
    BitBlt(dc, 0, 0, rc.right, rc.bottom, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old);
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(hwnd, &ps);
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

/// Four times a second: the updater may have gone on, or the window has been up long enough.
unsafe fn tick(hwnd: HWND) {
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
    InvalidateRect(hwnd, null(), 0);
}

unsafe fn click(hwnd: HWND, button: usize) {
    let Some(step) = P.with_borrow(|p| p.as_ref().map(|p| p.step.clone())) else { return };
    match (step, button) {
        (Step::Done { stale, .. }, RIGHT) if !stale.is_empty() => {
            go(Step::Restarting);
            thread::spawn(|| {
                let r = updater_ui::restart_all_stale();
                *RESTARTED.lock().unwrap() = Some(r);
            });
            InvalidateRect(hwnd, null(), 0);
            return;
        }
        (Step::Done { version, stale }, LEFT) if stale.is_empty() => {
            let _ = Command::new(winy_common::launch::system_program("explorer.exe")).arg(format!("{}/tag/{version}", update::BASE)).spawn();
        }
        (Step::Failed { version, .. }, RIGHT) => super::toast::launch_update(&version),
        _ => {}
    }
    DestroyWindow(hwnd);
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => paint(hwnd),
        WM_ERASEBKGND => return 1,
        WM_TIMER => tick(hwnd),
        WM_MOUSEMOVE => {
            let h = hit(lp);
            if P.with_borrow_mut(|p| p.as_mut().is_some_and(|p| std::mem::replace(&mut p.hover, h) != h)) {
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

fn desk_clock() -> f32 {
    ui::clock_part(1400)
}

fn show(step: Step) {
    const CLASS: &str = "WinyUpdateStatus";
    unsafe {
        if !FindWindowW(wide(CLASS).as_ptr(), null()).is_null() {
            return; // one is up already and follows the same file
        }
        let s = ui::scale();
        P.set(Some(Popup { step: Step::Restarting, since: Instant::now(), scale: s, hover: None }));
        go(step);
        popup_window(CLASS, wndproc, s, W, H, |hwnd| {
            SetTimer(hwnd, 1, 250, None);
        });
    }
}
