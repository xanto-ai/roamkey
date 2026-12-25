---
title: RoamKey와 ShareMouse 비교
description: ShareMouse는 개인용 무료 에디션이 있는 Windows와 macOS용 상용 소프트웨어입니다. 에디션별로 RoamKey와 출처를 밝혀 비교합니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 이 비교 글의 제목과 RoamKey 로고
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouse는 Free, Standard, Professional 에디션이 있는 Windows와 macOS용 상용 소프트웨어입니다[^shop][^dl]. RoamKey는 에디션이 하나뿐인 macOS, Windows, Linux용 무료 오픈 소스 소프트웨어입니다. ShareMouse는 Windows와 macOS를 쓰면서 더 풍부한 클립보드, 모니터 기능, 메인 PC가 없는 설정을 원하고 그 대가로 유료 에디션을 받아들이는 사람을 위한 것입니다. RoamKey는 업무용과 Linux에서도 항상 켜진 암호화가 있는 무료 프로그램 하나를 원하는 사람을 위한 것입니다.

![RoamKey: PC 세 대에 키보드 세 개와 마우스 세 개. 그중 두 세트가 책상에서 사라지고, 한 세트만으로 세 대 모두를 쓸 수 있습니다](/media/one-desk.webp)

## 나란히 보기

| | RoamKey | ShareMouse |
| --- | --- | --- |
| 가격과 라이선스 | 무료. GPL-3.0-or-later. 유료 등급 없음, PC 수 제한 없음. | Free, Standard, Professional의 세 에디션이 있는 상용 소프트웨어입니다. 유료 에디션은 평생 유효하며 12개월의 유지 관리가 포함된 라이선스를 한 번 결제하는 방식이고, 환불 정책은 없습니다[^shop]. Standard와 Professional의 가격: 확인하지 않음. Free 에디션은 개인용입니다[^home]. PC 수: Free 2대, Standard 2대, Professional 최대 9대[^shop]. 다운로드로 모든 기능을 30분 동안 체험할 수 있고 재시작하면 30분이 더 주어집니다[^dl]. |
| 운영 체제 | Apple 실리콘의 macOS 15 이상과 64비트 Windows 10 이상용 설치 파일. Linux는 Wayland 데스크톱용으로 소스에서 빌드합니다. X11의 Linux PC는 제어받을 수는 있지만 다른 PC를 제어할 수는 없습니다. | "ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27"[^dl]. Linux와는 호환되지 않으며 현재 계획도 없습니다. iPhone, iPad, Android도 없습니다[^faq]. |
| 계정 또는 특수 하드웨어 | 계정과 라이선스 키 없음. 메인 PC는 키보드와 마우스가 연결된 PC입니다. | 계정이 필요한지: 확인하지 않음. 우리가 읽은 페이지에는 언급되어 있지 않습니다. 유료 에디션은 라이선스를 활성화할 때 짧게 인터넷에 연결해야 합니다. ShareMouse는 로컬 네트워크용이며 인터넷을 건너서는 쓸 수 없습니다[^faq]. |
| 클립보드와 파일 | 한 번에 100 MiB까지의 일반 텍스트. macOS와 Windows의 파일과 폴더(Windows에서는 새 기능이라 더 많은 테스트가 필요하며 Linux에서는 아직 안 됨). 이미지와 서식 있는 텍스트는 동기화되지 않음. | 유료 에디션의 클립보드는 "formatted text, bitmaps, files and folders containing multiple files"를 담습니다[^features]. 파일과 폴더를 드래그 앤 드롭할 수 있으며[^drag] Mac과 Windows 사이에서도 됩니다[^shop]. 클립보드는 복사하는 순간이 아니라 대상 PC에서 전용 붙여넣기 단축키를 눌렀을 때 전송됩니다[^clip]. Free 에디션에는 클립보드 공유와 파일 드래그 앤 드롭이 없습니다[^shop]. |
| 암호화 | 항상 켜짐: 키보드와 마우스 입력은 DTLS, 파일은 TLS. | 암호화는 선택 사항인 암호 보호와 함께 제공됩니다[^features]. 암호를 설정하면 키보드 입력, 마우스 좌표, 클립보드 전송, 파일 전송의 네트워크 데이터가 AES 128(CBC 모드)로 암호화됩니다[^net]. 암호 보호는 Standard와 Professional에만 있습니다[^shop]. |
| 설정 | 모든 PC에서 RoamKey를 열고 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭합니다. 나머지는 저절로 찾아지며, 하나씩 배치로 드래그해 책상 위 실제 자리에 맞는 곳에 놓습니다. | 기본적으로 ShareMouse는 로컬 네트워크의 다른 ShareMouse 설치를 모두 자동으로 설정에 추가합니다[^net]. 스스로를 "Zero configuration"이라고 소개하며 모니터 위치를 스스로 알아냅니다. 고정된 메인 PC는 없으며 어느 PC든 다른 PC를 제어할 수 있습니다[^features]. 모니터를 직접 배치하기: 확인하지 않음. |
| 유지 관리 | 버전 0.19.2가 2026-12-25에 릴리스되었습니다. 첫 공개 릴리스는 2026-12-22에 나온 0.19.0입니다. RoamKey는 스스로 업데이트하지 않습니다. | 다운로드 페이지는 Windows용과 Mac용 모두 버전 7.0.33을 표시하며 둘 다 2026년 12월 15일에 릴리스되었습니다[^dl]. |

