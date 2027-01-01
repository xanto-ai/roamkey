---
title: Mac과 Windows PC에서 키보드와 마우스 하나를 함께 쓰는 방법
description: 다운로드부터 처음 화면을 넘기까지 단계별로 설명합니다. Mac과 Windows PC에 RoamKey를 설치하고, 메인 PC를 고르고, 다른 PC를 드래그해 넣은 다음 넘어가 보세요.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: 이 가이드의 제목과 RoamKey 로고
topic: t003
product: 0.19.5
related: [docs/getting-started, guides/computers-cannot-connect, guides/copy-and-paste-between-computers]
---

두 PC에 RoamKey를 설치하고 둘 다에서 엽니다. 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 클릭하세요. 다른 PC가 나타나면 배치로 드래그합니다. 그런 다음 포인터를 화면 가장자리 너머로 밀면 다른 PC에서 이어지고 키보드도 따라갑니다. RoamKey는 무료입니다.

![포인터가 Mac에서 Windows PC로 넘어가고, 같은 키보드로 그곳에 텍스트를 입력한 다음 포인터가 다시 돌아옵니다](/media/mac-windows.webp)

## 준비물

- Apple 실리콘과 macOS 15 이상이 설치된 Mac. Intel Mac에서는 RoamKey를 소스에서 빌드해야 합니다. [소스에서 빌드하기](/docs/building-from-source/)를 참고하세요.
- 64비트 Windows 10 이상이 설치된 PC.
- 유선이든 Wi-Fi든 같은 로컬 네트워크에 있는 두 PC. 신뢰할 수 있는 네트워크를 사용하세요.
- PC마다 하나씩의 화면. RoamKey는 키보드와 마우스를 공유하며 화면은 공유하지 않습니다.
- 두 PC에서 같은 버전의 RoamKey.

## 1단계: Mac에 RoamKey 설치

1. [다운로드 페이지](/download/)에서 `.dmg` 파일을 받습니다.
2. 파일을 열고 RoamKey를 Applications로 드래그합니다.
3. RoamKey를 시작합니다. 앱은 Developer ID로 서명되어 있고 Apple의 공증을 받았습니다.
4. **RoamKey 준비하기** 창에 손쉬운 사용과 입력 모니터링 두 가지 권한이 나열되고, 각각 **설정 열기** 버튼이 있습니다. 시스템 설정에서 허용하세요. 허용되면 RoamKey가 스스로 재시작합니다. RoamKey가 작동하려면 손쉬운 사용만으로 충분합니다.

![Mac의 ‘RoamKey 준비하기’ 창. RoamKey가 요청하는 두 가지 권한인 ‘손쉬운 사용’과 ‘입력 모니터링’이 모두 아직 허용되지 않았습니다](/media/window-permissions.en.webp)

RoamKey는 메뉴 막대에서 실행되며 Dock 아이콘이 없습니다. 메뉴 막대 항목으로 창을 여세요.

## 2단계: Windows PC에 RoamKey 설치

1. [다운로드 페이지](/download/)에서 `-setup.exe` 파일을 받아 실행합니다. 현재 사용자용으로 설치되며 관리자 권한이 필요하지 않습니다.
2. 설치 마지막 페이지에서 또는 시작 메뉴에서 RoamKey를 시작합니다.
3. 처음 시작하면 RoamKey가 Windows 방화벽에 규칙을 추가할 수 있도록 관리자 확인을 한 번 요청합니다. 확인하세요. 규칙이 없으면 두 PC가 서로 닿지 못할 수 있습니다.

창을 닫아도 RoamKey는 종료되지 않으며 알림 영역에 남아 있습니다. Windows 11은 새 아이콘을 작은 화살표 뒤의 오버플로 영역에 넣습니다. RoamKey 아이콘을 작업 표시줄로 드래그할 수 있습니다.

## 3단계: 메인 PC 고르기

이제 두 PC에 같은 작은 창이 표시됩니다. PC의 이름, 로컬 네트워크에서의 주소, **이 PC를 메인 PC로 설정** 버튼이 있습니다.

