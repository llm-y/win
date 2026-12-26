use super::*;
use super::super::wintools_links::{self, OLD_NOTEPAD, WT_LINKS};
use winy_common::assoc::{self, STORE_NOTEPAD_MENU, WT_REPLACES, WT_TYPES};

pub(crate) fn wt_dir() -> PathBuf {
    program_files().join("wintools")
}

fn ifeo(exe: &str) -> String {
    format!(r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\{exe}")
}

fn wt_redirected(key: &str) -> bool {
    reg_str(key, "Debugger").is_some_and(|d| d.to_lowercase().contains("wintools.exe"))
}

/// IFEO Debugger, as for Task Manager: the system files stay untouched. Another program's Debugger is left alone.
fn wt_redirect() -> Result<(), String> {
    let exe = format!("\"{}\"", wt_dir().join("wintools.exe").display());
    for name in WT_REPLACES {
        let key = ifeo(name);
        if reg_str(&key, "Debugger").is_some() && !wt_redirected(&key) {
            soft(name, Err(tf!("уже заменён другой программой, не трогаю", "already replaced by another program, left alone", es: "ya reemplazado por otro programa, se deja como está", tw: "已由其他程式取代，保持不變", uk: "уже замінено іншою програмою, не чіпаю")));
            continue;
        }
        // Windows 11 filters notepad.exe to its Store app, which skips the Debugger above
        if reg_dword(&key, "UseFilter") == Some(1) {
            run("reg", &["add", &key, "/v", "WinyUseFilter", "/t", "REG_DWORD", "/d", "1", "/f"])?;
            run("reg", &["add", &key, "/v", "UseFilter", "/t", "REG_DWORD", "/d", "0", "/f"])?;
        }
        run("reg", &["add", &key, "/v", "Debugger", "/t", "REG_SZ", "/d", &exe, "/f"])?;
    }
    Ok(())
}

fn wt_restore() -> Result<(), String> {
    for name in WT_REPLACES {
        let key = ifeo(name);
        if wt_redirected(&key) {
            run("reg", &["delete", &key, "/v", "Debugger", "/f"])?;
        }
        if reg_dword(&key, "WinyUseFilter") == Some(1) {
            run("reg", &["add", &key, "/v", "UseFilter", "/t", "REG_DWORD", "/d", "1", "/f"])?;
            run("reg", &["delete", &key, "/v", "WinyUseFilter", "/f"])?;
        }
    }
    Ok(())
}

/// Makes the shortcut of tool `i`, or takes away those of its `names` that are ours.
fn wt_link(i: usize, names: &[&str], remove: bool) {
    let (ru, en, tool) = WT_LINKS[i];
    let quote = |p: &Path| format!("'{}'", p.display().to_string().replace('\'', "''"));
    let preferred = start_lnk(i18n::tables::extra(en, t!(ru, en)));
    let names = names.iter().map(|n| quote(&start_lnk(n))).collect::<Vec<_>>().join(",");
    let script = format!("& {{\n{}\n}} {} '{tool}' {i} {} @({names}) ${remove}",
        include_str!("../wintools-link.ps1"), quote(&wt_dir().join("wintools.exe")), quote(&preferred));
    soft(en, run("powershell", &["-NoProfile", "-NonInteractive", "-Command", &script]));
}

fn wt_links(remove: bool) {
    if OLD_NOTEPAD.iter().any(|n| start_lnk(n).is_file()) {
        wt_link(0, &OLD_NOTEPAD, true);
    }
    for (i, (ru, en, _)) in WT_LINKS.into_iter().enumerate() {
        wt_link(i, &wintools_links::names(ru, en), remove);
    }
}

const GIVEN: &str = r"HKLM\SOFTWARE\Winy\wintools"; // value "Links"; the key goes with the uninstall

fn wt_links_given() {
    soft("Links", run("reg", &["add", GIVEN, "/v", "Links", "/d", &wintools_links::given(), "/f"]));
}

/// Shortcuts, then Windows' own programs are redirected to ours.
pub(crate) fn wt_install() -> Result<(), String> {
    tool_install("wintools.exe", &wt_dir(), None)?;
    wt_links(false);
    wt_links_given();
    soft("Open with", wt_open_with());
    soft("Edit in Winypad", wt_menu());
    wt_redirect()
}

/// "Open with" and Default apps entries; Windows lets only the user pick the default.
fn wt_open_with() -> Result<(), String> {
    let exe = wt_dir().join("wintools.exe").display().to_string();
    let add = |key: &str, name: Option<&str>, data: &str| {
        let mut a = vec!["add", key, "/d", data, "/f"];
        match name {
            Some(n) => a.extend(["/v", n]),
            None => a.push("/ve"),
        }
        run("reg", &a)
    };
    for (prog, app, tool, what, exts) in WT_TYPES {
        let what = i18n::tables::extra(what, what);
        add(&format!(r"HKLM\SOFTWARE\Classes\{prog}"), None, what)?;
        add(&format!(r"HKLM\SOFTWARE\Classes\{prog}\shell\open\command"), None, &format!("\"{exe}\" {tool} \"%1\""))?;
        let caps = format!(r"SOFTWARE\Winy\wintools\{tool}\Capabilities");
        add(&format!(r"HKLM\{caps}"), Some("ApplicationName"), i18n::tables::extra(app, app))?;
        add(&format!(r"HKLM\{caps}"), Some("ApplicationDescription"), what)?;
        for e in exts {
            add(&format!(r"HKLM\{caps}\FileAssociations"), Some(&format!(".{e}")), prog)?;
            add(&format!(r"HKLM\SOFTWARE\Classes\.{e}\OpenWithProgids"), Some(prog), "")?;
        }
        add(r"HKLM\SOFTWARE\RegisteredApplications", Some(app), &caps)?;
    }
    if reg_str(REGISTERED, OLD_APP).is_some() {
        run("reg", &["delete", REGISTERED, "/v", OLD_APP, "/f"])?;
    }
    Ok(())
}

const REGISTERED: &str = r"HKLM\SOFTWARE\RegisteredApplications";
const OLD_APP: &str = "Winy Notepad"; // the name of Winypad up to v0.8.25
const MENU: &str = r"HKLM\SOFTWARE\Classes\*\shell\WinyNotepad";
const BLOCKED: &str = r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked";
const OURS: &str = "WinyNotepad"; // the data of our value there: a block somebody else set stays when Winy goes

/// The right-click menu of a file: ours in, the one of the Store's Notepad out.
fn wt_menu() -> Result<(), String> {
    let exe = wt_dir().join("wintools.exe").display().to_string();
    let command = format!("\"{exe}\" notepad \"%1\"");
    run("reg", &["add", MENU, "/v", "MUIVerb", "/d", assoc::edit_label(), "/f"])?;
    run("reg", &["add", MENU, "/v", "Icon", "/d", &format!("{exe},0"), "/f"])?;
    run("reg", &["add", MENU, "/v", "MultiSelectModel", "/d", "Single", "/f"])?;
    run("reg", &["add", &format!(r"{MENU}\command"), "/ve", "/d", &command, "/f"])?;
    if reg_str(BLOCKED, STORE_NOTEPAD_MENU).is_none() {
        run("reg", &["add", BLOCKED, "/v", STORE_NOTEPAD_MENU, "/d", OURS, "/f"])?;
    }
    Ok(())
}

/// The updater changes programs only: an install from before Winypad had its name and its place in the menu gets both here,
/// and a tool that came later (Winy PDF, the clock) its shortcut, once.
pub(crate) fn wt_update() {
    if !wt_dir().join("wintools.exe").is_file() {
        return;
    }
    soft("Edit in Winypad", wt_menu());
    let given = reg_str(GIVEN, "Links");
    let late = wintools_links::not_given(given.as_deref());
    let new: Vec<&str> = WT_TYPES.iter().filter(|t| reg_str(REGISTERED, t.1).is_none()).map(|t| t.2).collect();
    if !new.is_empty() || reg_str(REGISTERED, OLD_APP).is_some() {
        soft("Open with", wt_open_with());
    }
    for (i, (ru, en, _)) in WT_LINKS.into_iter().enumerate().filter(|(_, l)| new.contains(&l.2) || late.contains(&l.2)) {
        wt_link(i, &wintools_links::names(ru, en), false);
    }
    if !late.is_empty() {
        wt_links_given();
    }
    if OLD_NOTEPAD.iter().any(|n| start_lnk(n).is_file()) {
        wt_links(false);
    }
}

fn wt_menu_remove() {
    let _ = run("reg", &["delete", MENU, "/f"]);
    if reg_str(BLOCKED, STORE_NOTEPAD_MENU).as_deref() == Some(OURS) {
        let _ = run("reg", &["delete", BLOCKED, "/v", STORE_NOTEPAD_MENU, "/f"]);
    }
}

fn wt_open_without() {
    for (prog, app, _, _, exts) in WT_TYPES {
        for e in exts {
            let _ = run("reg", &["delete", &format!(r"HKLM\SOFTWARE\Classes\.{e}\OpenWithProgids"), "/v", prog, "/f"]);
        }
        let _ = run("reg", &["delete", r"HKLM\SOFTWARE\RegisteredApplications", "/v", app, "/f"]);
        let _ = run("reg", &["delete", &format!(r"HKLM\SOFTWARE\Classes\{prog}"), "/f"]);
    }
    let _ = run("reg", &["delete", REGISTERED, "/v", OLD_APP, "/f"]);
    let _ = run("reg", &["delete", r"HKLM\SOFTWARE\Winy\wintools", "/f"]);
}

pub(crate) fn wt_uninstall() -> Result<(), String> {
    wt_restore()?; // first: with the exe gone, Notepad and the rest would not start at all
    wt_links(true);
    wt_open_without();
    wt_menu_remove();
    tool_remove("wintools.exe", &wt_dir(), None);
    Ok(())
}
