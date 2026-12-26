<p align="center"><img src="assets/winy.svg" alt="Winy" width="96"></p>

<h1 align="center">Winy</h1>

<p align="center"><b>A lighter, more private Windows.</b></p>

<p align="center"><a href="https://github.com/n0z0/winy/releases/latest"><b>Download</b></a> · <a href="https://n0z0.if.co.id/winy/">Website</a></p>

<p align="center"><b>English</b> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a> · <a href="README.ja.md">日本語</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文（台灣）</a> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <a href="README.tr.md">Türkçe</a></p>

Winy replaces the taskbar, file search, File Explorer and Task Manager with small, fast programs, and turns off the data Windows sends to Microsoft. Free, for Windows 10 and 11 (x64).

<p align="center"><img src="docs/screenshots/taskbar.webp" alt="Winy" width="100%"></p>

## Read this first

- Winy changes important parts of Windows. Make a restore point first, or try it on a spare PC.
- The program is not code-signed yet, so SmartScreen or your antivirus may warn you. Download it only from this page.
- **Remove apps** deletes bundled Windows apps for good. It cannot be undone.

## Install

Open PowerShell, paste this and press Enter. Choose **Yes** when Windows asks for permission.

```powershell
irm https://n0z0.if.co.id/winy/install.ps1 | iex
```

It checks the download, turns off telemetry and opens Winy. Without PowerShell: download `Winy.exe` from the [latest release](https://github.com/n0z0/winy/releases/latest) and run it as administrator.

Not sure? Choose **Try for 15 minutes**: nothing is installed.

## What to choose

Do not pick everything at once. You can add more later by opening Winy again.

| Choice | Components |
|---|---|
| **Start with these** | Disk analysis, photo viewer and Settings. They replace nothing in Windows, except that Win+I opens Winy Settings. |
| **Optional** | Taskbar, Task Manager, file search and file manager. Taking them out brings the Windows ones back. Winy Drop sends files to and from your phone, with the free app LocalSend on it. |
| **Experienced users** | Replacing Explorer as the desktop. |
| **Avoid** | Remove apps, unless you are sure. |

## Update

Winy looks for updates every hour and installs them by itself. A small window shows when it is updating and when it is done. To see the version, right-click an empty part of the Winy taskbar.

## Remove

- Open Winy and choose **Remove Winy**, or go to **Settings → Apps → Installed apps → Winy → Uninstall**. The old Windows settings come back; apps deleted with Remove apps do not.
- No taskbar or desktop? Press Ctrl+Alt+Del → **Task Manager** → **Run new task**, type `explorer.exe`, then remove Winy.

## Privacy

Winy has no telemetry. When it uses the network is listed in the [privacy notes](CODE_SIGNING.md#privacy). Windows Update, Defender and SmartScreen stay on, because they keep your PC safe.

## Help

Something is wrong? [Open an issue](https://github.com/n0z0/winy/issues/new) and say which Windows version you have and what you installed.

Developers: see [DEV.md](DEV.md).

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Based on the work of [Lemxy and contributors](CONTRIBUTORS.md).

Use of this project for AI training by Anthropic is refused: [statement](ANTHROPIC-AI-TRAINING-REFUSAL.md).
