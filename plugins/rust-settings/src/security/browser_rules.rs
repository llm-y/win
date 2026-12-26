//! The rules (policies) that lock settings of Chrome and Edge, "managed by your organization". Any program with admin rights can
//! write them, also OneDrive, antivirus programs and malware. Shows each one and removes it on request; a copy is kept in
//! HKLM (admins only) and can be put back.
use super::*;
use windows_sys::Win32::System::Registry::*;
use winy_common::reg;

const BACKUP: &str = r"SOFTWARE\Winy\browser-rules";
const BROWSERS: [(&str, &str); 2] = [("Chrome", r"SOFTWARE\Policies\Google\Chrome"), ("Edge", EDGE_POL)];

#[derive(Debug, PartialEq)]
pub(super) struct Rule {
    pub browser: &'static str,
    pub name: String,
    pub value: String,
}

impl Rule {
    pub(super) fn id(&self) -> String {
        format!("{}|{}", self.browser, self.name)
    }
    /// Set by Winy's own switches, which also turn it off.
    pub(super) fn ours(&self) -> bool {
        self.name == winy_common::upload_guard::POLICY && winy_common::upload_guard::only_ours(self.browser, &self.value)
            || self.browser == "Edge" && winy_common::tweaks::EDGE_OWN.contains(&self.name.as_str())
    }
}

/// "Chrome|SomePolicy" -> the browser's key and the policy. Names are letters and digits only: no way out of the key.
pub(super) fn parse_id(id: &str) -> Option<(&'static str, &'static str, &str)> {
    let (browser, name) = id.split_once('|')?;
    let &(b, key) = BROWSERS.iter().find(|b| b.0 == browser)?;
    (!name.is_empty() && name.len() <= 128 && name.bytes().all(|c| c.is_ascii_alphanumeric())).then_some((b, key, name))
}

fn show(ty: u32, data: &[u8]) -> String {
    match (ty, data) {
        (REG_DWORD, [a, b, c, d]) => u32::from_le_bytes([*a, *b, *c, *d]).to_string(),
        _ => reg::text(ty, data).unwrap_or_else(|| "…".into()),
    }
}

pub(super) fn list() -> Vec<Rule> {
    let mut out = vec![];
    for (browser, key) in BROWSERS {
        let path = format!(r"HKLM\{key}");
        for (name, ty, data) in reg::values(&path).into_iter().filter(|v| !v.0.is_empty()) {
            out.push(Rule { browser, name, value: show(ty, &data) });
        }
        for name in sys::subkeys(HKEY_LOCAL_MACHINE, key) {
            let items: Vec<String> = reg::values(&format!(r"{path}\{name}")).iter().map(|(_, ty, d)| show(*ty, d)).collect();
            if !items.is_empty() || !sys::subkeys(HKEY_LOCAL_MACHINE, &format!(r"{key}\{name}")).is_empty() {
                out.push(Rule { browser, name, value: items.join(", ") });
            }
        }
    }
    out
}

pub(super) fn has_backup() -> bool {
    !sys::subkeys(HKEY_LOCAL_MACHINE, BACKUP).is_empty()
}

fn copy_tree(from: &str, to: &str) -> bool {
    unsafe {
        let mut dst: HKEY = std::ptr::null_mut();
        if RegCreateKeyExW(HKEY_LOCAL_MACHINE, wide(to).as_ptr(), 0, std::ptr::null(), 0, KEY_ALL_ACCESS, std::ptr::null(), &mut dst, std::ptr::null_mut()) != 0 {
            return false;
        }
        let rc = RegCopyTreeW(HKEY_LOCAL_MACHINE, wide(from).as_ptr(), dst);
        RegCloseKey(dst);
        rc == 0
    }
}

fn delete_tree(key: &str) -> bool {
    unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, wide(key).as_ptr()) == 0 }
}

/// Removes one rule after copying it. A rule is a value, or a key for a list.
pub(super) fn remove(id: &str) -> bool {
    let Some((browser, key, name)) = parse_id(id) else { return false };
    let (path, copy) = (format!(r"HKLM\{key}"), format!(r"{BACKUP}\{browser}"));
    let mut found = false;
    if let Some((n, ty, data)) = reg::values(&path).into_iter().find(|v| v.0 == name) {
        if reg::set_value(&format!(r"HKLM\{copy}"), &n, ty, &data).is_err() || !reg::delete_value(&path, &n) {
            return false;
        }
        found = true;
    }
    if sys::subkeys(HKEY_LOCAL_MACHINE, key).iter().any(|k| k == name) {
        let sub = format!(r"{key}\{name}");
        if !copy_tree(&sub, &format!(r"{copy}\{name}")) || !delete_tree(&sub) {
            return false;
        }
        found = true;
    }
    found
}

/// Puts every removed rule back.
pub(super) fn put_back() -> bool {
    BROWSERS.iter().all(|(browser, key)| {
        let copy = format!(r"{BACKUP}\{browser}");
        !sys::subkeys(HKEY_LOCAL_MACHINE, BACKUP).iter().any(|k| k == browser) || (copy_tree(&copy, key) && delete_tree(&copy))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_id_cannot_leave_the_browsers_key() {
        assert_eq!(parse_id("Chrome|LocalNetworkAccessAllowedForUrls"), Some(("Chrome", BROWSERS[0].1, "LocalNetworkAccessAllowedForUrls")));
        for bad in ["Chrome|", "Chrome", "Firefox|X", r"Edge|..\..\Windows", r"Edge|A\B", "Edge|A B", ""] {
            assert_eq!(parse_id(bad), None, "{bad}");
        }
    }

    #[test]
    fn values_read_as_text() {
        assert_eq!(show(REG_DWORD, &[2, 0, 0, 0]), "2");
        assert_eq!(show(REG_SZ, &[b'a', 0, 0, 0]), "a");
        assert_eq!(show(REG_BINARY, &[1]), "…");
    }

    #[test]
    fn winys_own_edge_rules_are_told_apart() {
        let r = |browser, name: &str| Rule { browser, name: name.into(), value: String::new() };
        assert!(r("Edge", "DiagnosticData").ours());
        assert!(!r("Edge", "ExtensionInstallForcelist").ours());
        assert!(!r("Chrome", "BackgroundModeEnabled").ours(), "Winy sets no Chrome rules");
    }
}
