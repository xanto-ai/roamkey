---
title: PC 사이의 클립보드 동기화가 작동하는 방식
description: RoamKey 클립보드 동기화가 보내는 내용, 방향별·PC별 스위치, 암호 관리자를 제외하는 방법, 제한 사항을 설명합니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 클립보드 동기화를 다룬 이 페이지의 제목과 어두운 배경 위의 RoamKey 로고
product: 0.19.2
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

한 PC에서 텍스트를 복사해 다른 PC에 붙여넣으세요. RoamKey는 연결된 PC 사이에서 클립보드를 양방향으로 동기화합니다. 한 번에 복사하는 일반 텍스트는 100 MiB까지이며, macOS와 Windows에서는 파일과 폴더도 됩니다. 새 연결에서는 켜져 있고, 방향은 PC 쌍마다 따로 끌 수 있습니다.

![Mac에서 복사한 텍스트를 Windows PC의 창에 붙여넣는 모습](/media/clipboard.en.webp)

## 동기화되는 내용

- macOS, Windows, Linux의 **텍스트**. 복사하는 즉시 전송됩니다.
- macOS와 Windows의 **파일과 폴더**. 붙여넣을 때만 전송됩니다. [파일 복사와 드래그](/docs/copying-files/)를 참고하세요.

클립보드 텍스트는 배치에서 메인 PC 옆에 있지 않은 PC에도 전달됩니다. 아직 추가를 기다리는 PC는 아무것도 받지 못합니다. [PC 추가하기](/docs/adding-a-computer/)를 참고하세요.

## 방향마다 스위치 하나

방향마다 따로 제어되며, 그 방향으로 클립보드 텍스트가 흐르려면 양쪽 모두 허용해야 합니다.

| 방향 | `config.toml`의 키 | 위치 | 설정 창 |
| --- | --- | --- | --- |
| 보내기 | `clipboard_send` | 각 `[[clients]]` 항목 | **상대 PC와 클립보드 공유** |
| 받기 | `clipboard_receive` | 각 `[authorized_fingerprints]` 항목 | **상대 PC의 클립보드 받기** |

`clipboard_send`가 켜져 있으면 이 PC에서 복사한 내용이 그 상대 PC로 갑니다. `clipboard_receive`가 켜져 있으면 그 상대 PC의 클립보드 텍스트가 이 PC의 클립보드에 적용됩니다.

![클립보드는 방향마다 전용 스위치가 있어서, 하나를 끄면 그 방향으로는 복사한 내용이 전달되지 않고 반대 방향으로는 계속 전달됩니다](/media/clipboard-direction.webp)

파일에는 같은 두 위치에 별도의 스위치 한 쌍, `file_send`와 `file_receive`가 있습니다. 텍스트는 `clipboard_*` 키로, 파일은 `file_*` 키로 판단하므로 파일을 꺼도 텍스트 동기화는 계속 동작하고 그 반대도 마찬가지입니다. 각 방향마다 양쪽을 모두 확인합니다.

