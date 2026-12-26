//! "Upload guard" on the App & browser page: the warning before an upload, the block, and the user's list of sites.
use super::{defender::blocked_text, ops::dispatch_op, *};
use winy_common::upload_guard::{self as guard, blocked};

fn warn_on() -> Option<bool> {
    Some(guard::load().warn)
}

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

/// On: exactly the sites of the list are blocked.
fn block_on() -> Option<bool> {
    let now = blocked();
    Some(!now.is_empty() && now == sorted(guard::load().sites))
}

/// Only the bar can show the warnings of this program's pages.
pub(super) fn needs_bar() -> Row {
    Row::Info(t!("Предупреждает панель задач Winy: установите её", "The Winy taskbar shows the warning: install it", ja: "警告は Winy のタスク バーが表示します。インストールしてください", pt: "O aviso vem da barra de tarefas do Winy: instale-a", zh: "提醒由 Winy 任务栏显示，请先安装", es: "El aviso lo muestra la barra de tareas de Winy: instálala", de: "Die Warnung zeigt die Winy-Taskleiste: bitte installieren", fr: "L’avertissement vient de la barre des tâches Winy : installez-la", tr: "Uyarıyı Winy görev çubuğu gösterir: yükleyin", tw: "提醒由 Winy 工作列顯示，請先安裝", ko: "경고는 Winy 작업 표시줄이 표시합니다. 설치하세요", uk: "Попереджає панель завдань Winy: установіть її").into(), String::new())
}

pub(super) fn rows() -> Vec<Row> {
    let list = guard::load();
    let mut out = vec![
        Row::Header(t!("Защита от лишних загрузок", "Upload guard", ja: "アップロード ガード", pt: "Proteção de envios", zh: "上传提醒", es: "Protección de subidas", de: "Upload-Schutz", fr: "Protection des envois", tr: "Yükleme koruması", tw: "上傳提醒", ko: "업로드 보호", uk: "Захист від зайвих завантажень").into()),
        Row::Switch(t!("Предупреждать перед загрузкой на эти сайты", "Warn before uploading to these sites", ja: "これらのサイトへのアップロード前に警告", pt: "Avisar antes de enviar a estes sites", zh: "上传到这些网站前提醒", es: "Avisar antes de subir a estos sitios", de: "Vor dem Hochladen auf diese Seiten warnen", fr: "Avertir avant un envoi vers ces sites", tr: "Bu sitelere yüklemeden önce uyar", tw: "上傳到這些網站前提醒", ko: "이 사이트에 업로드하기 전에 경고", uk: "Попереджати перед завантаженням на ці сайти").into(), warn_on, Op::UploadWarn),
    ];
    if list.warn && !crate::rows::topbar_installed() {
        out.push(needs_bar());
    }
    out.push(Row::Switch(t!("Блокировать эти сайты в Chrome и Edge", "Block these sites in Chrome and Edge", ja: "これらのサイトを Chrome と Edge でブロック", pt: "Bloquear estes sites no Chrome e no Edge", zh: "在 Chrome 和 Edge 中屏蔽这些网站", es: "Bloquear estos sitios en Chrome y Edge", de: "Diese Seiten in Chrome und Edge sperren", fr: "Bloquer ces sites dans Chrome et Edge", tr: "Bu siteleri Chrome ve Edge’de engelle", tw: "在 Chrome 和 Edge 中封鎖這些網站", ko: "Chrome과 Edge에서 이 사이트 차단", uk: "Блокувати ці сайти в Chrome та Edge").into(), block_on, Op::UploadBlock));
    if !blocked().is_empty() && block_on() == Some(false) {
        out.push(Row::Info(t!("Блокировка ещё по старому списку: включите её снова", "The block still uses the old list: switch it on again", ja: "ブロックは古いリストのままです。もう一度オンにしてください", pt: "O bloqueio ainda usa a lista antiga: ative-o de novo", zh: "屏蔽仍使用旧列表，请重新开启", es: "El bloqueo aún usa la lista anterior: actívalo de nuevo", de: "Die Sperre nutzt noch die alte Liste: bitte erneut einschalten", fr: "Le blocage utilise encore l’ancienne liste : réactivez-le", tr: "Engel hâlâ eski listeyi kullanıyor: yeniden açın", tw: "封鎖仍使用舊清單，請重新開啟", ko: "차단이 아직 이전 목록을 사용합니다. 다시 켜세요", uk: "Блокування ще за старим списком: увімкніть його знову").into(), String::new()));
    }
    out.push(Row::Info(t!("С блокировкой браузер пишет «управляется организацией» и закрывает свою настройку DNS", "With the block the browser says \"managed by your organization\" and locks its own DNS setting", ja: "ブロック中はブラウザーに「組織によって管理」と表示され、DNS 設定が固定されます", pt: "Com o bloqueio, o navegador diz \"gerenciado pela sua organização\" e trava a própria configuração de DNS", zh: "屏蔽后浏览器会显示“由贵组织管理”，并锁定自己的 DNS 设置", es: "Con el bloqueo, el navegador dice «administrado por tu organización» y bloquea su ajuste de DNS", de: "Mit der Sperre meldet der Browser „von Ihrer Organisation verwaltet“ und sperrt seine DNS-Einstellung", fr: "Avec le blocage, le navigateur affiche « géré par votre organisation » et verrouille son réglage DNS", tr: "Engel açıkken tarayıcı \"kuruluşunuz tarafından yönetiliyor\" der ve kendi DNS ayarını kilitler", tw: "封鎖後瀏覽器會顯示「由貴機構管理」，並鎖定自己的 DNS 設定", ko: "차단하면 브라우저에 \"조직에서 관리함\"이 표시되고 자체 DNS 설정이 잠깁니다", uk: "З блокуванням браузер пише «керується організацією» і закриває своє налаштування DNS").into(), String::new()));
    for s in &list.sites {
        out.push(Row::Item(s.clone(), t!("Удалить", "Remove", ja: "削除", pt: "Remover", zh: "移除", es: "Quitar", de: "Entfernen", fr: "Retirer", tr: "Kaldır", tw: "移除", ko: "제거", uk: "Видалити").into(), Cmd::UploadSite(s.clone())));
    }
    out.push(Row::Cycle(t!("Добавить сайт…", "Add a site…", ja: "サイトを追加…", pt: "Adicionar um site…", zh: "添加网站…", es: "Añadir un sitio…", de: "Seite hinzufügen…", fr: "Ajouter un site…", tr: "Site ekle…", tw: "新增網站…", ko: "사이트 추가…", uk: "Додати сайт…").into(), String::new, Op::UploadAdd));
    out
}

