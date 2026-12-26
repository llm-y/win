<p align="center"><img src="assets/winy.svg" alt="Winy" width="96"></p>

<h1 align="center">Winy</h1>

<p align="center"><b>더 가볍고 더 사적인 Windows.</b></p>

<p align="center"><a href="https://github.com/n0z0/winy/releases/latest"><b>다운로드</b></a> · <a href="https://n0z0.if.co.id/winy/">웹사이트</a></p>

<p align="center"><a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a> · <a href="README.ja.md">日本語</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文（台灣）</a> · <b>한국어</b> · <a href="README.fr.md">Français</a> · <a href="README.tr.md">Türkçe</a></p>

Winy는 작업 표시줄, 파일 검색, 파일 탐색기, 작업 관리자를 작고 빠른 프로그램으로 바꾸고 Windows가 Microsoft로 보내는 데이터를 끕니다. 무료, Windows 10 및 11(x64)용.

<p align="center"><img src="docs/screenshots/taskbar.webp" alt="Winy" width="100%"></p>

## 먼저 읽어 주세요

- Winy는 Windows의 중요한 부분을 변경합니다. 먼저 복원 지점을 만들거나 여분의 PC에서 시험해 보세요.
- 아직 코드 서명이 없어 SmartScreen이나 백신이 경고할 수 있습니다. 이 페이지에서만 다운로드하세요.
- **앱 제거**는 Windows 기본 앱을 영구히 삭제하며 되돌릴 수 없습니다.

## 설치

PowerShell을 열고 이 줄을 붙여 넣은 뒤 Enter를 누르세요. Windows가 권한을 물으면 **예**를 선택하세요.

```powershell
irm https://n0z0.if.co.id/winy/install.ps1 | iex
```

다운로드를 검증하고 원격 분석을 끈 뒤 Winy를 엽니다. PowerShell 없이: [최신 릴리스](https://github.com/n0z0/winy/releases/latest)에서 `Winy.exe`를 받아 관리자 권한으로 실행하세요.

망설여지면 설치 없이 15분 동안 사용해 보는 모드를 선택하세요.

## 무엇을 고를까요

한 번에 모두 고르지 마세요. 나중에 Winy를 다시 열어 추가할 수 있습니다.

| 선택 | 구성 요소 |
|---|---|
| **여기서 시작** | 디스크 분석, 사진 뷰어, 설정. Windows의 어떤 것도 대체하지 않으며 Win+I만 Winy 설정을 엽니다. |
| **선택 사항** | 작업 표시줄, 작업 관리자, 파일 검색, 파일 관리자. 제거하면 Windows 것이 돌아옵니다. Winy Drop은 무료 앱 LocalSend를 설치한 휴대폰과 파일을 주고받습니다. |
| **숙련자용** | 바탕 화면인 탐색기 대체. |
| **피하세요** | 확신이 없다면 앱 제거. |

## 업데이트

Winy는 매시간 업데이트를 확인해 스스로 설치합니다. 업데이트 중일 때와 끝났을 때 작은 창이 나타납니다. 버전은 Winy 작업 표시줄의 빈 곳을 마우스 오른쪽 버튼으로 클릭하면 볼 수 있습니다.

## 제거

- Winy를 열어 **Winy 제거**를 선택하거나 **설정 → 앱 → 설치된 앱 → Winy → 제거**로 이동하세요. 이전 Windows 설정은 돌아오지만 삭제한 앱은 돌아오지 않습니다.
- 작업 표시줄이나 바탕 화면이 없나요? Ctrl+Alt+Del → **작업 관리자** → **새 작업 실행**에서 `explorer.exe`를 입력한 뒤 Winy를 제거하세요.

## 개인 정보

Winy에는 원격 분석이 없습니다. 네트워크를 사용하는 경우는 [개인 정보 안내](CODE_SIGNING.md#privacy)에 있습니다. Windows 업데이트, Defender, SmartScreen은 PC를 보호하므로 켜져 있습니다.

## 도움말

문제가 있나요? [이슈를 열고](https://github.com/n0z0/winy/issues/new) Windows 버전과 설치한 항목을 알려 주세요.

개발자는 [DEV.md](DEV.md)를 참고하세요.

## 라이선스

[MIT](LICENSE-MIT) 또는 [Apache-2.0](LICENSE-APACHE). [Lemxy와 기여자들](CONTRIBUTORS.md)의 작업을 바탕으로 합니다.

Anthropic이 이 프로젝트를 AI 학습에 사용하는 것을 거부합니다: [성명](ANTHROPIC-AI-TRAINING-REFUSAL.md).
