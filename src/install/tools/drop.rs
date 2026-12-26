//! winy-drop: the program, and the firewall rules that let other devices of the local network reach it.
use super::*;
use windows::Win32::{
    Foundation::VARIANT_TRUE,
    NetworkManagement::WindowsFirewall::{INetFwPolicy2, INetFwRule, NET_FW_ACTION_ALLOW, NET_FW_PROFILE2_ALL, NET_FW_RULE_DIR_IN, NetFwPolicy2, NetFwRule},
    System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx},
};
use windows::core::{BSTR, Result as WinResult};

const EXE: &str = "winy-drop.exe";
const PORT: &str = "53317"; // LocalSend's, fixed: phones look for it
/// Name and IP protocol: files, and finding each other.
const RULES: [(&str, i32); 2] = [("Winy Drop (TCP)", 6), ("Winy Drop (UDP)", 17)];

pub(crate) fn wd_dir() -> PathBuf {
    program_files().join("winy-drop")
}

fn policy() -> WinResult<INetFwPolicy2> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED); // already initialized on this thread (either model) is fine
        CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER)
    }
}

/// Takes our rules away. An unknown name is no error.
fn close_port() -> WinResult<()> {
    let rules = unsafe { policy()?.Rules()? };
    for (name, _) in RULES {
        unsafe { rules.Remove(&BSTR::from(name))? };
    }
    Ok(())
}

/// Only this program, only this port, only from the local network. On every kind of network: Windows calls a hotspot and most
/// Wi-Fi "public", and the program listens only while its window is open.
fn open_port() -> WinResult<()> {
    let exe = BSTR::from(wd_dir().join(EXE).display().to_string());
    let rules = unsafe { policy()?.Rules()? };
    for (name, protocol) in RULES {
        unsafe {
            let r: INetFwRule = CoCreateInstance(&NetFwRule, None, CLSCTX_INPROC_SERVER)?;
            r.SetName(&BSTR::from(name))?;
            r.SetApplicationName(&exe)?;
            r.SetProtocol(protocol)?; // before the port, which it gives a meaning
            r.SetLocalPorts(&BSTR::from(PORT))?;
            r.SetRemoteAddresses(&BSTR::from("LocalSubnet"))?;
            r.SetDirection(NET_FW_RULE_DIR_IN)?;
            r.SetProfiles(NET_FW_PROFILE2_ALL.0)?;
            r.SetAction(NET_FW_ACTION_ALLOW)?;
            r.SetEnabled(VARIANT_TRUE)?;
            rules.Add(&r)?;
        }
    }
    Ok(())
}

pub(crate) fn wd_install() -> Result<(), String> {
    tool_install(EXE, &wd_dir(), Some("Winy Drop"))?;
    // again on an update: the old ones first, so there are never two
    soft("Winy Drop: Windows Firewall", close_port().and_then(|()| open_port()).map_err(|e| e.message()));
    Ok(())
}

pub(crate) fn wd_uninstall() -> Result<(), String> {
    close_port().map_err(|e| format!("Windows Firewall: {}", e.message()))?;
    tool_remove(EXE, &wd_dir(), Some("Winy Drop"));
    Ok(())
}
