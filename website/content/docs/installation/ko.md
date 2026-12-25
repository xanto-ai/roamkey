---
title: macOS, Windows, Linux에 RoamKey 설치하고 업그레이드하기
description: macOS나 Windows 설치 파일로, 또는 Linux에서 RoamKey를 설치하고 권한과 방화벽을 설정하며 로그인 시 시작하도록 하고 이전 버전에서 업그레이드하는 방법입니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 설치와 업그레이드를 다룬 이 페이지의 제목과 어두운 배경 위의 RoamKey 로고
product: 0.19.2
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

[다운로드 페이지](/download/)에서 macOS나 Windows용 설치 파일을 받아 실행하세요. Linux용 패키지는 아직 없으므로 소스에서 RoamKey를 빌드해야 합니다. RoamKey는 스스로 업데이트하지 않습니다. 업그레이드하려면 모든 PC에서 RoamKey를 종료하고 이전 버전 위에 새 버전을 설치하세요. 설정, 연결, 승인은 유지됩니다.

## macOS

1. `.dmg`를 다운로드합니다. Apple 실리콘과 macOS 15 이상이 필요합니다. Intel Mac에서는 [소스에서 빌드](/docs/building-from-source/)하세요.
2. `.dmg`를 열고 `RoamKey.app`을 `Applications`로 드래그합니다.
3. 앱을 실행합니다. 릴리스 빌드는 Developer ID로 서명되고 Apple의 공증을 받았으므로, 확인되지 않은 개발자의 앱에 대해 macOS가 표시하는 경고 없이 열립니다.
4. RoamKey에 필요한 시스템 권한을 허용합니다. 손쉬운 사용이 아직 허용되지 않았으면 **RoamKey 준비하기** 창이 열립니다. 이 창에는 손쉬운 사용과 입력 모니터링이 현재 상태와 함께 나열되고, 각 항목에 **설정 열기** 버튼이 있어 시스템 설정의 해당 패널로 바로 이동합니다. 창은 저절로 새로 고쳐지며, 모두 허용되면 RoamKey가 스스로 재시작합니다.

![Mac의 ‘RoamKey 준비하기’ 창. RoamKey가 요청하는 두 가지 권한인 ‘손쉬운 사용’과 ‘입력 모니터링’이 모두 아직 허용되지 않았습니다](/media/window-permissions.en.webp)

권한에 관해 알아 두세요.

