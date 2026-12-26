//! The words of the clock.
use super::state::Page;
use winy_common::{t, tf};

pub(super) fn page(p: Page) -> &'static str {
    match p {
        Page::Alarms => t!("Будильник", "Alarm", ja: "アラーム", pt: "Alarme", zh: "闹钟", es: "Alarma", de: "Wecker", fr: "Alarme", tr: "Alarm", tw: "鬧鐘", ko: "알람", uk: "Будильник"),
        Page::Timer => t!("Таймер", "Timer", ja: "タイマー", pt: "Timer", zh: "计时器", es: "Temporizador", de: "Timer", fr: "Minuteur", tr: "Zamanlayıcı", tw: "計時器", ko: "타이머", uk: "Таймер"),
        Page::Stopwatch => t!("Секундомер", "Stopwatch", ja: "ストップウォッチ", pt: "Cronômetro", zh: "秒表", es: "Cronómetro", de: "Stoppuhr", fr: "Chronomètre", tr: "Kronometre", tw: "碼錶", ko: "스톱워치", uk: "Секундомір"),
    }
}

pub(super) fn no_alarms() -> &'static str {
    t!("Будильников пока нет", "No alarms yet", ja: "アラームはまだありません", pt: "Nenhum alarme ainda", zh: "还没有闹钟", es: "Aún no hay alarmas", de: "Noch keine Wecker", fr: "Aucune alarme pour l’instant", tr: "Henüz alarm yok", tw: "尚無鬧鐘", ko: "아직 알람이 없습니다", uk: "Будильників ще немає")
}

pub(super) fn add() -> &'static str {
    t!("Добавить будильник", "Add an alarm", ja: "アラームを追加", pt: "Adicionar alarme", zh: "添加闹钟", es: "Añadir alarma", de: "Wecker hinzufügen", fr: "Ajouter une alarme", tr: "Alarm ekle", tw: "新增鬧鐘", ko: "알람 추가", uk: "Додати будильник")
}

pub(super) fn save() -> &'static str {
    t!("Сохранить", "Save", ja: "保存", pt: "Salvar", zh: "保存", es: "Guardar", de: "Speichern", fr: "Enregistrer", tr: "Kaydet", tw: "儲存", ko: "저장", uk: "Зберегти")
}

pub(super) fn cancel() -> &'static str {
    t!("Отмена", "Cancel", ja: "キャンセル", pt: "Cancelar", zh: "取消", es: "Cancelar", de: "Abbrechen", fr: "Annuler", tr: "İptal", tw: "取消", ko: "취소", uk: "Скасувати")
}

pub(super) fn name() -> &'static str {
    t!("Название…", "Name…", ja: "名前…", pt: "Nome…", zh: "名称…", es: "Nombre…", de: "Name …", fr: "Nom…", tr: "Ad…", tw: "名稱…", ko: "이름…", uk: "Назва…")
}

pub(super) fn start() -> &'static str {
    t!("Старт", "Start", ja: "開始", pt: "Iniciar", zh: "开始", es: "Iniciar", de: "Start", fr: "Démarrer", tr: "Başlat", tw: "開始", ko: "시작", uk: "Старт")
}

pub(super) fn stop() -> &'static str {
    t!("Стоп", "Stop", ja: "停止", pt: "Parar", zh: "停止", es: "Detener", de: "Stopp", fr: "Arrêter", tr: "Durdur", tw: "停止", ko: "중지", uk: "Стоп")
}

pub(super) fn lap() -> &'static str {
    t!("Круг", "Lap", ja: "ラップ", pt: "Volta", zh: "计次", es: "Vuelta", de: "Runde", fr: "Tour", tr: "Tur", tw: "分圈", ko: "랩", uk: "Коло")
}

pub(super) fn reset() -> &'static str {
    t!("Сбросить", "Reset", ja: "リセット", pt: "Zerar", zh: "重置", es: "Restablecer", de: "Zurücksetzen", fr: "Réinitialiser", tr: "Sıfırla", tw: "重設", ko: "초기화", uk: "Скинути")
}

pub(super) fn minutes() -> &'static str {
    t!("минут", "minutes", ja: "分", pt: "minutos", zh: "分钟", es: "minutos", de: "Minuten", fr: "minutes", tr: "dakika", tw: "分鐘", ko: "분", uk: "хвилин")
}

