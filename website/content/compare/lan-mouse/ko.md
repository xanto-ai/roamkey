---
title: RoamKey와 Lan Mouse 비교
description: RoamKey는 Lan Mouse의 포크인 Mousehop을 수정한 버전입니다. 두 프로그램의 공통점과 차이, 어떤 책상에 어느 쪽이 맞는지 설명합니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 이 비교 글의 제목과 RoamKey 로고
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

RoamKey와 Lan Mouse는 뿌리가 같습니다. RoamKey는 Mousehop을 수정한 버전이고 Mousehop은 lan-mouse의 포크입니다[^roamkey]. RoamKey는 두 프로젝트와 제휴하거나 보증을 받은 관계가 아니며 두 프로젝트에 연결할 수 없습니다. 가장 큰 차이는 그 위에 무엇을 더했는가입니다. RoamKey는 PC를 스스로 찾고, 원하는 만큼의 PC를 캔버스에 배치하며, 클립보드 텍스트와 파일을 동기화합니다. Lan Mouse는 여러 Linux 배포판에 패키지가 있고 아직 클립보드를 지원하지 않습니다[^lmreadme]. Lan Mouse는 특히 Linux에서 원래 프로젝트를 원하는 사람을 위한 것입니다. RoamKey는 복사와 붙여넣기도 필요한 Mac과 Windows PC가 섞인 책상을 위한 것입니다.

## 둘의 공통점

둘 다 GPL 버전 3의 무료 소프트웨어입니다[^lmlicense]. 둘 다 키보드와 마우스 입력을 DTLS로 암호화하며, Lan Mouse README에는 RoamKey 가이드와 같은 주석이 있습니다. 현재 타이밍 부채널 공격에 대한 방어책은 없다는 것입니다[^lmreadme]. 둘 다 같은 Linux 데스크톱을 나열하며, 둘 다 X11의 Linux PC는 받는 쪽으로만 쓸 수 있습니다[^lmreadme]. 둘 다 명령줄 인터페이스와 백그라운드 모드가 있습니다[^lmreadme].

## 나란히 보기

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| 가격과 라이선스 | 무료. GPL-3.0-or-later. | 무료 오픈 소스. 라이선스 파일은 GNU GPL 버전 3이며[^lmlicense], `Cargo.toml`에는 `GPL-3.0-or-later`라고 쓰여 있습니다[^lmcargo]. |
| 운영 체제 | Apple 실리콘의 macOS 15 이상과 64비트 Windows 10 이상용 설치 파일. Linux는 소스에서 빌드: GNOME 45 이상, KDE Plasma 6.1 이상, 대부분의 wlroots 기반 컴포지터. X11의 Linux PC는 제어받을 수는 있지만 다른 PC를 제어할 수는 없습니다. | GNOME >= 45, KDE Plasma >= 6.1, Sway(>= 1.8), Hyprland, Wayfire를 포함한 대부분의 wlroots 기반 컴포지터, Windows, macOS. X11은 입력 에뮬레이션만 있어 받는 쪽으로만 쓸 수 있습니다. README는 macOS 앱이 Apple의 공증을 받지 않았다고 말합니다. 또한 다른 작성자가 만든 Android와 iOS용 개념 증명 앱을 언급하며, 이 앱은 원격 제어기로 쓸 수 있습니다[^lmreadme]. Windows와 macOS의 최소 버전: 확인하지 않음. |
| 계정 또는 특수 하드웨어 | 계정 없음. 메인 PC는 키보드와 마우스가 연결된 PC입니다. | 계정이 필요한지: 확인하지 않음. 연결은 인터페이스의 **Authorize**로 다른 PC의 인증서 지문을 승인해서 설정합니다[^lmreadme]. |
| 클립보드와 파일 | 한 번에 4 KiB까지의 일반 텍스트. macOS와 Windows의 파일과 폴더(Windows에서는 새 기능이라 더 많은 테스트가 필요하며 Linux에서는 아직 안 됨). 이미지와 서식 있는 텍스트는 동기화되지 않음. | 클립보드는 아직 지원하지 않습니다. "Clipboard support"는 README 로드맵에서 열려 있는 항목입니다[^lmreadme]. 파일 전송: 확인하지 않음. README는 이를 언급하지 않습니다. |
| 암호화 | 항상 켜짐: 키보드와 마우스 입력은 DTLS, 파일은 TLS. | 모든 네트워크 트래픽이 WebRTC.rs의 DTLS 구현으로 암호화됩니다[^lmreadme]. |
| 설정 | 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭합니다. 나머지는 저절로 찾아지며 각각 **허용**을 클릭합니다. 타일을 어느 쪽으로든, 몇 개든 드래그합니다. IP 주소로 PC를 추가하는 것은 대체 수단입니다. | 인터페이스에서 **Add**를 클릭해 다른 PC의 호스트 이름을 입력하고, 받는 PC가 지문을 승인합니다. 설정 파일 `$XDG_CONFIG_HOME/lan-mouse/config.toml`에는 왼쪽, 오른쪽, 위, 아래 위치가 있습니다. 명령줄 인터페이스와 백그라운드 모드 `lan-mouse daemon`이 있습니다. UDP 포트 4242, 또는 선택한 포트가 방화벽에서 열려 있어야 합니다[^lmreadme]. 자동 탐색: 확인하지 않음. |
| 유지 관리 | 버전 0.19.0이 2026-12-22에 릴리스되었으며 첫 공개 릴리스입니다. | 2026-12-24 15:23 UTC에 GitHub의 최신 릴리스는 v0.11.0이며 2026-06-12에 게시되었습니다[^lmlatest]. 그 앞의 v0.10.0은 2024-11-07입니다[^lmreleases]. 저장소에는 태그 v0.12.0도 있으며[^lmtags], 2026-12-24 12:48 UTC의 커밋에 붙어 있고 커밋 메시지는 "chore: Release"입니다[^lmcommits]. crates.io는 0.12.0을 가장 새로운 안정 버전으로 표시했습니다[^lmcrates]. 그 시점에 GitHub의 릴리스 목록에는 v0.12.0이 없었습니다[^lmreleases]. 저장소는 보관되어 있지 않으며 마지막 푸시는 2026-12-24입니다[^lmrepo]. |

