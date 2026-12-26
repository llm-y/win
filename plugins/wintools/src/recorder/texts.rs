//! The words of the recorder.
use super::mic::Failure;
use winy_common::{t, tf};

pub(super) fn title() -> &'static str {
    t!("Диктофон", "Recorder", ja: "レコーダー", pt: "Gravador", zh: "录音机", es: "Grabadora", de: "Rekorder", fr: "Enregistreur", tr: "Ses Kaydedici", tw: "錄音機", ko: "녹음기", uk: "Диктофон")
}

pub(super) fn record() -> &'static str {
    t!("Записать", "Record", ja: "録音", pt: "Gravar", zh: "录音", es: "Grabar", de: "Aufnehmen", fr: "Enregistrer", tr: "Kaydet", tw: "錄音", ko: "녹음", uk: "Записати")
}

pub(super) fn stop() -> &'static str {
    t!("Готово", "Done", ja: "完了", pt: "Concluir", zh: "完成", es: "Listo", de: "Fertig", fr: "Terminé", tr: "Bitti", tw: "完成", ko: "완료", uk: "Готово")
}

pub(super) fn pause() -> &'static str {
    t!("Пауза", "Pause", ja: "一時停止", pt: "Pausar", zh: "暂停", es: "Pausa", de: "Pause", fr: "Pause", tr: "Duraklat", tw: "暫停", ko: "일시 중지", uk: "Пауза")
}

pub(super) fn resume() -> &'static str {
    t!("Продолжить", "Resume", ja: "再開", pt: "Continuar", zh: "继续", es: "Reanudar", de: "Fortsetzen", fr: "Reprendre", tr: "Sürdür", tw: "繼續", ko: "계속", uk: "Продовжити")
}

pub(super) fn folder() -> &'static str {
    t!("Открыть папку", "Open folder", ja: "フォルダーを開く", pt: "Abrir pasta", zh: "打开文件夹", es: "Abrir carpeta", de: "Ordner öffnen", fr: "Ouvrir le dossier", tr: "Klasörü aç", tw: "開啟資料夾", ko: "폴더 열기", uk: "Відкрити папку")
}

pub(super) fn name() -> &'static str {
    t!("Название", "Name", ja: "名前", pt: "Nome", zh: "名称", es: "Nombre", de: "Name", fr: "Nom", tr: "Ad", tw: "名稱", ko: "이름", uk: "Назва")
}

pub(super) fn quiet() -> &'static str {
    t!("Микрофон включается только на время записи", "The microphone is on only while recording", ja: "マイクは録音中だけオンになります", pt: "O microfone só fica ligado durante a gravação", zh: "麦克风仅在录音时开启", es: "El micrófono solo se activa al grabar", de: "Das Mikrofon ist nur während der Aufnahme an", fr: "Le micro n’est actif que pendant l’enregistrement", tr: "Mikrofon yalnızca kayıt sırasında açıktır", tw: "麥克風僅在錄音時開啟", ko: "마이크는 녹음 중에만 켜집니다", uk: "Мікрофон вмикається лише на час запису")
}

pub(super) fn broken() -> &'static str {
    t!("запись оборвана", "cut off", ja: "途中で切れています", pt: "interrompida", zh: "录音中断", es: "interrumpida", de: "abgebrochen", fr: "interrompu", tr: "yarıda kesildi", tw: "錄音中斷", ko: "중단됨", uk: "запис обірвано")
}

/// The name of a new recording, before its date.
pub(super) fn recording() -> &'static str {
    t!("Запись", "Recording", ja: "録音", pt: "Gravação", zh: "录音", es: "Grabación", de: "Aufnahme", fr: "Enregistrement", tr: "Kayıt", tw: "錄音", ko: "녹음", uk: "Запис")
}

pub(super) fn failure(f: &Failure) -> String {
    match f {
        Failure::NoMicrophone => t!("Микрофон не найден", "No microphone found", ja: "マイクが見つかりません", pt: "Nenhum microfone encontrado", zh: "未找到麦克风", es: "No se encontró ningún micrófono", de: "Kein Mikrofon gefunden", fr: "Aucun micro trouvé", tr: "Mikrofon bulunamadı", tw: "找不到麥克風", ko: "마이크를 찾을 수 없습니다", uk: "Мікрофон не знайдено").into(),
        Failure::Denied => t!("Микрофон запрещён в параметрах конфиденциальности", "The microphone is switched off in the privacy settings", ja: "プライバシー設定でマイクがオフになっています", pt: "O microfone está desativado nas configurações de privacidade", zh: "麦克风已在隐私设置中关闭", es: "El micrófono está desactivado en la configuración de privacidad", de: "Das Mikrofon ist in den Datenschutzeinstellungen aus", fr: "Le micro est désactivé dans les paramètres de confidentialité", tr: "Mikrofon gizlilik ayarlarında kapalı", tw: "麥克風已在隱私權設定中關閉", ko: "개인 정보 설정에서 마이크가 꺼져 있습니다", uk: "Мікрофон вимкнено в параметрах конфіденційності").into(),
        Failure::Other(e) => tf!("Не удалось записать: {}", "Could not record: {}", ja: "録音できませんでした: {}", pt: "Não foi possível gravar: {}", zh: "无法录音：{}", es: "No se pudo grabar: {}", de: "Aufnahme fehlgeschlagen: {}", fr: "Échec de l’enregistrement : {}", tr: "Kaydedilemedi: {}", tw: "無法錄音：{}", ko: "녹음하지 못했습니다: {}", uk: "Не вдалося записати: {}", e),
    }
}