pub(super) fn snooze() -> &'static str {
    t!("Ещё 5 минут", "5 more minutes", ja: "あと 5 分", pt: "Mais 5 minutos", zh: "再睡 5 分钟", es: "5 minutos más", de: "Noch 5 Minuten", fr: "Encore 5 minutes", tr: "5 dakika daha", tw: "再睡 5 分鐘", ko: "5분 더", uk: "Ще 5 хвилин")
}

/// The short name of a weekday, 0 = Monday.
pub(super) fn day(i: u8) -> String {
    let week = t!("Пн Вт Ср Чт Пт Сб Вс", "Mon Tue Wed Thu Fri Sat Sun", ja: "月 火 水 木 金 土 日", pt: "Seg Ter Qua Qui Sex Sáb Dom", zh: "一 二 三 四 五 六 日", es: "Lun Mar Mié Jue Vie Sáb Dom", de: "Mo Di Mi Do Fr Sa So", fr: "Lun Mar Mer Jeu Ven Sam Dim", tr: "Pzt Sal Çar Per Cum Cmt Paz", tw: "一 二 三 四 五 六 日", ko: "월 화 수 목 금 토 일", uk: "Пн Вт Ср Чт Пт Сб Нд");
    week.split(' ').nth(i as usize).unwrap_or_default().to_string()
}

pub(super) fn days(mask: u8) -> String {
    match mask {
        0 => t!("Один раз", "Once", ja: "1 回のみ", pt: "Uma vez", zh: "仅一次", es: "Una vez", de: "Einmal", fr: "Une fois", tr: "Bir kez", tw: "僅一次", ko: "한 번", uk: "Один раз").into(),
        127 => t!("Каждый день", "Every day", ja: "毎日", pt: "Todos os dias", zh: "每天", es: "Todos los días", de: "Jeden Tag", fr: "Tous les jours", tr: "Her gün", tw: "每天", ko: "매일", uk: "Щодня").into(),
        _ => (0..7).filter(|i| mask >> i & 1 == 1).map(day).collect::<Vec<_>>().join(" "),
    }
}

/// How long until it rings.
pub(super) fn left(minutes: i64) -> String {
    let (h, m) = (minutes / 60, minutes % 60);
    if h == 0 {
        return tf!("через {} мин", "in {} min", ja: "{} 分後", pt: "em {} min", zh: "{} 分钟后", es: "en {} min", de: "in {} Min.", fr: "dans {} min", tr: "{} dk sonra", tw: "{} 分鐘後", ko: "{}분 후", uk: "через {} хв", m);
    }
    tf!("через {} ч {} мин", "in {} h {} min", ja: "{} 時間 {} 分後", pt: "em {} h {} min", zh: "{} 小时 {} 分钟后", es: "en {} h {} min", de: "in {} Std. {} Min.", fr: "dans {} h {} min", tr: "{} sa {} dk sonra", tw: "{} 小時 {} 分鐘後", ko: "{}시간 {}분 후", uk: "через {} год {} хв", h, m)
}

/// While the bar is not there nothing rings once the window is closed: said, not left to be found out.
pub(super) fn only_open() -> &'static str {
    t!("Панель Winy не запущена: сигнал прозвучит, только пока это окно открыто.", "Winy's bar is not running: it rings only while this window is open.", ja: "Winy のバーが動作していません。このウィンドウを開いている間だけ鳴ります。", pt: "A barra do Winy não está em execução: só toca com esta janela aberta.", zh: "Winy 任务栏未运行：仅在此窗口打开时才会响铃。", es: "La barra de Winy no está en marcha: solo suena con esta ventana abierta.", de: "Die Winy-Leiste läuft nicht: Es klingelt nur, solange dieses Fenster offen ist.", fr: "La barre Winy n’est pas lancée : la sonnerie ne marche que fenêtre ouverte.", tr: "Winy çubuğu çalışmıyor: yalnızca bu pencere açıkken çalar.", tw: "Winy 工作列未執行：只有在此視窗開啟時才會響鈴。", ko: "Winy 막대가 실행 중이 아닙니다. 이 창이 열려 있을 때만 울립니다.", uk: "Панель Winy не запущено: сигнал пролунає, лише поки це вікно відкрите.")
}
