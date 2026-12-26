# wintools

One exe (`wintools.exe`) that holds Notepad, Calculator, Registry Editor, Event Viewer, Device Manager, Disk Management, a PDF reader, the media
player and the notification card; the first argument picks the tool (`wintools <notepad|calc|regedit|events|devices|disks|player|pdf|clock|recorder|paint|notify> [args]`).
The installer also registers it as the stand-in for the Windows programs through IFEO (`redirect.rs`; `mmc.exe` only for
eventvwr/devmgmt/diskmgmt.msc, the rest passes through).
Test with `scripts\check.ps1 -p wintools`.

Disk and registry tools change a real system: `disks/` formats and deletes partitions, `regedit/` and `regperm.rs` write the
registry. Do not run those paths to try a change; test pure logic only. Every registry delete is backed up to a `.reg` first: keep that.

| File under `src/` | What |
|---|---|
| `main.rs` | argument dispatch; tool order = icon resource ids in `app.rc` |
| `gui/` | the Win32 wrappers every tool uses: window, controls (`controls.rs`), dialogs (`dialogs.rs`) |
| `theme/`, `anim.rs`, `draw.rs` | painting in the style from `common::style` (`theme/mod.rs`, `theme/paint.rs`); motion; hand-painted surfaces |
| `sci/` | the text box: Scintilla from `vendor/scintilla/` (built by `build.rs`), its messages and helpers. Positions are UTF-8 bytes |
| `notepad/` | the editor. `ids.rs` command numbers, `texts.rs` their words, `keys.rs` shortcuts, `menus.rs` where they stand, `commands.rs` what they do; `editing.rs` + `lines.rs` (pure) work on the text; `look.rs` colours and margins, `lang/` languages; `find/` bar, list, folder search; `split.rs` two panes; `prefs.rs` settings (`notepad.ini`); `window.rs` messages; `tabs.rs`, `same_file.rs`, `codec.rs`, `conflict.rs`, `print.rs`, `macros.rs`, `session*.rs` |
| `notepad/chrome.rs` | the frame: the tabs stand in the title bar, the three buttons are painted here and answered as Windows' own |
| `notepad/preview/` | the Markdown preview beside the text: `marks.rs` + `inline.rs` + `page.rs` (pure) turn it into RTF, `mod.rs` shows it in Windows' rich text box, loaded only when used. It fetches nothing: pictures are named, not shown. A link is found by its colour (`link_of`) |
| `calc/` | standard, scientific, programmer, converter (`mod.rs`, `eval.rs`, `num.rs`: whole numbers kept exact, `ui.rs`) |
| `regedit/`, `regsearch.rs`, `regperm.rs` | registry editor (`mod.rs`, `ops.rs`, `value.rs`, `multi.rs`), search, permissions |
| `events.rs` | event log viewer |
| `devices.rs`, `devices/menu.rs`, `disks/` | Device Manager and its right-click menu, Disk Management (`disks/mod.rs`, `disks/ops.rs`, the picture in `disks/map.rs`) |
| `player/` | audio and video through Media Foundation (MFPlay): `mod.rs`, `gdip.rs`, `icons.rs`, `layout.rs`, `media.rs`, `paint.rs`, `playlist.rs`, `state.rs`, `wndproc.rs` |
| `pdf/` | PDF reader drawn by Windows' own engine (Windows.Data.Pdf): `engine.rs` its thread, `pages.rs` where pages stand (pure), `picture.rs` a drawn page, `view.rs` what is shown, `bar.rs` the strip that is the title bar too, `paper.rs` printing. It has no text search or selection: that engine gives pictures only |
| `clock/` | alarms, timer, stopwatch: `state.rs` numbers and stopwatch (pure), `parts.rs` what stands where (pure), `window.rs`, `ring.rs` the window that rings. The list and its rules are `common/src/alarm.rs`; topbar looks at it once a second and starts `wintools clock --ring <line>`; change the list only with `alarm::edit` |
| `recorder/` | sound recorder: `mic.rs` WASAPI, open only while recording, `m4a.rs` AAC file by Media Foundation and its length, `session.rs` the thread between them, `files.rs` Music\Recordings, `parts.rs`, `window.rs` |
| `paint/` | picture editor: `picture.rs` pixels, `history.rs` undo (only the changed area), `view.rs` zoom and sizes (all pure), `state.rs` + `chosen.rs` what presses and letters do, `gdip.rs` drawing and files by GDI+, `clip.rs` clipboard and WIC for WebP and HEIC, `bar.rs`, `screen.rs`, `window.rs` |
| `sheet.rs` | the look of clock and recorder: a list of parts (`Look`) that is drawn and clicked |
| `notify/` | `notify <title> <text> [--open <file or link>]` card and history (`mod.rs`, `centre.rs`, `history.rs`, `toast.rs`) |
| `redirect.rs` | standing in for Windows programs (IFEO) |

In Notepad use `edit()` for the box in use (the right pane counts) and `doc().edit` for the tab's own box, which carries the
"edited" mark. A new command needs an id, its words, a place in `menus.rs` and an arm in `commands.rs`; the test in `menus.rs` finds a missing word.

"Edit in Winypad" on a file: Winy Explorer's own menu (`menus/launch.rs`) and `*\shell\WinyNotepad` for Windows' menu. The
installer blocks the entry of Microsoft's Store app (`common::assoc::STORE_NOTEPAD_MENU`), which starts that app past our redirect.
