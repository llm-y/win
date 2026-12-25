// purge              show what would be removed (nothing is modified)
// purge --apply      REMOVE it, for good (admin). There is no undo: only a log of what went is kept
// purge --ask        list, then ask to type YES before removing (what the topbar menu starts, in its own window)
// purge --apply --progress   the same for the installer: "@step 4/37 name" lines, and it reads "skip" / "stop" on stdin
// purge --resume     goes on with a removal that was cut off or that Windows did not answer (left.rs); else does nothing
// purge --onedrive   (with --apply) also uninstall OneDrive      purge --edge   (with --apply) also try to uninstall Edge
//
// What Tiny11 cuts out of the image, done on a running system: bundled Store apps (installed and provisioned, so new
// users do not get them back) and the telemetry scheduled tasks. Never touched: the Store, Settings, the shell hosts,
// runtimes and everything in PROTECTED. Reinstalling an app means Store or winget; deleted tasks do not come back.
mod junk;
mod left;
mod limited;
use junk::is_junk;
use left::Left;
use limited::End;
use std::{env, fs, io::Write, path::PathBuf, time::Duration};
use winy_common::{t, tf, tweaks::TELEMETRY_TASKS};

/// One app gets this long. The installer's window names the limit (`APP_MINUTES` in src/ui/progress.rs).
const APP_TIME: Duration = Duration::from_secs(3 * 60);
/// After this many apps in a row without an answer Windows' app service itself is stuck: the rest would wait as well.
const GIVE_UP: usize = 2;

enum Item {
    Appx { full: String, name: String },
    Prov { pkg: String, name: String },
}

fn run(prog: &str, args: &[&str]) -> (bool, String) {
    match limited::run(prog, args, Duration::from_secs(5 * 60)) {
        End::Done(ok, out) => (ok, out),
        End::Late | End::Skipped => (false, String::new()),
    }
}

fn ps(script: &str, limit: Duration) -> End {
    limited::run("powershell", &["-NoProfile", "-NonInteractive", "-Command", script], limit)
}

impl Item {
    /// What left.rs calls it.
    fn key(&self) -> String {
        match self {
            Item::Appx { name, .. } => format!("appx|{name}"),
            Item::Prov { name, .. } => format!("prov|{name}"),
        }
    }
}

/// Removes one app; the reason of a failure is its output.
fn remove(i: &Item) -> End {
    let command = match i {
        Item::Appx { full, .. } => format!("Remove-AppxPackage -Package '{full}' -AllUsers -ErrorAction Stop"),
        Item::Prov { pkg, .. } => format!("Remove-AppxProvisionedPackage -Online -PackageName '{pkg}' -ErrorAction Stop | Out-Null"),
    };
    ps(&format!("try {{ {command} }} catch {{ $_.Exception.Message; exit 1 }}"), APP_TIME)
}

/// `appx|FullName|Name|NonRemovable` and `prov|PackageName|DisplayName` lines of the listing script.
fn parse(out: &str) -> Vec<Item> {
    let mut v = vec![];
    for l in out.lines().map(str::trim) {
        let f: Vec<&str> = l.split('|').collect();
        // a name with a quote would break out of the removal command: such a package is left alone
        if f.iter().any(|x| x.contains('\'')) {
            continue;
        }
        match f.as_slice() {
            ["appx", full, name, nonremovable] if *nonremovable != "True" && is_junk(name) => v.push(Item::Appx { full: full.to_string(), name: name.to_string() }),
            ["prov", pkg, name] if is_junk(name) => v.push(Item::Prov { pkg: pkg.to_string(), name: name.to_string() }),
            _ => {}
        }
    }
    v
}

