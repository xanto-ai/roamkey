---
title: RoamKey와 Synergy 비교
description: RoamKey와 Synergy의 가격, 라이선스, 지원 시스템, 클립보드, 파일, 암호화, 설정 차이를 Synergy에 관한 모든 설명의 출처와 함께 설명합니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 이 비교 글의 제목과 RoamKey 로고
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergy는 키보드와 마우스 하나를 PC 사이에서 공유하는 상용 프로그램입니다. Synergy 1, Synergy 3, Synergy 4 Dragon의 세 제품으로 판매되며, 각 제품에는 PC 수와 일부 기능을 정하는 등급이 있습니다[^features]. RoamKey는 다운로드가 하나뿐이고 등급이 없는 무료 소프트웨어입니다. Synergy는 릴리스마다 테스트하고 고객 지원을 제공하는 회사를 원하거나 장기 지원 Linux 배포판을 쓰는 사람을 위한 것입니다[^sdeskflow]. RoamKey는 Mac, Windows PC, Wayland Linux 데스크톱에서 항상 켜진 암호화가 있는 무료 오픈 소스 프로그램을 원하는 사람을 위한 것입니다.

이름에 관한 참고 사항이 있습니다. 이 회사는 몇 년 동안 Symless라고 불렸으며 2026년 7월에 이름을 다시 Synergy로 바꾸었습니다[^about]. 웹사이트는 여전히 symless.com에 있고 바닥글에는 Synergy App Ltd가 나옵니다[^shome]. 다운로드 페이지는 세 번째 제품을 "Synergy 4 Dragon Beta"라고 표기합니다[^sdownload].

![RoamKey: PC 세 대에 키보드 세 개와 마우스 세 개. 그중 두 세트가 책상에서 사라지고, 한 세트만으로 세 대 모두를 쓸 수 있습니다](/media/one-desk.webp)

## 나란히 보기

