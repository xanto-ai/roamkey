---
title: "소프트웨어 KVM 프로그램 비교: RoamKey와 다른 아홉 가지"
description: RoamKey, Synergy, Deskflow, Input Leap, Barrier, Lan Mouse, Mouse Without Borders, Logitech Flow, Universal Control, ShareMouse를 한 표로 비교합니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 이 개요의 제목과 RoamKey 로고
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

이 페이지는 키보드와 마우스 하나를 여러 PC에서 쓰게 하는 열 가지 방법을 다룹니다. 이들은 실행되는 시스템, 가격, 설정 방법이 서로 다릅니다. 표가 나란히 비교하고, 그다음 섹션이 어느 책상에 어느 것이 맞는지 알려 줍니다. RoamKey가 아닌 프로그램에 관한 모든 설명에는 각주에 출처가 있으며 2026-12-24에 읽은 것입니다. 업체 페이지가 질문에 답하지 않은 곳은 표에 "확인하지 않음"이라고 적었습니다.

![RoamKey: PC 세 대에 키보드 세 개와 마우스 세 개. 그중 두 세트가 책상에서 사라지고, 한 세트만으로 세 대 모두를 쓸 수 있습니다](/media/one-desk.webp)

## 모든 프로그램을 한 표로

각 이름은 전체 비교가 있는 페이지로 이어집니다.