fn found() -> Result<Vec<Item>, String> {
    let listing = ps(r#"Get-AppxPackage -AllUsers | ForEach-Object { "appx|$($_.PackageFullName)|$($_.Name)|$($_.NonRemovable)" }; Get-AppxProvisionedPackage -Online | ForEach-Object { "prov|$($_.PackageName)|$($_.DisplayName)" }"#, APP_TIME);
    let (ok, out) = match listing {
        End::Done(ok, out) => (ok, out),
        End::Late | End::Skipped => (false, String::new()),
    };
    if !ok && out.trim().is_empty() {
        return Err(t!("не удалось получить список приложений (нужны права администратора)", "cannot list apps (run as administrator)", ja: "アプリの一覧を取得できません (管理者として実行してください)", pt: "não foi possível listar os aplicativos (execute como administrador)", zh: "无法列出应用（请以管理员身份运行）", es: "no se pueden listar las aplicaciones (ejecuta como administrador)", de: "Apps können nicht aufgelistet werden (als Administrator ausführen)", fr: "impossible de lister les applications (exécutez en tant qu’administrateur)", tr: "uygulamalar listelenemedi (yönetici olarak aç)", tw: "無法列出應用程式（請以系統管理員身分執行）", uk: "не вдалося отримати список програм (потрібні права адміністратора)").into());
    }
    Ok(parse(&out))
}

fn task_exists(t: &str) -> bool {
    run("schtasks.exe", &["/Query", "/TN", t]).0
}

fn onedrive_setup() -> Option<PathBuf> {
    let root = PathBuf::from(env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()));
    ["SysWOW64", "System32"].iter().map(|d| root.join(d).join("OneDriveSetup.exe")).find(|p| p.is_file())
}

fn edge_setup() -> Option<PathBuf> {
    let base = PathBuf::from(env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into())).join(r"Microsoft\Edge\Application");
    let mut vs: Vec<PathBuf> = fs::read_dir(base).ok()?.flatten().map(|e| e.path().join(r"Installer\setup.exe")).filter(|p| p.is_file()).collect();
    vs.sort();
    vs.pop()
}

