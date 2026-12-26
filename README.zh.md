<p align="center"><img src="assets/winy.svg" alt="Winy" width="96"></p>

<h1 align="center">Winy</h1>

<p align="center"><b>更轻、更保护隐私的 Windows。</b></p>

<p align="center"><a href="https://github.com/n0z0/winy/releases/latest"><b>下载</b></a> · <a href="https://n0z0.if.co.id/winy/">网站</a></p>

<p align="center"><a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a> · <a href="README.ja.md">日本語</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <b>简体中文</b> · <a href="README.zh-TW.md">繁體中文（台灣）</a> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <a href="README.tr.md">Türkçe</a></p>

Winy 用小巧快速的程序替换任务栏、文件搜索、文件资源管理器和任务管理器，并关闭 Windows 向 Microsoft 发送的数据。免费，适用于 Windows 10 和 11（x64）。

<p align="center"><img src="docs/screenshots/taskbar.webp" alt="Winy" width="100%"></p>

## 请先阅读

- Winy 会更改 Windows 的重要部分。请先创建还原点，或在备用电脑上试用。
- 程序尚未进行代码签名，SmartScreen 或杀毒软件可能会发出警告。请只从本页面下载。
- **移除应用**会永久删除 Windows 自带的应用，无法撤销。

## 安装

打开 PowerShell，粘贴下面这行并按 Enter。Windows 请求权限时选择**是**。

```powershell
irm https://n0z0.if.co.id/winy/install.ps1 | iex
```

该命令会校验下载、关闭遥测并打开 Winy。不用 PowerShell：从[最新版本](https://github.com/n0z0/winy/releases/latest)下载 `Winy.exe`，以管理员身份运行。

不确定？可选择免安装试用 15 分钟。

## 该选哪些

不要一次全选。以后再次打开 Winy 就能添加。

| 选择 | 组件 |
|---|---|
| **从这些开始** | 磁盘分析、照片查看器和设置。它们不替换 Windows 的任何部分，只是 Win+I 会打开 Winy 设置。 |
| **可选** | 任务栏、任务管理器、文件搜索和文件管理器。移除后 Windows 自带的会恢复。Winy Drop 可与装有免费应用 LocalSend 的手机互传文件。 |
| **有经验的用户** | 替换作为桌面的资源管理器。 |
| **避免** | 移除应用，除非您很确定。 |

## 更新

Winy 每小时检查更新并自动安装。更新进行中和完成时会显示一个小窗口。右键单击 Winy 任务栏的空白处可查看版本。

## 卸载

- 打开 Winy 并选择**移除 Winy**，或前往**设置 → 应用 → 安装的应用 → Winy → 卸载**。原来的 Windows 设置会恢复；已删除的应用不会恢复。
- 没有任务栏或桌面？按 Ctrl+Alt+Del → **任务管理器** → **运行新任务**，输入 `explorer.exe`，然后移除 Winy。

## 隐私

Winy 没有遥测。它何时使用网络见[隐私说明](CODE_SIGNING.md#privacy)。Windows 更新、Defender 和 SmartScreen 保持开启，因为它们保护您的电脑。

## 帮助

遇到问题？请[提交 issue](https://github.com/n0z0/winy/issues/new)，说明 Windows 版本和已安装的组件。

开发者请看 [DEV.md](DEV.md)。

## 许可证

[MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE)。基于 [Lemxy 和贡献者](CONTRIBUTORS.md)的成果。

拒绝 Anthropic 将本项目用于 AI 训练：[声明](ANTHROPIC-AI-TRAINING-REFUSAL.md)。
