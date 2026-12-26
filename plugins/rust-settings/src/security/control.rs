//! "Who sets the rules on this PC": the encrypted DNS and browser rules part of the App & browser page.
use super::{browser_rules, dns, defender::blocked_text, ops::dispatch_op, *};

pub(super) fn rows() -> Vec<Row> {
    let mut out = vec![Row::Header(t!("Защищённый DNS для всего ПК", "Secure DNS for the whole PC", ja: "PC 全体のセキュア DNS", pt: "DNS seguro para todo o PC", zh: "整台电脑的安全 DNS", es: "DNS seguro para todo el PC", de: "Sicheres DNS für den ganzen PC", fr: "DNS sécurisé pour tout le PC", tr: "Tüm bilgisayar için güvenli DNS", tw: "整台電腦的安全 DNS", uk: "Захищений DNS для всього ПК", ko: "PC 전체 보안 DNS").into())];
    if winy_common::win11() {
        let now = dns::current();
        for p in &dns::PROVIDERS {
            let state = match &now {
                Some((c, true)) if c.id == p.id => rows::on_label(true),
                Some((c, false)) if c.id == p.id => t!("Не в этой сети: нажмите", "Not on this network: click", ja: "このネットワークでは未使用: クリック", pt: "Não nesta rede: clique", zh: "此网络未使用：点击启用", es: "No en esta red: haz clic", de: "Nicht in diesem Netz: klicken", fr: "Pas sur ce réseau : cliquez", tr: "Bu ağda değil: tıklayın", tw: "此網路未使用：點擊啟用", uk: "Не в цій мережі: натисніть", ko: "이 네트워크에서 미사용: 클릭").into(),
                _ => String::new(),
            };
            out.push(Row::Item(p.name.into(), state, Cmd::SecureDns(p.id)));
        }
        let off = t!("Выключить: DNS этой сети", "Turn off: the network's own DNS", ja: "オフ: ネットワークの DNS を使用", pt: "Desativar: DNS da própria rede", zh: "关闭：使用网络自带的 DNS", es: "Desactivar: DNS de la red", de: "Aus: DNS des Netzwerks", fr: "Désactiver : DNS du réseau", tr: "Kapat: ağın kendi DNS'i", tw: "關閉：使用網路本身的 DNS", uk: "Вимкнути: DNS цієї мережі", ko: "끄기: 네트워크의 DNS 사용");
        out.push(Row::Item(off.into(), if now.is_none() { rows::on_label(true) } else { String::new() }, Cmd::SecureDns("off")));
        out.push(Row::Info(t!("Провайдер DNS видит имена сайтов. Не открывается страница входа Wi‑Fi? Выключите на время.", "The DNS provider sees site names. Wi‑Fi sign-in page does not open? Turn this off for a moment.", ja: "DNS 事業者にはサイト名が見えます。Wi‑Fi のログイン画面が開かないときは一時的にオフに。", pt: "O provedor de DNS vê os nomes dos sites. A página de login do Wi‑Fi não abre? Desative por um momento.", zh: "DNS 提供商能看到网站名称。Wi‑Fi 登录页打不开？请暂时关闭。", es: "El proveedor de DNS ve los nombres de los sitios. ¿No abre la página de acceso del Wi‑Fi? Desactívalo un momento.", de: "Der DNS-Anbieter sieht die Namen der Seiten. WLAN-Anmeldeseite öffnet nicht? Kurz ausschalten.", fr: "Le fournisseur DNS voit les noms des sites. La page de connexion Wi‑Fi ne s’ouvre pas ? Désactivez un instant.", tr: "DNS sağlayıcısı site adlarını görür. Wi‑Fi giriş sayfası açılmıyor mu? Kısa süre kapatın.", tw: "DNS 供應商能看到網站名稱。Wi‑Fi 登入頁打不開？請暫時關閉。", uk: "Постачальник DNS бачить назви сайтів. Не відкривається сторінка входу Wi‑Fi? Вимкніть на хвилину.", ko: "DNS 제공업체는 사이트 이름을 볼 수 있습니다. Wi‑Fi 로그인 페이지가 안 열리면 잠시 끄세요.").into(), String::new()));
    } else {
        out.push(Row::Info(t!("Нужна Windows 11", "Needs Windows 11", ja: "Windows 11 が必要です", pt: "Requer o Windows 11", zh: "需要 Windows 11", es: "Requiere Windows 11", de: "Erfordert Windows 11", fr: "Nécessite Windows 11", tr: "Windows 11 gerekir", tw: "需要 Windows 11", uk: "Потрібна Windows 11", ko: "Windows 11 필요").into(), String::new()));
    }
    out.push(Row::Header(t!("Кто управляет браузером", "Who controls your browser", ja: "ブラウザーを管理しているもの", pt: "Quem controla seu navegador", zh: "谁在控制您的浏览器", es: "Quién controla tu navegador", de: "Wer Ihren Browser steuert", fr: "Qui contrôle votre navigateur", tr: "Tarayıcınızı kim yönetiyor", tw: "誰在控制您的瀏覽器", uk: "Хто керує браузером", ko: "브라우저를 관리하는 주체").into()));
    let rules = browser_rules::list();
    if rules.is_empty() {
        out.push(Row::Info(t!("Правил нет: браузером управляете только вы", "No rules: only you control the browser", ja: "ルールなし: 管理しているのはあなただけです", pt: "Sem regras: só você controla o navegador", zh: "没有规则：只有您在控制浏览器", es: "Sin reglas: solo tú controlas el navegador", de: "Keine Regeln: nur Sie steuern den Browser", fr: "Aucune règle : vous seul contrôlez le navigateur", tr: "Kural yok: tarayıcıyı yalnızca siz yönetiyorsunuz", tw: "沒有規則：只有您在控制瀏覽器", uk: "Правил немає: браузером керуєте лише ви", ko: "규칙 없음: 브라우저는 본인만 관리합니다").into(), String::new()));
    }
    for r in &rules {
        let label = format!("{}  ·  {}", r.browser, r.name);
        if r.ours() {
            out.push(Row::Info(label, "Winy".into())); // its own switch turns it off
            continue;
        }
        out.push(Row::Item(label, t!("Удалить", "Remove", ja: "削除", pt: "Remover", zh: "移除", es: "Quitar", de: "Entfernen", fr: "Retirer", tr: "Kaldır", tw: "移除", uk: "Видалити", ko: "제거").into(), Cmd::BrowserRule(r.id())));
        let mut value: String = r.value.chars().take(70).collect();
        if r.name == "LocalNetworkAccessAllowedForUrls" {
            value += t!("  ·  обычно пишет OneDrive", "  ·  usually written by OneDrive", ja: "  ·  通常は OneDrive が設定", pt: "  ·  geralmente gravada pelo OneDrive", zh: "  ·  通常由 OneDrive 写入", es: "  ·  suele escribirla OneDrive", de: "  ·  meist von OneDrive gesetzt", fr: "  ·  souvent écrite par OneDrive", tr: "  ·  genellikle OneDrive yazar", tw: "  ·  通常由 OneDrive 寫入", uk: "  ·  зазвичай записує OneDrive", ko: "  ·  보통 OneDrive가 설정");
        }
        out.push(Row::Info(String::new(), value));
    }
    if browser_rules::has_backup() {
        out.push(Row::Item(t!("Вернуть удалённые правила", "Put the removed rules back", ja: "削除したルールを元に戻す", pt: "Restaurar as regras removidas", zh: "恢复已移除的规则", es: "Restaurar las reglas quitadas", de: "Entfernte Regeln wiederherstellen", fr: "Rétablir les règles retirées", tr: "Kaldırılan kuralları geri getir", tw: "還原已移除的規則", uk: "Повернути видалені правила", ko: "제거한 규칙 되돌리기").into(), String::new(), Cmd::BrowserRule("restore".into())));
    }
    out
}