fn plan(od: bool, edge: bool) {
    println!("{}", t!("Пробный прогон: ничего не удаляется. --apply УДАЛЯЕТ НАВСЕГДА (отмены нет).\n", "Dry run: nothing is removed. --apply REMOVES it FOR GOOD (no undo).\n", ja: "確認のみ: 何も削除されません。--apply で完全に削除されます (元に戻せません)。\n", pt: "Simulação: nada é removido. --apply REMOVE DEFINITIVAMENTE (não há como desfazer).\n", zh: "试运行：不会移除任何内容。--apply 会永久移除（无法撤销）。\n", es: "Simulación: no se quita nada. --apply lo QUITA PARA SIEMPRE (sin deshacer).\n", de: "Testlauf: Es wird nichts entfernt. --apply ENTFERNT ES DAUERHAFT (kein Rückgängigmachen).\n", fr: "Simulation : rien n’est supprimé. --apply SUPPRIME DÉFINITIVEMENT (sans possibilité d’annulation).\n", tr: "Deneme: hiçbir şey kaldırılmaz. --apply uygulamaları KALICI OLARAK SİLER (geri alınamaz).\n", tw: "試執行：不會移除任何項目。--apply 將永久移除（無法復原）。\n", uk: "Пробний прогін: нічого не видаляється. --apply ВИДАЛЯЄ НАЗАВЖДИ (скасувати неможливо).\n"));
    match found() {
        Ok(items) => {
            for i in &items {
                match i {
                    Item::Appx { name, .. } => println!("{}", tf!("  приложение (установлено)  {name}", "  app (installed)    {name}", ja: "  アプリ (インストール済み)  {name}", pt: "  app (instalado)    {name}", zh: "  应用（已安装）    {name}", es: "  app (instalada)    {name}", de: "  App (installiert)     {name}", fr: "  application (installée)    {name}", tr: "  uygulama (yüklü)      {name}", tw: "  應用程式（已安裝）  {name}", uk: "  програма (встановлено)  {name}")),
                    Item::Prov { name, .. } => println!("{}", tf!("  приложение (подготовлено)  {name}", "  app (provisioned)  {name}", ja: "  アプリ (プロビジョニング済み)  {name}", pt: "  app (provisionado) {name}", zh: "  应用（预置）      {name}", es: "  app (en imagen)    {name}", de: "  App (bereitgestellt)  {name}", fr: "  application (préinstallée)  {name}", tr: "  uygulama (ön yüklü)   {name}", tw: "  應用程式（預載）    {name}", uk: "  програма (підготовлено)  {name}")),
                }
            }
            println!("{}", tf!("  найдено записей приложений: {}", "  {} app entries found", ja: "  アプリのエントリが {} 件見つかりました", pt: "  {} entradas de aplicativos encontradas", zh: "  找到 {} 个应用条目", es: "  {} entradas de aplicaciones encontradas", de: "  {} App-Einträge gefunden", fr: "  {} entrées d’applications trouvées", tr: "  {} uygulama girdisi bulundu", tw: "  找到 {} 個應用程式項目", uk: "  знайдено записів програм: {}", items.len()));
        }
        Err(e) => println!("  {e}"),
    }
    for t in TELEMETRY_TASKS.iter().filter(|t| task_exists(t)) {
        println!("{}", tf!("  задача             {t}", "  task               {t}", ja: "  タスク             {t}", pt: "  tarefa             {t}", zh: "  任务               {t}", es: "  tarea              {t}", de: "  Aufgabe               {t}", fr: "  tâche              {t}", tr: "  görev                 {t}", tw: "  排程工作            {t}", uk: "  завдання           {t}"));
    }
    if od {
        println!("{}", tf!("  OneDrive           {}", "  OneDrive           {}", ja: "  OneDrive           {}", pt: "  OneDrive           {}", zh: "  OneDrive           {}", es: "  OneDrive           {}", de: "  OneDrive              {}", tr: "  OneDrive             {}", tw: "  OneDrive            {}", uk: "  OneDrive           {}", onedrive_setup().map_or(t!("не найден", "not present", ja: "見つかりません", pt: "não encontrado", zh: "未安装", es: "no existe", de: "nicht vorhanden", fr: "absent", tr: "mevcut değil", tw: "未安裝", uk: "не знайдено").to_string(), |p| p.display().to_string())));
    }
    if edge {
        println!("{}", tf!("  Edge               {}", "  Edge               {}", ja: "  Edge               {}", pt: "  Edge               {}", zh: "  Edge               {}", es: "  Edge               {}", de: "  Edge                  {}", tr: "  Edge                 {}", tw: "  Edge                {}", uk: "  Edge               {}", edge_setup().map_or(t!("не найден", "not present", ja: "見つかりません", pt: "não encontrado", zh: "未安装", es: "no existe", de: "nicht vorhanden", fr: "absent", tr: "mevcut değil", tw: "未安裝", uk: "не знайдено").to_string(), |p| p.display().to_string())));
    }
}

/// What a run before this one has left, None = nothing.
fn unfinished(removed: &str) -> Option<Left> {
    if let Some(left) = Left::load() {
        if left.tries < left::TRIES {
            return Some(Left { tries: left.tries + 1, ..left });
        }
        Left { names: vec![], ..left }.save();
        return None;
    }
    left::cut_off(removed, TELEMETRY_TASKS, TELEMETRY_TASKS.iter().any(|t| task_exists(t))).then(|| Left::all(1))
}

/// Two runs at once (the installer's window and the hourly task) would wait for each other. Goes with the process.
fn only_one() -> Option<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    fs::OpenOptions::new().create(true).write(true).truncate(true).share_mode(0).open(left::file("running.lock")?).ok()
}