| 프로그램 | 가격과 라이선스 | 운영 체제 | 계정 또는 특수 하드웨어 | 클립보드와 파일 | 암호화 | 설정 | 유지 관리 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RoamKey | 무료. GPL-3.0-or-later | macOS, Windows, Linux(Wayland. X11에서는 제어받기만 가능) | 계정 없음 | 한 번에 100 MiB까지의 텍스트. macOS와 Windows의 파일. 이미지 없음 | 항상 켜짐 | 자동으로 찾은 뒤 제자리로 드래그 | 0.19.2, 2026-12-25[^rk] |
| [Synergy](/compare/synergy/) | 유료이며 제품과 등급에 따름. Synergy 3은 $49에서 $69까지, 한 번 결제, 2026-12-24에 표시된 미국 달러 기준, 2026-12-25에는 일부 방문자에게 월 $5 구독도 제시됨[^spurchase] | Windows, macOS, Linux[^sfeatures] | 개인 라이선스는 프로그램이 처음 시작될 때 활성화[^spurchase]; Synergy 4 Dragon은 얼리 액세스 동안 활성화 없음[^sfeatures] | 텍스트와 이미지. 파일 전송은 Synergy 4 Dragon Plus와 Max에만 있음[^sfeatures] | TLS는 등급에 따름. Synergy 1 Basic과 Synergy 3 Lite에는 없음[^sfeatures] | Synergy 3과 Synergy 4 Dragon은 자동 탐색, Synergy 1은 IP 주소[^sfeatures] | Synergy 1 v1.22.5, Synergy 3 v3.9.1, Synergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | 무료. OpenSSL 예외가 있는 GPL-2.0[^dreadme] | Windows, macOS, Linux, FreeBSD[^dreadme] | 확인하지 않음 | 클립보드 공유[^dreadme]. 파일: 확인하지 않음 | TLS, 기본으로 켜져 있음[^dreadme] | 클라이언트에 서버의 주소를 입력[^dconfig]. 자동 탐색 없음[^dforks] | v1.27.0, 2026-10-01[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | 무료. OpenSSL 예외가 있는 GNU GPL 버전 2[^illicense] | Windows 10과 11, macOS 10.12 이상, Linux, FreeBSD, OpenBSD[^ilreadme] | 확인하지 않음 | 클립보드 공유. Wayland의 Linux에서는 안 됨[^ilreadme] | 확인하지 않음 | 화면을 격자로 드래그. 클라이언트에 서버의 주소 입력[^ilreadme] | 저장소가 2026년 7월 26일에 보관됨[^ilreadme]. v3.0.3, 2025-06-13[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | 무료. OpenSSL 예외가 있는 GNU GPL 버전 2[^blicense] | Windows 7, 8, 8.1, 10, 11, macOS, Linux, FreeBSD, OpenBSD. Wayland 없음[^breadme] | 확인하지 않음 | 클립보드 공유[^breadme] | v2.4.0부터 명령줄에서 기본값[^b240] | 화면을 격자로 드래그. 클라이언트에 서버의 주소 입력[^breadme] | v2.4.0의 노트에 따르면 더 이상 유지 관리되지 않음[^b240]. v2.4.0, 2021-11-01[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | 무료. GNU GPL 버전 3[^lmlicense] | Linux(GNOME, KDE Plasma, wlroots 기반 컴포지터), Windows, macOS. X11은 받는 쪽만[^lmreadme] | 계정: 확인하지 않음 | 클립보드는 아직 지원하지 않음[^lmreadme] | 모든 트래픽, DTLS로[^lmreadme] | 호스트 이름 입력, 지문 승인[^lmreadme] | v0.12.0, 2026-12-24[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | 무료이며 Microsoft PowerToys의 일부[^pt]. MIT 라이선스[^ptlicense] | Windows 11, 또는 Windows 10 버전 2004 이상. 요구 사항에는 Windows만 나열됨[^ptinstall] | 계정: 확인하지 않음. 최대 4대[^mwb] | 클립보드. 한 번에 파일 하나, 100 MB까지[^mwb] | 확인하지 않음 | PC 이름과 보안 키를 직접 입력[^mwb] | PowerToys v0.103.3551, 2026-12-22[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | 가격: 확인하지 않음. Flow 호환 Logitech 마우스 필요[^flow] | Windows 10 이상, macOS 14 이상[^flow]. Linux 없음[^lplus] | Flow 지원 Logitech 마우스[^flow]. 최대 3대[^lplus] | 복사와 붙여넣기로 텍스트, 이미지, 파일[^flow] | 이전 Logitech Options 소프트웨어에 관한 문서에 따르면 암호화됨[^lold]. Logi Options+: 확인하지 않음 | 같은 문서에 따르면 같은 마우스와 페어링된 PC가 자동으로 찾아짐[^lold] | 버전: 확인하지 않음. 지원 문서는 2026-11-26에 수정됨[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | macOS와 iPadOS의 일부. 지원 페이지는 가격을 언급하지 않음[^uc] | macOS Monterey 12.4 이상, iPadOS 15.4 이상. Mac과 iPad만[^uc] | 모든 기기에 같은 Apple 계정. 최대 3대[^uc] | 콘텐츠 복사. 기기 사이의 드래그 앤 드롭[^uc] | 확인하지 않음 | 포인터를 화면 가장자리 너머로 밂[^uc] | 시스템 기능. 지원 페이지는 자체 버전 번호를 주지 않음[^uc] |
| [ShareMouse](/compare/sharemouse/) | 개인용 Free 에디션[^smhome]. 유료 에디션 Standard와 Professional[^smshop], 가격: 확인하지 않음 | Windows 10/11, macOS 14-15, 26-27[^smdl]. Linux 없음[^smfaq] | 계정: 확인하지 않음. 2대, Professional은 최대 9대[^smshop] | 유료 에디션: 서식 있는 텍스트, 비트맵, 파일, 폴더[^smfeatures]. Free 에디션: 없음[^smshop] | 암호를 설정하면 AES 128[^smnet]. 유료 에디션만[^smshop] | 로컬 네트워크의 다른 설치가 자동으로 추가됨[^smnet] | 7.0.33, 2026년 12월 15일 릴리스[^smdl] |

가격은 미국의 네트워크에서 읽은 것이며 다른 지역에서는 다를 수 있습니다. Synergy는 등급이 있는 세 제품으로[^sfeatures], ShareMouse는 세 에디션으로[^smshop] 나뉘므로 한 칸에 모든 경우를 담을 수 없습니다. 연결된 페이지가 설명마다 제품, 등급, 에디션을 밝힙니다.

## 누구에게 어느 것이 맞는가

- **Mac과 iPad만 있고, Apple 계정이 하나이며, 기기가 세 대 이하일 때:** Universal Control. macOS와 iPadOS의 일부이며 iPad를 지원합니다[^uc].
- **Windows PC만 있고 네 대 이하일 때:** Mouse Without Borders. Microsoft PowerToys의 일부입니다[^mwb].
- **Windows와 macOS에서 Flow 지원 Logitech 마우스와 키보드를 쓸 때:** Logitech Flow. Logi Options+ 앱의 기능입니다[^flow].
- **고객 지원이 있는 회사, 또는 우선 지원과 여러 PC 설치 지원이 있는 비즈니스 라이선스를 원할 때:** Synergy[^sdeskflow].
- **FreeBSD와 Intel Mac을 포함한 많은 시스템에서 무료 오픈 소스를 원하거나, 이미 관련 프로그램을 실행하는 PC가 있을 때:** Deskflow. Input Leap, Barrier, Synergy 1과 네트워크 호환이 됩니다[^dreadme].
- **배포판의 패키지로 Linux를 쓰고 공유 클립보드가 필요 없을 때:** Lan Mouse[^lmreadme].
- **Windows와 macOS에서 클립보드에 서식 있는 텍스트와 사진을 담고 싶고 유료 에디션도 괜찮을 때:** ShareMouse[^smfeatures].
- **Input Leap이나 Barrier가 이미 설치되어 있고 필요한 것을 해 줄 때:** 계속 써도 되지만 먼저 Input Leap의 보관 안내[^ilreadme]와 Barrier의 유지 관리 안내[^b240]를 읽어 보세요.
- **Mac, Windows PC, Wayland Linux 데스크톱을 함께 쓰며, 무료이고, 항상 켜진 암호화가 있고, 주소를 입력하고 싶지 않을 때:** RoamKey.

![RoamKey: 메인 PC 창. 가운데에 Mac이 있고, 그 주위에 연결된 PC 네 대가 있습니다. Windows가 두 대, Linux가 한 대, 또 다른 Mac이 한 대입니다](/media/window-cross.en.webp)

## RoamKey가 맞지 않는 경우

RoamKey가 모든 책상에 맞는 것은 아니며, 설치하기 전에 아는 편이 낫습니다.

- 휴대폰이나 태블릿용 버전은 없습니다.
- 이미지와 서식 있는 텍스트는 동기화되지 않으며, 클립보드는 일반 텍스트와 파일을 전달합니다.
- X11에서 Linux PC는 제어받을 수는 있지만 메인 PC가 될 수는 없습니다.
- 아직 Linux 패키지도 Intel Mac용 설치 파일도 없습니다. 둘 다 소스에서 빌드합니다.
- Linux에서는 파일 복사를 아직 지원하지 않으며, Windows에서는 새 기능이라 더 많은 테스트가 필요합니다.
- RoamKey는 스스로 업데이트하지 않습니다.

전체 목록은 [OS 지원](/docs/os-support/)에 있습니다. 개념 자체가 낯설다면 [소프트웨어 KVM이란 무엇인가요?](/guides/what-is-a-software-kvm/)부터 시작하세요. RoamKey를 써 보려면 [다운로드 페이지](/download/)로 가세요.

[^rk]: RoamKey 0.19.2 README, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>. 릴리스 날짜는 릴리스 페이지에 있습니다, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>.
[^spurchase]: Synergy 웹사이트, 구매 페이지, <https://symless.com/synergy/purchase>.
[^sfeatures]: Synergy 웹사이트, 제품과 등급별 기능, <https://symless.com/synergy/features>.
[^sdownload]: Synergy 웹사이트, 다운로드 페이지, <https://symless.com/synergy/download>.
[^sdeskflow]: Synergy 웹사이트, Synergy와 Deskflow에 관한 페이지, <https://symless.com/synergy/deskflow>.
[^dreadme]: Deskflow 저장소, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Deskflow 저장소, 설정 문서, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^dforks]: Deskflow 위키, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dlatest]: GitHub 인터페이스, Deskflow의 최신 릴리스, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^ilreadme]: Input Leap 저장소, README와 보관 안내, <https://github.com/input-leap/input-leap>.
[^illicense]: Input Leap 저장소, 라이선스 파일, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^illatest]: GitHub 인터페이스, Input Leap의 최신 릴리스, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^breadme]: Barrier 저장소, README, <https://github.com/debauchee/barrier>.
[^blicense]: Barrier 저장소, 라이선스 파일, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, v2.4.0 릴리스 노트, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: GitHub 인터페이스, Barrier의 최신 릴리스, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^lmreadme]: Lan Mouse 저장소, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Lan Mouse 저장소, 라이선스 파일, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmlatest]: GitHub 인터페이스, Lan Mouse의 최신 릴리스, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, PowerToys 설치, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: PowerToys 저장소, 라이선스 파일, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: GitHub 인터페이스, PowerToys의 최신 릴리스, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^flow]: Logitech, Flow 제품 페이지, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, Logi Options+에 관한 문서, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, 이전 Logitech Options 소프트웨어에 관한 문서 "Logitech Flow", <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>.
[^lplusapi]: Logitech Support, 고객센터 인터페이스를 통한 Logi Options+ 문서, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
[^uc]: Apple 지원, Universal Control에 관한 문서 102459, <https://support.apple.com/en-us/102459>.
[^smhome]: ShareMouse 웹사이트, 홈 페이지, <https://www.sharemouse.com/>.
[^smshop]: ShareMouse 웹사이트, 에디션 표가 있는 상점 페이지, <https://www.sharemouse.com/shop/>.
[^smdl]: ShareMouse 웹사이트, 다운로드 페이지, <https://www.sharemouse.com/download/>.
[^smfaq]: ShareMouse 웹사이트, 자주 묻는 질문, <https://www.sharemouse.com/faq/>.
[^smfeatures]: ShareMouse 웹사이트, 기능, <https://www.sharemouse.com/features/>.
[^smnet]: ShareMouse 문서, 네트워크 설정, <https://www.sharemouse.com/doc/settings/network/>.
