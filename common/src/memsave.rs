//! "Save memory" on the task manager's Speed page: when memory runs short, programs in the background get a low memory
//! priority, so Windows takes their pages first and the program in front stays quick. Nothing is closed and no memory is
//! emptied by force (see mem.rs for why). topbar runs `auto_loop` on a thread.
use crate::eco::{KEEP, open, processes, times};
use std::{collections::HashMap, path::PathBuf, thread, time::Duration};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::{
        RemoteDesktop::ProcessIdToSessionId,
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
        Threading::*,
    },
    UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
};

const TICK: Duration = Duration::from_secs(10);

/// The switch is debloat's "memory" group: its undo file exists while it is on.
fn on() -> bool {
    PathBuf::from(crate::launch::program_data_dir()).join(r"winy-debloat\undo-memory.txt").is_file()
}

/// Percent of the memory in use.
fn load() -> u32 {
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    unsafe { GlobalMemoryStatusEx(&mut m) };
    m.dwMemoryLoad
}

/// Starts at 75% and ends below 65%, so that it does not flip back and forth.
fn short_of_memory(load: u32, before: bool) -> bool {
    load >= if before { 65 } else { 75 }
}

fn priority(h: HANDLE) -> Option<u32> {
    let mut i = MEMORY_PRIORITY_INFORMATION { MemoryPriority: 0 };
    let ok = unsafe { GetProcessInformation(h, ProcessMemoryPriority, (&mut i as *mut MEMORY_PRIORITY_INFORMATION).cast(), size_of::<MEMORY_PRIORITY_INFORMATION>() as u32) };
    (ok != 0).then_some(i.MemoryPriority)
}

fn set_priority(h: HANDLE, value: u32) -> bool {
    let i = MEMORY_PRIORITY_INFORMATION { MemoryPriority: value };
    unsafe { SetProcessInformation(h, ProcessMemoryPriority, (&i as *const MEMORY_PRIORITY_INFORMATION).cast(), size_of::<MEMORY_PRIORITY_INFORMATION>() as u32) != 0 }
}

/// Session 0 holds the services: they are left alone.
fn of_a_user(pid: u32) -> bool {
    let mut session = 0;
    unsafe { ProcessIdToSessionId(pid, &mut session) != 0 && session != 0 }
}

/// pid -> (creation time, so a reused pid is left alone; the priority it had)
type Changed = HashMap<u32, (u64, u32)>;

fn restore(pid: u32, (born, was): (u64, u32)) {
    if let Some(h) = open(pid) {
        if unsafe { times(h) }.is_some_and(|t| t.0 == born) {
            set_priority(h, was);
        }
        unsafe { CloseHandle(h) };
    }
}

fn front() -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
    pid
}

/// Endless loop for topbar: one file check per tick while the switch is off.
pub fn auto_loop() {
    let mut changed = Changed::new();
    let mut short = false;
    loop {
        thread::sleep(TICK);
        short = on() && short_of_memory(load(), short);
        if !short {
            changed.drain().for_each(|(p, c)| restore(p, c));
            continue;
        }
        let (me, fg, procs) = (std::process::id(), front(), processes());
        let name = procs.iter().find(|p| p.0 == fg).map(|p| p.1.clone()).unwrap_or_default();
        changed.retain(|p, _| procs.iter().any(|x| x.0 == *p));
        for (pid, exe) in procs {
            // by name: a browser in front is many processes
            if exe == name || pid == fg {
                if let Some(c) = changed.remove(&pid) {
                    restore(pid, c);
                }
                continue;
            }
            if pid <= 4 || pid == me || changed.contains_key(&pid) || KEEP.contains(&exe.as_str()) || !of_a_user(pid) {
                continue;
            }
            let Some(h) = open(pid) else { continue };
            if let (Some((born, _)), Some(was)) = (unsafe { times(h) }, priority(h)) {
                // a program that lowered itself (a sleeping browser tab) stays as it is
                if was > MEMORY_PRIORITY_LOW && set_priority(h, MEMORY_PRIORITY_LOW) {
                    changed.insert(pid, (born, was));
                }
            }
            unsafe { CloseHandle(h) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn does_not_flip_back_and_forth() {
        assert!(!short_of_memory(74, false) && short_of_memory(75, false));
        assert!(short_of_memory(65, true) && !short_of_memory(64, true));
    }

    #[test]
    fn a_priority_is_set_and_put_back() {
        let me = std::process::id();
        let h = open(me).unwrap();
        let (born, was) = (unsafe { times(h) }.unwrap().0, priority(h).unwrap());
        assert!(set_priority(h, MEMORY_PRIORITY_LOW));
        assert_eq!(priority(h), Some(MEMORY_PRIORITY_LOW));
        restore(me, (born + 1, was)); // another program with a reused pid
        assert_eq!(priority(h), Some(MEMORY_PRIORITY_LOW));
        restore(me, (born, was));
        assert_eq!(priority(h), Some(was));
        unsafe { CloseHandle(h) };
    }
}
