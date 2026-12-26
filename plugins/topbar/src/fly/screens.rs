//! The Display tile and Win+P: a menu of the four screen modes, in place of Windows' own panel.
use super::*;
use winy_common::screens::{self, Topo};

const MODES: [Topo; 4] = [Topo::PcOnly, Topo::Duplicate, Topo::Extend, Topo::SecondOnly];

fn title() -> &'static str {
    t!("Экран", "Display", ja: "ディスプレイ", pt: "Tela", zh: "显示", es: "Pantalla", de: "Bildschirm", fr: "Affichage", tr: "Ekran", tw: "顯示", ko: "디스플레이", uk: "Екран")
}

/// The modes, the current one marked; with one screen only the reason why there are none. The last row opens Settings.
fn items(connected: usize, now: Option<Topo>) -> Vec<MItem> {
    let mut v: Vec<MItem> = if connected > 1 {
        MODES.iter().map(|&m| MItem::new(m.name()).on(Some(m) == now)).collect()
    } else {
        vec![MItem::head(t!("Второй экран не подключён", "No second screen connected", ja: "2 台目の画面は接続されていません", pt: "Nenhuma segunda tela conectada", zh: "未连接第二个屏幕", es: "No hay una segunda pantalla conectada", de: "Kein zweiter Bildschirm angeschlossen", fr: "Aucun second écran connecté", tr: "İkinci ekran bağlı değil", tw: "未連接第二個螢幕", ko: "두 번째 화면이 연결되지 않음", uk: "Другий екран не підключено"))]
    };
    let mut more = MItem::new(t!("Параметры экрана", "Display settings", ja: "ディスプレイの設定", pt: "Configurações de tela", zh: "显示设置", es: "Configuración de pantalla", de: "Bildschirmeinstellungen", fr: "Paramètres d’affichage", tr: "Ekran ayarları", tw: "顯示設定", ko: "디스플레이 설정", uk: "Параметри екрана"));
    more.sep = true;
    v.push(more);
    v
}

/// `back`: opened from the quick settings, and the header returns there.
pub(crate) unsafe fn screen_menu(back: bool) {
    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    let bar = BAR.load(Relaxed) as HWND;
    let at = if vert() { pt.y } else if back { pt.x } else { tip_cx(&bar_layout(bar), CLOCK) };
    let modes = screens::connected() > 1;
    let now = screens::topology();
    menu(at, Some((null_mut(), if back { "\u{E72B}" } else { "\u{E7F4}" }, title().into(), String::new())), items(if modes { 2 } else { 1 }, now), move |i| {
        match MODES.get(i).filter(|_| modes) {
            Some(&m) if Some(m) == now => {}
            Some(&m) => _ = crate::shared::spawn(move || unsafe {
                // the screens take a second or more: not on the panel's thread
                if !screens::set_topology(m.id()) {
                    let msg = t!("Не удалось переключить экраны", "Could not switch the screens", ja: "画面を切り替えられませんでした", pt: "Não foi possível trocar as telas", zh: "无法切换屏幕", es: "No se pudieron cambiar las pantallas", de: "Bildschirme konnten nicht umgeschaltet werden", fr: "Impossible de changer d’écran", tr: "Ekranlar değiştirilemedi", tw: "無法切換螢幕", ko: "화면을 전환할 수 없습니다", uk: "Не вдалося перемкнути екрани");
                    MessageBoxW(null_mut(), wide(msg).as_ptr(), wide(title()).as_ptr(), MB_OK | MB_ICONWARNING);
                }
            }),
            None => open(&wide("ms-settings:display")),
        }
    });
    if back {
        menu_header(|| toggle(Kind::Quick));
    }
}

#[test]
fn the_screen_menu_marks_the_mode_and_ends_with_settings() {
    let two = items(2, Some(Topo::Extend));
    assert_eq!(two.iter().map(|i| i.on).collect::<Vec<_>>(), [false, false, true, false, false]);
    assert!(two[4].sep);
    let one = items(1, Some(Topo::PcOnly));
    assert!(one.len() == 2 && one[0].head && !one[1].head, "nothing to switch with one screen");
}
