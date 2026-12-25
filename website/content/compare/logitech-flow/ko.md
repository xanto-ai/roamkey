---
title: RoamKey와 Logitech Flow 비교
description: Logitech Flow는 Windows와 macOS에서 Flow를 지원하는 Logitech 마우스와 함께 동작합니다. 한 PC의 키보드와 마우스를 공유하는 RoamKey와 비교합니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 이 비교 글의 제목과 RoamKey 로고
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flow는 Logi Options+ 앱의 기능입니다. Flow를 지원하는 Logitech 마우스와, 함께 쓰는 Flow 지원 Logitech 키보드를 Windows나 macOS를 실행하는 PC 사이에서 옮깁니다[^flow]. RoamKey는 한 PC, 즉 메인 PC에 연결된 키보드와 마우스를 공유하는 무료 프로그램이며 Linux에서도 실행됩니다. Logitech Flow는 호환되는 Logitech 기기를 이미 가지고 있고 PC가 두세 대인 사람을 위한 것입니다[^lplus]. RoamKey는 Flow 지원 기기가 없거나, Linux PC가 있거나, PC가 더 많은 사람을 위한 것입니다.

![RoamKey: 일반 마우스, 버티컬 마우스, 터치패드를 번갈아 사용해도 어느 것으로든 포인터가 다른 PC로 넘어갑니다](/media/any-mouse.webp)

## 나란히 보기

| | RoamKey | Logitech Flow |
| --- | --- | --- |
| 가격과 라이선스 | 무료. GPL-3.0-or-later. | 가격: 확인하지 않음. 제품 페이지는 다운로드를 제공하며 가격은 밝히지 않습니다. Flow와 호환되는 Logitech 마우스가 필요합니다[^flow]. 라이선스 조건: 확인하지 않음. |
| 운영 체제 | Apple 실리콘의 macOS 15 이상과 64비트 Windows 10 이상용 설치 파일. Linux는 Wayland 데스크톱용으로 소스에서 빌드합니다. X11의 Linux PC는 제어받을 수는 있지만 다른 PC를 제어할 수는 없습니다. | Flow 페이지는 Windows 10 이상과 macOS 14 이상을 나열합니다[^flow]. Logi Options+에는 Linux 빌드가 없습니다. "There is currently no native Linux build."[^lplus] |
| 계정 또는 특수 하드웨어 | 계정 없음. RoamKey는 메인 PC에 연결된 키보드와 마우스를 공유합니다. PC 수 제한 없음. | PC마다 별도의 채널로 페어링된 Flow 지원 Logitech 마우스, 키보드가 따라가려면 Flow 지원 Logitech 키보드, 모든 PC에 Logi Options+, 모두 같은 네트워크[^flow]. 최대 PC 세 대[^lplus]. 마우스가 지원하는 Easy-Switch 기기 수에 따라 두세 대이며[^lold], 제품 페이지는 두 대를 말합니다[^flow]. 설정 백업을 위해 Logi ID로 로그인할 것을 권하며, 오프라인 설치 파일에는 Flow가 들어 있지 않습니다. Logitech은 Flow를 클라우드에 의존하는 기능으로 꼽습니다[^lplus]. Flow에 로그인이 필요한지: 확인하지 않음. |
| 클립보드와 파일 | 한 번에 100 MiB까지의 일반 텍스트. macOS와 Windows의 파일과 폴더(Windows에서는 새 기능이라 더 많은 테스트가 필요하며 Linux에서는 아직 안 됨). 이미지와 서식 있는 텍스트는 동기화되지 않음. | 복사와 붙여넣기로 PC 사이에서 텍스트, 이미지, 파일을 전송할 수 있습니다[^flow]. 2022년 10월에 마지막으로 수정된 이전 Logitech Options 소프트웨어에 관한 문서에 따르면, 한 PC에서 다른 PC로 파일을 드래그하는 것은 지원되지 않습니다[^lold]. 이것이 Logi Options+에도 여전히 해당하는지: 확인하지 않음. |
| 암호화 | 항상 켜짐: 키보드와 마우스 입력은 DTLS, 파일은 TLS. | 이전 Logitech Options 소프트웨어에 관한 문서는 PC들이 TCP 포트 59866에 보안 피어 네트워크를 만들며 그 위로 보내는 모든 트래픽이 암호화된다고 말합니다[^lold]. 이 설명이 Logi Options+에도 해당하는지: 확인하지 않음. |
| 설정 | 모든 PC에서 RoamKey를 열고 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭합니다. 나머지는 저절로 찾아지며, 하나씩 배치로 드래그해 책상 위 실제 자리에 맞는 곳에 놓습니다. | 이전 Logitech Options 소프트웨어에 관한 문서에 따르면, 같은 마우스와 페어링된 PC는 자동으로 찾아지고, 라우터나 방화벽 뒤의 PC를 찾는 데 Logitech 클라우드 서비스가 도움을 주며, 첫 연결에는 인터넷 접속이 필요하고, PC는 인터페이스에서 드래그해 위치를 정합니다[^lold]. Logi Options+ 문서는 Wi-Fi나 유선 네트워크 서브넷이 정확히 같을 것을 요구하며, PC가 절전 모드이거나 잠금 화면일 때는 Flow가 일시 중지된다고 말합니다[^lplus]. |
| 유지 관리 | 버전 0.19.2가 2026-12-25에 릴리스되었습니다. 첫 공개 릴리스는 2026-12-22에 나온 0.19.0입니다. | Logi Options+ 지원 문서는 2026-11-26에 마지막으로 수정되었습니다[^lplusapi]. Logi Options+의 현재 버전과 릴리스 날짜: 확인하지 않음. |

