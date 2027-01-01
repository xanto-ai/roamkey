---
title: "RoamKey 설정 파일: config.toml 설명"
description: config.toml의 위치, 복사해서 쓸 수 있는 예시, 공유 스위치 네 개, Command를 Control로 사용, 보조 키로 이동, 연결 주소를 설명합니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 설정 파일을 다룬 이 페이지의 제목과 어두운 배경 위의 RoamKey 로고
product: 0.19.5
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKey는 시작할 때 `$XDG_CONFIG_HOME/roamkey/config.toml` 파일을 읽고 거기에 나열된 PC를 불러옵니다. `$XDG_CONFIG_HOME`의 기본값은 `~/.config/`이며, Windows에서는 설정이 `%LOCALAPPDATA%\RoamKey\`에 있습니다. 파일을 만들려면 아래 예시를 복사하세요. 연결의 옵션은 설정 창에서도 지정할 수 있습니다.

## 설정 예시

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position`은 `left`, `right`, `top`, `bottom` 중 하나일 수 있습니다.

![config.toml의 position은 PC가 메인 PC의 어느 쪽에 있는지를 나타냅니다. right 대신 left로 쓰면 타일이 반대쪽에 놓입니다](/media/config-file.webp)

`release_bind`의 키 기호는 [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.5/input-event/src/scancode.rs)에 있는 이름을 따릅니다. 이 이름은 바뀔 수 있습니다.

## RoamKey가 직접 기록하는 키

캔버스에서 만든 배치는 `[arrangement]` 테이블에 저장되며, PC마다 `[[arrangement.cell]]`이 하나씩 있습니다(`fp`, `x`, `y`, `name`, `os`). 메인 PC는 `x = 0, y = 0`에 있습니다. RoamKey는 배치가 바뀔 때마다 이 테이블을 다시 쓰며, 모든 PC가 각자 자기 버전을 보관하고 메인 PC가 이를 갱신합니다. RoamKey가 실행 중일 때는 편집하지 마세요. 그런 변경은 적용되지 않고 덮어써집니다.

RoamKey는 메인 PC와 참여 기능을 사용하면 몇 가지 키도 스스로 기록합니다.