- 손쉬운 사용이 켜져 있는데 약 10초가 지나도 입력 모니터링이 여전히 "허용되지 않음"으로 표시되면, 창에 **RoamKey 재시작** 버튼이 나타납니다. RoamKey가 작동하려면 손쉬운 사용만으로 충분합니다.
- 창을 일찍 닫아도 괜찮습니다. 다음에 실행하면 다시 확인하며, 손쉬운 사용이 여전히 없으면 창을 다시 표시합니다.
- 다른 PC에서 복사한 파일을 Finder에 처음 붙여넣을 때, macOS는 RoamKey의 Finder 제어를 허용할지도 묻습니다. [파일 복사와 드래그](/docs/copying-files/#copy-and-paste)를 참고하세요.
- `.app` 번들에서 실행되지 않는 개발 빌드는 스스로 재시작하는 대신 종료한 다음 다시 열라고 안내합니다.

설치된 앱은 메뉴 막대 앱으로 실행되며 Dock에 아이콘을 계속 표시하지 않습니다. 메뉴 막대 항목을 사용해 RoamKey 창을 열거나 RoamKey를 종료하세요.

### 화면 보호기와 잠긴 Mac

이 Mac이 상대 PC를 제어하는 동안 RoamKey는 macOS가 유휴 상태의 화면 보호기를 시작하거나 디스플레이를 끄지 않게 합니다. 커서가 이 Mac으로 돌아오면 바로 끝납니다.

제어받던 PC가 절전 모드에 들어가거나 연결이 끊긴 뒤에 Mac이 잠기더라도, RoamKey는 입력 읽기를 해제하고 확인된 복구 상태를 그 PC에 표시합니다. Mac에 물리적으로 연결된 키보드를 사용하세요. Shift는 문제를 일으키지 않는 깨우기 키입니다. 그런 다음 상태를 기다리고, 그 PC가 계속 **잠김**으로 표시할 때만 Mac 암호를 입력하세요. 이 창에는 암호 입력란이 없으며, RoamKey는 암호를 읽거나 전송하지 않습니다. 상태가 **확인할 수 없음**이 되면 모니터를 Mac으로 전환하거나, 대신 Touch ID, Apple Watch 또는 하드웨어 입력 전환기를 사용하세요.

## Windows

1. `-setup.exe`를 다운로드해 실행합니다. 64비트 Windows 10 이상이 필요하며, 현재 사용자용으로 `%LOCALAPPDATA%\Programs\RoamKey`에 설치되고 관리자 권한이 필요하지 않습니다.
2. 설치 마지막 페이지에서 또는 시작 메뉴에서 RoamKey를 시작합니다.

더 새로운 설치 파일을 실행하면 설치된 버전을 교체하며, 먼저 RoamKey를 닫습니다. 제거해도 설정은 유지됩니다.

**알림 영역.** RoamKey 창을 닫아도 RoamKey는 종료되지 않습니다. 알림 영역("시스템 트레이")으로 숨겨지고 입력 공유를 계속합니다.

- 트레이 아이콘을 왼쪽 클릭하면 RoamKey 창이 표시되거나 숨겨집니다.
- 오른쪽 클릭하면 **RoamKey 열기**와 **RoamKey 종료**가 나옵니다. 입력 공유를 멈추는 방법은 이 메뉴에서 종료하는 것뿐입니다.
- Windows 11은 새 트레이 아이콘을 기본적으로 오버플로 창(`^` 화살표)에 넣습니다. 항상 보이게 하려면 RoamKey 아이콘을 그 창에서 작업 표시줄로 드래그하세요. 또는 설정 → 개인 설정 → 작업 표시줄 → 기타 시스템 트레이 아이콘에서 찾을 수 있습니다.

**Windows 방화벽.** RoamKey를 시작했을 때 방화벽에 이 프로그램의 규칙이 아직 없으면, 관리자 확인을 한 번 요청하고 TCP와 UDP에 대해 `roamkey.exe`를 허용하는 인바운드 규칙을 추가합니다. 거절하면 RoamKey는 다시 묻지 않습니다. 나중에 규칙을 추가하려면 관리자 권한 프롬프트에서 `roamkey firewall`을 실행하세요. `roamkey firewall --remove`는 규칙을 삭제하고, `--dry-run`은 명령을 출력만 합니다.

**Windows와 함께 시작.** RoamKey는 로그인할 때 시작되도록 스스로 등록하므로 직접 설정할 것이 없습니다. [로그인 시 열기](#launch-at-login)를 참고하세요.

## Linux

RoamKey는 아직 배포판 저장소(Arch, Fedora, nixpkgs)에 패키지로 올라 있지 않습니다. 소스에서 빌드하거나 Nix flake를 사용하세요. Nix flake는 [flake README](https://github.com/xanto-ai/roamkey/blob/v0.19.2/nix/README.md)에 설명되어 있습니다. 절차는 [소스에서 RoamKey 빌드하기](/docs/building-from-source/)에 있습니다.

빌드한 뒤에는 아래의 선택 명령으로 프로그램, 앱 아이콘, 데스크톱 항목, firewalld용 규칙을 설치할 수 있습니다. 이 규칙은 UDP에만 적용됩니다. 긴 텍스트를 쓰려면 같은 포트 번호의 TCP도 직접 허용하세요.

```sh
# install roamkey (replace path/to/ with the correct path)
sudo cp path/to/roamkey /usr/local/bin/

# install app icon
sudo mkdir -p /usr/local/share/icons/hicolor/scalable/apps
sudo cp roamkey-gtk/resources/com.roamkey.RoamKey.svg /usr/local/share/icons/hicolor/scalable/apps

# update icon cache
gtk-update-icon-cache /usr/local/share/icons/hicolor/

# install desktop entry
sudo mkdir -p /usr/local/share/applications
sudo cp roamkey/com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

## 로그인 시 열기

RoamKey는 로그인할 때 백그라운드에서 시작되므로, 제어받기만 하는 PC는 재부팅한 뒤 아무도 앱을 열지 않아도 준비됩니다. `--hidden`으로 시작하므로 메인 창은 없고 메뉴 막대나 트레이 아이콘만 있습니다. macOS에서는 시스템 권한이 하나라도 없으면 **RoamKey 준비하기** 창이 여전히 나타납니다.

기본값은 켜짐입니다. 끄려면 설정 창의 일반 섹션에서 **로그인 시 열기**를 끄거나, `config.toml`에서 `launch_at_login = false`로 설정하세요. 백그라운드 서비스는 시작할 때마다 로그인 항목을 설정 및 현재 프로그램 경로와 비교하며, 앱이 옮겨졌으면 항목을 바로잡습니다.

![설정 창의 ‘일반’ 그룹. 언어, 호스트 이름 및 포트, 인증서 지문, ‘로그인 시 열기’가 보입니다](/media/window-general.en.webp)

| 시스템 | 로그인 항목의 위치 |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`. `/usr/bin/open -g -a <bundle> --args --hidden`으로 `.app` 번들을 엽니다 |
| Windows | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 아래의 `RoamKey` 값. `"<path>\roamkey.exe" --hidden`을 실행합니다 |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop`(기본값 `~/.config/autostart/`). `roamkey --hidden`을 실행합니다 |

제한 사항은 다음과 같습니다.

- Flatpak 빌드는 로그인 시 시작되도록 스스로 등록하지 않습니다. 샌드박스가 설정 디렉터리와 프로그램 경로를 데스크톱에 보여 주지 않기 때문입니다. 원하면 데스크톱 환경의 자동 시작 설정을 사용하세요.
- `config.toml`에서 `launch_at_login`을 직접 `false`로 설정하면, 로그인 항목은 RoamKey가 다음에 시작될 때에야 제거됩니다. 설정 창의 스위치는 즉시 적용됩니다.
- Windows에서 프로그램 경로에 ASCII가 아닌 문자가 있으면(예: 중국어 사용자 이름) RoamKey가 `reg`와 `netsh`의 출력을 안정적으로 읽을 수 없습니다. 그러면 시작할 때마다 로그인 항목을 다시 쓰고, 규칙이 있는데도 일회성 방화벽 안내가 다시 나타날 수 있습니다. 모든 것은 계속 정상적으로 동작합니다.
- 소스 체크아웃에서 실행한 빌드(프로그램 경로가 `target` 디렉터리 아래에 있거나, macOS에서 `.app` 번들 밖에 있는 경우)는 등록되지 않습니다.

`--hidden`은 어떤 실행에서도 동작하며(`roamkey --hidden`), 환경 변수 `ROAMKEY_HIDDEN`도 같은 효과를 냅니다. Windows에서 트레이 아이콘을 만들 수 없으면 메인 창을 대신 표시하므로 앱에 계속 접근할 수 있습니다. 백그라운드 서비스는 이 플래그를 무시합니다.

## 새 버전으로 업그레이드

RoamKey는 스스로 업데이트하지 않습니다. RoamKey를 종료하고 이전 버전 위에 새 버전을 설치한 다음, 다른 PC에서도 똑같이 하세요. 모든 PC에서 같은 버전을 사용하세요.

### 직접 설정한 연결이 있는 버전에서

이미 있는 연결과 승인은 계속 동작하며 다시 설정할 것이 없습니다. RoamKey는 설정에 들어 있는 내용으로 화면을 정합니다.

- 나가는 연결이 있는 PC는 승인된 들어오는 PC가 함께 있더라도 **메인 PC**로 열립니다.
- 들어오는 승인만 있는 PC는 **제어받는 PC**로 열립니다.
- 둘 다 없는 PC는 홈 화면으로 열립니다.

승인된 PC는 이 PC가 이미 속해 있는 메인 PC로 간주됩니다. 묻지 않고 다시 연결되며, 다른 메인 PC는 먼저 사용자에게 물어야 합니다. 그런 메인 PC가 나타나 연결하고 스스로를 메인 PC라고 알리면, RoamKey는 그 PC를 이 PC의 메인 PC로 기록합니다.

이제 메인 PC는 직접 추가한 연결을 포함해 사용하도록 설정된 모든 연결을 적극적으로 유지합니다. 전에는 포인터가 그쪽으로 처음 움직일 때 연결했습니다. 그래서 모든 타일에 연결됨 또는 오프라인 상태가 정확히 표시됩니다. 메인 PC가 아닌 PC는 전과 똑같이 동작합니다.

이전 버전으로 돌아갈 수도 있습니다. 이전 버전은 새 설정 키를 무시하고 파일을 평소처럼 읽지만, 설정을 저장하는 즉시 그 키들을 버립니다. 그 뒤에 다시 업그레이드하면 역할은 내용으로부터 다시 정해지고, 연결에 기록된 지문도 다시 학습됩니다. 키는 [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md)에 설명되어 있습니다.

### 배치 캔버스가 없는 버전에서

다시 설정할 것은 없습니다. 메인 PC가 처음 시작될 때 RoamKey는 있는 내용으로 배치를 만듭니다. 메인 PC는 가운데에 놓이고, 각 연결은 그것이 가지고 있던 쪽(`position`)의 칸으로 갑니다. 두 연결의 쪽이 같았으면 두 번째 연결은 자동으로 배치됩니다. 배치는 바로 저장됩니다.

이미 있는 연결은 추가된 것으로 간주되므로 드래그해 넣지 않아도 연결됩니다. 제외했지만 추가하지는 않은 PC는 한 번 다시 묻습니다. 그 선택은 예전에는 RoamKey가 실행되는 동안에만 유지되었기 때문입니다.

RoamKey는 `position`을 메인 PC 옆의 쪽으로 계속 기록하며, 메인 PC 옆에 있지 않은 PC에 대해서는 바꾸지 않습니다. 그래서 캔버스가 없는 버전도 메인 PC에 맞닿은 PC를 그 PC가 있던 쪽에서 계속 찾습니다. 그런 버전으로 돌아가면 다음과 같은 결과가 따릅니다.

- 메인 PC에 맞닿지 않은 PC는 그곳에 배치할 수 없습니다. 각 PC는 메인 PC에 마지막으로 맞닿았던 쪽에 나타나며 다른 PC 위에 겹칠 수도 있고, 같은 쪽의 PC 두 대 중 하나만 켜집니다.
- `[arrangement]` 테이블과 다른 새 키는 무시되며, 이전 버전이 설정을 저장하는 즉시 사라집니다. 다시 업그레이드하면 배치는 위와 같이 `position`으로부터 다시 만들어지므로, 더 멀리 있던 PC는 다시 옮겨야 합니다.
- 새 PC에 대해 **허용**과 **무시**로 묻지만 캔버스는 없던 버전으로 돌아가면, 추가하지 않기로 한 PC는 재시작 후 다시 묻습니다. 메인 PC 변경 때 함께 와서 아직 연결되지 않은 PC에는 그 버전에서 "허용 대기 중"이 표시됩니다.

## Mousehop에서 업그레이드

RoamKey와 Mousehop은 프로토콜 식별자가 달라서 서로 연결할 수 없습니다. 모든 PC에서 Mousehop을 RoamKey로 함께 교체하세요.

RoamKey는 설정을 `$XDG_CONFIG_HOME/roamkey/`(Windows에서는 `%LOCALAPPDATA%\RoamKey\`)에 보관합니다. 이전 릴리스인 Mousehop은 `mousehop` 디렉터리를 사용했습니다. RoamKey는 시작할 때 두 조건이 충족되면 Mousehop 설정을 가져옵니다.

- RoamKey 자체 설정이 아직 없습니다. `roamkey.pem`이 없고 `config.toml`이 없거나 비어 있습니다.
- Mousehop 디렉터리가 있습니다.

그러면 RoamKey는 Mousehop의 `config.toml`과 인증서를 `roamkey.pem`으로 이름을 바꿔 복사합니다. Mousehop 디렉터리는 그대로 둡니다. 복사에 실패하면 일부만 복사된 파일을 제거하고 다음 시작 때 가져오기를 다시 시도합니다. `--config`를 지정했거나 RoamKey에 이미 인증서나 비어 있지 않은 `config.toml`이 있으면 아무것도 가져오지 않습니다.

인증서를 그대로 옮기므로 지문이 같게 유지되고, 연결과 승인은 기존 설정을 그대로 유지합니다. [공유 기본값](/docs/configuration/#sharing-defaults)을 참고하세요.
