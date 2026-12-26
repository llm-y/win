# Winy for developers

User guide: [README.md](README.md). How to contribute: [CONTRIBUTING.md](CONTRIBUTING.md). Internals: [docs/agents/architecture.md](docs/agents/architecture.md) and [gotchas.md](docs/agents/gotchas.md).

One installer, `Winy.exe` (crate `plugin-launcher`), carries every program and installs the ones the user picks. Each component saves the Windows values it changes, and uninstalling puts them back.

## Components

| Component | What it is | What it changes in Windows |
|---|---|---|
| `topbar` | Taskbar, Start, quick settings, notifications, screen recording. Brings `reshell` (hotkeys, puts the taskbar back if the bar dies) and `rs-du` | Hides the taskbar; adds a block to the PowerShell profile |
| `rust-search` | File search on NTFS drives (Alt+Space), launcher, mods | Disables the Windows Search service, blocks `SearchHost.exe` |
| `rust-explorer` | File manager and desktop (Winy Explorer). Needs `topbar` | Replaces Explorer as the shell; changes the start of InventorySvc and DoSvc and the svchost grouping threshold |
| `rust-explorer-app` | The file manager alone | Nothing |
| `rtaskmgr-win32` | Task Manager, with a Speed page of reversible switches | Redirects `taskmgr.exe` (IFEO) |
| `rust-settings` | Settings, including secure DNS, browser rules and the upload guard (the taskbar shows its warning) | Win+I opens it. Its switches change the system only on a click |
| `wiztree`, `photoview` | Disk map, photo viewer | `photoview` joins "Open with" |
| `wintools` | Notepad, Calculator, Registry Editor, Event Viewer and more | Redirects those programs (IFEO) |
| `rust-shortcuts` | Editor for the shortcuts of the Winy programs | Nothing |
| `winy-drop` | Sends files to phones and PCs on the local network and receives them. Speaks the LocalSend protocol | Two firewall rules: port 53317, this program, local network only |
| `debloat` | Turns off telemetry, error reports, Copilot, Recall, ads | Services, scheduled tasks, policies; undone on uninstall |
| `purge` | Removes bundled apps | **Cannot be undone** |

`scripts\install-touches.ps1 <component>` lists what an install touches, read from the source.

## Build and test

Windows x64, Rust stable 1.85 or later with the MSVC toolchain.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1   # target\release\plugin-launcher.exe with everything inside
powershell -ExecutionPolicy Bypass -File scripts\check.ps1       # clippy and all tests, as CI does
```

Close a running installer before building. Try changes to installing, updating or the shell in a virtual machine.

| Script | What it does |
|---|---|
| `build-plugins.ps1` | the programs only, into `payload\` |
| `update-plugin.ps1 <name>` | rebuilds and reinstalls one installed component (asks for admin rights) |
| `user-mode.ps1`, `dev-update.ps1` | run the shell programs from `%LOCALAPPDATA%` without admin rights |
| `shot-window.ps1 <program> out.png` | a picture of a window |
| `bench.ps1` | search and Task Manager benchmark |

## Layout

```
src/          the installer: plugin table (main.rs), install and undo code (install/), command line, window, updates
common/       winy-common: translations, styles, registry, services, NTFS reader
plugins/      the programs, one crate each
ReShell/      hotkeys and the taskbar safety net
mods/ store/  search mods and the app store index
payload.txt   the list of embedded programs
```

One Cargo workspace, except `plugins/rust-search` and `vendor/rust-glass`.

## Command line

In a terminal with administrator rights, in `%ProgramFiles%\Winy`:

```
Winy.exe list
Winy.exe install <name>... --yes          without --yes it only prints the warnings; `all` = the default ones
Winy.exe install <name>... --dry-run --json
Winy.exe update <name>|all
Winy.exe uninstall <name>
Winy.exe rollback --yes                   removes everything
Winy.exe try [minutes]                    runs the bar from a temporary folder
Winy.exe autoupdate [on|off]              checks now, or switches the hourly check
```

Exit codes: 0 done, 1 something failed, 2 wrong arguments or no `--yes`. Log: `%ProgramData%\plugin-launcher\install.log`.

## Releases

Every push to `main` that changes more than documents becomes a release: `.github/workflows/release.yml` picks the next version, builds, tests, signs the manifest with the `UPDATE_SIGNING_KEY` secret and publishes. Installed copies check every hour and accept only files signed with that key (`update-key.pub`), so a push reaches users within about an hour of the release.

## Adding things

- **A component:** a crate in `plugins/<name>` (listed in the root `Cargo.toml`), a line in `payload.txt`, install and undo code in `src/install/<name>.rs`, an entry in `PLUGINS` in `src/main.rs`.
- **A text:** `t!("русский", "english", ja: "日本語", …)` or `tf!(…)`. Russian and English are required; a missing language shows English. Languages are the `Lang` enum in `common/src/lib.rs`.
- **A search mod:** [mods/README.md](mods/README.md). **An app for the store:** [docs/store.md](docs/store.md).
- **The README** exists in ten languages: change them together.