fn apply(od: bool, edge: bool, progress: bool, resume: bool) -> Result<(), String> {
    let lock = only_one();
    if resume && lock.is_none() {
        return Ok(()); // the other one goes on
    }
    let dir = PathBuf::from(env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into())).join("winy-purge");
    fs::create_dir_all(&dir).map_err(|e| tf!("{0}: {1} (нужны права администратора)", "{0}: {1} (run as admin)", ja: "{0}: {1} (管理者として実行してください)", pt: "{0}: {1} (execute como admin)", zh: "{0}: {1}（请以管理员身份运行）", es: "{0}: {1} (ejecuta como administrador)", de: "{0}: {1} (als Administrator ausführen)", fr: "{0} : {1} (exécutez en tant qu’administrateur)", tr: "{0}: {1} (yönetici olarak aç)", tw: "{0}: {1}（請以系統管理員身分執行）", uk: "{0}: {1} (потрібні права адміністратора)", dir.display(), e))?;
    let removed = fs::read_to_string(dir.join("removed.txt")).unwrap_or_default();
    let mut rest = if resume {
        let Some(rest) = unfinished(&removed) else { return Ok(()) };
        rest
    } else {
        Left::all(1)
    };
    rest.save(); // before Windows is asked for the list: that can hang as well
    let mut log = fs::OpenOptions::new().create(true).append(true).open(dir.join("removed.txt")).map_err(|e| e.to_string())?;
    let mut failed: Vec<String> = vec![]; // wanted gone, still there
    let mut did = |what: String, ok: bool| {
        println!("{}  {what}", if ok { t!("удалено", "removed", ja: "削除しました", pt: "removido", zh: "已移除", es: "quitado", de: "entfernt", fr: "supprimé", tr: "kaldırıldı", tw: "已移除", uk: "видалено") } else { t!("ОШИБКА ", "FAILED ", ja: "失敗   ", pt: "FALHOU ", zh: "失败   ", es: "FALLÓ", de: "FEHLER ", fr: "ÉCHEC ", tr: "BAŞARISIZ ", tw: "失敗   ", uk: "ПОМИЛКА ") });
        if ok {
            let _ = writeln!(log, "{what}");
        } else {
            failed.push(what);
        }
    };
    if progress && !resume {
        limited::listen();
    }
    let no_list = resume && rest.is_all(); // the log is all there is: what it names is done
    let items: Vec<Item> = found()?.into_iter().filter(|i| {
        rest.wants(&i.key()) && !(no_list && matches!(i, Item::Appx { name, .. } if left::logged(&removed, name)))
    }).collect();
    rest.names = items.iter().map(Item::key).collect();
    rest.save();
    let mut late = 0;
    for (k, i) in items.iter().enumerate() {
        if limited::stopped() {
            rest.names.clear(); // the person's own decision: not tried again
            println!("{}", t!("Остановлено: остальные приложения остаются.", "Stopped: the other apps stay.", ja: "停止しました: 残りのアプリはそのまま残ります。", pt: "Parado: os outros apps ficam.", zh: "已停止：其余应用将保留。", es: "Detenido: las demás aplicaciones se quedan.", de: "Angehalten: Die übrigen Apps bleiben.", fr: "Arrêté : les autres applications restent.", tr: "Durduruldu: diğer uygulamalar kalıyor.", tw: "已停止：其餘應用程式會保留。", uk: "Зупинено: решта програм залишається."));
            break;
        }
        if late == GIVE_UP {
            println!("{}", t!("Служба приложений Windows не отвечает: остальные приложения остаются.", "The app service of Windows does not answer: the other apps stay.", ja: "Windows のアプリ サービスが応答しません: 残りのアプリはそのまま残ります。", pt: "O serviço de apps do Windows não responde: os outros apps ficam.", zh: "Windows 应用服务没有响应：其余应用将保留。", es: "El servicio de aplicaciones de Windows no responde: las demás aplicaciones se quedan.", de: "Der App-Dienst von Windows antwortet nicht: Die übrigen Apps bleiben.", fr: "Le service d’applications de Windows ne répond pas : les autres applications restent.", tr: "Windows uygulama hizmeti yanıt vermiyor: diğer uygulamalar kalıyor.", tw: "Windows 應用程式服務沒有回應：其餘應用程式會保留。", uk: "Служба програм Windows не відповідає: решта програм залишається."));
            break;
        }
        let (name, what) = match i {
            Item::Appx { name, .. } => (name, tf!("приложение {name}", "app {name}", ja: "アプリ {name}", pt: "app {name}", zh: "应用 {name}", es: "aplicación {name}", de: "App {name}", fr: "application {name}", tr: "uygulama {name}", tw: "應用程式 {name}", uk: "програма {name}")),
            Item::Prov { name, .. } => (name, tf!("подготовлено {name}", "provisioned {name}", ja: "プロビジョニング {name}", pt: "provisionado {name}", zh: "预置应用 {name}", es: "en imagen {name}", de: "bereitgestellt {name}", fr: "application préinstallée {name}", tr: "ön yüklü {name}", tw: "預載應用程式 {name}", uk: "підготовлено {name}")),
        };
        println!("{} {}/{} {name}", if progress { "@step" } else { ">" }, k + 1, items.len());
        let end = remove(i);
        if matches!(end, End::Done(true, _)) || end == End::Skipped {
            rest.names.retain(|n| *n != i.key());
            rest.save();
        }
        match end {
            End::Done(ok, why) => {
                late = 0;
                if !ok {
                    println!("  {}", why.lines().next().unwrap_or_default().trim());
                }
                did(what, ok);
            }
            End::Late => {
                late += 1;
                println!("{}", tf!("  Windows не ответила за {} мин: пропускаем", "  no answer from Windows in {} min: skipped", ja: "  Windows から {} 分間応答がないためスキップします", pt: "  o Windows não respondeu em {} min: pulado", zh: "  Windows 在 {} 分钟内没有响应：已跳过", es: "  Windows no respondió en {} min: se omite", de: "  keine Antwort von Windows in {} Min.: übersprungen", fr: "  pas de réponse de Windows en {} min : ignorée", tr: "  Windows {} dakika içinde yanıt vermedi: atlandı", tw: "  Windows 在 {} 分鐘內沒有回應：已略過", uk: "  Windows не відповіла за {} хв: пропускаємо", APP_TIME.as_secs() / 60));
                did(what, false);
            }
            End::Skipped => println!("{}  {what}", t!("пропущено", "skipped", ja: "スキップしました", pt: "pulado", zh: "已跳过", es: "omitido", de: "übersprungen", fr: "ignoré", tr: "atlandı", tw: "已略過", uk: "пропущено")),
        }
    }
    for t in TELEMETRY_TASKS.iter().filter(|t| !limited::stopped() && task_exists(t)) {
        did(tf!("задача {t}", "task {t}", ja: "タスク {t}", pt: "tarefa {t}", zh: "任务 {t}", es: "tarea {t}", de: "Aufgabe {t}", fr: "tâche {t}", tr: "görev {t}", tw: "排程工作 {t}", uk: "завдання {t}"), run("schtasks.exe", &["/Delete", "/TN", t, "/F"]).0);
    }
    if od {
        let _ = run("taskkill", &["/f", "/im", "OneDrive.exe"]);
        match onedrive_setup() {
            Some(p) => did("OneDrive".into(), run(&p.display().to_string(), &["/uninstall"]).0),
            None => println!("{}", t!("пропуск  OneDrive: не найден", "skip     OneDrive: not present", ja: "スキップ OneDrive: 見つかりません", pt: "pular    OneDrive: não encontrado", zh: "跳过     OneDrive：未安装", es: "omite    OneDrive: no existe", de: "überspr. OneDrive: nicht vorhanden", fr: "ignoré     OneDrive : absent", tr: "atla     OneDrive: mevcut değil", tw: "略過     OneDrive：未安裝", uk: "пропуск  OneDrive: не знайдено")),
        }
    }
    if edge {
        match edge_setup() {
            // Windows only lets Edge go outside the EU when this value exists
            Some(p) => {
                let _ = run("reg", &["add", r"HKLM\SOFTWARE\Microsoft\EdgeUpdateDev", "/v", "AllowUninstall", "/t", "REG_SZ", "/d", "", "/f"]);
                did(t!("Edge (по возможности, Windows может отказать)", "Edge (best effort, Windows may refuse)", ja: "Edge (可能な範囲で。Windows が拒否することがあります)", pt: "Edge (melhor esforço, o Windows pode recusar)", zh: "Edge（尽力而为，Windows 可能会拒绝）", es: "Edge (con lo que se pueda, Windows puede negarse)", de: "Edge (nach Möglichkeit, Windows kann es verweigern)", fr: "Edge (dans la mesure du possible, Windows peut refuser)", tr: "Edge (mümkünse kaldırılır, Windows reddedebilir)", tw: "Edge（盡力嘗試，Windows 可能會拒絕）", uk: "Edge (за можливості, Windows може відмовити)").into(), run(&p.display().to_string(), &["--uninstall", "--system-level", "--verbose-logging", "--force-uninstall"]).0)
            }
            None => println!("{}", t!("пропуск  Edge: не найден", "skip     Edge: not present", ja: "スキップ Edge: 見つかりません", pt: "pular    Edge: não encontrado", zh: "跳过     Edge：未安装", es: "omite    Edge: no existe", de: "überspr. Edge: nicht vorhanden", fr: "ignoré     Edge : absent", tr: "atla     Edge: mevcut değil", tw: "略過     Edge：未安裝", uk: "пропуск  Edge: не знайдено")),
        }
    }
    println!("{}", tf!("\nОтменить это нельзя. Журнал удалённого: {}", "\nThis cannot be undone. A log of what was removed: {}", ja: "\nこの操作は元に戻せません。削除したもののログ: {}", pt: "\nIsto não pode ser desfeito. Registro do que foi removido: {}", zh: "\n此操作无法撤销。已移除内容的日志：{}", es: "\nEsto no se puede deshacer. Registro de lo que se quitó: {}", de: "\nDas lässt sich nicht rückgängig machen. Protokoll der entfernten Elemente: {}", fr: "\nCette opération est irréversible. Journal des éléments supprimés : {}", tr: "\nBu işlem geri alınamaz. Kaldırılanların günlüğü: {}", tw: "\n此操作無法復原。已移除項目的記錄檔：{}", uk: "\nСкасувати це не можна. Журнал видаленого: {}", dir.join("removed.txt").display()));
    if limited::stopped() {
        rest.names.clear();
    }
    rest.save();
    if resume {
        let names: Vec<&str> = rest.names.iter().filter_map(|n| n.split_once('|')).map(|n| n.1).collect();
        println!("@left {}", names.join(", "));
    } else if !rest.names.is_empty() {
        println!("{}", t!("Winy сама попробует удалить остальное ещё раз в фоне.", "Winy tries to remove the rest again by itself, in the background.", ja: "残りは Winy がバックグラウンドで自動的に再試行します。", pt: "A Winy tenta remover o restante de novo sozinha, em segundo plano.", zh: "其余的 Winy 会在后台自动重试删除。", es: "Winy volverá a intentar quitar el resto por sí solo, en segundo plano.", de: "Winy versucht im Hintergrund selbst, den Rest zu entfernen.", fr: "Winy réessaiera seul de supprimer le reste, en arrière-plan.", tr: "Winy kalanları arka planda kendisi yeniden kaldırmayı dener.", tw: "其餘的 Winy 會在背景自動重試移除。", uk: "Winy сама спробує видалити решту ще раз у фоні.", ko: "나머지는 Winy가 백그라운드에서 자동으로 다시 제거합니다."));
    }
    if failed.is_empty() { Ok(()) } else { Err(tf!("не удалено: {}. Перезагрузите компьютер, прежде чем пробовать снова.", "not removed: {}. Restart the PC before trying again.", ja: "削除できませんでした: {}。もう一度試す前に PC を再起動してください。", pt: "não removido: {}. Reinicie o PC antes de tentar de novo.", zh: "未移除：{}。请先重启电脑再重试。", es: "no se quitó: {}. Reinicia el PC antes de volver a intentarlo.", de: "nicht entfernt: {}. Starten Sie den PC neu, bevor Sie es erneut versuchen.", fr: "non supprimé : {}. Redémarrez le PC avant de réessayer.", tr: "kaldırılamadı: {}. Yeniden denemeden önce bilgisayarı yeniden başlatın.", tw: "未移除：{}。請先重新啟動電腦再重試。", uk: "не видалено: {}. Перезавантажте комп’ютер, перш ніж пробувати знову.", failed.join(", "))) }
}

