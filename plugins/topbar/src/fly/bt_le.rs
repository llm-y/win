//! Bluetooth LE devices (most newer mice, keyboards and pens): the Win32 Bluetooth API behind `read_bt` lists classic ones only.
//! Asks SetupAPI for the nodes of the LE bus alone, so it takes milliseconds and no WinRT.
use super::{BT_DEVS, BtDev, wide};
use crate::devbat::{AUDIO, CONNECTED, CONTAINER, glyph, input_kinds, or_kind, prop, utf16, valid_container};
use std::{mem::{size_of, zeroed}, ptr::{null, null_mut}};
use windows_sys::Win32::{
    Devices::{DeviceAndDriverInstallation::*, Properties::DEVPKEY_Device_FriendlyName},
    Foundation::INVALID_HANDLE_VALUE,
};

/// The address in `BTHLE\DEV_D1A2B3C4D5E6\7&...`; None for the nodes of a device's services.
fn mac_of(instance: &str) -> Option<String> {
    let mac = instance.to_ascii_uppercase().strip_prefix(r"BTHLE\DEV_")?.get(..12)?.to_string();
    mac.bytes().all(|b| b.is_ascii_hexdigit()).then_some(mac)
}

/// Every paired LE device. Its node stays present while the device is off.
pub(super) fn read_le() -> Vec<BtDev> {
    let mut out = Vec::new();
    unsafe {
        let set = SetupDiGetClassDevsW(null(), wide("BTHLE").as_ptr(), null_mut(), DIGCF_ALLCLASSES | DIGCF_PRESENT);
        if set == INVALID_HANDLE_VALUE as HDEVINFO {
            return out;
        }
        let mut info: SP_DEVINFO_DATA = zeroed();
        info.cbSize = size_of::<SP_DEVINFO_DATA>() as u32;
        let kinds = input_kinds();
        let mut i = 0;
        while SetupDiEnumDeviceInfo(set, i, &mut info) != 0 {
            i += 1;
            let mut id = [0u16; 256];
            if SetupDiGetDeviceInstanceIdW(set, &info, id.as_mut_ptr(), id.len() as u32, null_mut()) == 0 {
                continue;
            }
            let Some(mac) = mac_of(&super::wstr(&id)) else { continue };
            let name = prop(set, &info, &DEVPKEY_Device_FriendlyName).map(|b| utf16(&b)).unwrap_or_default();
            if name.trim().is_empty() {
                continue;
            }
            let connected = prop(set, &info, &CONNECTED).is_some_and(|c| c.first().is_some_and(|&v| v != 0));
            let glyph = or_kind(glyph(0, &name), valid_container(prop(set, &info, &CONTAINER)), &kinds);
            out.push(BtDev { id: mac.clone(), name, mac, connected, input: glyph != AUDIO, glyph });
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    out
}

/// Adds the LE devices to the classic ones. One that speaks both is one device: connected when either side is.
pub(super) fn merge(devs: &mut Vec<BtDev>, le: Vec<BtDev>) {
    for d in le {
        match devs.iter_mut().find(|x| x.mac == d.mac) {
            Some(x) => x.connected |= d.connected,
            None => devs.push(d),
        }
    }
}

/// "2 connected".
pub(super) fn connected_text(n: usize) -> String {
    tf!("Подключено устройств: {n}", "{n} connected", ja: "{n} 台が接続済み", pt: "{n} conectado(s)", zh: "已连接 {n} 个设备", es: "{n} conectado(s)", de: "{n} verbunden", fr: "{n} connecté(s)", tr: "{n} bağlı", tw: "已連線 {n} 個裝置", uk: "Підключено пристроїв: {n}", ko: "{n}개 연결됨")
}

/// The Bluetooth tile's line: the connected device by its name, several by their number. None when none is.
pub(super) fn bt_tile_line() -> Option<String> {
    BT_DEVS.with_borrow(|d| {
        let mut on = d.iter().filter(|d| d.connected);
        let first = on.next()?;
        Some(match on.count() {
            0 => first.name.clone(),
            more => connected_text(more + 1),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(mac: &str, connected: bool) -> BtDev {
        BtDev { id: mac.into(), name: mac.into(), mac: mac.into(), connected, input: false, glyph: "" }
    }

    #[test]
    fn the_address_is_read_from_device_nodes_only() {
        assert_eq!(mac_of(r"BTHLE\Dev_d1a2b3c4d5e6\7&1a2b&0&d1a2b3c4d5e6").as_deref(), Some("D1A2B3C4D5E6"));
        for other in [r"BTHLEDEVICE\{00001812-0000-1000-8000-00805F9B34FB}_DEV_VID&02046D\8&1", r"BTHLE\DEV_12", r"BTHLE\DEV_NOTANADDRESS", ""] {
            assert_eq!(mac_of(other), None, "{other}");
        }
    }

    #[test]
    fn a_mouse_joins_the_speaker_and_a_dual_device_stays_one() {
        let mut v = vec![dev("AA", true), dev("BB", false)];
        merge(&mut v, vec![dev("CC", true), dev("BB", true)]);
        assert_eq!(v.iter().map(|d| (d.mac.as_str(), d.connected)).collect::<Vec<_>>(), [("AA", true), ("BB", true), ("CC", true)]);
    }

    #[test]
    #[ignore = "reads live Bluetooth hardware"]
    fn live_le_devices() {
        println!("{:?}", read_le());
    }
}