fn block(sites: Vec<String>) {
    let done = t!("Готово. Перезапустите браузер", "Done. Restart the browser", ja: "完了。ブラウザーを再起動してください", pt: "Pronto. Reinicie o navegador", zh: "完成。请重启浏览器", es: "Listo. Reinicia el navegador", de: "Fertig. Browser neu starten", fr: "Terminé. Redémarrez le navigateur", tr: "Tamam. Tarayıcıyı yeniden başlatın", tw: "完成。請重新啟動瀏覽器", ko: "완료. 브라우저를 다시 시작하세요", uk: "Готово. Перезапустіть браузер");
    dispatch_op(SecOp::BlockSites(sites), done.into(), blocked_text());
}

fn store(list: &guard::List) {
    if !guard::save(list) {
        note(blocked_text());
    } else if !blocked().is_empty() {
        block(list.sites.clone()); // a block that is on follows the list
    }
}

pub(crate) fn upload_warn() {
    let mut list = guard::load();
    list.warn = !list.warn;
    if !guard::save(&list) {
        note(blocked_text());
    }
}

pub(crate) fn upload_block() {
    block(if block_on() == Some(true) { vec![] } else { guard::load().sites });
}

pub(crate) fn upload_remove(site: &str) {
    let mut list = guard::load();
    list.sites.retain(|s| s != site);
    store(&list);
}

/// False: not a site name.
pub(crate) fn upload_add(typed: &str) -> bool {
    let Some(site) = guard::domain(typed) else { return false };
    let mut list = guard::load();
    if !list.sites.contains(&site) {
        list.sites.push(site);
        store(&list);
    }
    true
}
