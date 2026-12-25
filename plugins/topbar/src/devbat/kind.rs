//! What an LE device is when neither its class nor its name says so: Windows makes a mouse or a keyboard node for it,
//! in the same container as the device itself.
use super::{CONTAINER, prop, valid_container};
use std::{mem::{size_of, zeroed}, ptr::{null, null_mut}};
use windows_sys::{
    Win32::{Devices::DeviceAndDriverInstallation::*, Foundation::INVALID_HANDLE_VALUE},
    core::GUID,
};

pub(crate) const MOUSE: &str = "\u{E962}";
pub(crate) const KEYBOARD: &str = "\u{E765}";
pub(crate) const UNKNOWN: &str = "\u{E702}"; // the Bluetooth sign

pub(crate) type Kinds = Vec<([u8; 16], &'static str)>;

/// The container of every mouse and keyboard present. Mice come first: many of them also make a keyboard node, for their buttons.
pub(crate) fn input_kinds() -> Kinds {
    let mut out = Vec::new();
    for (class, glyph) in [(0x4d36e96f_e325_11ce_bfc1_08002be10318, MOUSE), (0x4d36e96b_e325_11ce_bfc1_08002be10318, KEYBOARD)] {
        unsafe {
            let set = SetupDiGetClassDevsW(&GUID::from_u128(class), null(), null_mut(), DIGCF_PRESENT);
            if set == INVALID_HANDLE_VALUE as HDEVINFO {
                continue;
            }
            let mut info: SP_DEVINFO_DATA = zeroed();
            info.cbSize = size_of::<SP_DEVINFO_DATA>() as u32;
            let mut i = 0;
            while SetupDiEnumDeviceInfo(set, i, &mut info) != 0 {
                i += 1;
                if let Some(c) = valid_container(prop(set, &info, &CONTAINER)) {
                    out.push((c, glyph));
                }
            }
            SetupDiDestroyDeviceInfoList(set);
        }
    }
    out
}

/// `glyph`, or the kind of the input node in the same container when `glyph` says nothing.
pub(crate) fn or_kind(glyph: &'static str, container: Option<[u8; 16]>, kinds: &[([u8; 16], &'static str)]) -> &'static str {
    if glyph != UNKNOWN {
        return glyph;
    }
    kinds.iter().find(|k| Some(k.0) == container).map_or(glyph, |k| k.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nameless_kind_comes_from_the_input_node() {
        let (a, b) = ([1u8; 16], [2u8; 16]);
        let kinds = [(a, MOUSE), (a, KEYBOARD), (b, KEYBOARD)];
        assert_eq!(or_kind(UNKNOWN, Some(a), &kinds), MOUSE);
        assert_eq!(or_kind(UNKNOWN, Some(b), &kinds), KEYBOARD);
        assert_eq!(or_kind(UNKNOWN, Some([3; 16]), &kinds), UNKNOWN);
        assert_eq!(or_kind(UNKNOWN, None, &kinds), UNKNOWN);
        assert_eq!(or_kind("\u{E7F6}", Some(b), &kinds), "\u{E7F6}", "a headset with keys stays a headset");
    }
}
