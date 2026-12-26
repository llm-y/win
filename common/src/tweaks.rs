//! Registry groups that debloat applies and the task manager's Speed page shows.
use crate::{reg, t};

/// Telemetry scheduled tasks (Tiny11 deletes the same ones). purge deletes them for good; debloat disables every task whose path starts
/// with one of these ("... Appraiser Exp" on newer builds).
pub const TELEMETRY_TASKS: &[&str] = &[
    r"\Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser",
    r"\Microsoft\Windows\Application Experience\ProgramDataUpdater",
    r"\Microsoft\Windows\Application Experience\StartupAppTask",
    r"\Microsoft\Windows\Customer Experience Improvement Program\Consolidator",
    r"\Microsoft\Windows\Customer Experience Improvement Program\UsbCeip",
    r"\Microsoft\Windows\Customer Experience Improvement Program\KernelCeipTask",
    r"\Microsoft\Windows\Feedback\Siuf\DmClient",
    r"\Microsoft\Windows\Feedback\Siuf\DmClientOnScenarioDownload",
    r"\Microsoft\Windows\Windows Error Reporting\QueueReporting",
];

// (key, value, DWORD data, what it does). A function, not a `const`: `t!` needs the language at run time.
pub fn ntfs_regs() -> Vec<(&'static str, &'static str, u32, &'static str)> {
    vec![
        (r"HKLM\SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisableLastAccessUpdate", 0x8000_0001, t!("время последнего доступа не пишется при каждом чтении", "no last-access time written on every read", ja: "読み取りのたびに最終アクセス日時を書き込まない", pt: "o horário do último acesso não é gravado a cada leitura", zh: "每次读取时不写入最后访问时间", es: "no se escribe la hora del último acceso en cada lectura", de: "keine Zeitstempel des letzten Zugriffs bei jedem Lesevorgang", fr: "Aucune date de dernier accès écrite à chaque lecture", tr: "her okumada son erişim tarihi yazılmasın", tw: "每次讀取時不寫入最後存取時間", uk: "час останнього доступу не записується під час кожного читання")),
        (r"HKLM\SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisable8dot3NameCreation", 1, t!("короткие имена 8.3 не создаются для новых файлов", "no 8.3 short name created with every new file", ja: "新しいファイルごとに 8.3 形式の短い名前を作成しない", pt: "nenhum nome curto 8.3 é criado para cada novo arquivo", zh: "不为每个新文件创建 8.3 短名称", es: "no se crea un nombre corto 8.3 con cada archivo nuevo", de: "kein 8.3-Kurzname für jede neue Datei", fr: "Aucun nom court 8.3 créé pour chaque nouveau fichier", tr: "her yeni dosyada 8.3 kısa ad oluşturulmasın", tw: "新增檔案時不建立 8.3 短檔名", uk: "короткі імена 8.3 не створюються для нових файлів")),
    ]
}

