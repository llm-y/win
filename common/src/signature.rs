//! Who signed a file, checked offline: a signature inside the file or in one of Windows' catalogs, where most of its own files are
//! signed. The name comes from the certificate, not from the file's own "Company" text, which anyone can write.
use std::{os::windows::io::AsRawHandle, ptr::{null, null_mut}};
use windows_sys::Win32::Security::{
    Cryptography::{Catalog::*, CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW},
    WinTrust::*,
};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Trust {
    /// Valid; the signer's name.
    Signed(String),
    Unsigned,
    /// Signed, but the file was changed afterwards or the signer is not trusted.
    Invalid,
    Missing,
    /// No right to read it.
    Unknown,
}

const NO_SIGNATURE: u32 = 0x800B_0100;
const NO_FORMAT: u32 = 0x800B_0003;
const NO_PROVIDER: u32 = 0x800B_0001;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// WinVerifyTrust on `data`: its answer and, when valid, the signer's name.
unsafe fn verify(data: &mut WINTRUST_DATA) -> (u32, String) {
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let no_window = -1isize as _;
    data.cbStruct = size_of::<WINTRUST_DATA>() as u32;
    data.dwUIChoice = WTD_UI_NONE;
    data.fdwRevocationChecks = WTD_REVOKE_NONE;
    data.dwStateAction = WTD_STATEACTION_VERIFY;
    data.dwProvFlags = WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE; // nothing goes to the network
    unsafe {
        let rc = WinVerifyTrust(no_window, &mut action, (data as *mut WINTRUST_DATA).cast()) as u32;
        let name = if rc == 0 { signer(data.hWVTStateData) } else { String::new() };
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(no_window, &mut action, (data as *mut WINTRUST_DATA).cast());
        (rc, name)
    }
}

unsafe fn signer(state: windows_sys::Win32::Foundation::HANDLE) -> String {
    unsafe {
        let prov = WTHelperProvDataFromStateData(state);
        if prov.is_null() {
            return String::new();
        }
        let sgnr = WTHelperGetProvSignerFromChain(prov, 0, 0, 0);
        if sgnr.is_null() {
            return String::new();
        }
        let cert = WTHelperGetProvCertFromChain(sgnr, 0);
        if cert.is_null() {
            return String::new();
        }
        let mut b = [0u16; 256];
        let n = CertGetNameStringW((*cert).pCert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, null(), b.as_mut_ptr(), b.len() as u32) as usize;
        String::from_utf16_lossy(&b[..n.saturating_sub(1)])
    }
}

/// Looks the file up in Windows' catalogs by its hash.
unsafe fn catalog(file: &std::fs::File, path: &[u16], algorithm: &str) -> Option<(u32, String)> {
    let alg = wide(algorithm);
    unsafe {
        let mut admin = 0isize;
        if CryptCATAdminAcquireContext2(&mut admin, null(), alg.as_ptr(), null(), 0) == 0 {
            return None;
        }
        let (mut hash, mut n) = ([0u8; 64], 64u32);
        let mut out = None;
        if CryptCATAdminCalcHashFromFileHandle2(admin, file.as_raw_handle() as _, &mut n, hash.as_mut_ptr(), 0) != 0 {
            let cat = CryptCATAdminEnumCatalogFromHash(admin, hash.as_ptr(), n, 0, null_mut());
            if cat != 0 {
                let mut info = CATALOG_INFO { cbStruct: size_of::<CATALOG_INFO>() as u32, ..Default::default() };
                if CryptCATCatalogInfoFromContext(cat, &mut info, 0) != 0 {
                    let tag = wide(&hash[..n as usize].iter().map(|b| format!("{b:02X}")).collect::<String>());
                    let mut c = WINTRUST_CATALOG_INFO {
                        cbStruct: size_of::<WINTRUST_CATALOG_INFO>() as u32,
                        pcwszCatalogFilePath: info.wszCatalogFile.as_ptr(),
                        pcwszMemberTag: tag.as_ptr(),
                        pcwszMemberFilePath: path.as_ptr(),
                        hMemberFile: file.as_raw_handle() as _,
                        pbCalculatedFileHash: hash.as_mut_ptr(),
                        cbCalculatedFileHash: n,
                        hCatAdmin: admin,
                        ..Default::default()
                    };
                    let mut data = WINTRUST_DATA { dwUnionChoice: WTD_CHOICE_CATALOG, ..Default::default() };
                    data.Anonymous.pCatalog = &mut c;
                    out = Some(verify(&mut data));
                }
                CryptCATAdminReleaseCatalogContext(admin, cat, 0);
            }
        }
        CryptCATAdminReleaseContext(admin, 0);
        out
    }
}

/// Reads the whole file: call it in a background thread.
pub fn check(path: &str) -> Trust {
    let file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Trust::Missing,
        Err(_) => return Trust::Unknown,
    };
    let w = wide(path);
    let mut info = WINTRUST_FILE_INFO { cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32, pcwszFilePath: w.as_ptr(), hFile: null_mut(), pgKnownSubject: null_mut() };
    let mut data = WINTRUST_DATA { dwUnionChoice: WTD_CHOICE_FILE, ..Default::default() };
    data.Anonymous.pFile = &mut info;
    let (mut rc, mut name) = unsafe { verify(&mut data) };
    if matches!(rc, NO_SIGNATURE | NO_FORMAT | NO_PROVIDER) {
        for algorithm in ["SHA256", "SHA1"] {
            if let Some(found) = unsafe { catalog(&file, &w, algorithm) } {
                (rc, name) = found;
                break;
            }
        }
    }
    match rc {
        0 => Trust::Signed(name),
        NO_SIGNATURE | NO_FORMAT | NO_PROVIDER => Trust::Unsigned,
        _ => Trust::Invalid,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_files_are_signed_in_a_catalog_and_our_test_is_not_signed() {
        let win = std::env::var("SystemRoot").unwrap();
        for f in ["cmd.exe", "svchost.exe"] {
            let got = check(&format!(r"{win}\System32\{f}"));
            assert!(matches!(&got, Trust::Signed(n) if n.starts_with("Microsoft ")), "{f}: {got:?}");
        }
        assert_eq!(check(&std::env::current_exe().unwrap().to_string_lossy()), Trust::Unsigned);
        assert_eq!(check(r"C:\no\such\file.exe"), Trust::Missing);
    }
}