## Logitech Flow가 더 나은 경우

- **이미 Flow 호환 Logitech 기기를 쓰고 있을 때.** 제품 페이지가 소개하는 MX 마우스 같은 Flow 지원 마우스가 있으면 Logitech Flow는 세 단계로 설정됩니다. 각 PC에 Logi Options+를 설치하고, 마우스를 각 PC와 페어링하고, 같은 네트워크에 연결합니다[^flow].
- **PC 사이에서 사진을 복사할 때.** Logitech Flow는 복사와 붙여넣기로 텍스트, 이미지, 파일을 전송합니다[^flow]. RoamKey는 일반 텍스트와 파일을 동기화하며 이미지는 동기화하지 않습니다.
- **PC가 Windows와 macOS뿐이고 두세 대일 때.** Logitech은 Flow가 같은 로컬 네트워크의 Windows와 macOS PC를 최대 세 대까지 제어한다고 설명합니다[^lplus].
- **Mac이 macOS 14일 때.** Logitech Flow 페이지는 macOS 14 이상을 나열합니다[^flow]. RoamKey 설치 파일에는 Apple 실리콘과 macOS 15 이상이 필요합니다.

## RoamKey가 더 나은 경우

- **Flow 지원 기기가 없을 때.** RoamKey는 메인 PC에 연결된 키보드와 마우스를 공유하며, 그 기기들은 그 PC에 계속 연결되어 있습니다.
- **책상에 Linux PC가 있을 때.** RoamKey는 Linux에서 소스로 빌드하며 Wayland 데스크톱을 지원합니다. Logi Options+에는 Linux 빌드가 없습니다[^lplus].
- **PC가 세 대보다 많을 때.** RoamKey는 PC 수에 제한이 없습니다. 캔버스의 어느 쪽에든 PC를 놓을 수 있고 포인터는 여러 PC를 연달아 건너갈 수 있습니다.
- **모든 것이 로컬 네트워크 안에 머물기를 원할 때.** RoamKey에는 계정이 없으며 중간 서버 없이 로컬 네트워크에서만 동작합니다.
- **소스 코드를 읽고 싶을 때.** RoamKey는 GPL-3.0-or-later 라이선스의 무료 소프트웨어이며 코드는 공개되어 있습니다.

RoamKey에도 나름의 제한이 있습니다. 사진과 서식 있는 텍스트는 동기화되지 않으며, Windows와의 파일 복사는 새 기능입니다.

## 전환하는 방법

RoamKey에서는 키보드와 마우스가 한 PC, 즉 메인 PC에 연결된 채로 있고, RoamKey가 그 입력을 로컬 네트워크로 다른 PC에 전달합니다.

1. [다운로드 페이지](/download/)에서 모든 PC에 RoamKey를 설치합니다.
2. 키보드와 마우스는 가장 자주 앉는 PC에 연결해 둡니다. 그곳에서 **이 PC를 메인 PC로 설정**을 클릭합니다.
3. 나머지 PC를 하나씩 배치로 드래그해 책상 위 실제 자리에 맞는 곳에 놓습니다.

![아무것도 연결되지 않은 상태의 RoamKey 창. PC의 이름과 주소, 그리고 ‘이 PC를 메인 PC로 설정’ 버튼이 보입니다](/media/window-home.en.webp)

각 단계는 [시작하기](/docs/getting-started/)에, 다른 PC가 메인 PC 역할을 넘겨받는 방법은 [메인 PC 변경](/docs/changing-the-host/)에 있습니다. 다른 프로그램은 [개요](/compare/software-kvm-overview/)에 있습니다.

[^flow]: Logitech, Flow 제품 페이지, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, Logi Options+에 관한 문서, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, 이전 Logitech Options 소프트웨어에 관한 문서 "Logitech Flow", <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>. 마지막 수정 날짜는 고객센터 인터페이스에 있습니다, <https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>.
[^lplusapi]: Logitech Support, 고객센터 인터페이스를 통한 같은 Logi Options+ 문서, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
