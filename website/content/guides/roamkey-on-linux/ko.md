---
title: "Linux에서 RoamKey 사용하기: Wayland, X11, 소스에서 빌드"
description: Wayland와 X11의 Linux에서 RoamKey가 하는 일, 아직 되지 않는 것, 패키지가 없으므로 소스에서 빌드하는 방법을 설명합니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 이 가이드의 제목과 RoamKey 로고
topic: t005
product: 0.19.2
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

RoamKey는 Linux에서 실행되지만 아직 패키지가 없으므로 소스에서 빌드해야 합니다. Wayland에서는 Linux PC가 다른 PC를 제어할 수도, 제어받을 수도 있습니다. X11에서는 제어받을 수만 있습니다. 클립보드 텍스트는 동작합니다. 파일 복사는 Linux에서 아직 지원하지 않으며, 여러 PC 배치도 그곳에서는 테스트되지 않았습니다.

## Linux에서 되는 것

| 기능 | Linux에서 |
| --- | --- |
| 다른 PC 제어 | Wayland에서는 가능, X11에서는 불가 |
| 제어받기 | Wayland와 X11 모두 가능 |
| 클립보드 텍스트 | 가능 |
| 파일 복사와 드래그 | 아직 안 됨 |
| 여러 PC 배치 | 아직 테스트되지 않음 |
| 설치 파일 또는 패키지 | 없음. 소스에서 빌드 |

세 시스템 모두의 같은 표는 [OS 지원](/docs/os-support/)에 있습니다.

![가운데 Windows PC에 연결된 키보드와 마우스 하나로 Mac 노트북과 Linux PC까지 제어하는 모습. Linux가 포함된 여러 PC의 배치는 아직 테스트되지 않았습니다](/media/three-systems.webp)

## Wayland에서

다음 데스크톱을 지원합니다.

- GNOME 45 이상
- KDE Plasma 6.1 이상
- Sway 1.8 이상, Hyprland, Wayfire를 포함한 대부분의 wlroots 기반 컴포지터

RoamKey는 데스크톱에 따라 입력을 읽고 재생하는 방법을 스스로 고릅니다. GNOME과 KDE Plasma에서는 libei를 사용하며, 입력을 재생할 때는 데스크톱의 `RemoteDesktop` 포털을 쓸 수도 있습니다. wlroots 컴포지터에서는 입력을 읽는 데 layer-shell 프로토콜을, 재생하는 데 wlroots의 가상 포인터와 키보드 프로토콜을 사용합니다.

알려진 문제가 세 가지 있습니다.

- **wlroots 컴포지터의 보조 키.** libei를 지원하지 않는 wlroots 컴포지터가 제어받는 PC일 때는, 입력을 보내는 PC가 layer-shell 방식을 사용하는 경우에만 보조 키 Ctrl, Shift, Alt, Super를 처리합니다. 다른 보내는 PC에서는 이 키들이 동작하지 않습니다.
- **Wayfire.** 최신 버전을 사용하고 Wayfire 설정의 플러그인 목록에 `shortcuts-inhibit`을 추가하세요. 그러지 않으면 RoamKey가 입력을 읽을 수 없습니다.
- **여러 PC 배치.** 캔버스, 여러 PC를 연달아 건너가기, 바탕화면 타일은 Linux에서 테스트되지 않았습니다. 그곳에서는 설명과 다르게 동작할 수 있습니다.

## X11에서

X11에서 RoamKey는 입력을 재생할 수는 있지만 읽을 수는 없습니다. 실제로는 X11 PC를 macOS, Windows 또는 Wayland의 Linux에서 실행되는 메인 PC가 제어할 수 있고, X11 PC 자신의 키보드와 마우스는 다른 PC로 넘어갈 수 없습니다. X11에서 입력을 읽는 기능은 로드맵에 있으며 아직 완료되지 않았습니다.

## 소스에서 빌드하기

RoamKey는 아직 Arch, Fedora, nixpkgs의 패키지 저장소에 없습니다. Rust와 GTK 4 및 libadwaita의 개발 패키지가 필요합니다. 그런 다음 명령 하나로 빌드하고 설치합니다.

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

프로그램은 `~/.cargo/bin`에 설치됩니다. Debian과 Ubuntu, Arch, Fedora, Nix의 패키지 이름은 [소스에서 빌드하기](/docs/building-from-source/)에 있습니다.

## 빌드한 뒤

- **시작.** `roamkey`를 실행합니다. 창이 열리며 절차는 다른 시스템과 같습니다. [시작하기](/docs/getting-started/)를 참고하세요.
- **방화벽.** RoamKey는 다른 포트를 고르지 않는 한 UDP 포트 4252를 사용하며, 긴 텍스트에는 같은 포트 번호의 TCP를 사용합니다. `sudo roamkey firewall`을 실행하세요. ufw나 firewalld에서는 규칙을 직접 추가하고, nftables나 iptables에서는 명령만 출력하므로 직접 실행해야 합니다. 이 명령은 UDP만 엽니다. 긴 텍스트를 쓰려면 같은 포트 번호의 TCP도 직접 허용하세요.
- **로그인 시 시작.** RoamKey는 `~/.config/autostart/`의 파일로 로그인할 때 시작되도록 스스로 등록합니다. 소스 체크아웃의 `target` 디렉터리에서 실행하는 복사본은 등록되지 않습니다.
- **창 없이.** `roamkey daemon`은 RoamKey를 백그라운드에서 실행합니다. 예를 들어 systemd 사용자 서비스로 쓸 수 있습니다. [명령줄](/docs/command-line/)을 참고하세요.
- **설정과 로그.** 설정 파일은 `~/.config/roamkey/config.toml`이고 로그는 `~/.local/state/roamkey/`에 있습니다. [설정](/docs/configuration/)을 참고하세요.

## 아직 되지 않는 것

- **파일.** Linux PC는 파일 복사나 드래그에 참여하지 않습니다. 키보드, 마우스, 클립보드 텍스트는 평소처럼 동작합니다. 다른 PC의 설정에서 Linux PC에 대해서는 **파일 보내기**와 **파일 받기**를 쓸 수 없으며 회색으로 표시됩니다.
- **긴 텍스트, 아직 테스트되지 않음.** 몇 킬로바이트보다 긴 텍스트를 복사하는 것은 새 기능이며 Linux에서는 아직 테스트되지 않았습니다. Linux에만 적용되는 제한도 몇 가지 있습니다. 제한은 [클립보드 동기화](/docs/clipboard-sync/#long-text)에 나열되어 있습니다.
- **X11에서 메인 PC 되기.** 위를 참고하세요.
- **패키지.** 아직 Linux 패키지가 없으며 RoamKey는 스스로 업데이트하지 않습니다. 업그레이드하려면 RoamKey를 종료하고 새 버전을 빌드해 이전 버전 위에 설치하세요. 모든 PC에서 같은 버전을 사용하세요.
- **일부 텍스트의 한국어 번역.** 데스크톱 항목은 영어, 독일어, 중국어 간체로만 있습니다.

RoamKey의 여러 부분은 아직 Linux에서 테스트되지 않았습니다. 사용하는 데스크톱에서 무언가 동작하지 않으면 [GitHub에서 이슈를 열고](https://github.com/xanto-ai/roamkey/issues) 배포판, 데스크톱, 세션이 Wayland인지 X11인지 알려 주세요. 지금은 Linux 데스크톱에서 온 보고가 가장 도움이 됩니다.
