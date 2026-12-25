---
title: RoamKey와 Deskflow 비교
description: RoamKey와 Deskflow는 둘 다 무료 오픈 소스입니다. 지원 시스템, 클립보드, 암호화, 설정, 유지 관리를 Deskflow의 출처와 함께 비교합니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 이 비교 글의 제목과 RoamKey 로고
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

RoamKey와 Deskflow는 둘 다 키보드와 마우스 하나를 공유하는 무료 오픈 소스 프로그램이며, Deskflow도 RoamKey처럼 기본적으로 연결을 암호화합니다[^dreadme]. 가장 큰 차이는 지원 범위와 설정입니다. Deskflow는 FreeBSD와 Intel Mac을 포함해 더 많은 시스템을 나열하며, Input Leap, Barrier, Synergy 1과의 네트워크 호환을 명시합니다[^dreadme]. RoamKey는 다른 PC를 스스로 찾으며 macOS와 Windows용 서명된 설치 파일이 있습니다. Deskflow는 그런 시스템이나 호환성이 필요한 사람을 위한 것입니다. RoamKey는 Mac, Windows PC, Wayland Linux 데스크톱을 쓰면서 주소를 입력하고 싶지 않은 사람을 위한 것입니다.

![RoamKey: 포인터가 Mac에서 Windows PC로 넘어가고, 같은 키보드로 그곳에 텍스트를 입력한 다음 포인터가 다시 돌아옵니다](/media/mac-windows.webp)

## 나란히 보기

| | RoamKey | Deskflow |
| --- | --- | --- |
| 가격과 라이선스 | 무료. GPL-3.0-or-later. 유료 등급 없음. | 무료 오픈 소스이며 OpenSSL 예외가 있는 GPL-2.0입니다[^dreadme]. |
| 운영 체제 | Apple 실리콘의 macOS 15 이상과 64비트 Windows 10 이상용 설치 파일. Linux는 소스에서 빌드: GNOME 45 이상, KDE Plasma 6.1 이상, 대부분의 wlroots 기반 컴포지터. X11의 Linux PC는 제어받을 수는 있지만 다른 PC를 제어할 수는 없습니다. | Windows 10 v1809 이상. 프로젝트의 Apple 실리콘용 빌드는 macOS 13 이상이며, Intel Mac이나 로컬 빌드는 macOS 12 이상입니다. Linux는 서버와 클라이언트에 libei 1.3+와 libportal 0.8+가, 인터페이스에 Qt 6.7+가 필요합니다. 이를 충족하지 못하는 시스템에는 README가 Flatpak을 권합니다. FreeBSD는 공식 지원됩니다. Wayland는 지원되며 "Some features may be unavailable or broken on Wayland"라는 주석이 있습니다[^dreadme]. |
| 계정 또는 특수 하드웨어 | 계정 없음. 메인 PC는 키보드와 마우스가 연결된 PC입니다. | 확인하지 않음. 우리가 읽은 페이지에는 계정도 특수 하드웨어도 언급되어 있지 않습니다. |
| 클립보드와 파일 | 한 번에 100 MiB까지의 일반 텍스트. macOS와 Windows의 파일과 폴더(Windows에서는 새 기능이라 더 많은 테스트가 필요하며 Linux에서는 아직 안 됨). 이미지와 서식 있는 텍스트는 동기화되지 않음. | 클립보드 공유를 지원합니다[^dreadme]. 한 설정은 클립보드 크기를 메가바이트 단위로 제한하고, 다른 설정은 클립보드 공유를 끕니다[^dconfig]. v1.27.0의 릴리스 노트에는 Wayland의 클립보드 지원이 나열되어 있습니다[^d127]. 어떤 형식(텍스트, 이미지 등)인지: 확인하지 않음. 파일 복사나 드래그: 확인하지 않음. |
| 암호화 | 항상 켜짐: 키보드와 마우스 입력은 DTLS, 파일은 TLS. PC마다 고유한 인증서가 있습니다. | TLS 암호화가 기본적으로 켜져 있습니다[^dreadme]. 설정 `tlsEnabled`의 기본값은 `true`입니다[^dconfig]. |
| 설정 | 모든 PC에서 RoamKey를 열고 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭합니다. 나머지는 저절로 찾아지며, 하나씩 배치로 드래그합니다. 설치 파일은 서명되어 있고 macOS 앱은 Apple의 공증을 받았습니다. | 인터페이스와 일반 텍스트 설정 파일이 있으며, 클라이언트에는 서버의 IP 주소나 호스트 이름을 지정합니다[^dconfig]. 자동 탐색은 없으며, 2024년 10월 기준으로 정확하다고 표시된 위키 페이지에 따르면 프로젝트도 개발할 계획이 없습니다[^forks]. 인터페이스 없이 명령줄에서 실행할 수 있습니다[^dwiki]. README에 따르면 프로젝트가 공증용 Apple 인증서를 사용하지 않으므로 macOS는 서명되지 않은 앱을 손상된 것으로 보고하며, Windows에는 Microsoft Visual C++ Redistributable을 따로 설치해야 합니다[^dreadme]. 드래그로 PC 배치하기: 확인하지 않음. |
| 유지 관리 | 버전 0.19.2가 2026-12-25에 릴리스되었습니다. 첫 공개 릴리스는 2026-12-22에 나온 0.19.0입니다. RoamKey는 스스로 업데이트하지 않습니다. | 최신 릴리스는 v1.27.0이며 2026-10-01에 게시되었습니다[^dlatest]. 지속적 프리릴리스 빌드 "Continuous v1.27.0.38"은 2026-12-23 날짜입니다[^dreleases]. 저장소는 보관되어 있지 않으며 마지막 푸시는 2026-12-23입니다[^drepo]. |

