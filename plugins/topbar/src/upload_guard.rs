//! Upload guard: a short notice before a file goes to a site where anyone can read it. The rule, the list and the block are in
//! `common::upload_guard`. It looks at a browser's window title only when Windows says that it changed: no timer, no page content.
use super::*;
use std::time::{Duration, Instant};
use winy_common::upload_guard::{self as guard, List};

const AGAIN: Duration = Duration::from_secs(120); // the same upload gives several events
const REREAD: Duration = Duration::from_secs(5); // how old the list may be: Settings writes the file
const SHOWN_MS: u32 = 10_000;

thread_local! {
    static LIST: RefCell<Option<(Instant, List)>> = const { RefCell::new(None) };
    static SAID: RefCell<Option<(Instant, String)>> = const { RefCell::new(None) };
}

unsafe fn is_class(h: HWND, name: &str) -> bool {
    let mut b = [0u16; 32];
    let n = GetClassNameW(h, b.as_mut_ptr(), b.len() as i32).max(0) as usize;
    String::from_utf16_lossy(&b[..n]) == name
}

/// The window whose title counts, and whether its "Open" dialog is up. "Save as" has no such name box: a download is no upload.
unsafe fn subject(ev: u32, w: HWND) -> Option<(HWND, bool)> {
    match ev {
        0x0003 | 0x8002 if is_class(w, "#32770") => {
            let owner = GetWindow(w, GW_OWNER);
            (!owner.is_null() && is_class(GetDlgItem(w, 0x47C), "ComboBoxEx32")).then_some((owner, true))
        }
        0x0003 | 0x800C if w == GetForegroundWindow() => Some((w, false)),
        _ => None,
    }
}

/// From `win_event`, for whole windows only.
pub(crate) unsafe fn on_event(bar: HWND, ev: u32, w: HWND) {
    let Some((win, picking)) = subject(ev, w) else { return };
    if !guard::is_browser(&exe_of(win)) {
        return;
    }
    let title = win_title(win);
    let site = LIST.with_borrow_mut(|l| {
        if l.as_ref().is_none_or(|(at, _)| at.elapsed() > REREAD) {
            *l = Some((Instant::now(), guard::load()));
        }
        let (_, list) = l.as_ref()?;
        if list.warn { guard::risky(&title, picking, &list.sites).map(String::from) } else { None }
    });
    let Some(site) = site else { return };
    if quiet::on() || SAID.with_borrow(|s| s.as_ref().is_some_and(|(at, x)| *x == site && at.elapsed() < AGAIN)) {
        return;
    }
    let head = t!("Подождите секунду", "Stop for a moment", ja: "少しお待ちください", pt: "Espere um momento", zh: "请稍等", es: "Espera un momento", de: "Einen Moment", fr: "Un instant", tr: "Bir dakika", tw: "請稍等", ko: "잠시만요", uk: "Зачекайте хвилинку");
    let name = guard::name(&site);
    let body = tf!("Файлы на {} может прочитать кто угодно. Проверьте, нет ли в них паспортных данных, оценок или других личных сведений.", "Files uploaded to {} can be read by anyone. Make sure there are no ID numbers, grades or other private data in them.", ja: "{} にアップロードしたファイルは誰でも読めます。身分証番号や成績などの個人情報がないか確認してください。", pt: "Qualquer pessoa pode ler os arquivos enviados ao {}. Verifique se não há documentos, notas ou outros dados pessoais.", zh: "上传到 {} 的文件任何人都能看到。请确认其中没有证件号码、成绩或其他隐私信息。", es: "Cualquiera puede leer los archivos subidos a {}. Comprueba que no contengan números de identidad, notas ni otros datos privados.", de: "Auf {} hochgeladene Dateien kann jeder lesen. Prüfen Sie, ob Ausweisnummern, Noten oder andere private Daten darin stehen.", fr: "Tout le monde peut lire les fichiers envoyés sur {}. Vérifiez qu’ils ne contiennent ni numéro d’identité, ni notes, ni autres données privées.", tr: "{} sitesine yüklenen dosyaları herkes okuyabilir. İçinde kimlik numarası, not veya başka özel bilgi olmadığından emin olun.", tw: "上傳到 {} 的檔案任何人都能看到。請確認其中沒有證件號碼、成績或其他隱私資訊。", ko: "{}에 업로드한 파일은 누구나 읽을 수 있습니다. 신분증 번호, 성적 등 개인 정보가 없는지 확인하세요.", uk: "Файли на {} може прочитати будь-хто. Перевірте, чи немає в них паспортних даних, оцінок або інших особистих відомостей.", name);
    KillTimer(bar, 2);
    if show_tip(format!("{head}\n{body}"), tip_cx(&bar_layout(bar), CLOCK), false) {
        SetTimer(bar, 6, SHOWN_MS, None); // timer 6 hides the tip
        SAID.set(Some((Instant::now(), site)));
    }
}