| | RoamKey | Synergy |
| --- | --- | --- |
| 가격과 라이선스 | 무료. GPL-3.0-or-later. 유료 등급 없음, PC 수 제한 없음. | 유료. 개인 라이선스는 한 번 결제하는 방식입니다[^purchase]. 2026-12-24에 미국 방문자에게 표시된 가격(미국 달러)은 다음과 같습니다. Synergy 3 Lite $49, Plus $59, Max $69, Synergy 1 Basic $29, Pro $39[^purchase]. 2026-12-25에는 이 페이지가 일부 방문자에게 모든 Synergy 제품을 포함하는 월 $5 구독도 제시했습니다[^purchase]. Synergy 4 Dragon 가격: 확인하지 않음. 페이지는 방문자의 국가에 따라 통화를 고르므로 지역마다 가격이 다릅니다[^purchase]. 등급이 PC 수를 정합니다. Synergy 1 Basic 3대, Pro 15대, Synergy 3 Lite 3대, Plus 5대, Max 15대, Synergy 4 Dragon Lite 2대, Plus 5대, Max 15대[^features]. 라이선스: Synergy는 Synergy 1과 Synergy 3, Synergy 4 안의 Core가 GPL 2.0이라고 밝힙니다[^sdeskflow]. Deskflow 위키는 2024년 10월 기준으로 정확하다고 표시된 목록에서 Synergy 3을 독점 소프트웨어로 제시합니다[^forks]. |
| 운영 체제 | Apple 실리콘의 macOS 15 이상과 64비트 Windows 10 이상용 설치 파일. Linux는 소스에서 빌드: GNOME 45 이상, KDE Plasma 6.1 이상, 대부분의 wlroots 기반 컴포지터. X11의 Linux PC는 제어받을 수는 있지만 다른 PC를 제어할 수는 없습니다. | Windows 10 이상: Synergy 1은 x64와 Arm, Synergy 3과 Synergy 4 Dragon은 x64. macOS 12 이상: 세 제품 모두 Apple 실리콘과 Intel. Linux: Synergy 1이 Rocky 8과 Ubuntu 22.04를 포함해 가장 넓은 범위를 나열하며 x64와 Arm, Synergy 3은 deb, rpm, Arch, Flatpak을 x64와 Arm으로, Synergy 4 Dragon은 Debian 13, Fedora 43 이상, Ubuntu 26.04, Arch를 x64로 나열합니다[^features]. 세 제품 모두 Wayland와 X11에서 동작합니다[^sdeskflow]. 구매 페이지는 Raspberry Pi OS도 언급합니다[^purchase]. |
| 계정 또는 특수 하드웨어 | 계정과 라이선스 키 없음. 메인 PC는 키보드와 마우스가 연결된 PC이며, PC들은 같은 로컬 네트워크에 있습니다. | 구매 페이지의 시스템 요구 사항: PC들이 같은 네트워크에 있고 각각 자기 화면이 있어야 합니다. 사용하는 데 인터넷 연결은 필요하지 않습니다. 개인 라이선스는 프로그램이 서버나 클라이언트로 처음 시작될 때 활성화되며, 오프라인 네트워크용으로 계정에서 오프라인 시리얼 키를 받을 수 있습니다[^purchase]. Synergy 4 Dragon은 얼리 액세스 중이며 그동안에는 활성화가 없습니다[^features]. 다운로드 페이지에는 어떤 제품을 가지고 있는지 알아보기 위한 로그인이 있습니다[^sdownload]. 프로그램을 실행하려면 로그인해야 하는지: 확인하지 않음. |
| 클립보드와 파일 | 한 번에 100 MiB까지의 일반 텍스트. macOS와 Windows의 파일과 폴더(Windows에서는 새 기능이라 더 많은 테스트가 필요하며 Linux에서는 아직 안 됨). 이미지와 서식 있는 텍스트는 동기화되지 않음. | 세 제품 모두 모든 등급에서 텍스트와 이미지를 복사하고 붙여넣습니다. 파일 전송: Synergy 1과 Synergy 3에는 없고, Synergy 4 Dragon에서는 Plus와 Max 등급에만 있습니다[^features]. |
| 암호화 | 항상 켜짐: 키보드와 마우스 입력은 DTLS, 파일은 TLS. PC마다 고유한 인증서가 있습니다. | 제품과 등급에 따라 다릅니다. TLS는 Synergy 1 Pro, Synergy 3 Plus와 Max, Synergy 4 Dragon의 모든 등급에 있으며 Synergy 4 Dragon에서는 기본으로 켜져 있습니다. Synergy 1 Basic과 Synergy 3 Lite에는 포함되지 않습니다[^features]. |
| 설정 | 모든 PC에서 RoamKey를 열고 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭합니다. 나머지는 저절로 찾아지며, 하나씩 배치로 드래그해 책상 위 실제 자리에 맞는 곳에 놓습니다. | Synergy 1에는 자동 탐색이 없어서 IP 주소를 입력합니다. Synergy 3과 Synergy 4 Dragon은 PC를 자동으로 찾습니다[^features]. 인터페이스에서 드래그로 PC를 배치하는지: 확인하지 않음. |
| 유지 관리 | 버전 0.19.2가 2026-12-25에 릴리스되었습니다. 첫 공개 릴리스는 2026-12-22에 나온 0.19.0입니다. RoamKey는 스스로 업데이트하지 않으며 새 버전은 직접 설치합니다. | 2026-12-24의 다운로드 페이지에는 Synergy 1 v1.22.5(2026년 12월 16일), Synergy 3 v3.9.1(2026년 10월 29일), Synergy 4 Dragon Beta v4.2.0(2026년 12월 21일)이 표시되었습니다[^sdownload]. Synergy는 세 제품 모두 개발되고 있으며 새 기능과 수정을 받는다고 밝힙니다[^sdeskflow]. |

## Synergy가 더 나은 경우

- **프로그램 뒤에 회사가 있기를 원할 때.** Synergy는 오픈 소스 프로젝트인 Deskflow 위에 만든 상용 제품이라고 스스로를 소개합니다. 회사는 릴리스를 공개하기 전에 테스트하고 고객 지원을 제공하며, 비즈니스 라이선스에는 우선 지원, 잠긴 설정, 여러 PC에 설치할 때의 도움이 더해집니다[^sdeskflow]. RoamKey는 버그와 질문을 GitHub의 이슈 목록으로 보냅니다.
- **장기 지원 Linux 배포판을 쓸 때.** Synergy 1은 Ubuntu 22.04와 Rocky Linux 8 같은 배포판을 지원합니다[^sdeskflow]. RoamKey에는 아직 Linux 패키지가 없으며 소스에서 빌드합니다.
- **Linux PC가 X11을 쓸 때.** Synergy는 세 제품 모두 Wayland뿐 아니라 X11에서도 동작한다고 밝힙니다[^sdeskflow]. RoamKey에서는 X11의 Linux PC를 제어받기만 할 수 있습니다.
- **Intel Mac이나 오래된 macOS를 쓸 때.** Synergy는 Apple 실리콘과 Intel의 macOS 12 이상을 나열합니다[^features]. RoamKey 설치 파일에는 Apple 실리콘과 macOS 15 이상이 필요하며, Intel Mac에서는 RoamKey를 소스에서 빌드합니다.
- **PC 사이에서 사진을 복사할 때.** Synergy는 모든 등급에서 텍스트와 이미지를 복사하고 붙여넣습니다[^features]. RoamKey는 일반 텍스트와 파일을 동기화하며 이미지는 동기화하지 않습니다.
- **먼저 써 보고 한 번만 결제하고 싶을 때.** 개인 라이선스는 한 번 결제하는 방식이며, 카드가 필요 없는 30일 무료 체험과 30일 이내 환불이 있습니다[^purchase].
- **오랜 역사를 중시할 때.** Synergy는 2001년에 처음 릴리스되었고 회사가 2008년에 인수했습니다[^about].