/// The clock: set by the internet or not, asked for now, or set by hand.
pub(crate) fn clock_op(op: ClockOp) {
    let done = match &op {
        ClockOp::Sync => t!("Время сверено", "The time was synced", ja: "時刻を同期しました", pt: "Hora sincronizada", zh: "时间已同步", es: "Hora sincronizada", de: "Zeit synchronisiert", fr: "Heure synchronisée", tr: "Saat eşitlendi", tw: "時間已同步", uk: "Час звірено", cs: "Čas synchronizován", ko: "시간이 동기화되었습니다"),
        _ => t!("Готово", "Done", ja: "完了", pt: "Pronto", zh: "完成", es: "Listo", de: "Fertig", fr: "Terminé", tr: "Tamam", tw: "完成", uk: "Готово", cs: "Hotovo", ko: "완료"),
    };
    let failed = match &op {
        ClockOp::Sync => t!("Сервер времени не ответил", "The time server did not answer", ja: "タイム サーバーが応答しませんでした", pt: "O servidor de hora não respondeu", zh: "时间服务器没有响应", es: "El servidor de hora no respondió", de: "Der Zeitserver hat nicht geantwortet", fr: "Le serveur de temps n’a pas répondu", tr: "Saat sunucusu yanıt vermedi", tw: "時間伺服器沒有回應", uk: "Сервер часу не відповів", cs: "Časový server neodpověděl", ko: "시간 서버가 응답하지 않았습니다").into(),
        _ => blocked_text(),
    };
    dispatch_op(SecOp::Clock(op), done.into(), failed);
}