## Deskflow가 더 나은 경우

- **RoamKey가 다루지 않는 시스템이 필요할 때.** Deskflow는 Windows, macOS, Linux, BSD 계열 시스템을 명시하고 FreeBSD를 공식 지원하며 macOS 12부터의 Intel Mac을 지원합니다[^dreadme]. RoamKey의 설치 파일은 Apple 실리콘 Mac과 64비트 Windows용뿐입니다.
- **일부 PC가 이미 관련 프로그램을 실행할 때.** v1.17.0.96 이후의 Deskflow는 Input Leap, Barrier, Synergy 1과 네트워크 호환이 되며 Synergy 3과는 아직 호환되지 않습니다[^dreadme]. RoamKey를 쓰면 모든 PC에서 RoamKey를 실행해야 합니다.
- **Linux에서 소스로 빌드하고 싶지 않을 때.** 라이브러리 요구 사항을 충족하지 못하는 Linux 시스템에는 Deskflow README가 Flatpak을 권합니다[^dreadme]. RoamKey에는 아직 Linux 패키지가 없습니다.
- **클립보드 한도를 직접 정하고 싶을 때.** Deskflow에는 메가바이트 단위로 센 클립보드 크기 한도 설정이 있습니다[^dconfig]. RoamKey에서 텍스트 한도는 한 번에 100 MiB로 고정되어 있으며 더 긴 텍스트는 전송되지 않습니다.
- **오랜 역사를 중시할 때.** Deskflow는 2001년 Chris Schoeneman이 Synergy로 처음 만들었습니다[^dreadme]. Synergy의 공식 업스트림 프로젝트이며 Synergy가 코드 기여와 재정 지원으로 후원합니다[^drel].

## RoamKey가 더 나은 경우

- **주소를 입력하고 싶지 않을 때.** RoamKey에서는 메인 PC가 로컬 네트워크의 다른 PC를 스스로 찾으며, 새 PC는 배치로 드래그하기 전까지 아무것도 받지 못합니다. 위키에 따르면 Deskflow에는 자동 탐색이 없습니다[^forks].
- **추가 단계 없이 열리는 설치 파일을 원할 때.** macOS용 RoamKey 앱은 Developer ID로 서명되어 있고 Apple의 공증을 받았으며, Windows 설치 파일은 서명되어 있고 관리자 권한이 필요하지 않습니다. Deskflow는 README의 공증과 Visual C++ Redistributable에 관한 설명을 참고하세요[^dreadme].
- **Linux 데스크톱이 Wayland일 때.** RoamKey는 GNOME 45 이상, KDE Plasma 6.1 이상, 대부분의 wlroots 기반 컴포지터의 Wayland에서 제어하고 제어받을 수 있으며 클립보드 텍스트도 동작합니다. Deskflow README는 Wayland가 지원되며 일부 기능을 쓸 수 없거나 고장 났을 수 있다고 밝힙니다[^dreadme]. RoamKey도 Linux에서 나름의 제한이 있습니다. 파일 복사가 아직 안 되고, 긴 텍스트와 여러 PC 배치는 그곳에서 테스트되지 않았습니다.

![RoamKey: 캔버스에 연결된 PC가 한 대 있는 메인 PC 창. 그 아래에서 새 PC 두 대의 카드가 추가를 기다리고 있습니다](/media/window-allow.en.webp)

## 전환하는 방법

Deskflow는 서버와 클라이언트로 설정하며, 각 클라이언트에 서버의 주소를 지정합니다[^dconfig]. RoamKey에는 입력할 주소가 없습니다. 키보드와 마우스가 있는 PC인 메인 PC를 고르면 나머지를 찾아냅니다.

1. [다운로드 페이지](/download/)에서, 또는 Linux에서는 [소스에서 빌드](/docs/building-from-source/)해서 모든 PC에 RoamKey를 설치합니다.
2. [시작하기](/docs/getting-started/)를 따릅니다. **이 PC를 메인 PC로 설정**한 다음 나머지 PC를 배치로 드래그합니다.

PC를 찾지 못하면 RoamKey도 IP 주소로 추가할 수 있습니다. [PC 추가하기](/docs/adding-a-computer/)를 참고하세요. 다른 프로그램은 [개요](/compare/software-kvm-overview/)에 있습니다.

[^dreadme]: Deskflow 저장소, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Deskflow 저장소, 설정 문서, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^d127]: Deskflow, v1.27.0 릴리스 노트, <https://github.com/deskflow/deskflow/releases/tag/v1.27.0>.
[^forks]: Deskflow 위키, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dwiki]: Deskflow 위키, 홈 페이지, <https://github.com/deskflow/deskflow/wiki>.
[^drel]: Deskflow 위키, "Relationship with Synergy", <https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>.
[^dlatest]: GitHub 인터페이스, Deskflow의 최신 릴리스, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^dreleases]: GitHub 인터페이스, Deskflow의 릴리스, <https://api.github.com/repos/deskflow/deskflow/releases>.
[^drepo]: GitHub 인터페이스, Deskflow 저장소, <https://api.github.com/repos/deskflow/deskflow>.