## RoamKey가 더 나은 경우

- **결제하거나 등급을 고르고 싶지 않을 때.** RoamKey는 무료이며 모든 기능이 하나뿐인 다운로드에 들어 있습니다. 암호화, 클립보드 동기화, 파일 복사, 원하는 만큼의 PC가 그렇습니다. Synergy에서는 등급이 PC 수를 정하며, Synergy 1과 Synergy 3에서는 TLS 포함 여부도 정합니다[^features].
- **Mac과 Windows PC 사이에서 파일을 복사할 때.** RoamKey는 macOS와 Windows 사이에서 복사하고 붙여넣기로 파일과 폴더를 복사합니다. Windows에서는 새 기능이라 더 많은 테스트가 필요합니다. Synergy 1과 Synergy 3에는 파일 전송이 나열되어 있지 않습니다[^features]. [파일 복사](/docs/copying-files/)를 참고하세요.
- **계정과 활성화가 없기를 원할 때.** RoamKey에는 로그인할 것도 활성화할 것도 없습니다. Synergy 1 또는 Synergy 3의 개인 라이선스는 프로그램이 처음 시작될 때 활성화됩니다[^purchase]. Synergy 4 Dragon에는 얼리 액세스 동안 활성화가 없습니다[^features].
- **회사가 소프트웨어 비용을 낼 때.** RoamKey는 모두에게 라이선스가 하나이며 별도의 비즈니스 에디션이 없습니다. Synergy의 구매 페이지는 회사가 Synergy 비용을 내거나, 환급하거나, 배포하거나, 관리하면 Business 라이선스가 필요하고, 업무에 쓰더라도 자기 돈으로 결제하면 개인 라이선스가 맞다고 말합니다[^purchase].

RoamKey에도 여기서 중요한 제한이 있습니다. 버전 0.19.0은 첫 공개 릴리스이고, 이미지와 서식 있는 텍스트는 동기화되지 않으며, Linux에는 패키지도 파일 복사도 아직 없습니다. 전체 목록은 [OS 지원](/docs/os-support/)에 있습니다.

## 전환하는 방법

1. 키보드와 마우스를 공유하는 모든 PC에 RoamKey를 설치합니다. 설치 파일은 [다운로드 페이지](/download/)에 있으며 자세한 내용은 [설치](/docs/installation/)에 있습니다.
2. 모든 PC에서 RoamKey를 열고 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭합니다. 아는 PC를 하나씩 배치로 드래그합니다. 각 단계는 [시작하기](/docs/getting-started/)에 있습니다.
3. 책상과 같아질 때까지 타일을 드래그합니다.

![RoamKey: ‘이 PC를 메인 PC로 설정’을 클릭한 다음 PC 두 대의 카드를 배치로 드래그하면, 두 PC가 연결된 타일이 되는 화면](/media/setup.en.webp)

RoamKey에는 라이선스 키도 계정도 필요 없으므로 따로 설정할 것이 없습니다. 다른 프로그램과 비교하려면 [소프트웨어 KVM 프로그램 개요](/compare/software-kvm-overview/)를 참고하세요.

[^features]: Synergy 웹사이트, 제품과 등급별 기능, <https://symless.com/synergy/features>.
[^purchase]: Synergy 웹사이트, 구매 페이지, <https://symless.com/synergy/purchase>.
[^sdownload]: Synergy 웹사이트, 다운로드 페이지, <https://symless.com/synergy/download>.
[^sdeskflow]: Synergy 웹사이트, Synergy와 Deskflow에 관한 페이지, <https://symless.com/synergy/deskflow>.
[^about]: Synergy 웹사이트, 소개 페이지, <https://symless.com/synergy/about>.
[^shome]: Synergy 웹사이트, 홈 페이지, <https://symless.com/synergy>.
[^forks]: Deskflow 위키, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
