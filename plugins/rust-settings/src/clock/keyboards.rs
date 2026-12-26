//! The keyboard layouts of the signed-in user, through the documented functions of input.dll. A layout's id is
//! "0409:00000409" (language:layout); an input method has GUIDs instead.
use super::*;
use windows_sys::Win32::{
    Globalization::GetLocaleInfoW,
    System::LibraryLoader::{GetProcAddress, LoadLibraryW},
};
use winy_common::reg;

const LAYOUTS: &str = r"HKLM\SYSTEM\CurrentControlSet\Control\Keyboard Layouts";
const REMOVE: u32 = 1; // ILOT_UNINSTALL

#[repr(C)]
#[derive(Clone, Copy)]
struct Profile {
    kind: u32,
    lang: u16,
    ids: [windows_sys::core::GUID; 3], // text service, its profile, category
    substitute: u32,
    flags: u32,
    id: [u16; 260],
}

type Enum = unsafe extern "system" fn(*const u16, *const u16, *const u16, *mut Profile, u32) -> u32;
type Describe = unsafe extern "system" fn(*const u16, *mut u16, *mut u32, u32) -> i32;
type Install = unsafe extern "system" fn(*const u16, u32) -> i32;

/// input.dll is not in the SDK's import libraries: looked up when it is needed.
fn api() -> Option<(Enum, Describe, Install)> {
    unsafe {
        let m = LoadLibraryW(wide("input.dll").as_ptr());
        if m.is_null() {
            return None;
        }
        Some((
            std::mem::transmute::<unsafe extern "system" fn() -> isize, Enum>(GetProcAddress(m, c"EnumEnabledLayoutOrTip".as_ptr().cast())?),
            std::mem::transmute::<unsafe extern "system" fn() -> isize, Describe>(GetProcAddress(m, c"GetLayoutDescription".as_ptr().cast())?),
            std::mem::transmute::<unsafe extern "system" fn() -> isize, Install>(GetProcAddress(m, c"InstallLayoutOrTip".as_ptr().cast())?),
        ))
    }
}

fn text(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())])
}

fn language(lang: u16) -> String {
    let mut b = [0u16; 128];
    unsafe { GetLocaleInfoW(u32::from(lang), 2, b.as_mut_ptr(), 128) }; // LOCALE_SLOCALIZEDDISPLAYNAME
    text(&b)
}

/// The language of "0409:00000409".
fn lang_of(id: &str) -> Option<u16> {
    u16::from_str_radix(id.split_once(':')?.0.trim_start_matches("0x"), 16).ok()
}

/// "Indonesian (Indonesia) · US".
fn label(language: &str, layout: &str) -> String {
    [language, layout].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
}

/// The ids in use.
fn enabled() -> Vec<String> {
    let Some((list, ..)) = api() else { return vec![] };
    unsafe {
        let n = list(null(), null(), null(), null_mut(), 0);
        let mut v = vec![std::mem::zeroed::<Profile>(); n.min(200) as usize];
        let got = if v.is_empty() { 0 } else { list(null(), null(), null(), v.as_mut_ptr(), v.len() as u32) };
        v.iter().take(got as usize).map(|p| text(&p.id)).filter(|s| !s.is_empty()).collect()
    }
}

fn name(id: &str) -> String {
    let mut b = [0u16; 260];
    let mut n = 260u32;
    let ok = api().is_some_and(|(_, describe, _)| unsafe { describe(wide(id).as_ptr(), b.as_mut_ptr(), &mut n, 0) } >= 0);
    label(&lang_of(id).map(language).unwrap_or_default(), &if ok { text(&b) } else { id.to_string() })
}

pub(super) fn rows() -> Vec<Row> {
    let list = enabled();
    let only = list.len() < 2;
    list.into_iter()
        .map(|id| match only {
            true => Row::Info(name(&id), String::new()), // the last one stays: without any nothing could be typed
            false => Row::Item(name(&id), t!("Удалить", "Remove", ja: "削除", pt: "Remover", zh: "移除", es: "Quitar", de: "Entfernen", fr: "Retirer", tr: "Kaldır", tw: "移除", uk: "Видалити", cs: "Odebrat", ko: "제거").into(), Cmd::RemoveKeyboard(id)),
        })
        .collect()
}

/// What Windows has and is not in use, as (id, name) by name. A layout belongs to the language in the end of its number.
fn available() -> Vec<(String, String)> {
    let used: Vec<String> = enabled().into_iter().map(|i| i.to_lowercase()).collect();
    let mut v: Vec<(String, String)> = reg::subkeys(LAYOUTS)
        .into_iter()
        .filter(|k| k.len() == 8 && k.bytes().all(|b| b.is_ascii_hexdigit()) && !k.to_lowercase().starts_with('e')) // e...: an old input method
        .filter_map(|k| {
            let id = format!("{}:{k}", &k[4..]).to_lowercase();
            let name = label(&language(lang_of(&id)?), &reg::get_text(&format!(r"{LAYOUTS}\{k}"), "Layout Text")?);
            (!used.contains(&id)).then_some((id, name))
        })
        .collect();
    v.sort_by_key(|x| x.1.to_lowercase());
    v
}

pub(crate) fn add_choices() -> (Vec<String>, Option<usize>) {
    (available().into_iter().map(|x| x.1).collect(), None)
}

fn install(id: &str, flags: u32) {
    if !api().is_some_and(|(_, _, f)| unsafe { f(wide(id).as_ptr(), flags) } != 0) {
        note(failed());
    }
}

pub(crate) fn add_keyboard(i: usize) {
    if let Some((id, _)) = available().get(i) {
        install(id, 0);
    }
}

pub(crate) fn remove_keyboard(id: &str) {
    if enabled().len() > 1 {
        install(id, REMOVE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_names_its_language() {
        assert_eq!(lang_of("0409:00000409"), Some(0x409));
        assert_eq!(lang_of("0411:{03B5835F-F03C-411B-9CE2-AA23E1171E36}{A76C93D9-5523-4E90-AAFA-4DB112F9AC76}"), Some(0x411));
        assert_eq!(lang_of("junk"), None);
        assert_eq!(label("Indonesian", ""), "Indonesian");
        assert_eq!(size_of::<Profile>(), 584);
    }

    /// Reads only: what Windows answers fits the structure above.
    #[test]
    fn windows_tells_its_layouts() {
        let on = enabled();
        assert!(!on.is_empty() && on.iter().all(|i| lang_of(i).is_some()), "{on:?}");
        assert!(on.iter().all(|i| !name(i).is_empty()));
        let more = available();
        assert!(more.len() > 50 && more.iter().all(|(id, _)| !on.iter().any(|o| o.eq_ignore_ascii_case(id))));
    }
}