fn main() {
    winy_common::utf8_console();
    let a: Vec<String> = winy_common::launch::args().skip(1).collect();
    let has = |f: &str| a.iter().any(|x| x == f);
    let r = if has("--ask") {
        plan(has("--onedrive"), has("--edge"));
        print!("{}", t!("
Это УДАЛИТ эти приложения НАВСЕГДА, отмены нет. Введите YES, чтобы продолжить: ", "
This REMOVES the apps above FOR GOOD, there is no undo. Type YES to continue: ", ja: "
上記のアプリを完全に削除します。元に戻せません。続けるには YES と入力してください: ", pt: "
Isto REMOVE os aplicativos acima DEFINITIVAMENTE, não há como desfazer. Digite YES para continuar: ", zh: "
这将永久删除上面的应用，无法撤销。输入 YES 继续: ", es: "
Esto QUITARÁ las aplicaciones anteriores PARA SIEMPRE; no se puede deshacer. Escribe YES para continuar: ", tw: "
這將永久移除上述應用程式，且無法復原。請輸入 YES 以繼續: ", uk: "
Це НАЗАВЖДИ ВИДАЛИТЬ зазначені вище програми, скасувати дію неможливо. Введіть YES, щоб продовжити: "));
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        let _ = std::io::stdin().read_line(&mut line);
        let r = if line.trim() == "YES" { apply(has("--onedrive"), has("--edge"), has("--progress"), false) } else { println!("{}", t!("Ничего не удалено.", "Nothing removed.", ja: "何も削除されませんでした。", pt: "Nada foi removido.", zh: "未移除任何内容。", es: "No se quitó nada.", de: "Nichts entfernt.", fr: "Aucun élément supprimé.", tr: "Hiçbir şey kaldırılmadı.", tw: "未移除任何項目。", uk: "Нічого не видалено.")); Ok(()) };
        println!("{}", t!("
Нажмите Enter, чтобы закрыть.", "
Press Enter to close.", ja: "
Enter キーを押すと閉じます。", pt: "
Pressione Enter para fechar.", zh: "
按 Enter 关闭。", es: "
Pulsa Enter para cerrar.", tw: "
請按 Enter 鍵關閉。", uk: "
Натисніть Enter, щоб закрити."));
        let _ = std::io::stdin().read_line(&mut line);
        r
    } else if has("--resume") {
        apply(false, false, true, true)
    } else if has("--apply") {
        apply(has("--onedrive"), has("--edge"), has("--progress"), false)
    } else {
        plan(has("--onedrive"), has("--edge"));
        Ok(())
    };
    if let Err(e) = r {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_goes_and_the_system_stays() {
        for n in ["Microsoft.BingNews", "Clipchamp.Clipchamp", "Microsoft.ZuneMusic", "MicrosoftTeams", "king.com.CandyCrushSaga", "Microsoft.Windows.DevHome", "MicrosoftWindows.Client.WebExperience", "5319275A.Facebook"] {
            assert!(is_junk(n), "{n}");
        }
        for n in ["Microsoft.WindowsStore", "windows.immersivecontrolpanel", "Microsoft.Windows.ShellExperienceHost", "Microsoft.Windows.StartMenuExperienceHost", "Microsoft.WindowsCalculator", "Microsoft.XboxIdentityProvider", "MicrosoftWindows.Client.CBS", "Microsoft.VCLibs.140.00", "Microsoft.Windows.Photos"] {
            assert!(!is_junk(n), "{n}");
        }
    }

    #[test]
    fn parses_listing_and_skips_nonremovable_and_quotes() {
        let out = "appx|Microsoft.BingNews_1_x64__8wekyb|Microsoft.BingNews|False\nappx|Microsoft.ZuneMusic_1|Microsoft.ZuneMusic|True\nprov|Clipchamp.Clipchamp_1|Clipchamp.Clipchamp\nprov|X'Y|Microsoft.BingNews\nappx|a|Microsoft.WindowsStore|False\n";
        assert_eq!(parse(out).len(), 2);
    }
}
