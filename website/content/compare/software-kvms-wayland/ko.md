---
title: Wayland에서 작동하는 소프트웨어 KVM은 무엇인가요?
description: Wayland에서 RoamKey, Deskflow, Lan Mouse, Input Leap, Barrier를 비교하고 컴포지터 요구 사항과 제한을 설명합니다.
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: 호스트를 중심으로 Linux, macOS, Windows 컴퓨터가 배치된 RoamKey 화면
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Wayland는 여러 컴포지터 세션을 가리키므로 “Wayland를 지원한다”는 말만으로 모든 데스크톱에서 같은 결과를 보장할 수 없습니다. 공개된 RoamKey 0.19.2 가이드는 GNOME 45 이상, KDE Plasma 6.1 이상, 그리고 Sway 1.8 이상, Hyprland, Wayfire를 포함한 대부분의 wlroots 컴포지터를 지원 대상으로 명시합니다. 또한 X11, Sway, Wayfire의 제한도 기록합니다[^rk].

![Studio Mac 호스트 위에 Linux Desk가 있고 왼쪽과 오른쪽에 Windows 컴퓨터, 아래에 Mac mini가 표시된 RoamKey 화면](/media/window-cross.en.webp)

## 현재 비교

이 표에는 2027-01-01에 각 프로젝트의 공식 페이지에서 확인한 내용이 기록되어 있습니다. “확인되지 않음”은 확인한 페이지가 해당 열에 대해 명확한 설명을 하지 않았다는 뜻입니다. 기능이 작동할 수 없다는 뜻은 아닙니다.

| 프로그램 | Wayland 입력 | 조건 또는 제한 | Wayland에서 클립보드 |
| --- | --- | --- | --- |
| RoamKey[^rk] | 지원 | GNOME 45 이상, KDE Plasma 6.1 이상, Sway 1.8 이상·Hyprland·Wayfire를 포함한 대부분의 wlroots 컴포지터를 지원합니다. X11은 입력을 받는 쪽으로만 사용할 수 있습니다. Sway와 일부 wlroots 세션에서는 보조 키 이벤트가 누락될 수 있으며, Wayfire에는 최신 버전과 `shortcuts-inhibit`가 필요합니다. | 확인되지 않음 |
| Deskflow[^deskflow] | 지원 | README는 `libei`와 `libportal`이 Wayland를 지원한다고 설명합니다. Linux 패키지에는 `libei` 1.3 이상과 `libportal` 0.8 이상이 필요하며, 일부 기능은 사용할 수 없거나 제대로 작동하지 않을 수 있습니다. | 확인되지 않음 |
| Lan Mouse[^lan] | 지원 | 지원 매트릭스에 wlroots, KDE, GNOME 백엔드가 나열되어 있습니다. X11은 입력을 받는 쪽으로만 사용할 수 있습니다. Wayfire에는 최신 버전과 `shortcuts-inhibit`가 필요하며, 필요한 백엔드가 없는 wlroots 세션에서는 보조 키 이벤트가 누락될 수 있습니다. | 확인되지 않음 |
| Input Leap[^input] | v3.0.0에서 추가 | 릴리스 노트는 Wayland 지원이 추가되었다고 설명하면서 XWayland가 제대로 작동하지 않는다고 경고합니다. 저장소는 보관 처리되었습니다[^inputarchive]. | 확인되지 않음 |
| Barrier[^barrier] | 확인되지 않음 | README는 Wayland를 향후 지원 대상으로 설명하며, 2021년 말 기준으로 완료 예상일이 없다고 말합니다. | 확인되지 않음 |

## RoamKey의 Wayland 지원이 의미하는 것

RoamKey는 X11에서 입력을 받을 수 있지만, 공개 가이드는 X11을 입력을 보내는 세션으로 설명하지 않습니다. Wayland 데스크톱의 경우 가이드는 GNOME 45 이상, KDE Plasma 6.1 이상, 대부분의 wlroots 컴포지터를 지원 대상으로 나열합니다. 수신 쪽의 Sway 또는 다른 wlroots 세션에 필요한 `libei` 지원이 없고 입력을 보내는 장치가 `layer-shell` 백엔드를 사용하지 않으면 Control, Shift, Alt, Super 이벤트가 누락될 수 있습니다. Wayfire에는 최신 버전과 설정의 `shortcuts-inhibit` 플러그인이 필요합니다[^rk].

