//! The Time & language page: time zone, setting the clock by the internet or by hand, and the keyboards of the language button.
use super::*;
use windows_sys::Win32::System::Time::DYNAMIC_TIME_ZONE_INFORMATION;

mod keyboards;
mod set;
mod zone;

pub(super) use keyboards::{add_choices, add_keyboard, remove_keyboard};
pub(super) use set::{apply_auto, apply_time, parse_time, sync_now};
pub(super) use zone::{choices as zone_choices, choose as choose_zone};

fn now_text() -> String {
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut t) };
    format!("{:04}-{:02}-{:02} {:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute)
}

fn nothing() -> String {
    String::new()
}

fn auto_on() -> Option<bool> {
    set::auto()
}

fn failed() -> String {
    t!("Не удалось изменить", "Could not change it", ja: "変更できませんでした", pt: "Não foi possível alterar", zh: "无法更改", es: "No se pudo cambiar", de: "Konnte nicht geändert werden", fr: "Modification impossible", tr: "Değiştirilemedi", tw: "無法變更", uk: "Не вдалося змінити", cs: "Nelze změnit", ko: "변경할 수 없습니다").into()
}

pub(super) fn title() -> &'static str {
    t!("Время и язык", "Time & language", ja: "時刻と言語", pt: "Hora e idioma", zh: "时间和语言", es: "Hora e idioma", de: "Zeit und Sprache", fr: "Heure et langue", tr: "Saat ve dil", tw: "時間與語言", uk: "Час і мова", cs: "Čas a jazyk", ko: "시간 및 언어")
}

/// The clock is set by the internet: asks for administrator rights.
pub(super) fn toggle_auto() {
    let Some(on) = set::auto() else { return };
    security::clock_op(security::ClockOp::Auto(!on));
}

pub(super) fn rows() -> Vec<Row> {
    let mut out = vec![
        Row::Header(t!("Дата и время", "Date & time", ja: "日付と時刻", pt: "Data e hora", zh: "日期和时间", es: "Fecha y hora", de: "Datum und Uhrzeit", fr: "Date et heure", tr: "Tarih ve saat", tw: "日期和時間", uk: "Дата й час", cs: "Datum a čas", ko: "날짜 및 시간").into()),
        Row::Cycle(t!("Сейчас", "Now", ja: "現在", pt: "Agora", zh: "当前", es: "Ahora", de: "Jetzt", fr: "Maintenant", tr: "Şimdi", tw: "目前", uk: "Зараз", cs: "Nyní", ko: "현재").into(), now_text, Op::Nop),
        Row::Cycle(t!("Часовой пояс", "Time zone", ja: "タイム ゾーン", pt: "Fuso horário", zh: "时区", es: "Zona horaria", de: "Zeitzone", fr: "Fuseau horaire", tr: "Saat dilimi", tw: "時區", uk: "Часовий пояс", cs: "Časové pásmo", ko: "표준 시간대").into(), zone::text, Op::Zone),
    ];
    match set::auto() {
        // a domain gives the time to its computers: not ours to change
        None => out.push(Row::Info(t!("Точное время", "Exact time", ja: "正確な時刻", pt: "Hora exata", zh: "准确时间", es: "Hora exacta", de: "Genaue Zeit", fr: "Heure exacte", tr: "Kesin saat", tw: "準確時間", uk: "Точний час", cs: "Přesný čas", ko: "정확한 시간").into(), t!("задаёт организация", "set by your organization", ja: "組織が設定", pt: "definida pela organização", zh: "由组织设置", es: "la fija tu organización", de: "von der Organisation vorgegeben", fr: "définie par l’organisation", tr: "kuruluşunuz ayarlar", tw: "由組織設定", uk: "задає організація", cs: "nastavuje organizace", ko: "조직에서 설정").into())),
        Some(on) => {
            out.push(Row::Switch(t!("Ставить время по интернету", "Set the time from the internet", ja: "インターネットの時刻に合わせる", pt: "Definir a hora pela internet", zh: "通过互联网设置时间", es: "Ajustar la hora por internet", de: "Zeit aus dem Internet einstellen", fr: "Régler l’heure par Internet", tr: "Saati internetten ayarla", tw: "透過網際網路設定時間", uk: "Встановлювати час з інтернету", cs: "Nastavit čas z internetu", ko: "인터넷에서 시간 설정").into(), auto_on, Op::AutoTime));
            if on {
                out.push(Row::Item(t!("Сверить сейчас", "Sync now", ja: "今すぐ同期", pt: "Sincronizar agora", zh: "立即同步", es: "Sincronizar ahora", de: "Jetzt synchronisieren", fr: "Synchroniser maintenant", tr: "Şimdi eşitle", tw: "立即同步", uk: "Звірити зараз", cs: "Synchronizovat", ko: "지금 동기화").into(), String::new(), Cmd::SyncTime));
            } else {
                out.push(Row::Cycle(t!("Задать дату и время…", "Set date and time…", ja: "日付と時刻を設定…", pt: "Definir data e hora…", zh: "设置日期和时间…", es: "Ajustar fecha y hora…", de: "Datum und Uhrzeit einstellen…", fr: "Régler la date et l’heure…", tr: "Tarih ve saati ayarla…", tw: "設定日期和時間…", uk: "Задати дату й час…", cs: "Nastavit datum a čas…", ko: "날짜 및 시간 설정…").into(), nothing, Op::SetTime));
            }
        }
    }
    out.push(Row::Header(t!("Раскладки клавиатуры", "Keyboard layouts", ja: "キーボード レイアウト", pt: "Layouts de teclado", zh: "键盘布局", es: "Distribuciones de teclado", de: "Tastaturlayouts", fr: "Dispositions de clavier", tr: "Klavye düzenleri", tw: "鍵盤配置", uk: "Розкладки клавіатури", cs: "Rozložení klávesnice", ko: "키보드 레이아웃").into()));
    out.extend(keyboards::rows());
    out.push(Row::Cycle(t!("Добавить раскладку…", "Add a layout…", ja: "レイアウトを追加…", pt: "Adicionar layout…", zh: "添加布局…", es: "Añadir distribución…", de: "Layout hinzufügen…", fr: "Ajouter une disposition…", tr: "Düzen ekle…", tw: "新增配置…", uk: "Додати розкладку…", cs: "Přidat rozložení…", ko: "레이아웃 추가…").into(), nothing, Op::AddKeyboard));
    // a language with an input method is a download of Windows' own
    out.push(Row::Item(t!("Китайский, японский, корейский и языковые пакеты…", "Chinese, Japanese, Korean and language packs…", ja: "中国語・日本語・韓国語と言語パック…", pt: "Chinês, japonês, coreano e pacotes de idioma…", zh: "中文、日语、韩语和语言包…", es: "Chino, japonés, coreano y paquetes de idioma…", de: "Chinesisch, Japanisch, Koreanisch und Sprachpakete…", fr: "Chinois, japonais, coréen et modules linguistiques…", tr: "Çince, Japonca, Korece ve dil paketleri…", tw: "中文、日文、韓文和語言套件…", uk: "Китайська, японська, корейська та мовні пакети…", cs: "Čínština, japonština, korejština a jazykové sady…", ko: "중국어, 일본어, 한국어 및 언어 팩…").into(), t!("в Windows", "in Windows", ja: "Windows で開く", pt: "no Windows", zh: "在 Windows 中", es: "en Windows", de: "in Windows", fr: "dans Windows", tr: "Windows'ta", tw: "在 Windows 中", uk: "у Windows", cs: "ve Windows", ko: "Windows에서").into(), Cmd::WinLanguages));
    out
}
