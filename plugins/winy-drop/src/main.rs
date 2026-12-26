#![windows_subsystem = "windows"]
#![allow(unsafe_op_in_unsafe_fn)]
//! Winy Drop: sends files to a phone or another PC on the same network and receives them, without a cloud or an account.
//! It speaks the protocol of LocalSend, so the other side needs only that free app. This PC can be found only while the window
//! is open. The network part is the library in `net/`; this is the window.
#[cfg(windows)]
#[macro_use]
extern crate winy_common;

#[cfg_attr(not(windows), allow(dead_code))]
mod layout;
#[cfg(windows)]
mod window;

fn main() {
    #[cfg(windows)]
    window::run();
}