직접 작성한 `config.toml`에서 클립보드 키가 없으면 꺼진 것으로 간주하고, 파일 키가 없으면 클립보드 키를 따릅니다. 새 연결의 기본값은 [공유 기본값](/docs/configuration/#sharing-defaults)에 있습니다.

## 제어받는 PC의 클립보드

제어받기만 하는 PC에는 자신을 제어하는 PC에 대한 `[[clients]]` 항목이 없습니다. 그래도 클립보드를 보낼 수 있습니다. 복사한 내용은 제어하는 PC에서 이미 들어와 있는 연결을 통해 되돌아갑니다. 그래서 가운데에 있는 PC 한 대가 나머지를 움직일 수 있으며, 모든 PC를 서로의 클라이언트로 설정할 필요가 없습니다. 양쪽이 모두 허용해야 합니다.

- **제어받는 PC**: 제어하는 PC의 `[authorized_fingerprints]` 항목에 `clipboard_send = true`(설정 창에서는 **상대 PC로 클립보드 되돌려 보내기**).
- **제어하는 PC**: 그 PC의 `[[clients]]` 항목에 `clipboard_receive = true`(설정 창에서는 **상대 PC의 클립보드 받기**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

제어하는 PC는 텍스트를 적용하고 다른 클립보드 상대에게도 전달하므로 모든 PC가 같은 클립보드를 갖게 됩니다. 제어받는 PC에서 복사한 내용은 제어하는 PC가 연결되어 있는 동안에만 전송됩니다. 연결이 끊긴 동안 복사한 내용은 대기열에 쌓이지 않습니다.

## 앱을 클립보드에서 제외하기

제외 목록은 클립보드 내용을 절대 전송하면 안 되는 앱을 지정합니다. 암호 관리자, 민감한 편집기, Apple 메시지가 그 예입니다. RoamKey는 복사하는 순간 가장 앞에 있는 앱을 확인합니다.

설정 창에서 **클립보드 개인정보 보호 → 관리**를 여세요. 이 PC에서 지금 실행 중인 앱을 이름과 아이콘으로 검색해 고를 수 있는 선택기와, 현재 제외된 앱의 목록이 있으며, 각 앱은 한 번의 클릭으로 제거할 수 있습니다.

![‘클립보드 개인정보 보호’ 창. 공유하지 않는 앱이 두 개 있고, 하나를 더 추가하는 선택 항목이 있습니다](/media/window-clipboard-privacy.en.webp)

`config.toml`에서는 이 목록이 `clipboard_suppress_apps`이며, 시스템마다 슬롯이 하나씩 있습니다.

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

각 PC는 자신의 시스템 슬롯만 읽고 쓰며 다른 슬롯은 건드리지 않습니다. 그래서 설정 파일 하나를 예를 들어 dotfiles 저장소를 통해 여러 PC에서 사용해도, 한 PC가 자신의 식별자를 엉뚱한 슬롯에 쓰는 일이 없습니다.

## macOS의 자동 제외

macOS의 RoamKey는 사용자의 목록 외에도 [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/) 유형이 붙은 클립보드 내용을 제외합니다. 이것은 1Password, Bitwarden, KeePassXC와 대부분의 최신 암호 관리자가 쓰는 커뮤니티 규약이므로, 목록에 항목이 없어도 그 앱들이 복사한 내용은 제외됩니다.

## 세 대 이상의 PC

RoamKey가 보내는 모든 복사에는 그 내용이 온 PC의 인증서 지문이 붙어 있습니다. RoamKey는 각 복사의 출처와 내용을 1초 동안 기억하고 같은 것을 다시 전달하지 않습니다. 그래서 PC가 세 대 이상이어도 복사한 내용이 출발한 곳으로 되돌아오지 않습니다. A에서 B를 거쳐 C로 간 내용은 A로 돌아오지 않습니다.

## 긴 텍스트

긴 텍스트 복사는 새 기능입니다. 지금까지는 macOS에서만 테스트되었고 Windows나 Linux에서는 아직 테스트되지 않았습니다.

짧은 텍스트는 복사했다는 알림과 함께 전송됩니다. 몇 킬로바이트보다 긴 텍스트는 파일에 쓰는 것과 같은 암호화된 TCP 연결로 상대 PC가 바로 가져옵니다. 다음 조건에서 동작합니다.

- **두 PC 모두 긴 텍스트를 지원하는 버전이어야 합니다.** 이전 버전을 쓰는 PC도 짧은 텍스트는 받습니다.
- **TCP 포트에 닿을 수 있어야 합니다.** 입력용 UDP 포트와 같은 번호이며 기본값은 `4252`입니다. [방화벽과 포트](/docs/command-line/#firewall-and-ports)를 참고하세요.
- **클립보드 스위치만 적용됩니다.** 긴 텍스트는 파일용 스위치가 아니라 `clipboard_send`와 `clipboard_receive`를 따릅니다.

텍스트가 한도를 넘었을 때, 연결된 PC의 버전이 너무 오래되어 긴 텍스트를 받을 수 없을 때, 긴 텍스트가 도착하지 않았을 때 알림이 알려 줍니다. 느린 전송이 진행되는 동안에는 텍스트를 받고 있다는 알림이 하나 표시되고, 이어서 이제 붙여넣을 수 있다는 알림이 표시됩니다. Windows와 Linux에서 이 알림이 표시되려면 RoamKey 창 프로세스가 실행 중이어야 합니다. 백그라운드 서비스만 실행 중이면 표시되지 않으며, 로그에는 알림이 표시되지 않았다는 사실만 알림 내용 없이 남습니다.

Linux에서는 긴 텍스트에 몇 가지 제한이 더 있습니다.

- 클립보드에 긴 텍스트가 있는 동안 클립보드 전체를 1초에 두 번 읽습니다. Linux에는 변경을 가볍게 알아챌 방법이 없기 때문입니다.
- 같은 긴 텍스트를 다시 복사해도 다시 전송되지 않습니다. 중간에 다른 것을 복사하세요.
- 제외 목록은 텍스트를 읽은 뒤에 확인하므로, 목록에 있는 앱에서 긴 텍스트를 복사한 직후에 다른 앱으로 전환하지 마세요.
- X11에서는 일부 프로그램이 아주 긴 텍스트를 붙여넣지 못할 수 있습니다. X 서버의 최대 요청 크기가 기준이며, 보통 16 MiB 정도입니다.

## 제한 사항

- **텍스트와 파일만 지원하며**, 파일은 macOS와 Windows에서만 됩니다. 이미지와 서식 있는 텍스트(RTF, HTML)는 동기화되지 않으며, 여러 형식을 한꺼번에 담은 클립보드도 마찬가지입니다.
- **한 번에 100 MiB까지의 텍스트.** 더 긴 텍스트는 전송되지 않으며 알림으로 알려 줍니다. 복사한 PC의 클립보드에는 영향이 없습니다.
- **UTF-8만 지원합니다.** 잘못된 바이트 시퀀스는 거부됩니다.
- **아주 빠른 연속 복사는 한 번으로 취급될 수 있습니다.** macOS에는 클립보드 변경을 알리는 기본 이벤트가 없어서 RoamKey는 일정한 간격으로 클립보드를 확인해 변경을 알아챕니다. 한 번의 확인 안에서 아주 빠르게 연달아 한 복사는 합쳐질 수 있습니다.
- **이전 버전의 연결.** 새 PC에 대해 아직 묻지 않던 버전에서 메인 PC가 자동으로 만든 연결은 포인터가 그 PC로 한 번 이동하기 전까지 클립보드 텍스트를 받지 못합니다. [RoamKey가 연결을 암호화하는 방법](/docs/encryption/#connections-from-earlier-versions)을 참고하세요.
