//! One recording: a thread that carries sound from the microphone into the file until it is told to stop.
use super::{m4a::M4a, mic::{Failure, HZ, Mic}};
use crate::gui::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, atomic::{AtomicBool, AtomicI64, Ordering::Relaxed}};
use std::time::Duration;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows_sys::Win32::System::Power::{ES_CONTINUOUS, ES_SYSTEM_REQUIRED, SetThreadExecutionState};
use winy_common::t;

pub(super) const WM_ENDED: u32 = WM_APP + 50; // the thread is done: `Session::end` tells how it went
/// How many bars of loudness are kept; one is a twentieth of a second.
pub(super) const BARS: usize = 96;

#[derive(Default)]
struct Shared {
    stop: AtomicBool,
    pause: AtomicBool,
    over: AtomicBool,
    frames: AtomicI64,
    loud: Mutex<Vec<u8>>, // 0..=100, the newest last
}

pub(super) struct Session {
    shared: Arc<Shared>,
    thread: std::thread::JoinHandle<Result<(), Failure>>,
}

pub(super) fn in_com<T>(f: impl FnOnce() -> T) -> T {
    unsafe {
        let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let out = f();
        if com {
            CoUninitialize();
        }
        out
    }
}

impl Session {
    pub(super) fn start(h: HWND, path: PathBuf) -> Session {
        let shared = Arc::new(Shared::default());
        let (mine, to) = (shared.clone(), h as isize);
        let thread = std::thread::spawn(move || {
            unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) }; // no sleep in the middle of it; ends with the thread
            let done = in_com(|| record(&mine, &path));
            if mine.frames.load(Relaxed) == 0 {
                let _ = std::fs::remove_file(&path); // ours, and nothing in it
            }
            mine.over.store(true, Relaxed);
            unsafe { PostMessageW(to as HWND, WM_ENDED, 0, 0) };
            done
        });
        Session { shared, thread }
    }

    pub(super) fn seconds(&self) -> i64 {
        self.shared.frames.load(Relaxed) / HZ
    }

    pub(super) fn loud(&self) -> Vec<u8> {
        self.shared.loud.lock().unwrap().clone()
    }

    pub(super) fn paused(&self) -> bool {
        self.shared.pause.load(Relaxed)
    }

    pub(super) fn toggle_pause(&self) {
        self.shared.pause.fetch_xor(true, Relaxed);
    }

    /// The thread has nothing more to do.
    pub(super) fn over(&self) -> bool {
        self.shared.over.load(Relaxed)
    }

    /// Waits until the file is complete.
    pub(super) fn end(self) -> Result<(), Failure> {
        self.shared.stop.store(true, Relaxed);
        self.thread.join().unwrap_or_else(|_| Err(Failure::Other(String::new())))
    }
}

fn record(s: &Shared, path: &std::path::Path) -> Result<(), Failure> {
    let other = |e: windows::core::Error| Failure::Other(e.message());
    let mic = Mic::open()?;
    let no_encoder = || Failure::Other(t!("В этой Windows нет Media Foundation", "This Windows has no Media Foundation", ja: "この Windows には Media Foundation がありません", pt: "Este Windows não tem o Media Foundation", zh: "此 Windows 没有 Media Foundation", es: "Este Windows no tiene Media Foundation", de: "Dieses Windows hat kein Media Foundation", fr: "Ce Windows n’a pas Media Foundation", tr: "Bu Windows’ta Media Foundation yok", tw: "此 Windows 沒有 Media Foundation", ko: "이 Windows에는 Media Foundation이 없습니다", uk: "У цій Windows немає Media Foundation").into());
    let mut out = M4a::create(path).ok_or_else(no_encoder)?.map_err(other)?;
    let mut heard = Vec::new();
    let mut end = Ok(());
    while end.is_ok() {
        let last = s.stop.load(Relaxed);
        let there = mic.read(&mut heard);
        if !s.pause.load(Relaxed) {
            end = out.write(&heard).map_err(other);
            s.frames.store(out.frames, Relaxed);
            note(&mut s.loud.lock().unwrap(), &heard);
        }
        heard.clear();
        if last {
            break;
        }
        if !there {
            end = Err(Failure::NoMicrophone); // unplugged: what was heard so far is kept
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let closed = out.finish().map_err(other);
    end.and(closed)
}

fn note(loud: &mut Vec<u8>, pcm: &[i16]) {
    if !pcm.is_empty() {
        loud.push(loudness(pcm));
        let old = loud.len().saturating_sub(BARS);
        loud.drain(..old);
    }
}

/// The highest point on a scale of ears: 60 dB below full is 0.
fn loudness(pcm: &[i16]) -> u8 {
    let top = pcm.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0) as f32 / 32768.0;
    if top == 0.0 { 0 } else { ((20.0 * top.log10() + 60.0) / 0.6).round().clamp(0.0, 100.0) as u8 }
}

#[cfg(test)]
#[test]
fn loudness_and_its_history() {
    assert_eq!((loudness(&[0, 0]), loudness(&[i16::MIN]), loudness(&[1])), (0, 100, 0));
    assert!((70..95).contains(&loudness(&[5, -8000])));
    let mut v = vec![1; BARS];
    note(&mut v, &[]);
    note(&mut v, &[i16::MAX]);
    assert!(v.len() == BARS && v[BARS - 1] >= 99);
}
