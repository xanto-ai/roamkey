---
title: "macOS, Windows, Linux에서의 RoamKey: 무엇이 어디서 되는가"
description: RoamKey가 지원하는 시스템과 Linux 데스크톱, 시스템별로 할 수 있는 일, 알려진 문제, 데스크톱마다 RoamKey가 사용하는 백엔드를 설명합니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 지원하는 시스템을 다룬 이 페이지의 제목과 어두운 배경 위의 RoamKey 로고
product: 0.19.5
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

RoamKey는 macOS, Windows, Linux에서 실행됩니다. macOS와 Windows에는 설치 파일이 있고, Linux는 소스에서 빌드합니다. Linux PC는 지원되는 Wayland 데스크톱에서는 메인 PC가 될 수 있지만 X11에서는 제어받을 수만 있습니다. 파일 복사는 macOS와 Windows에서 동작하며 Linux에서는 아직 지원하지 않습니다. 휴대폰이나 태블릿용 버전은 없습니다.

## 무엇이 어디서 되는가

| 기능 | macOS | Windows | Linux |
| --- | --- | --- | --- |
| 다른 PC 제어 | 가능 | 가능 | Wayland만 가능, X11은 불가 |
| 제어받기 | 가능 | 가능 | Wayland와 X11 모두 가능 |
| 클립보드 텍스트 | 가능 | 가능 | 가능 |
| 파일 복사와 드래그 | 가능 | 새 기능, 테스트 필요 | 아직 안 됨 |
| 여러 PC 배치 | 가능 | 가능 | 아직 테스트되지 않음 |

클립보드 동기화는 한 번에 100 MiB까지의 일반 텍스트와 파일을 지원합니다. 이미지와 서식 있는 텍스트는 동기화되지 않습니다.

![가운데 Windows PC에 연결된 키보드와 마우스 하나로 Mac 노트북과 Linux PC까지 제어하는 모습. Linux가 포함된 여러 PC의 배치는 아직 테스트되지 않았습니다](/media/three-systems.webp)

## 지원하는 시스템과 데스크톱

- **macOS**: 설치 파일에는 Apple 실리콘과 macOS 15 이상이 필요합니다. Intel Mac에서는 RoamKey를 소스에서 빌드하세요.
- **Windows**: 설치 파일에는 64비트 Windows 10 이상이 필요합니다.
- **Linux**: GNOME 45 이상, KDE Plasma 6.1 이상, 그리고 Sway 1.8 이상, Hyprland, Wayfire를 포함한 대부분의 wlroots 기반 컴포지터. 아직 Linux 패키지는 없습니다. [소스에서 RoamKey 빌드하기](/docs/building-from-source/)를 참고하세요.

설치 방법은 [RoamKey 설치](/docs/installation/)에 있습니다.

## 알려진 문제

