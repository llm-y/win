//! Winy Clock: alarms, a timer and a stopwatch. The list is `winy_common::alarm`; the bar, which runs anyway, watches it and starts
//! `wintools clock --ring <line>` (`ring.rs`), so nothing of the clock stays in memory once its window is closed.
mod parts;
mod ring;
mod state;
mod texts;
mod window;

use crate::gui::*;
use std::ffi::OsString;
use winy_common::{alarm, t};

pub fn run(args: &[OsString]) {
    let args: Vec<_> = args.iter().map(|a| a.to_string_lossy()).collect();
    if let [ring, line] = &args[..] {
        if ring == "--ring" {
            return alarm::Entry::parse(line).map_or((), |e| ring::run(&e));
        }
    }
    let h = window("wintools-clock", t!("Часы", "Clock", ja: "時計", pt: "Relógio", zh: "时钟", es: "Reloj", de: "Uhr", fr: "Horloge", tr: "Saat", tw: "時鐘", ko: "시계", uk: "Годинник"), 520, 600, window::proc, MAIN, 0);
    winy_common::caption::attach(h);
    crate::gui::run(h, &[]);
}
