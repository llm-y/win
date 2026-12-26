//! Winy Recorder: speech and sound from the microphone into an M4A file on this PC. No account, no cloud, nothing in the background.
mod files;
mod m4a;
mod mic;
mod parts;
mod session;
mod texts;
mod window;

use crate::gui::*;

pub fn run() {
    let h = window("wintools-recorder", texts::title(), 520, 600, window::proc, MAIN, 0);
    winy_common::caption::attach(h);
    crate::gui::run(h, &[]);
}
