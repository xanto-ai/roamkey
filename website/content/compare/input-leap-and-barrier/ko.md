---
title: RoamKey와 Input Leap, Barrier 비교
description: Input Leap은 보관되었고 Barrier는 더 이상 유지 관리되지 않습니다. 두 프로그램이 다루는 범위를 문장마다 출처와 함께 설명하고 RoamKey의 차이를 짚습니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 이 비교 글의 제목과 RoamKey 로고
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier와 Input Leap은 같은 계열의 무료 오픈 소스 프로그램입니다. Barrier는 Synergy 1.9 코드베이스에서 포크되었고[^breadme], Input Leap은 Barrier를 유지 관리하던 사람들이 만든 Barrier의 포크입니다[^ilreadme]. 지금 RoamKey와의 가장 큰 차이는 유지 관리입니다. Input Leap 저장소는 2026년 7월 26일에 보관되어 읽기 전용이며[^ilreadme], Barrier v2.4.0의 노트는 Barrier가 더 이상 유지 관리되지 않는다고 말합니다[^b240]. 이미 쓰고 있거나 새 프로그램이 다루지 않는 시스템을 쓰는 사람에게는 둘 다 여전히 선택지입니다. RoamKey는 최신 Mac, Windows PC, Wayland Linux 데스크톱에서 새로 설정하는 사람을 위한 것입니다.

![RoamKey: PC 세 대에 키보드 세 개와 마우스 세 개. 그중 두 세트가 책상에서 사라지고, 한 세트만으로 세 대 모두를 쓸 수 있습니다](/media/one-desk.webp)