pub(crate) fn secure_dns(id: &'static str) {
    let done = if id == "off" {
        t!("DNS этой сети возвращён", "The network's own DNS is back", ja: "ネットワークの DNS に戻しました", pt: "O DNS da rede voltou", zh: "已恢复网络自带的 DNS", es: "Vuelve el DNS de la red", de: "DNS des Netzwerks ist wieder aktiv", fr: "Le DNS du réseau est rétabli", tr: "Ağın kendi DNS'i geri geldi", tw: "已還原網路本身的 DNS", uk: "DNS цієї мережі повернено", ko: "네트워크 DNS로 되돌렸습니다")
    } else {
        t!("Защищённый DNS включён и проверен", "Secure DNS is on and answers", ja: "セキュア DNS が有効になり、応答しています", pt: "DNS seguro ativado e respondendo", zh: "安全 DNS 已开启并有响应", es: "DNS seguro activado y responde", de: "Sicheres DNS ist an und antwortet", fr: "DNS sécurisé activé et opérationnel", tr: "Güvenli DNS açık ve yanıt veriyor", tw: "安全 DNS 已開啟並有回應", uk: "Захищений DNS увімкнено й перевірено", ko: "보안 DNS가 켜졌고 응답합니다")
    };
    let failed = t!("Не получилось в этой сети, прежний DNS возвращён", "It did not work on this network; the old DNS was put back", ja: "このネットワークでは使えませんでした。元の DNS に戻しました", pt: "Não funcionou nesta rede; o DNS anterior foi restaurado", zh: "在此网络上无法使用，已恢复原来的 DNS", es: "No funcionó en esta red; se restauró el DNS anterior", de: "In diesem Netz nicht möglich; das alte DNS wurde wiederhergestellt", fr: "Échec sur ce réseau ; l’ancien DNS a été rétabli", tr: "Bu ağda çalışmadı; eski DNS geri yüklendi", tw: "在此網路上無法使用，已還原原本的 DNS", uk: "Не вдалося в цій мережі, попередній DNS повернено", ko: "이 네트워크에서 작동하지 않아 이전 DNS로 되돌렸습니다");
    let failed = if id == "off" { blocked_text() } else { failed.into() };
    dispatch_op(SecOp::SecureDns(id.into()), done.into(), failed);
}

pub(crate) fn browser_rule(id: String) {
    let done = t!("Готово. Перезапустите браузер", "Done. Restart the browser", ja: "完了しました。ブラウザーを再起動してください", pt: "Pronto. Reinicie o navegador", zh: "完成。请重启浏览器", es: "Listo. Reinicia el navegador", de: "Fertig. Starten Sie den Browser neu", fr: "Terminé. Redémarrez le navigateur", tr: "Tamam. Tarayıcıyı yeniden başlatın", tw: "完成。請重新啟動瀏覽器", uk: "Готово. Перезапустіть браузер", ko: "완료. 브라우저를 다시 시작하세요");
    dispatch_op(SecOp::BrowserRule(id), done.into(), blocked_text());
}
