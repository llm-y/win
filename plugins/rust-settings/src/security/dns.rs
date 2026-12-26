//! Encrypted DNS (DoH) for the whole PC, through the documented `SetInterfaceDnsSettings` (Windows 11). Every program that uses
//! Windows' DNS gets it, also a browser whose own switch is locked by a policy. The old servers of each adapter are saved in
//! HKLM (admins only) before the first change; `off` puts them back.
use super::*;
use std::net::{IpAddr, ToSocketAddrs};
use windows_sys::core::GUID;
use windows_sys::Win32::{
    NetworkManagement::IpHelper::*,
    System::LibraryLoader::{GetProcAddress, LoadLibraryW},
};
use winy_common::reg;

const SAVED: &str = r"HKLM\SOFTWARE\Winy\secure-dns"; // {adapter} = "<IPv4 servers>|<IPv6 servers>"; Provider = id

pub(super) struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    v4: &'static str,
    v6: &'static str,
    template: &'static str,
    host: &'static str,
}

pub(super) const PROVIDERS: [Provider; 2] = [
    Provider { id: "cloudflare", name: "Cloudflare (1.1.1.1)", v4: "1.1.1.1,1.0.0.1", v6: "2606:4700:4700::1111,2606:4700:4700::1001", template: "https://cloudflare-dns.com/dns-query", host: "one.one.one.one" },
    Provider { id: "quad9", name: "Quad9 (9.9.9.9)", v4: "9.9.9.9,149.112.112.112", v6: "2620:fe::fe,2620:fe::9", template: "https://dns.quad9.net/dns-query", host: "dns.quad9.net" },
];

pub(super) fn provider(id: &str) -> Option<&'static Provider> {
    PROVIDERS.iter().find(|p| p.id == id)
}

/// The provider picked here, and whether every connected adapter uses it now (a new adapter or another program may not).
pub(super) fn current() -> Option<(&'static Provider, bool)> {
    let p = provider(&reg::get_text(SAVED, "Provider")?)?;
    let live = connected().iter().all(|a| a.dns.iter().any(|d| p.v4.split(',').any(|s| s == d)));
    Some((p, live))
}

fn connected() -> Vec<net::Adapter> {
    net::adapters().into_iter().filter(|a| a.up && a.guid.is_some() && !a.gateway.is_empty()).collect()
}

/// A server list as Windows keeps it: addresses with commas or spaces between. Anything else is not written back.
fn clean_servers(s: &str) -> String {
    s.split([',', ' ']).filter(|x| x.parse::<IpAddr>().is_ok()).collect::<Vec<_>>().join(",")
}

type Get = unsafe extern "system" fn(GUID, *mut DNS_INTERFACE_SETTINGS) -> u32;
type Set = unsafe extern "system" fn(GUID, *const DNS_INTERFACE_SETTINGS) -> u32;
type Free = unsafe extern "system" fn(*mut DNS_INTERFACE_SETTINGS);

/// Looked up at run time: older Windows 10 has none of them, and the program must still start there.
fn api() -> Option<(Get, Set, Free)> {
    unsafe {
        let m = LoadLibraryW(wide("iphlpapi.dll").as_ptr());
        if m.is_null() {
            return None;
        }
        Some((
            std::mem::transmute::<unsafe extern "system" fn() -> isize, Get>(GetProcAddress(m, c"GetInterfaceDnsSettings".as_ptr().cast())?),
            std::mem::transmute::<unsafe extern "system" fn() -> isize, Set>(GetProcAddress(m, c"SetInterfaceDnsSettings".as_ptr().cast())?),
            std::mem::transmute::<unsafe extern "system" fn() -> isize, Free>(GetProcAddress(m, c"FreeInterfaceDnsSettings".as_ptr().cast())?),
        ))
    }
}

/// The servers set by hand on this adapter ("" = given by the network), and whether they are already encrypted.
fn read(guid: u128, v6: bool) -> Option<(String, bool)> {
    let (get, _, free) = api()?;
    let mut s = DNS_INTERFACE_SETTINGS3 { Version: DNS_INTERFACE_SETTINGS_VERSION3, Flags: if v6 { DNS_SETTING_IPV6 as u64 } else { 0 }, ..Default::default() };
    unsafe {
        let p = (&mut s as *mut DNS_INTERFACE_SETTINGS3).cast();
        if get(GUID::from_u128(guid), p) != 0 {
            return None;
        }
        let mut n = 0;
        while !s.NameServer.is_null() && *s.NameServer.add(n) != 0 {
            n += 1;
        }
        let list = if n == 0 { String::new() } else { String::from_utf16_lossy(std::slice::from_raw_parts(s.NameServer, n)) };
        let encrypted = s.cServerProperties > 0;
        free(p);
        Some((clean_servers(&list), encrypted))
    }
}