- 최상위: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved`, 그리고 `[arrangement]` 테이블.
- RoamKey가 만든 연결: `fingerprint`, `managed`, `entered`, `cell`.

보통은 이 키를 직접 쓰지 않습니다. 키는 [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md#roles-and-joining-configuration-keys)에 설명되어 있습니다.

## 공유 기본값

모든 연결에는 공유 스위치가 네 개 있습니다. 클립보드 텍스트와 파일은 별개이며, 방향마다 PC별 스위치가 따로 있습니다.

| 키 | 위치 | 의미 |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | 여기서 복사한 텍스트가 이 PC로 갑니다 |
| `clipboard_receive` | `[[clients]]` | 이 PC에서 복사한 텍스트가 여기에 적용됩니다 |
| `file_send` | `[[clients]]` | 여기서 복사하거나 드래그한 파일을 이 PC로 보낼 수 있습니다 |
| `file_receive` | `[[clients]]` | 이 PC에서 복사하거나 드래그한 파일을 여기서 받을 수 있습니다 |

같은 네 가지 키가 각 `[authorized_fingerprints."<fingerprint>"]` 항목에도 있습니다. 거기에서 `*_send`는 "들어온 연결을 통해 이 상대 PC로"를, `*_receive`는 "이 상대 PC로부터"를 뜻합니다. 양쪽이 함께 동작하는 방식은 [클립보드 동기화가 작동하는 방식](/docs/clipboard-sync/)에 설명되어 있습니다.

- **새 연결.** 추가한 연결과 승인한 PC는 스위치 네 개가 모두 켜진 채로 시작합니다. 설정 창에서는 이것이 **상대 PC와 클립보드 공유**, **상대 PC의 클립보드 받기**, **파일 보내기**, **파일 받기**로 표시됩니다. 이미 승인된 PC를 다시 승인하면 이름만 갱신되고 스위치는 값을 유지합니다.
- **기존 항목.** 항목은 `config.toml`에 있는 값을 유지합니다.
- **직접 작성한 파일.** 클립보드 키가 없으면 꺼진 것으로 간주합니다. 파일 키가 없으면 같은 항목의 클립보드 키를 따릅니다. `file_send`는 `clipboard_send`를, `file_receive`는 `clipboard_receive`를 따릅니다. RoamKey가 파일을 처음 저장할 때 두 파일 키를 true나 false로 명시해 쓰므로, 그 뒤로는 파일 키가 독립적입니다. `authorized_fingerprints`의 짧은 형식 `"<fingerprint>" = "name"`에서는 모든 스위치가 꺼져 있습니다.

스위치를 끄면 즉시 적용되며 재시작해도 유지됩니다.

![설정 창에서 한 연결의 공유 스위치 네 개. 클립보드용 두 개와 파일용 두 개이고, 모두 켜져 있습니다](/media/window-sharing.en.webp)

## Mac에서 Command를 Control로 사용

Mac에서는 나가는 각 클라이언트에 선택 사항인 **Command를 Control로 사용** 스위치가 있습니다. 기본값은 꺼짐입니다. 상대 PC가 Windows나 Linux일 때 유용합니다. Command+C, V, A, Z가 그쪽에는 Ctrl+C, V, A, Z로 전달됩니다.

이것은 서로 바꾸는 것이 아니라 한쪽으로만 적용되는 별칭입니다. 실제 Control 키는 계속 Control로 동작하고, 그 클라이언트에 대해서는 Command가 더 이상 상대 PC의 Super 키나 Windows 키로 동작하지 않습니다. 파일에서는 `[[clients]]` 항목에 `command_as_ctrl = true`를 설정합니다. 보내는 PC가 macOS가 아니면 이 키는 무시됩니다.

## 보조 키를 눌러야 이동

나가는 각 클라이언트에는 선택 사항인 **보조 키를 눌러야 이동** 스위치가 있습니다. 켜져 있으면 선택한 보조 키를 누르고 있지 않을 때 그 클라이언트 쪽 가장자리로 움직여도 아무 일도 일어나지 않습니다. 키를 누르고 있으면 자동으로 넘어갈 때와 똑같이 동작합니다. 왼쪽 키와 오른쪽 키 중 어느 쪽이든 됩니다.

설정 창에서 Control, Alt / Option, Shift, Super / Command / Windows 중에서 고릅니다. 파일에서는 `[[clients]]` 항목의 설정이 `require_crossing_modifier = true`와 `crossing_modifier = "control"`, `"alt"`, `"shift"`, `"super"`입니다. 기본값은 꺼짐이므로 기존 클라이언트는 자동으로 넘어가는 동작을 유지합니다.

가장자리에서 어떤 보조 키가 눌려 있는지 알려 주는 백엔드에서는 RoamKey가 포인터를 잠그거나 숨기기 전에 이를 확인합니다. 그러면 막힌 이동은 잠깐 붙잡았다 놓는 일 없이 로컬 화면 가장자리에 머뭅니다. 스위치가 꺼져 있는 동안에는 이 확인을 전혀 하지 않습니다.

## 주소가 둘 이상인 PC

주소가 둘 이상인 상대 PC, 예를 들어 유선과 Wi-Fi에 동시에 연결된 노트북은 mDNS로 모든 인터페이스의 주소를 알립니다. RoamKey는 아무 설정 없이 그 주소들을 모두 찾아냅니다. 주소들을 경쟁시켜 먼저 연결되는 것을 쓰면 느린 Wi-Fi 경로로 연결될 수 있으므로 선택할 수 있게 했습니다.

설정 창의 **연결 주소** 드롭다운에는 후보마다 IP 주소, 인터페이스 종류(유선 또는 Wi-Fi), 지연 시간이 나열됩니다. 인터페이스 종류는 상대 PC가 알리고, 지연 시간은 가벼운 백그라운드 검사에서 얻습니다. 드롭다운은 다음을 제공합니다.

- **자동**: 모든 후보를 경쟁시키되 mDNS로 알린 기본 인터페이스를 우선합니다. 스스로 전환하지는 않습니다.
- **가장 빠름**(기본값): 닿을 수 있는 후보 중 지연 시간이 가장 짧은 것을 우선해 그것을 계속 사용합니다. 사용 중인 경로가 끊기거나 다른 경로가 오랫동안 훨씬 빠를 때만 전환합니다. 전환은 다시 연결하는 것이며, 다시 연결하면 포인터가 이 PC로 돌아옵니다. 그래서 RoamKey는 포인터가 그 상대 PC에 마지막으로 들어간 뒤 1시간 동안 전환을 미루고(어차피 연결이 교체될 때까지), 상대 PC마다 5분에 최대 한 번만 전환합니다. 이 모드는 설정 없이 어떤 네트워크에서도 동작합니다.
- **특정 주소**: 현재 네트워크에서만 그 IP 주소로 연결을 고정합니다. 고정은 유지됩니다(조용한 장애 조치는 없습니다). 고정은 네트워크의 지문(기본 게이트웨이의 MAC 주소)에 묶여 있으므로, 집에서 설정한 고정이 다른 네트워크에서 연결을 깨뜨리지 않습니다. 그곳에서는 RoamKey가 기본 `mode`로 돌아갑니다.

`mode`는 `[[clients]]` 항목에 저장됩니다. 네트워크별 고정은 네트워크 지문을 키로 하는 `network_locks` 테이블에 저장되며 숫자 IP 주소만 들어갑니다. 찾아낸 주소, 지연 시간, 인터페이스 레이블은 실시간 상태이므로 저장되지 않습니다.
