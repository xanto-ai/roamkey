---
title: Mac과 Windows PC 사이에서 쓸 수 있는 무료 소프트웨어 KVM
description: Mac과 Windows PC 사이에서 키보드와 마우스 하나를 공유하는 무료 프로그램을 소개합니다. 각각 무엇을 복사하고 암호화하는지, 해당하지 않는 이름은 무엇인지 출처와 함께 설명합니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 이 비교 글의 제목과 RoamKey 로고
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme], Lan Mouse[^lmreadme]는 무료 오픈 소스이며 macOS와 Windows 모두에서 동작합니다. ShareMouse에도 이 조합에 쓸 수 있는 개인용 무료 에디션이 있지만, 클립보드 공유는 없습니다[^smshop]. RoamKey는 두 PC 사이에서 일반 텍스트와 파일을 복사합니다. Mac용 설치 파일에는 Apple 실리콘과 macOS 15 이상이 필요합니다. Deskflow도 클립보드를 공유하며 Intel Mac도 지원합니다[^dreadme]. Lan Mouse는 아직 클립보드를 공유하지 않습니다[^lmreadme].

![RoamKey: 포인터가 Mac에서 Windows PC로 넘어가고, 같은 키보드로 그곳에 텍스트를 입력한 다음 포인터가 다시 돌아옵니다](/media/mac-windows.webp)

## 이 조합에서 쓸 수 있는 무료 프로그램

표는 같은 책상에 Mac 한 대와 Windows PC 한 대가 있을 때 중요한 점만 봅니다. "확인하지 않음"은 2026-12-24에 읽은 페이지가 그 질문에 답하지 않았다는 뜻입니다.