같은 가이드는 캔버스, 여러 컴퓨터를 가로질러 이동하는 기능, 배경 화면 타일이 아직 Linux에서 테스트되지 않았다고 말합니다. 포인터와 키보드 전달이 작동하더라도 이 기능들은 자신의 데스크톱에서 확인해야 합니다. 이 비교에서는 Wayland에서의 클립보드 동작도 **확인되지 않음**으로 표시합니다.

![Mac 노트북, Windows 화면, Linux 터미널을 하나의 키보드와 마우스로 제어하는 모습](/media/three-systems.webp)

## 다른 선택지와의 차이

- **Deskflow**는 `libei`와 `libportal`을 통한 Wayland 지원을 문서화하고 해당 Linux 라이브러리 버전을 명시합니다. README는 일부 Wayland 기능을 사용할 수 없거나 제대로 작동하지 않을 수 있다고도 경고합니다[^deskflow].
- **Lan Mouse**는 백엔드 매트릭스를 공개합니다. wlroots 입력 캡처, GNOME과 KDE의 `libei`, 입력 에뮬레이션을 위한 원격 데스크톱 포털을 나열합니다. X11 백엔드는 입력을 받는 쪽으로만 표시되어 있으며 Wayfire 안내에는 `shortcuts-inhibit`가 포함됩니다[^lan].
- **Input Leap**는 v3.0.0에서 Wayland 지원을 발표하면서 XWayland 경고를 덧붙였습니다. 저장소가 현재 보관 처리되어 있으므로 설치할 릴리스를 확인하고 이후 수정이 계속 제공될 것이라고 가정하지 마세요[^input][^inputarchive].
- **Barrier**는 README에서 여전히 Wayland를 향후 작업으로 설명합니다. 해당 페이지에는 현재 지원되는 컴포지터 목록이 없으므로 이 비교에서는 Wayland 입력을 **확인되지 않음**으로 표시합니다[^barrier].

## 무엇부터 사용해 볼까요?

- 데스크톱이 GNOME 45 이상, KDE Plasma 6.1 이상 또는 나열된 wlroots 컴포지터라면 RoamKey의 제한과 Lan Mouse의 백엔드 매트릭스를 비교해 보세요. 두 프로젝트 모두 Wayland 경로와 컴포지터별 조건을 문서화합니다[^rk][^lan].
- `libei`와 `libportal`을 중심으로 구성된 환경을 원한다면 Deskflow가 해당 의존성과 알려진 Wayland 문제를 문서화하고 있습니다[^deskflow].
- Input Leap v3.0.0 빌드를 이미 가지고 있다면 릴리스 노트에서 XWayland 경고와 함께 Wayland 지원 내용을 확인할 수 있습니다. 저장소가 보관 처리되었으므로 지속적인 유지 관리를 가정하기보다 사용할 빌드를 직접 확인하는 편이 좋습니다[^input][^inputarchive].
- Wayland가 필수라면 Barrier의 자체 README는 현재 의지할 수 있는 지원 경로를 제공하지 않습니다[^barrier].

이 표의 어떤 프로그램도 다른 컴퓨터의 화면을 전송하지 않습니다. 모두 네트워크를 통해 입력을 공유하므로 각 컴퓨터의 컴포지터와 입력 캡처 권한이 실제 작동 여부를 결정합니다. RoamKey를 사용할 때는 모든 컴퓨터에 같은 공개 버전을 설치하고 [Linux 가이드](/guides/roamkey-on-linux/)부터 확인하세요. [Mac과 Windows 비교](/compare/free-software-kvm-for-mac-and-windows/)는 다른 컴퓨터 조합을 다룹니다.

[^rk]: RoamKey 0.19.2 공개 가이드의 운영 체제 지원 및 제한, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#os-support>.
[^deskflow]: Deskflow README의 Wayland FAQ 및 Linux 요구 사항, <https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>.
[^lan]: Lan Mouse README의 운영 체제 지원 및 백엔드 매트릭스, <https://github.com/feschber/lan-mouse#detailed-os-support>.
[^input]: Input Leap v3.0.0 릴리스 노트, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^inputarchive]: Input Leap 저장소 보관 안내, <https://github.com/input-leap/input-leap>.
[^barrier]: Barrier README의 Wayland FAQ, <https://github.com/debauchee/barrier#faq---frequently-asked-questions>.
