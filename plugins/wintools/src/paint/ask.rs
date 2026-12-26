//! Questions to the user: a colour of their own, a new size.
use super::{bar::{self, Cmd}, gdip, texts, view, window::PAINT};
use crate::gui::*;
use std::cell::Cell;
use windows_sys::Win32::UI::Controls::Dialogs::{CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW, ChooseColorW};

pub(super) fn own_colour(h: HWND) {
    thread_local!(static OWN: Cell<[u32; 16]> = const { Cell::new([0xFF_FFFF; 16]) });
    let mut own = OWN.get();
    let mut c: CHOOSECOLORW = unsafe { std::mem::zeroed() };
    c.lStructSize = size_of::<CHOOSECOLORW>() as u32;
    (c.hwndOwner, c.rgbResult, c.lpCustColors, c.Flags) = (h, PAINT.with_borrow(|s| bar::swapped(s.colour)), own.as_mut_ptr(), CC_FULLOPEN | CC_RGBINIT);
    if unsafe { ChooseColorW(&mut c) } != 0 {
        PAINT.with_borrow_mut(|s| s.colour = 0xFF00_0000 | bar::swapped(c.rgbResult));
    }
    OWN.set(own);
}

pub(super) fn resize(h: HWND) {
    let old = PAINT.with_borrow_mut(|s| {
        s.settle();
        (s.pic.w, s.pic.h)
    });
    let Some(answer) = prompt(h, texts::hint(Cmd::Size), &format!("{} x {}", old.0, old.1)) else { return };
    let Some(new) = view::size(&answer, old) else { return info(h, texts::bad_size()) };
    if new != old {
        PAINT.with_borrow_mut(|s| {
            let made = gdip::resized(&mut s.pic, new.0, new.1);
            if let Some(p) = made {
                s.turn(|_| p);
            }
        });
    }
}