| 프로그램 | 무료의 범위 | Mac에서 | PC에서 | 복사와 붙여넣기 | 암호화 |
| --- | --- | --- | --- | --- | --- |
| RoamKey | 모든 기능. GPL-3.0-or-later. 집에서도 직장에서도 | Apple 실리콘의 macOS 15 이상. 서명되고 공증된 설치 파일 | 64비트 Windows 10 이상. 서명된 설치 파일 | 한 번에 100 MiB까지의 일반 텍스트와 파일. 이미지는 제외 | 항상 켜짐[^rk] |
| [Deskflow](/compare/deskflow/) | 모든 기능. OpenSSL 예외가 있는 GPL-2.0[^dreadme] | Apple 실리콘은 macOS 13 이상, Intel은 macOS 12 이상. 앱은 공증을 받지 않음[^dreadme] | Windows 10 v1809 이상. Visual C++ Redistributable도 필요[^dreadme] | 클립보드 공유[^dreadme]. 파일: 확인하지 않음 | TLS, 기본으로 켜짐[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | 모든 기능. GNU GPL 버전 3[^lmlicense] | Intel과 ARM용 패키지. 앱은 공증을 받지 않음[^lmreadme]. 최소 macOS 버전: 확인하지 않음 | 설치 파일, 또는 `winget install lan-mouse`[^lmreadme]. 최소 Windows 버전: 확인하지 않음 | 아직 안 됨[^lmreadme] | 모든 트래픽, DTLS 사용[^lmreadme] |
| [ShareMouse](/compare/sharemouse/) Free 에디션 | 개인용. 화면이 하나씩인 PC 2대[^smshop] | macOS 14-15와 26-27[^smdl] | Windows 10과 11[^smdl] | Free 에디션에는 없음[^smshop] | Free 에디션에는 없음. 암호를 설정하면 암호화가 켜지며[^smnet], 암호 보호는 유료 에디션에만 있음[^smshop] |

Input Leap과 Barrier는 무료이고[^illicense][^blicense] 두 시스템을 모두 명시하지만[^ilreadme][^breadme], 둘 다 더 이상 개발되지 않습니다. Input Leap 저장소는 2026년 7월 26일에 보관 처리되었고[^ilreadme], Barrier의 마지막 릴리스 노트는 Barrier가 더 이상 유지 관리되지 않는다고 말합니다[^b240]. 새로 설정하는 경우에는 이 둘로 시작하지 않기를 권합니다. 이미 둘 중 하나를 쓰고 있다면 [해당 페이지](/compare/input-leap-and-barrier/)를 보세요.

## 이름은 나오지만 맞지 않는 것

같은 검색에서 다음 네 가지 이름을 만날 수 있습니다. 저마다 쓰임새가 있지만, 가진 마우스가 무엇이든 Mac과 Windows PC를 이어 주는 무료 프로그램은 하나도 없습니다.

- **Mouse Without Borders**는 무료이지만[^ptlicense], 시스템 요구 사항에 Windows만 나열되어 있습니다[^ptinstall]. Windows PC 두 대라면 [좋은 후보](/compare/mouse-without-borders/)입니다.
- **Universal Control**은 Mac과 iPad를 연결합니다[^uc]. Windows PC는 참여할 수 없습니다.
- **Synergy**는 두 시스템에서 모두 동작하며 30일 동안 무료로 써 볼 수 있습니다. 그 뒤에는 유료 제품입니다. 예를 들어 Synergy 3 Lite는 $49이며 한 번만 결제합니다[^spurchase].
- **Logitech Flow**는 Windows와 macOS 사이에서 동작하지만, Flow를 지원하는 마우스가 필요합니다[^flow]. 이미 가지고 있다면 먼저 살펴보세요.

## 내 두 PC에는 무엇이 맞을까

- **Apple 실리콘 Mac이고, 두 PC 사이에서 파일을 복사할 때:** RoamKey. 평소처럼 복사하고 붙여넣어 파일과 폴더를 양방향으로 복사합니다. Windows에서는 새 기능이라 더 많은 테스트가 필요합니다.
- **Intel Mac이거나 macOS 15보다 오래되었을 때:** Deskflow. Intel에서는 macOS 12부터, Apple 실리콘에서는 macOS 13부터입니다[^dreadme]. RoamKey에는 이런 Mac용 설치 파일이 없습니다. Lan Mouse에도 Intel Mac용 패키지가 있습니다[^lmreadme].
- **긴 글을 자주 복사할 때:** Deskflow. 클립보드 한도는 메가바이트로 센 설정입니다[^dconfig]. RoamKey는 한 번에 100 MiB까지의 일반 텍스트를 받지만, 긴 텍스트 복사는 RoamKey에서 새 기능이며 Windows에서는 아직 테스트되지 않았습니다.
- **포인터와 키만 중요할 때:** Lan Mouse는 클립보드 없이 그 일을 합니다[^lmreadme]. ShareMouse의 Free 에디션도 개인용으로는 마찬가지입니다[^smshop].
- **업무용 컴퓨터일 때:** RoamKey, Deskflow 또는 Lan Mouse. 무료 ShareMouse는 회사에서 쓰거나 수입이 생기는 일에 쓰도록 만들어지지 않았습니다[^smfreeware].

## 이 조합에서 RoamKey는 어떤가

RoamKey는 우리가 만든 프로그램입니다. Mousehop을 수정한 버전이며, Mousehop 자체가 lan-mouse의 포크입니다[^rk]. 이 조합에서의 제한은 다음과 같습니다. 이미지와 서식 있는 텍스트는 동기화되지 않습니다. 자동으로 업데이트되지 않으므로 새 버전은 직접 내려받아야 합니다. 2026-12-22의 버전 0.19.0이 첫 공개 릴리스이므로, 2001년까지 거슬러 올라가는 Deskflow보다 이력이 훨씬 짧습니다[^dreadme].

대신 설정할 것이 거의 없습니다. 두 PC에서 모두 열고, 키보드와 마우스가 있는 PC를 메인 PC로 고른 다음, 다른 PC를 배치로 드래그합니다. 보통은 주소를 입력할 필요가 없고, 계정도 유료 요금제도 없습니다.

![RoamKey: ‘이 PC를 메인 PC로 설정’을 클릭한 다음 PC 두 대의 카드를 배치로 드래그하면, 두 PC가 연결된 타일이 되는 화면](/media/setup.en.webp)

[Mac과 Windows PC 사이에서 키보드와 마우스 공유하기](/guides/share-keyboard-and-mouse-between-mac-and-windows/)에서 macOS가 요청하는 권한을 포함해 단계를 차례로 설명합니다. 설치 파일은 [다운로드 페이지](/download/)에 있습니다.

[^rk]: RoamKey 버전 0.19.2의 README, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>. 암호화는 가이드에 설명되어 있습니다, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#encryption>.
[^dreadme]: Deskflow 저장소, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Deskflow 저장소, 설정 문서, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: Lan Mouse 저장소, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Lan Mouse 저장소, 라이선스 파일, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: ShareMouse 웹사이트, 에디션 표가 있는 상점 페이지, <https://www.sharemouse.com/shop/>.
[^smdl]: ShareMouse 웹사이트, 다운로드 페이지, <https://www.sharemouse.com/download/>.
[^smnet]: ShareMouse 문서, 네트워크 설정, <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: ShareMouse 웹사이트, 프리웨어 정책, <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: Input Leap 저장소, README와 보관 안내, <https://github.com/input-leap/input-leap>.
[^illicense]: Input Leap 저장소, 라이선스 파일, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: Barrier 저장소, README, <https://github.com/debauchee/barrier>.
[^blicense]: Barrier 저장소, 라이선스 파일, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, v2.4.0 릴리스 노트, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn, PowerToys 설치, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: PowerToys 저장소, 라이선스 파일, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Apple 지원, Universal Control에 관한 문서 102459, <https://support.apple.com/en-us/102459>.
[^spurchase]: Synergy 웹사이트, 구매 페이지, <https://symless.com/synergy/purchase>.
[^flow]: Logitech, Flow 제품 페이지, <https://www.logitech.com/en-us/software/flow.html>.
