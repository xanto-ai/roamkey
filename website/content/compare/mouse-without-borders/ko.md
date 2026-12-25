---
title: "Mouse Without Borders와 Mac: RoamKey와의 비교"
description: Mouse Without Borders는 PowerToys의 일부이며 PowerToys 요구 사항에는 Windows만 나열됩니다. macOS, Windows, Linux의 RoamKey와 출처를 밝혀 비교합니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 이 비교 글의 제목과 RoamKey 로고
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Borders는 Microsoft가 만든 무료 오픈 소스 유틸리티 모음인 Microsoft PowerToys 안의 도구입니다[^pt]. 키보드와 마우스 하나로 최대 네 대의 PC를 제어하며[^mwb], PowerToys의 시스템 요구 사항에는 Windows만 나열됩니다[^ptinstall]. RoamKey는 macOS, Windows, Linux에서 실행됩니다. 책상 위의 모든 PC가 Windows이고 네 대 이하라면 Mouse Without Borders가 잘 맞습니다[^mwb]. RoamKey는 Mac이나 Linux PC가 함께 있거나 PC가 네 대보다 많은 책상을 위한 것입니다.

![RoamKey: 포인터가 Mac에서 Windows PC로 넘어가고, 같은 키보드로 그곳에 텍스트를 입력한 다음 포인터가 다시 돌아옵니다](/media/mac-windows.webp)

## 나란히 보기

| | RoamKey | Mouse Without Borders |
| --- | --- | --- |
| 가격과 라이선스 | 무료. GPL-3.0-or-later. | Microsoft PowerToys의 일부로 무료 오픈 소스입니다[^pt]. PowerToys는 MIT 라이선스입니다[^ptlicense]. |
| 운영 체제 | Apple 실리콘의 macOS 15 이상과 64비트 Windows 10 이상용 설치 파일. Linux는 Wayland 데스크톱용으로 소스에서 빌드합니다. X11의 Linux PC는 제어받을 수는 있지만 다른 PC를 제어할 수는 없습니다. | x64 또는 ARM64 프로세서의 Windows 11, 또는 Windows 10 버전 2004(20H1, 빌드 19041) 이상. 요구 사항에는 Windows만 나열되며 페이지는 macOS나 Linux를 언급하지 않습니다[^ptinstall]. |
| 계정 또는 특수 하드웨어 | 계정 없음. 메인 PC는 키보드와 마우스가 연결된 PC입니다. PC 수 제한 없음. | 계정이 필요한지: 확인하지 않음. 페이지는 언급하지 않습니다. PC 두 대는 보안 키로 연결됩니다. 한 PC에서 생성해 첫 PC의 이름과 함께 다른 PC에 입력합니다. 최대 PC 네 대[^mwb]. |
| 클립보드와 파일 | 한 번에 100 MiB까지의 일반 텍스트. 크기 제한 없는 macOS와 Windows의 파일과 폴더(Windows에서는 새 기능이라 더 많은 테스트가 필요하며 Linux에서는 아직 안 됨). 이미지와 서식 있는 텍스트는 동기화되지 않음. | 클립보드가 공유되고 기기 사이에서 파일이 전송됩니다. 파일은 클립보드를 통해 복사되며 한도는 100 MB입니다. 복사와 붙여넣기는 파일 하나에서 동작하고 드래그 앤 드롭도 마찬가지이며, 드래그 앤 드롭은 네트워크 파일에서는 동작하지 않습니다. 폴더와 여러 파일은 먼저 zip 파일로 묶어야 합니다[^mwb]. 클립보드를 통한 사진: 확인하지 않음. |
| 암호화 | 항상 켜짐: 키보드와 마우스 입력은 DTLS, 파일은 TLS. | 확인하지 않음. 문서는 보안 키를 설명하지만 연결이 암호화되는지는 밝히지 않습니다[^mwb]. |
| 설정 | 모든 PC에서 RoamKey를 열고 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭합니다. 나머지는 저절로 찾아지며, 하나씩 배치로 드래그해 책상 위 실제 자리에 맞는 곳에 놓습니다. | PowerToys 설정에서 합니다. 다른 PC의 이름과 보안 키를 직접 입력한 다음 기기 아이콘을 드래그해 순서를 정하며, 배치는 한 줄 또는 2 x 2 격자입니다. 서비스로 설치하면 잠금 화면과 높은 권한으로 실행되는 프로그램도 제어할 수 있으며, Microsoft는 이것이 추가적인 보안 위험을 가져온다고 경고합니다[^mwb]. 자동 탐색: 확인하지 않음. |
| 유지 관리 | 버전 0.19.2가 2026-12-25에 릴리스되었습니다. 첫 공개 릴리스는 2026-12-22에 나온 0.19.0입니다. RoamKey는 스스로 업데이트하지 않습니다. | PowerToys의 최신 릴리스는 "Release v0.103.3551"이며 2026-12-22에 게시되었습니다[^ptlatest]. 저장소는 보관되어 있지 않으며 마지막 푸시는 2026-12-24입니다[^ptrepo]. 문서 페이지는 2026-06-13에 마지막으로 업데이트되었습니다[^mwb]. |