## ShareMouse가 더 나은 경우

- **클립보드에 서식 있는 텍스트, 사진, 폴더를 담고 싶을 때.** ShareMouse의 유료 에디션은 서식 있는 텍스트, 비트맵, 파일, 폴더를 담습니다[^features]. RoamKey는 일반 텍스트와 파일을 동기화하며 이미지나 서식 있는 텍스트는 동기화하지 않습니다.
- **어느 키보드로든 제어하고 싶을 때.** ShareMouse에는 고정된 메인 PC가 없어서 어느 PC든 다른 PC를 제어할 수 있습니다[^features]. RoamKey에서는 메인 PC의 키보드와 마우스만 다른 PC로 넘어가며, 다른 PC가 넘겨받으려면 **대신 이 PC를 메인 PC로 설정**을 씁니다.
- **스스로 설정되기를 원할 때.** ShareMouse는 로컬 네트워크의 다른 설치를 스스로 추가하고[^net] 모니터 위치를 알아냅니다[^features].
- **모니터 기능이 필요할 때.** 에디션 표에는 모니터 하나를 여러 PC에서 공유, PC 잠금과 화면 보호기 동시 시작, 원격 Windows PC로 CTRL-ALT-DEL 보내기가 Professional 에디션에 나열되어 있습니다[^shop].
- **Mac이 macOS 14일 때.** ShareMouse는 macOS 14-15와 26-27을 나열합니다[^dl]. RoamKey 설치 파일에는 Apple 실리콘과 macOS 15 이상이 필요합니다.
- **휴대용 에디션을 원할 때.** ShareMouse 다운로드 페이지는 Windows와 Mac용 Portable Edition을 제공합니다[^dl].

## RoamKey가 더 나은 경우

- **업무에서 쓸 때.** RoamKey는 모두에게 라이선스가 하나입니다. ShareMouse의 Free 에디션은 개인 사용자용이며[^home], 화면이 모두 합쳐 두 개를 넘거나, 회사나 조직에서 쓰거나, 유료 기능을 쓰거나, 그 작업으로 수입을 얻는 경우에는 유료 에디션이 필요합니다[^freeware].
- **어떤 경우에나 암호화를 원할 때.** RoamKey는 키보드와 마우스 입력을 항상 DTLS로, 파일을 TLS로 암호화합니다. ShareMouse에서는 암호를 설정해야 암호화가 시작되며[^net], 암호 보호는 유료 에디션에 속합니다[^shop].
- **책상에 Linux PC가 있을 때.** RoamKey는 Linux에서 소스로 빌드하며 Wayland 데스크톱을 지원합니다. ShareMouse는 Linux와 호환되지 않습니다[^faq].
- **PC가 많을 때.** RoamKey는 PC 수에 제한이 없습니다. ShareMouse Professional은 최대 9대, 나머지 두 에디션은 2대입니다[^shop].
- **소스 코드를 읽고 싶을 때.** RoamKey는 GPL-3.0-or-later 라이선스의 무료 소프트웨어이며 코드는 공개되어 있습니다.

RoamKey에도 나름의 제한이 있습니다. 사진과 서식 있는 텍스트는 동기화되지 않으며, Windows와의 파일 복사는 새 기능입니다.

## 전환하는 방법

RoamKey에는 메인 PC가 있으므로 먼저 어느 PC에 키보드와 마우스가 있는지 정하세요.

1. [다운로드 페이지](/download/)에서 모든 PC에 RoamKey를 설치합니다.
2. 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭합니다.
3. 아는 PC의 카드를 하나씩 배치로 드래그합니다. 새 PC는 그 전에는 아무것도 받지 못합니다.
4. 책상과 같아질 때까지 타일을 드래그합니다.

나중에 다른 키보드로 작업하려면 그 PC에서 **대신 이 PC를 메인 PC로 설정**을 클릭하세요. 배치는 그대로입니다. [메인 PC 변경](/docs/changing-the-host/)과 [클립보드 동기화](/docs/clipboard-sync/)를 참고하세요. 다른 프로그램은 [개요](/compare/software-kvm-overview/)에 있습니다.

![RoamKey: 제어받는 PC의 창. 메인 PC에 연결되어 있고 ‘연결 해제’와 ‘대신 이 PC를 메인 PC로 설정’ 버튼이 있습니다](/media/window-member.en.webp)

[^home]: ShareMouse 웹사이트, 홈 페이지, <https://www.sharemouse.com/>.
[^shop]: ShareMouse 웹사이트, 에디션 표가 있는 상점 페이지, <https://www.sharemouse.com/shop/>.
[^freeware]: ShareMouse 웹사이트, Free 에디션 약관, <https://www.sharemouse.com/shop/freeware/>.
[^dl]: ShareMouse 웹사이트, 다운로드 페이지, <https://www.sharemouse.com/download/>.
[^faq]: ShareMouse 웹사이트, 자주 묻는 질문, <https://www.sharemouse.com/faq/>.
[^features]: ShareMouse 웹사이트, 기능, <https://www.sharemouse.com/features/>.
[^clip]: ShareMouse 웹사이트, 클립보드 공유, <https://www.sharemouse.com/features/clipboard-sharing/>.
[^drag]: ShareMouse 문서, 드래그 앤 드롭, <https://www.sharemouse.com/doc/drag-drop/>.
[^net]: ShareMouse 문서, 네트워크 설정, <https://www.sharemouse.com/doc/settings/network/>.