## 나란히 보기

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| 가격과 라이선스 | 무료. GPL-3.0-or-later. | 무료 오픈 소스. 라이선스 파일은 OpenSSL을 허용하는 예외가 있는 GNU GPL 버전 2입니다[^illicense]. | 무료 오픈 소스. 라이선스 파일은 OpenSSL 예외가 있는 GNU GPL 버전 2입니다[^blicense]. |
| 운영 체제 | Apple 실리콘의 macOS 15 이상과 64비트 Windows 10 이상용 설치 파일. Linux는 Wayland 데스크톱용으로 소스에서 빌드합니다. X11의 Linux PC는 제어받을 수는 있지만 다른 PC를 제어할 수는 없습니다. | Windows 10과 11, macOS 10.12 이상, Linux, FreeBSD, OpenBSD. 32비트 Windows는 없음[^ilreadme]. Wayland 지원은 v3.0.0에서 추가되었으며, XWayland는 제대로 동작하지 않는다는 주석이 있습니다[^il300]. | Windows 7, 8, 8.1, 10, 11, macOS(인터페이스에 10.12 Sierra 이상 필요), Linux, FreeBSD, OpenBSD. 32비트 Windows는 없음. Wayland는 지원되지 않습니다. "As of late 2021, there is no expected completion date for Wayland support"[^breadme]. |
| 계정 또는 특수 하드웨어 | 계정 없음. 메인 PC는 키보드와 마우스가 연결된 PC입니다. | 확인하지 않음. 우리가 읽은 페이지에는 둘 다 언급되어 있지 않습니다. | 확인하지 않음. 우리가 읽은 페이지에는 둘 다 언급되어 있지 않습니다. |
| 클립보드와 파일 | 한 번에 100 MiB까지의 일반 텍스트. macOS와 Windows의 파일과 폴더(Windows에서는 새 기능이라 더 많은 테스트가 필요하며 Linux에서는 아직 안 됨). 이미지와 서식 있는 텍스트는 동기화되지 않음. | 클립보드 공유를 지원하지만 Wayland의 Linux에서는 현재 지원하지 않습니다. 드래그 앤 드롭은 Linux에서 동작하지 않습니다[^ilreadme]. v3.0.0은 클립보드 크기 한도를 추가했고, X11에서 png, tiff, jpg, webp 사진을 복사하고 붙여넣을 때의 변환을 추가했습니다[^il300]. | 클립보드 공유를 지원합니다. 드래그 앤 드롭은 Linux에서 동작하지 않습니다[^breadme]. v2.4.0은 `--drop-target`을 추가했으며, 이는 "improves drag and drop support on Windows when Barrier is being run as a portable app"입니다[^b240]. |
| 암호화 | 항상 켜짐: 키보드와 마우스 입력은 DTLS, 파일은 TLS. | 확인하지 않음. 우리가 읽은 README와 릴리스 노트는 암호화가 기본으로 켜져 있는지 밝히지 않습니다. | v2.4.0부터 명령줄에서 암호화가 기본입니다. `--enable-crypto`가 기본값이 되었고 `--disable-crypto`로 끕니다. SSL 연결은 SHA256 지문으로 확인합니다. 클라이언트의 신원 확인은 기본적으로 꺼져 있습니다[^b240]. |
| 설정 | 모든 PC에서 RoamKey를 열고 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭합니다. 나머지는 저절로 찾아지며, 하나씩 배치로 드래그해 책상 위 실제 자리에 맞는 곳에 놓습니다. | 서버에서 새 화면을 격자로 드래그하며, 화면 이름은 대소문자까지 정확히 일치해야 합니다. 클라이언트에서는 서버의 IP 주소를 입력하거나, 안내가 나오면 Bonjour나 자동 구성을 사용합니다. `--config`는 설정 파일을 불러옵니다[^ilreadme]. | 같은 단계입니다. 서버에서 화면을 격자로 드래그하고, 클라이언트에서 서버의 IP 주소나 Bonjour 자동 구성을 사용하며, `--config`로 설정 파일을 씁니다[^breadme]. |
| 유지 관리 | 버전 0.19.2가 2026-12-25에 릴리스되었습니다. 첫 공개 릴리스는 2026-12-22에 나온 0.19.0입니다. | 저장소 페이지에는 이렇게 쓰여 있습니다. "This repository was archived by the owner on Jul 26, 2026. It is now read-only."[^ilreadme] 최신 릴리스는 v3.0.3이며 2025-06-13에 게시되었습니다[^illatest]. 기본 브랜치의 마지막 커밋: 2025-11-27[^ilcommits]. | v2.4.0의 노트에는 이렇게 쓰여 있습니다. "Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project."[^b240] 최신 릴리스는 v2.4.0이며 2021-11-01에 게시되었습니다[^blatest]. 기본 브랜치의 마지막 커밋: 2022-02-04[^bcommits]. 저장소 자체는 보관되어 있지 않습니다[^brepo]. |

## Input Leap이나 Barrier가 더 나은 경우

- **이미 잘 동작할 때.** 지금 설정이 동작한다면 바꿀 이유가 없습니다. 앞으로 몇 년 동안 둘 중 하나에 의존하기 전에, 표에 인용한 Input Leap의 보관 안내[^ilreadme]와 Barrier의 유지 관리 안내[^b240]를 읽어 보세요.
- **오래된 시스템을 쓸 때.** Barrier는 Windows 7, 8, 8.1을 나열하고[^breadme], Input Leap은 macOS 10.12 이상을 나열합니다[^ilreadme]. RoamKey 설치 파일에는 64비트 Windows 10 이상이나 Apple 실리콘의 macOS 15 이상이 필요합니다.
- **FreeBSD나 OpenBSD를 쓸 때.** 두 프로그램 모두 이를 나열합니다[^ilreadme][^breadme]. RoamKey는 macOS, Windows, Linux를 다룹니다.
- **배포판의 패키지를 원할 때.** Barrier README는 여러 배포판의 패키지 목록을 안내합니다[^breadme]. RoamKey에는 아직 Linux 패키지가 없으며 소스에서 빌드합니다.
- **X11에서 사진을 복사할 때.** Input Leap v3.0.0은 X11에서 클립보드의 png, tiff, jpg, webp 사진 변환을 추가했습니다[^il300]. RoamKey는 일반 텍스트와 파일을 동기화하며 이미지는 동기화하지 않습니다.