- **X11**은 현재 입력 에뮬레이션만 지원합니다. X11의 PC는 받는 쪽으로만 쓸 수 있습니다. 제어받을 수는 있지만 다른 PC를 제어할 수는 없습니다.
- **Sway와 그 밖의 wlroots 기반 컴포지터.** 받는 쪽에 libei가 없는 컴포지터는 현재 클라이언트 쪽에서 보조 키 이벤트를 처리하지 않습니다. 그러면 보내는 PC가 `layer-shell` 백엔드를 사용하지 않을 때 Ctrl, Shift, Alt, Super 키가 동작하지 않습니다.
- **Wayfire.** 최신 버전의 [Wayfire](https://github.com/WayfireWM/wayfire)를 사용하고(10월 23일보다 새로워야 합니다) Wayfire 설정의 플러그인 목록에 `shortcuts-inhibit`을 추가하세요. 그러지 않으면 입력 읽기가 동작하지 않습니다.
- **Windows.** 실제 마우스가 연결되어 있지 않은 Windows 시스템에 입력을 보내면 마우스 커서가 보이지 않습니다.
- **PC 배치.** 캔버스, 여러 PC 건너가기, 바탕화면 타일은 Linux에서 아직 테스트되지 않았으며 설명과 다르게 동작할 수 있습니다. 배치의 다른 제한 사항은 [PC 배치하기](/docs/arranging-computers/#limits)에 있습니다.
- **긴 텍스트.** 몇 킬로바이트보다 긴 텍스트를 복사하는 것은 새 기능입니다. 지금까지는 macOS에서만 테스트되었고 Windows나 Linux에서는 아직 테스트되지 않았으며, Linux에서는 몇 가지 제한이 더 있습니다. [긴 텍스트](/docs/clipboard-sync/#long-text)를 참고하세요.
- **파일.** 파일 복사와 드래그의 제한 사항은 [파일 복사와 드래그](/docs/copying-files/)에 있습니다.

## 휴대폰과 태블릿

RoamKey는 macOS, Windows, Linux용 데스크톱 소프트웨어입니다. 휴대폰이나 태블릿용 버전은 없습니다.

## 캡처와 에뮬레이션 백엔드

이벤트를 보내려면 PC에 입력 읽기(캡처) 백엔드가 필요합니다. 이벤트를 받으려면 입력 에뮬레이션 백엔드와 입력 읽기 백엔드가 필요합니다. RoamKey는 사용 중인 데스크톱 환경이나 컴포지터에 따라 알맞은 백엔드를 자동으로 고릅니다.

### 입력 에뮬레이션

| 데스크톱 | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | 가능 | | | | | |
| Wayland (KDE) | | 가능 | 가능 | | | |
| Wayland (GNOME) | | 가능 | 가능 | | | |
| Windows | | | | 가능 | | |
| macOS | | | | | 가능 | |
| X11 | | | | | | 가능 |

- `wlroots`는 [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1)과 [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1) 프로토콜을 사용합니다. 대부분의 wlroots 기반 컴포지터에 있습니다.
- `libei`는 [libei](https://gitlab.freedesktop.org/libinput/libei)를 사용합니다. GNOME 45 이상과 KDE Plasma 6.1 이상에서 사용할 수 있습니다.
- `xdp`는 [freedesktop remote-desktop portal](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop)을 사용합니다. GNOME과 Plasma에서 사용할 수 있습니다.
- `x11`, `windows`, `macos`는 각각 X11 세션, Windows, macOS용 백엔드입니다.

### 입력 읽기

| 데스크톱 | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | 가능 | | | | |
| Wayland (KDE) | 가능 | 가능 | | | |
| Wayland (GNOME) | | 가능 | | | |
| Windows | | | 가능 | | |
| macOS | | | | 가능 | |
| X11 | | | | | 아직 안 됨 |

- `layer-shell`은 [layer-shell 프로토콜](https://wayland.app/protocols/wlr-layer-shell-unstable-v1)을 사용해 커서를 붙잡기 위해 디스플레이 가장자리에 폭 1픽셀의 창을 만듭니다.
- `libei`는 [libei](https://gitlab.freedesktop.org/libinput/libei)를 사용합니다. GNOME 45 이상과 KDE Plasma 6.1 이상에서 사용할 수 있습니다.
- `windows`와 `macos`는 각각 Windows와 macOS의 입력 읽기 백엔드입니다.
- `x11` 입력 읽기는 아직 사용할 수 없으며 작업 중입니다.
- Hyprland에서는 모니터를 연결하거나 분리할 때 포털을 통한 입력 읽기가 방해받을 수 있으므로 RoamKey가 자동으로 `layer-shell` 입력 읽기를 우선합니다. 백엔드를 명시적으로 선택하면 그것이 여전히 우선합니다.
- 현재 버전을 실행하는 PC는 모니터 배치 전체를 서로 교환합니다. 그러면 화면에 들어가고, 돌아오고, 커서를 놓는 동작이 모니터가 어긋나 있거나 음수 좌표에 있을 때도 실제 바깥쪽 가장자리를 따릅니다. 이전 버전의 상대 PC는 계속 모든 디스플레이를 감싸는 사각형을 사용합니다.
- `layer-shell`에서 RoamKey가 로컬 대체 수단으로 포인터를 이 PC로 돌려줄 때, 컴포지터에 가상 포인터 입력이 있으면 포인터 잠금을 해제한 뒤 커서를 현재 디스플레이 가장자리에 놓습니다. 다른 컴포지터는 포인터 잠금의 위치 힌트를 사용합니다.