## Mouse Without Borders가 더 나은 경우

- **모든 PC가 Windows일 때.** Mouse Without Borders는 Microsoft에서 나온 것이며 무료이고 PowerToys의 일부입니다[^pt].
- **모든 PC에 동시에 입력하고 싶을 때.** 단축키 하나가 같은 입력을 모든 PC로 보내고, 다른 단축키는 모든 PC를 잠급니다[^mwb].
- **잠금 화면이나 높은 권한의 프로그램이 필요할 때.** 서비스로 설치하면 Mouse Without Borders는 잠금 화면과 높은 권한으로 실행되는 프로그램을 제어합니다[^mwb].
- **Windows PC가 ARM64 프로세서일 때.** PowerToys는 x64와 ARM64를 나열합니다[^ptinstall]. RoamKey의 Windows 설치 파일은 x64 빌드입니다.
- **PC가 네 대 이내이고 파일을 한 번에 하나씩 옮길 때.** 그 범위에서는 클립보드와 100 MB까지의 파일 하나가 다뤄집니다[^mwb].

## RoamKey가 더 나은 경우

- **책상에 Mac이나 Linux PC가 있을 때.** RoamKey는 macOS와 Windows용 설치 파일이 있고 Linux에서는 소스로 빌드합니다. 그러면 키보드와 마우스 하나가 세 시스템 모두에서 동작합니다. 가이드 [Mac과 Windows PC에서 키보드와 마우스 하나를 함께 쓰는 방법](/guides/share-keyboard-and-mouse-between-mac-and-windows/)이 설정 방법을 보여 줍니다.
- **PC가 네 대보다 많을 때.** RoamKey는 PC 수에 제한이 없습니다. 캔버스의 어느 쪽에든 PC를 놓을 수 있고 포인터는 여러 PC를 연달아 건너갈 수 있습니다.
- **폴더나 많은 파일을 복사할 때.** macOS와 Windows 사이에서 RoamKey는 크기에 관계없이 파일 하나든 여러 개든 폴더 전체든 복사하며, 붙여넣을 때 전송됩니다. Windows에서는 새 기능이라 더 많은 테스트가 필요합니다. [파일 복사](/docs/copying-files/)를 참고하세요.
- **연결이 암호화된다는 것을 알고 싶을 때.** RoamKey는 키보드와 마우스 입력을 항상 DTLS로, 파일을 TLS로 암호화하며 PC마다 고유한 인증서가 있습니다.
- **이름과 키를 입력하고 싶지 않을 때.** 메인 PC가 로컬 네트워크의 다른 PC를 스스로 찾으며, 새 PC는 배치로 드래그하기 전까지 아무것도 받지 못합니다.

RoamKey에도 나름의 제한이 있습니다. 사진과 서식 있는 텍스트는 동기화되지 않으며, Windows와의 파일 복사는 새 기능입니다.

## 전환하는 방법

모든 PC가 Windows이고 지금 설정이 필요한 것을 해 준다면 바꿀 필요가 없습니다. Mac이 책상에 들어오면 Windows PC를 포함한 모든 PC에 RoamKey를 설치하세요.

1. [다운로드 페이지](/download/)에서 설치 파일을 받습니다. Windows 설치 파일에는 관리자 권한이 필요하지 않습니다. 처음 시작할 때 Windows 방화벽에 RoamKey의 규칙이 아직 없으면 RoamKey가 관리자 확인을 한 번 요청하고 규칙을 추가합니다.
2. 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭한 다음 나머지 PC를 하나씩 배치로 드래그합니다. Mac에서는 macOS가 먼저 손쉬운 사용과 입력 모니터링 허용을 요청합니다.

![RoamKey: 캔버스에 연결된 PC가 한 대 있는 메인 PC 창. 그 아래에서 새 PC 두 대의 카드가 추가를 기다리고 있습니다](/media/window-allow.en.webp)

모든 단계는 [시작하기](/docs/getting-started/)에, 다른 프로그램은 [개요](/compare/software-kvm-overview/)에 있습니다.

[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, PowerToys 설치, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: PowerToys 저장소, 라이선스 파일, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: GitHub 인터페이스, PowerToys의 최신 릴리스, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^ptrepo]: GitHub 인터페이스, PowerToys 저장소, <https://api.github.com/repos/microsoft/PowerToys>.
