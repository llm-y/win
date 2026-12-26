//! Scheduled tasks, asked from the Task Scheduler itself (its files are for administrators), and shortcuts.
use super::{Entry, Source, sources::{entry, file_of}};
use crate::{reg, sensors::{DAY, stamp}};
use windows::Win32::{
    Foundation::VARIANT_TRUE,
    System::{
        Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, IPersistFile, STGM_READ},
        TaskScheduler::{IRegisteredTask, ITaskFolder, ITaskService, TASK_ENUM_HIDDEN, TaskScheduler},
        Variant::VARIANT,
    },
    UI::Shell::{IShellLinkW, ShellLink},
};
use windows_core::{BSTR, HSTRING, Interface};

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

/// The texts of all elements `<tag ..>`.
fn tags<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    let (mut out, mut rest) = (vec![], xml);
    while let Some(i) = rest.find(&open) {
        rest = &rest[i + open.len()..];
        if !rest.starts_with(|c: char| c == '>' || c.is_whitespace()) {
            continue; // <ExecX>, <Exec/>
        }
        let Some((head, body)) = rest.split_once('>') else { break };
        rest = body;
        if !head.ends_with('/') {
            let Some((text, after)) = body.split_once(&close) else { break };
            out.push(text);
            rest = after;
        }
    }
    out
}

#[derive(Debug, PartialEq)]
enum Action {
    Run(String),
    /// A COM class, by its id.
    Class(String),
}

/// What a task does and whether it starts with the PC or a sign-in; None: nothing starts it by itself.
fn parse(xml: &str) -> Option<(Vec<Action>, bool)> {
    let triggers = *tags(xml, "Triggers").first()?;
    if !triggers.contains('<') {
        return None;
    }
    let at_start = triggers.contains("<LogonTrigger") || triggers.contains("<BootTrigger");
    let text = |x: &str, t: &str| tags(x, t).first().map(|s| unescape(s.trim())).filter(|s| !s.is_empty());
    let mut out: Vec<Action> = tags(xml, "Exec")
        .into_iter()
        .filter_map(|x| {
            let c = text(x, "Command")?;
            let c = if c.contains(' ') && !c.starts_with('"') { format!("\"{c}\"") } else { c };
            Some(Action::Run(text(x, "Arguments").map_or(c.clone(), |a| format!("{c} {a}"))))
        })
        .collect();
    out.extend(tags(xml, "ComHandler").into_iter().filter_map(|x| text(x, "ClassId")).map(Action::Class));
    (!out.is_empty()).then_some((out, at_start))
}

/// A Task Scheduler date (days since 1899-12-30, local time); before 2000 it means never.
fn date(d: f64) -> String {
    if d < 36_526.0 || d > 2_000_000.0 { String::new() } else { stamp(((d + 109_205.0) * DAY as f64) as u64) }
}

fn class_file(id: &str) -> String {
    ["HKCU", "HKLM"]
        .into_iter()
        .flat_map(|root| ["InprocServer32", "LocalServer32"].map(|s| format!(r"{root}\Software\Classes\CLSID\{id}\{s}")))
        .find_map(|k| reg::get_text(&k, "").filter(|s| !s.is_empty()))
        .map_or(String::new(), |c| file_of(&c))
}

unsafe fn add(t: &IRegisteredTask, out: &mut Vec<Entry>) -> windows_core::Result<()> {
    unsafe {
        if t.Enabled()? != VARIANT_TRUE {
            return Ok(());
        }
        let Some((actions, at_start)) = parse(&t.Xml()?.to_string()) else { return Ok(()) };
        let (name, last) = (t.Path()?.to_string(), t.LastRunTime().map_or(String::new(), date));
        let source = if at_start { Source::Task } else { Source::Timed };
        for a in actions {
            out.push(match a {
                Action::Run(c) => Entry { last: last.clone(), ..entry(source, name.clone(), c) },
                Action::Class(id) => Entry { source, name: name.clone(), file: class_file(&id), command: id, last: last.clone() },
            });
        }
    }
    Ok(())
}

/// Every enabled task that something starts, hidden ones too; None when the Task Scheduler does not answer.
pub fn tasks() -> Option<Vec<Entry>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED); // already initialized on this thread (either model) is fine
        let s: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER).ok()?;
        let v = VARIANT::default();
        s.Connect(&v, &v, &v, &v).ok()?;
        let mut todo: Vec<ITaskFolder> = vec![s.GetFolder(&BSTR::from("\\")).ok()?];
        let mut out = vec![];
        while let Some(f) = todo.pop() {
            if let Ok(list) = f.GetTasks(TASK_ENUM_HIDDEN.0) {
                for i in 1..=list.Count().unwrap_or(0) {
                    if let Ok(t) = list.get_Item(&VARIANT::from(i)) {
                        let _ = add(&t, &mut out); // one that cannot be read is left out
                    }
                }
            }
            if let Ok(list) = f.GetFolders(0) {
                todo.extend((1..=list.Count().unwrap_or(0)).filter_map(|i| list.get_Item(&VARIANT::from(i)).ok()));
            }
        }
        Some(out)
    }
}

/// The command line behind a .lnk file.
pub(super) fn shortcut(path: &str) -> Option<String> {
    if !path.to_ascii_lowercase().ends_with(".lnk") {
        return None;
    }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(path), STGM_READ).ok()?;
        let (mut file, mut args) = ([0u16; 1024], [0u16; 1024]);
        l.GetPath(&mut file, std::ptr::null_mut(), 0).ok()?;
        let _ = l.GetArguments(&mut args);
        let text = |b: &[u16]| String::from_utf16_lossy(&b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())]);
        Some(text(&file)).filter(|f| !f.is_empty()).map(|f| format!("\"{f}\" {}", text(&args)).trim_end().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_task() {
        let xml = r#"<Task><Triggers><LogonTrigger><Enabled>true</Enabled></LogonTrigger></Triggers><Actions Context="Author"><Exec id="a"><Command>C:\Program Files\App\up.exe</Command><Arguments>/s &amp; /x</Arguments></Exec><Exec/><ComHandler><ClassId>{AB}</ClassId></ComHandler></Actions></Task>"#;
        let (actions, at_start) = parse(xml).unwrap();
        assert!(at_start);
        assert_eq!(actions, [Action::Run(r#""C:\Program Files\App\up.exe" /s & /x"#.into()), Action::Class("{AB}".into())]);
        assert!(!parse(&xml.replace("LogonTrigger", "CalendarTrigger")).unwrap().1, "at a time");
        assert_eq!(parse(&xml.replace("<LogonTrigger><Enabled>true</Enabled></LogonTrigger>", "")), None, "only by hand");
        assert_eq!(parse("<Task><Triggers /><Actions/></Task>"), None);
    }

    #[test]
    fn last_runs_read_as_dates() {
        assert_eq!(date(46_382.5), "2026-12-26 12:00");
        assert_eq!(date(0.0), "");
        assert_eq!(date(36_494.0), "", "Windows' way to say never");
    }
}
