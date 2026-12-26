//! What the PLUGINS table is made of.
use crate::*;

/// A text in all languages (ru, en, ja, pt, zh) for static tables: `.get()` picks the current one.
#[derive(Clone, Copy)]
pub(crate) struct Tr(pub(crate) &'static str, pub(crate) &'static str, pub(crate) &'static str, pub(crate) &'static str, pub(crate) &'static str);
impl Tr {
    pub(crate) fn get(&self) -> &'static str {
        i18n::tables::extra(self.1, t!(self.0, self.1, ja: self.2, pt: self.3, zh: self.4))
    }
}

pub(crate) struct Plugin {
    pub(crate) name: &'static str,
    pub(crate) desc: Tr,
    pub(crate) warn: Tr, // shown in a confirmation box before install
    pub(crate) installed: fn() -> bool,
    pub(crate) actions: Option<(fn() -> Result<(), String>, fn() -> Result<(), String>)>, // (install, uninstall); None = stub
    pub(crate) settings: bool, // shows a gear button that opens the plugin's settings panel
    pub(crate) bulk: bool, // visible in the window and eligible for bulk install; false = command line only
    pub(crate) glyph: &'static str, // Segoe MDL2 Assets icon
    pub(crate) title: Tr,
    pub(crate) group: u8, // the window's section: SHELL, REPLACE, APPS or CLEANUP
}
// the window's sections, top down
pub(crate) const SHELL: u8 = 0; // the bar and the Explorer replacement
pub(crate) const REPLACE: u8 = 1; // open in place of Windows programs
pub(crate) const APPS: u8 = 2; // change nothing in Windows
pub(crate) const CLEANUP: u8 = 3; // turn off or remove parts of Windows