## Lan Mouse가 더 나은 경우

- **Linux용 패키지를 원할 때.** Lan Mouse는 Arch 공식 저장소, nixpkgs, Fedora용 Terra 저장소에 있고, Windows에서는 winget으로 설치할 수 있습니다[^lmreadme]. RoamKey에는 아직 Linux 패키지가 없으며 소스에서 빌드합니다.
- **Linux가 주력 시스템일 때.** Lan Mouse는 많은 Linux 데스크톱, 특히 Sway와 Hyprland 같은 wlroots 기반 컴포지터를 다루며 README에 systemd 서비스가 설명되어 있습니다[^lmreadme]. RoamKey도 같은 데스크톱을 나열하지만 더 새로운 부분에는 그곳에서 제한이 있습니다. Linux에서는 파일 복사를 아직 지원하지 않고 여러 PC 배치는 테스트되지 않았습니다.
- **원래 프로젝트를 원할 때.** Lan Mouse는 이 코드가 시작된 곳이며, 저장소에는 우리가 확인한 날짜의 커밋에 붙은 새 태그 v0.12.0이 있습니다[^lmtags][^lmcommits]. RoamKey는 그 작업 덕분에 존재합니다.
- **공유 클립보드가 필요 없을 때.** 포인터 이동과 입력만 원한다면 Lan Mouse가 모든 트래픽을 암호화해 그것을 해 줍니다[^lmreadme].

## RoamKey가 더 나은 경우

- **PC 사이에서 복사하고 붙여넣고 싶을 때.** RoamKey는 한 번에 4 KiB까지의 클립보드 텍스트를 동기화하고 macOS와 Windows 사이에서 파일과 폴더를 복사합니다. Lan Mouse에서는 클립보드 지원이 아직 로드맵의 열린 항목입니다[^lmreadme].
- **호스트 이름을 입력하고 싶지 않을 때.** RoamKey에서는 메인 PC가 로컬 네트워크의 다른 PC를 스스로 찾으며, 새 PC는 **허용**을 클릭하기 전까지 아무것도 받지 못합니다.
- **PC를 자유롭게 배치하고 싶을 때.** RoamKey에는 타일을 어느 쪽으로든 드래그하는 캔버스가 있으며 포인터는 여러 PC를 연달아 건너갈 수 있습니다. Lan Mouse 설정 파일에는 왼쪽, 오른쪽, 위, 아래의 네 위치가 있습니다[^lmreadme].
- **Mac을 쓸 때.** macOS용 RoamKey 앱은 Developer ID로 서명되어 있고 Apple의 공증을 받았습니다. Lan Mouse README는 macOS 앱이 공증을 받지 않았다고 말합니다[^lmreadme].
- **인터페이스를 내 언어로 쓰고 싶을 때.** RoamKey는 18개 언어로 제공되며 재시작 없이 전환됩니다.

## 전환하는 방법

RoamKey는 lan-mouse에 연결할 수 없으므로 모든 PC가 동시에 바뀝니다[^roamkey].

1. 모든 PC에 RoamKey를 설치합니다. 설치 파일은 [다운로드 페이지](/download/)에 있고 Linux는 [소스에서 빌드하기](/docs/building-from-source/)에 있습니다.
2. 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭한 다음 나머지에서 **허용**을 클릭합니다. [시작하기](/docs/getting-started/)를 참고하세요.

RoamKey는 자체 포트를 사용하며 기본값은 4252입니다. 입력에는 UDP, 파일에는 같은 번호의 TCP를 씁니다. 방화벽 규칙을 직접 만들었다면 확인하세요. Linux에 대한 자세한 내용은 [Linux에서 RoamKey 사용하기](/guides/roamkey-on-linux/)에, 다른 프로그램은 [개요](/compare/software-kvm-overview/)에 있습니다.

[^roamkey]: RoamKey 0.19.0 README, "Credits and license" 섹션, <https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>.
[^lmreadme]: Lan Mouse 저장소, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Lan Mouse 저장소, 라이선스 파일, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmcargo]: Lan Mouse 저장소, `Cargo.toml`, <https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>.
[^lmlatest]: GitHub 인터페이스, Lan Mouse의 최신 릴리스, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^lmreleases]: GitHub 인터페이스, Lan Mouse의 릴리스, <https://api.github.com/repos/feschber/lan-mouse/releases>.
[^lmtags]: GitHub 인터페이스, Lan Mouse의 태그, <https://api.github.com/repos/feschber/lan-mouse/tags>.
[^lmcommits]: GitHub 인터페이스, Lan Mouse의 커밋, <https://api.github.com/repos/feschber/lan-mouse/commits>.
[^lmcrates]: crates.io 인터페이스, lan-mouse 크레이트, <https://crates.io/api/v1/crates/lan-mouse>.
[^lmrepo]: GitHub 인터페이스, Lan Mouse 저장소, <https://api.github.com/repos/feschber/lan-mouse>.
