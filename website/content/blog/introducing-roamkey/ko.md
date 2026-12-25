---
title: "RoamKey를 소개합니다: 키보드와 마우스 하나로 모든 PC를"
description: RoamKey가 하는 일, 유래, 지금 들어 있는 기능, 아직 없는 기능을 설명합니다. 첫 공개 릴리스 0.19.0은 2026년 12월에 나왔습니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 이 글의 제목과 RoamKey 로고
topic: t007
related: [changelog/0-19-0, docs/getting-started, compare/software-kvm-overview]
---

RoamKey 0.19.0은 2026년 12월 22일에 릴리스되었습니다. 첫 공개 릴리스입니다. 이 글은 RoamKey가 무엇인지, 어디서 왔는지, 무엇이 들어 있는지, 아직 무엇이 없는지를 설명합니다. 아래 목록은 계속 최신으로 유지합니다. 첫 릴리스만이 아니라 지금의 RoamKey를 설명합니다.

## RoamKey란

RoamKey는 소프트웨어 KVM입니다. 책상 위의 PC들이 로컬 네트워크로 키보드와 마우스 하나를 함께 쓰게 해 줍니다. 한 화면의 가장자리 너머로 포인터를 밀면 다음 PC에서 이어집니다. 키보드가 따라가고 클립보드 텍스트와 파일도 따라갑니다.

한 책상에서 Mac과 Windows PC처럼 두 대 이상의 PC로 일하는 사람을 위한 것입니다. 용어가 낯설다면 [소프트웨어 KVM이란 무엇인가요?](/guides/what-is-a-software-kvm/)를 읽어 보세요.

![포인터가 가운데 Mac을 떠나 오른쪽의 Windows PC로 들어가고 그곳에서 텍스트가 입력된 뒤, 이어서 왼쪽의 MacBook까지 이동하는 모습. 모두 키보드와 마우스 하나로 합니다](/media/hero.en.webp)

## 무료이며 전부 포함

RoamKey는 GNU General Public License 버전 3 이상(GPL-3.0-or-later)의 무료 소프트웨어입니다. 에디션은 하나입니다. 유료 등급도, PC 수 제한도, 계정도, 라이선스 키도 없습니다. 암호화, 클립보드 동기화, 파일 복사가 모두 들어 있습니다.

## 유래

RoamKey는 Jon Kinney와 기여자들의 [Mousehop](https://github.com/jondkinney/mousehop)을 수정한 버전이며, Mousehop은 Ferdinand Schober와 기여자들의 [lan-mouse](https://github.com/feschber/lan-mouse)를 포크한 프로젝트입니다. 이분들의 작업 덕분에 RoamKey가 존재합니다. 2026년 12월부터 수정되었으며 커밋 기록에는 원래의 모든 커밋과 작성자가 남아 있습니다. RoamKey는 두 프로젝트와 제휴하거나 보증을 받은 관계가 아니며, 두 프로젝트에 연결할 수 없습니다.

이전에 Mousehop을 사용하셨다면 RoamKey는 처음 시작할 때 설정과 인증서를 복사하므로 기존 연결이 그대로 동작합니다.

## RoamKey의 내용

- **주소 없는 설정.** 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭하세요. 로컬 네트워크에서 다른 PC를 찾아내며, 아는 PC를 하나씩 배치로 드래그하면 됩니다. [시작하기](/docs/getting-started/)를 참고하세요.
- **책상과 같은 배치.** 모든 PC는 캔버스의 타일입니다. 타일을 어느 쪽으로든, 또는 다른 두 타일 사이로 드래그하세요. 포인터는 여러 PC를 연달아 건너갈 수 있습니다. 각 타일에는 그 PC의 실제 바탕화면이 표시됩니다.
- **바꿀 수 있는 메인 PC.** 다른 PC에서 **대신 이 PC를 메인 PC로 설정**을 클릭하면 같은 배치로 그 PC가 넘겨받습니다.
- **클립보드 텍스트.** 한 PC에서 복사해 다른 PC에 붙여넣으며, 한 번에 100 MiB까지의 일반 텍스트입니다. 긴 텍스트 복사는 새 기능이며 지금까지는 macOS에서만 테스트되었습니다.
- **macOS와 Windows의 파일.** 파일이나 폴더를 복사하고 넘어가서 붙여넣으세요. 붙여넣을 때 전송됩니다. Mac은 파일을 백그라운드에서 받고, 작은 창에 진행 상황이 표시됩니다.
- **암호화.** 키보드와 마우스 입력은 DTLS로, 파일은 TLS로 전송됩니다. [기본으로 켜진 암호화](/blog/encryption-by-default/)를 참고하세요.
- **18개 언어.** 인터페이스 전체가 해당됩니다. [18개 언어로 만나는 RoamKey](/blog/eighteen-languages/)를 참고하세요.
- **서명된 설치 파일.** Apple 실리콘의 macOS 15 이상과 64비트 Windows 10 이상용입니다. macOS 앱은 Apple의 공증을 받았습니다. Linux에서는 RoamKey를 소스에서 빌드합니다.

![‘이 PC를 메인 PC로 설정’을 클릭한 다음 PC 두 대의 카드를 배치로 드래그하면, 두 PC가 연결된 타일이 되는 화면](/media/setup.en.webp)

0.19.0에서 바뀐 점은 [변경 내역 페이지](/changelog/0-19-0/)에 있습니다.

## 아직 없는 것

- **Linux 패키지.** Linux 패키지와 Intel Mac용 설치 파일은 없습니다. 둘 다 소스에서 빌드합니다.
- **Linux의 파일.** 파일 복사와 드래그는 Linux에서 아직 지원하지 않으며, Windows와의 파일 복사는 새 기능이라 더 많은 테스트가 필요합니다.
- **X11의 Linux 메인 PC.** X11에서 Linux PC는 제어받을 수는 있지만 다른 PC를 제어할 수는 없습니다. 여러 PC 배치는 Linux에서 테스트되지 않았습니다.
- **클립보드의 일반 텍스트 이상.** 이미지와 서식 있는 텍스트는 동기화되지 않습니다.
- **자동 업데이트.** RoamKey는 스스로 업데이트하지 않습니다. 새 버전은 직접 설치합니다.
- **휴대폰과 태블릿.** 휴대폰이나 태블릿용 버전은 없습니다.
- **로컬 네트워크 밖에서의 사용.** RoamKey는 로컬 네트워크에서만 동작합니다.

알려진 문제가 하나 있습니다. Windows에서 `roamkey cli`로 보낸 명령이 유실될 수 있습니다.

## 써 보기

[RoamKey를 다운로드](/download/)해 PC 두 대에 설치하고 포인터를 넘겨 보세요. 신뢰할 수 있는 네트워크에서만 사용하고, 아는 PC만 추가하세요. 무언가 동작하지 않으면 [GitHub에서 이슈를 열어](https://github.com/xanto-ai/roamkey/issues) 주세요. 지금은 Windows와 Linux 데스크톱에서 온 보고가 가장 도움이 됩니다.
