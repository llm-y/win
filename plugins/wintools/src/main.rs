#![windows_subsystem = "windows"]
// wintools <notepad|calc|regedit|events|devices|disks|player|pdf|clock|recorder|notify> [args]
// Small replacements of the Windows accessories, one exe. Nothing of Windows is replaced or hooked.
mod anim;
mod calc;
mod clock;
mod devices;
mod draw;
mod disks;
mod events;
mod gui;
mod notepad;
mod notify;
mod pdf;
mod player;
mod recorder;
mod redirect;
mod regedit;
mod regperm;
mod regsearch;
mod sci;
mod sheet;
mod theme;

/// Order = icon resource ids 1.. in app.rc.
const TOOLS: [&str; 11] = ["notepad", "calc", "regedit", "events", "devices", "disks", "player", "notify", "pdf", "clock", "recorder"];

fn main() {
    let mut args = std::env::args_os().skip(1);
    let tool = args.next().and_then(|a| a.into_string().ok()).unwrap_or_default();
    let rest: Vec<std::ffi::OsString> = args.collect();
    let mut file = rest.first().map(std::path::PathBuf::from);
    // started by Windows in place of one of its own programs (IFEO): the first argument is that program
    let tool = if tool.to_lowercase().ends_with(".exe") {
        let args: Vec<String> = rest.iter().map(|a| a.to_string_lossy().into_owned()).collect();
        match redirect::route(&tool, &args) {
            redirect::To::Tool(t, f) => {
                file = f.map(Into::into);
                t.to_string()
            }
            redirect::To::Windows => return redirect::pass_through(&tool),
            redirect::To::Exit => return,
        }
    } else {
        tool
    };
    if let Some(i) = TOOLS.iter().position(|&t| t == tool) {
        gui::ICON.store(i + 1, std::sync::atomic::Ordering::Relaxed);
        // separate taskbar buttons, each with its own icon
        unsafe { windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(gui::w(&format!("Winy.{tool}")).as_ptr()) };
    }
    match tool.as_str() {
        "notepad" => notepad::run(file),
        "calc" => calc::run(),
        "clock" => clock::run(&rest),
        "recorder" => recorder::run(),
        "regedit" => regedit::run(),
        "events" => events::run(),
        "devices" => devices::run(),
        "disks" => disks::run(),
        "player" => player::run(file),
        "pdf" => pdf::run(file),
        "notify" => notify::run(&rest.iter().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>()),
        _ => gui::info(std::ptr::null_mut(), winy_common::t!("wintools notepad | calc | regedit | events | devices | disks | player | pdf | clock | recorder | notify <title> <text>", "wintools notepad | calc | regedit | events | devices | disks | player | pdf | clock | recorder | notify <title> <text>", tw: "用法：wintools notepad | calc | regedit | events | devices | disks | player | pdf | clock | recorder | notify <標題> <內容>", uk: "wintools notepad | calc | regedit | events | devices | disks | player | pdf | clock | recorder | notify <заголовок> <текст>", es: "wintools notepad | calc | regedit | events | devices | disks | player | pdf | clock | recorder | notify <título> <texto>")),
    }
}