pub fn bg_regs() -> Vec<(&'static str, &'static str, u32, &'static str)> {
    vec![
        (r"HKLM\SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", "LetAppsRunInBackground", 2, t!("приложения Store не работают в фоне (уведомления закрытых приложений не приходят)", "Store apps do not run in the background (closed apps send no notifications)", ja: "ストア アプリをバックグラウンドで実行しない (閉じたアプリの通知は届きません)", pt: "apps da Store não rodam em segundo plano (apps fechados não enviam notificações)", zh: "商店应用不在后台运行（已关闭的应用不会发送通知）", es: "las apps de la Store no se ejecutan en segundo plano (las apps cerradas no envían notificaciones)", de: "Store-Apps laufen nicht im Hintergrund (geschlossene Apps senden keine Benachrichtigungen)", fr: "Les applications du Store ne s’exécutent pas en arrière-plan (les applications fermées n’envoient aucune notification)", tr: "Store uygulamaları arka planda çalışmasın (kapalı uygulamalar bildirim göndermez)", tw: "Microsoft Store 應用程式不在背景執行（關閉後不傳送通知）", uk: "програми Store не працюють у фоні (сповіщення закритих програм не надходять)")),
        (r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", 0, t!("обновления не раздаются другим компьютерам через ваш интернет", "updates are not shared with other PCs over your connection", ja: "更新プログラムを回線経由で他の PC と共有しない", pt: "atualizações não são compartilhadas com outros PCs pela sua conexão", zh: "不通过你的网络向其他电脑分享更新", es: "las actualizaciones no se comparten con otros PC a través de tu conexión", de: "Updates werden nicht über Ihre Verbindung an andere PCs weitergegeben", fr: "Les mises à jour ne sont pas partagées avec d’autres PC via votre connexion", tr: "güncellemeler bağlantın üzerinden diğer bilgisayarlarla paylaşılmasın", tw: "不透過您的網路向其他電腦分享更新", uk: "оновлення не роздаються іншим комп'ютерам через ваш інтернет")),
        (r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "StartupDelayInMSec", 0, t!("автозагрузка без задержки ~10 с после входа", "startup apps without the ~10 s delay after sign-in", ja: "サインイン後のスタートアップ アプリの約 10 秒の遅延をなくす", pt: "apps de inicialização sem o atraso de ~10 s após entrar", zh: "登录后启动应用不再延迟约 10 秒", es: "apps de inicio sin la espera de ~10 s tras iniciar sesión", de: "Autostart-Apps ohne die Verzögerung von ca. 10 s nach der Anmeldung", fr: "Applications au démarrage sans le délai d’environ 10 s après la connexion", tr: "oturum açılışındaki yaklaşık 10 sn gecikme olmadan başlangıç uygulamaları", tw: "登入後開機啟動應用程式不再延遲約 10 秒", uk: "автозапуск без затримки ~10 с після входу")),
        (r"HKLM\SOFTWARE\Policies\Microsoft\Windows Defender\Scan", "LowCpuPriority", 1, t!("плановые проверки Defender с низким приоритетом процессора", "Defender's scheduled scans at low CPU priority", ja: "Defender の定期スキャンを低い CPU 優先度で実行", pt: "verificações agendadas do Defender com baixa prioridade de CPU", zh: "Defender 计划扫描使用低 CPU 优先级", es: "análisis programados de Defender con prioridad baja de CPU", de: "geplante Defender-Scans mit niedriger CPU-Priorität", fr: "Analyses planifiées de Defender avec une priorité processeur basse", tr: "Defender'ın zamanlanmış taramaları düşük CPU önceliğiyle", tw: "Defender 排程掃描使用低 CPU 優先順序", uk: "планові перевірки Defender з низьким пріоритетом процесора")),
    ]
}

const CHROME: &str = r"HKLM\SOFTWARE\Policies\Google\Chrome";
/// Set by the "memory" group of v0.8.17 and v0.8.18 only: any machine policy makes Chrome lock its own "Use secure DNS".
pub const CHROME_OLD: [(&str, &str, u32); 3] = [(CHROME, "HighEfficiencyModeEnabled", 1), (CHROME, "MemorySaverModeSavings", 1), (CHROME, "BackgroundModeEnabled", 0)];

/// Edge policies that Winy sets (debloat's base and "memory" groups).
pub const EDGE_OWN: [&str; 8] = ["StartupBoostEnabled", "BackgroundModeEnabled", "DiagnosticData", "PersonalizationReportingEnabled", "SleepingTabsEnabled", "SleepingTabsTimeout", "HubsSidebarEnabled", "NewTabPagePrerenderEnabled"];

/// Which of CHROME_OLD this undo file says debloat created (there was no value before).
fn made_by_us(undo: &str) -> Vec<(&'static str, &'static str, u32)> {
    CHROME_OLD.into_iter().filter(|(k, v, _)| undo.lines().any(|l| l == format!("reg|{k}|{v}|-"))).collect()
}

/// Takes those Chrome policies away again; the undo file stays valid (deleting a missing value is no error).
pub fn drop_old_chrome_policies() {
    let undo = std::path::PathBuf::from(crate::launch::program_data_dir()).join(r"winy-debloat\undo-memory.txt");
    for (key, value, data) in made_by_us(&std::fs::read_to_string(undo).unwrap_or_default()) {
        if reg::get_dword(key, value) == Some(data) {
            reg::delete_value(key, value);
        }
    }
}

/// What holds most memory on a PC with 8 GB: browser tabs nobody looks at, and Widgets. Extensions, sites and open tabs stay.
pub fn mem_regs() -> Vec<(&'static str, &'static str, u32, &'static str)> {
    let edge = t!("вкладки Edge засыпают через 5 минут", "Edge tabs go to sleep after 5 minutes", ja: "Edge のタブは 5 分でスリープします", pt: "guias do Edge dormem após 5 minutos", zh: "Edge 标签页 5 分钟后休眠", es: "las pestañas de Edge se suspenden a los 5 minutos", de: "Edge-Tabs schlafen nach 5 Minuten", fr: "les onglets Edge se mettent en veille après 5 minutes", tr: "Edge sekmeleri 5 dakika sonra uykuya geçer", tw: "Edge 分頁在 5 分鐘後進入睡眠", uk: "вкладки Edge засинають через 5 хвилин", ko: "Edge 탭이 5분 후 절전 상태가 됨");
    let light = t!("Edge без боковой панели и предзагрузки новой вкладки", "Edge without the sidebar and the preloaded new tab", ja: "Edge のサイドバーと新しいタブの事前読み込みなし", pt: "Edge sem barra lateral nem nova guia pré-carregada", zh: "Edge 不显示侧边栏，也不预加载新标签页", es: "Edge sin barra lateral ni nueva pestaña precargada", de: "Edge ohne Seitenleiste und vorgeladenen neuen Tab", fr: "Edge sans barre latérale ni nouvel onglet préchargé", tr: "Kenar çubuğu ve önceden yüklenen yeni sekme olmadan Edge", tw: "Edge 不顯示側邊欄，也不預先載入新分頁", uk: "Edge без бічної панелі й попередньо завантаженої вкладки", ko: "사이드바와 새 탭 미리 로드가 없는 Edge");
    let widgets = t!("виджеты Windows выключены", "Windows widgets off", ja: "Windows ウィジェットをオフ", pt: "widgets do Windows desativados", zh: "关闭 Windows 小组件", es: "widgets de Windows desactivados", de: "Windows-Widgets aus", fr: "widgets Windows désactivés", tr: "Windows pencere öğeleri kapalı", tw: "關閉 Windows 小工具", uk: "віджети Windows вимкнено", ko: "Windows 위젯 끔");
    vec![
        (r"HKLM\SOFTWARE\Policies\Microsoft\Edge", "SleepingTabsEnabled", 1, edge),
        (r"HKLM\SOFTWARE\Policies\Microsoft\Edge", "SleepingTabsTimeout", 300, edge),
        (r"HKLM\SOFTWARE\Policies\Microsoft\Edge", "HubsSidebarEnabled", 0, light),
        (r"HKLM\SOFTWARE\Policies\Microsoft\Edge", "NewTabPagePrerenderEnabled", 0, light),
        (r"HKLM\SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests", 0, widgets),
    ]
}

pub fn vbs_regs() -> Vec<(&'static str, &'static str, u32, &'static str)> {
    vec![
        (r"HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard", "EnableVirtualizationBasedSecurity", 0, t!("безопасность на основе виртуализации выключена", "virtualization-based security off", ja: "仮想化ベースのセキュリティをオフ", pt: "segurança baseada em virtualização desligada", zh: "关闭基于虚拟化的安全性", es: "seguridad basada en virtualización desactivada", de: "virtualisierungsbasierte Sicherheit aus", fr: "Sécurité basée sur la virtualisation désactivée", tr: "sanallaştırma tabanlı güvenlik kapalı", tw: "關閉虛擬化型安全性", uk: "безпеку на основі віртуалізації вимкнено")),
        (r"HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity", "Enabled", 0, t!("целостность памяти (HVCI) выключена", "memory integrity (HVCI) off", ja: "メモリ整合性 (HVCI) をオフ", pt: "integridade de memória (HVCI) desligada", zh: "关闭内存完整性 (HVCI)", es: "integridad de memoria (HVCI) desactivada", de: "Speicherintegrität (HVCI) aus", fr: "Intégrité de la mémoire (HVCI) désactivée", tr: "bellek bütünlüğü (HVCI) kapalı", tw: "關閉記憶體完整性（HVCI）", uk: "цілісність пам'яті (HVCI) вимкнено")),
    ]
}

/// Every value of the group already has the wanted data, whoever set it. False for groups that are not plain registry values.
pub fn already_set(group: &str) -> bool {
    let regs = match group {
        "ntfs" => ntfs_regs(),
        "background" => bg_regs(),
        "vbs" => vbs_regs(),
        "memory" => mem_regs(),
        _ => return false,
    };
    regs.iter().all(|(key, value, data, _)| reg::get_dword(&reg::user_path(key), value) == Some(*data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_without_registry_values_are_never_already_set() {
        for g in ["updaters", "defender", "dns", "", "no-such-group"] {
            assert!(!already_set(g), "{g}");
        }
    }

    #[test]
    fn only_chrome_policies_debloat_created_are_dropped() {
        let undo = "reg|HKLM\\SOFTWARE\\Policies\\Google\\Chrome|HighEfficiencyModeEnabled|-\nreg|HKLM\\SOFTWARE\\Policies\\Google\\Chrome|BackgroundModeEnabled|1\n";
        assert_eq!(made_by_us(undo).iter().map(|x| x.1).collect::<Vec<_>>(), ["HighEfficiencyModeEnabled"]);
        assert!(made_by_us("").is_empty());
    }

    #[test]
    fn memory_group_sets_known_edge_policies_and_none_of_chrome() {
        for (key, value, _, _) in mem_regs() {
            assert!(!key.contains("Chrome"));
            assert!(!key.ends_with(r"Microsoft\Edge") || EDGE_OWN.contains(&value), "{value}");
        }
    }
}