/// Sets the servers; with a template they are asked over HTTPS only, never in plain text. "" gives them back to the network.
fn write(guid: u128, v6: bool, servers: &str, template: Option<&str>) -> bool {
    let Some((_, set, _)) = api() else { return false };
    let (mut list, mut tpl) = (wide(servers), wide(template.unwrap_or("")));
    let mut doh = DNS_DOH_SERVER_SETTINGS { Template: tpl.as_mut_ptr(), Flags: DNS_DOH_SERVER_SETTINGS_ENABLE as u64 };
    let n = if template.is_some() { servers.split(',').count() } else { 0 };
    let mut props: Vec<DNS_SERVER_PROPERTY> = (0..n)
        .map(|i| DNS_SERVER_PROPERTY { Version: DNS_SERVER_PROPERTY_VERSION1, ServerIndex: i as u32, Type: DnsServerDohProperty, Property: DNS_SERVER_PROPERTY_TYPES { DohSettings: &mut doh } })
        .collect();
    let s = DNS_INTERFACE_SETTINGS3 {
        Version: DNS_INTERFACE_SETTINGS_VERSION3,
        Flags: (DNS_SETTING_NAMESERVER | DNS_SETTING_DOH | if v6 { DNS_SETTING_IPV6 } else { 0 }) as u64,
        NameServer: list.as_mut_ptr(),
        cServerProperties: n as u32,
        ServerProperties: if n == 0 { std::ptr::null_mut() } else { props.as_mut_ptr() },
        ..Default::default()
    };
    unsafe { set(GUID::from_u128(guid), (&s as *const DNS_INTERFACE_SETTINGS3).cast()) == 0 }
}

fn key_of(guid: u128) -> String {
    format!("{guid:032x}")
}

/// Puts the saved servers back. What fails (an adapter that is unplugged now) stays saved for the next time.
fn restore() -> bool {
    let mut ok = true;
    let present: Vec<u128> = net::adapters().iter().filter_map(|a| a.guid).collect();
    for (name, ty, data) in reg::values(SAVED) {
        let Some(guid) = u128::from_str_radix(&name, 16).ok().filter(|_| name.len() == 32) else { continue };
        let Some(saved) = reg::text(ty, &data) else { continue };
        let (v4, v6) = saved.split_once('|').unwrap_or((&saved, ""));
        let done = write(guid, false, &clean_servers(v4), None) & (write(guid, true, &clean_servers(v6), None) || v6.is_empty());
        if done {
            reg::delete_value(SAVED, &name);
        } else if present.contains(&guid) {
            ok = false;
        }
    }
    reg::delete_value(SAVED, "Provider") && ok
}

/// Windows needs a moment to take the new servers over.
fn answers(host: &str) -> bool {
    (0..4).any(|i| {
        std::thread::sleep(std::time::Duration::from_millis(if i == 0 { 700 } else { 1500 }));
        (host, 443).to_socket_addrs().is_ok_and(|mut a| a.next().is_some())
    })
}

/// `off` or a provider's id. When names do not resolve after the change (a network that blocks it), everything goes back.
pub(super) fn apply(id: &str) -> bool {
    if id == "off" {
        return restore();
    }
    let Some(p) = provider(id) else { return false };
    let list = connected();
    if !winy_common::win11() || list.is_empty() {
        return false;
    }
    let mut ok = true;
    let mut changed = 0;
    for a in &list {
        let Some(guid) = a.guid else { continue };
        if reg::get_text(SAVED, &key_of(guid)).is_none() {
            let (Some((v4, own4)), Some((v6, own6))) = (read(guid, false), read(guid, true)) else {
                ok = false;
                break;
            };
            if own4 || own6 {
                continue; // someone encrypted this adapter's DNS already: theirs stays
            }
            if !reg::set_text(SAVED, &key_of(guid), &format!("{v4}|{v6}")) {
                ok = false; // nothing is changed that cannot be put back
                break;
            }
        }
        // without IPv6 on the adapter its half may be refused; with it, the network's own servers would still be asked
        ok = write(guid, false, p.v4, Some(p.template)) && (write(guid, true, p.v6, Some(p.template)) || a.ipv6.is_empty());
        changed += 1;
        if !ok {
            break;
        }
    }
    if ok && changed > 0 && reg::set_text(SAVED, "Provider", p.id) && answers(p.host) {
        return true;
    }
    restore();
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_addresses_are_written_back() {
        assert_eq!(clean_servers("8.8.8.8,8.8.4.4"), "8.8.8.8,8.8.4.4");
        assert_eq!(clean_servers("8.8.8.8 2620:fe::fe"), "8.8.8.8,2620:fe::fe");
        assert_eq!(clean_servers("evil.example, 1.1.1"), "");
        assert_eq!(clean_servers(""), "");
    }

    #[test]
    fn every_provider_is_complete() {
        for p in &PROVIDERS {
            for s in [p.v4, p.v6] {
                assert_eq!(clean_servers(s), s, "{}", p.id);
            }
            assert!(p.template.starts_with("https://"));
            assert!(provider(p.id).is_some_and(|x| x.name == p.name));
        }
        assert!(provider("off").is_none());
    }
}
