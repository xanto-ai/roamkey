---
title: RoamKey 0.19.5
description: 디스플레이 서비스가 다시 시작된 뒤에도 Mac을 제어하고, 보이지 않는 가상 화면 대신 실제 디스플레이에 포인터를 둡니다.
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: RoamKey 0.19.5라는 글자와 RoamKey 로고
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

RoamKey 0.19.5는 2026년 12월 30일에 출시되었습니다. 제어 중인 Mac에 들어갈 수 없게 하거나 보이지 않는 디스플레이로 포인터를 보낼 수 있던 macOS 문제 2가지를 수정했습니다. 이전 공개 버전은 0.19.2였습니다.

![제어되는 Mac 창에서 Studio Mac이 MacBook에 연결되어 있고 Disconnect와 Make This the Host Instead 버튼이 보임](/media/window-member.en.webp)

## 디스플레이 서비스가 다시 시작된 뒤에도 Mac 제어

Mac 화면이 검게 변하고 Mac을 다시 시작하지 않았는데 macOS가 암호를 요구하면, RoamKey가 계속 실행되면서도 그 Mac의 디스플레이와 제대로 연결되지 않을 수 있었습니다. 그러면 포인터가 Mac으로 들어가지 않았고, RoamKey를 종료하거나 새 버전을 설치해도 남은 백그라운드 프로세스가 교체되지 않았습니다.

0.19.5에서는 백그라운드 프로세스가 자신을 시작한 앱과 함께 종료되고, RoamKey가 시작될 때 남은 프로세스를 교체합니다. 포인터를 이동할 Mac에 이 버전을 설치하세요. 특히 그 Mac에서 이 문제가 나타났다면 꼭 설치해야 합니다.

## 포인터를 보이는 디스플레이에 유지

일부 원격 제어 프로그램은 모니터 옆에 가상 디스플레이를 추가합니다. 예전 RoamKey는 클릭은 되지만 아무것도 보이지 않는 그곳으로 포인터를 보낼 수 있었습니다. RoamKey 0.19.5는 실제 디스플레이와 AirPlay 디스플레이만 사용합니다. 모니터가 없는 Mac은 가상 디스플레이를 계속 사용하므로 제어할 수 있습니다.

## 모든 컴퓨터 업그레이드

모든 컴퓨터에 0.19.5를 설치해 같은 버전으로 실행하세요. 이번 릴리스에서 Windows 동작은 바뀌지 않았지만, 모든 컴퓨터를 같은 버전으로 유지하면 호스트와 제어되는 컴퓨터의 차이를 피할 수 있습니다.

macOS 설치 프로그램은 Apple 공증을 받았습니다. Windows 설치 프로그램, 본 프로그램과 제거 프로그램은 서명되고 타임스탬프가 기록됩니다. [다운로드 페이지](/download/)에서 설치 프로그램을 받거나 [GitHub 릴리스](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]를 확인하세요. 이전 버전에 덮어 설치해도 설정과 연결은 유지됩니다.

[^release]: RoamKey 0.19.5 릴리스 노트와 배포 파일, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>。