메인 PC는 키보드와 마우스가 있는 PC입니다. Mac이든 Windows PC든 메인 PC가 될 수 있습니다. 그 PC에서 **이 PC를 메인 PC로 설정**을 클릭하세요. 창이 커지고 주변 PC를 찾기 시작합니다.

## 4단계: 다른 PC 드래그해 넣기

다른 PC는 메인 PC 창의 **추가를 기다리는 PC** 아래에 카드로 나타납니다. 주소를 입력할 필요는 없습니다. 카드를 그 위의 배치로 드래그해, 책상에서 그 PC가 있는 쪽과 같은 메인 PC 옆자리에 놓으세요. 메인 PC가 그 PC에 연결하고 그 자리에 타일을 놓습니다. 이후에는 스스로 연결되며 다시 묻지 않습니다.

![‘이 PC를 메인 PC로 설정’을 클릭한 다음 PC 두 대의 카드를 배치로 드래그하면, 두 PC가 연결된 타일이 되는 화면](/media/setup.en.webp)

아는 PC만 추가하세요. 추가한 PC는 사용자의 키보드와 마우스 입력을 받으며 메인 PC와 클립보드와 파일을 공유합니다.

## 5단계: 놓인 쪽 확인하기

타일이 다른 PC가 실제로 있는 쪽에 있지 않으면 메인 PC 타일의 올바른 쪽으로 드래그했다가 놓으세요. 점선 테두리가 놓일 위치를 보여 줍니다. 변경은 바로 적용되고 저장됩니다.

![캔버스에서 PC의 타일을 다른 쪽으로 드래그하는 모습. 점선 테두리가 놓일 위치를 보여 줍니다](/media/arrange.en.webp)

## 6단계: 넘어가기

두 타일이 맞닿은 화면 가장자리 너머로 포인터를 미세요. 포인터가 다른 PC에서 이어지고, 이제 입력하는 내용은 그곳으로 갑니다. 같은 가장자리 너머로 되밀면 돌아옵니다.

포인터가 다른 PC에 계속 남아 있으면 해제 단축키를 누르세요. 기본값은 Ctrl + Shift + Alt + Super이며, 키보드와 마우스를 메인 PC로 되돌립니다.

## Mac과 Windows에서 알아 둘 것

- **Command와 Control.** Mac이 메인 PC라면 Windows PC에 대해 **Command를 Control로 사용**을 켤 수 있습니다. 그러면 Command+C, V, A, Z가 Windows에 Ctrl+C, V, A, Z로 전달됩니다. Control 키는 계속 Control로 동작합니다. 스위치는 Windows PC의 타일에서 메뉴를 열고 **세부 사항…**을 선택하면 찾을 수 있습니다. 기본값은 꺼짐입니다.
- **Windows에서 보이지 않는 포인터.** Windows PC에 실제 마우스가 연결되어 있지 않으면 다른 PC가 제어하는 동안 그 PC에서 포인터가 보이지 않습니다. 알려진 문제입니다.
- **복사하고 붙여넣기.** 한 PC에서 복사한 텍스트를 다른 PC에 붙여넣을 수 있으며, 한 번에 100 MiB까지입니다. 긴 텍스트 복사는 새 기능이며 Windows에서는 아직 테스트되지 않았습니다. [PC 사이에서 복사하고 붙여넣기](/guides/copy-and-paste-between-computers/)를 참고하세요.
- **파일.** Finder에서 파일을 복사해 파일 탐색기에서 Ctrl+V로 붙여넣거나, 반대로 Command+V로 붙여넣을 수 있습니다. Mac은 파일을 백그라운드에서 받으므로 다른 일을 계속할 수 있습니다. Windows와의 파일 복사는 새 기능이라 더 많은 테스트가 필요합니다. [파일 복사](/docs/copying-files/)를 참고하세요.

## 다른 PC가 나타나지 않을 때

메인 PC에서 **찾기**를 클릭하세요. 아무것도 찾지 못하면 [PC가 서로 찾지 못하거나 연결되지 않을 때](/guides/computers-cannot-connect/)를 차례로 확인하세요.

## PC가 두 대보다 많을 때

세 번째, 네 번째 PC에도 같은 단계가 적용됩니다. [PC 세 대 이상](/guides/three-or-more-computers/)을 참고하세요.