## RoamKey가 더 나은 경우

- **현재 릴리스가 있는 프로그램을 원할 때.** RoamKey 0.19.2는 2026-12-25에 릴리스되었습니다. Input Leap과 Barrier의 상태는 위 유지 관리 행을 참고하세요[^ilreadme][^b240].
- **Linux 데스크톱이 Wayland일 때.** RoamKey는 GNOME 45 이상, KDE Plasma 6.1 이상, 대부분의 wlroots 기반 컴포지터의 Wayland에서 제어하고 제어받을 수 있으며 Linux에서 클립보드 텍스트도 동작합니다. Barrier는 Wayland를 지원하지 않고[^breadme], Input Leap은 Wayland의 Linux에서 현재 클립보드를 공유하지 않습니다[^ilreadme].
- **화면 이름과 주소를 입력하고 싶지 않을 때.** RoamKey에서는 메인 PC가 로컬 네트워크의 다른 PC를 스스로 찾습니다. 새 PC는 배치로 드래그하기 전까지 아무것도 받지 못합니다.
- **Mac과 Windows PC 사이에서 파일을 복사할 때.** RoamKey는 macOS와 Windows 사이에서 파일과 폴더를 복사합니다. Windows에서는 새 기능이라 더 많은 테스트가 필요합니다. [파일 복사](/docs/copying-files/)를 참고하세요.
- **스위치 없이 암호화를 원할 때.** RoamKey는 키보드와 마우스 입력을 항상 DTLS로, 파일을 TLS로 암호화합니다. [암호화](/docs/encryption/)가 이것이 막아 주는 것을 설명합니다.

## 전환하는 방법

지금 쓰는 것과 비슷하게 유지하고 싶다면 먼저 Deskflow를 살펴보세요. Deskflow README는 v1.17.0.96 이후의 Deskflow가 Input Leap, Barrier와 네트워크 호환이 된다고 밝힙니다[^dreadme]. [RoamKey와 Deskflow 비교](/compare/deskflow/)를 참고하세요.

RoamKey를 쓰면 모든 PC에서 RoamKey를 실행해야 하므로 모든 PC가 함께 바뀝니다.

1. [다운로드 페이지](/download/)에서 모든 PC에 RoamKey를 설치합니다.
2. 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭한 다음 나머지 PC를 하나씩 배치로 드래그합니다. 자세한 내용은 [시작하기](/docs/getting-started/)에 있습니다.

화면 이름은 필요 없습니다. 각 PC는 자기 이름으로 나타납니다. 모든 프로그램은 [개요](/compare/software-kvm-overview/)에 있습니다.

![RoamKey: 캔버스 위에 나란히 놓인 PC 세 대. 각각 자기 이름이 붙어 있고 메인 PC가 가운데에 있습니다](/media/window-three.en.webp)

[^ilreadme]: Input Leap 저장소, README와 보관 안내, <https://github.com/input-leap/input-leap>.
[^illicense]: Input Leap 저장소, 라이선스 파일, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^il300]: Input Leap, v3.0.0 릴리스 노트, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^illatest]: GitHub 인터페이스, Input Leap의 최신 릴리스, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^ilcommits]: GitHub 인터페이스, Input Leap의 커밋, <https://api.github.com/repos/input-leap/input-leap/commits>.
[^breadme]: Barrier 저장소, README, <https://github.com/debauchee/barrier>.
[^blicense]: Barrier 저장소, 라이선스 파일, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, v2.4.0 릴리스 노트, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: GitHub 인터페이스, Barrier의 최신 릴리스, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^bcommits]: GitHub 인터페이스, Barrier의 커밋, <https://api.github.com/repos/debauchee/barrier/commits>.
[^brepo]: GitHub 인터페이스, Barrier 저장소, <https://api.github.com/repos/debauchee/barrier>.
[^dreadme]: Deskflow 저장소, README, <https://github.com/deskflow/deskflow>.
