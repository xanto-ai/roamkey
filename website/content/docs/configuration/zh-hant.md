---
title: "漫鍵設定檔：config.toml 說明"
description: config.toml 的位置、可以直接複製的範例、四個共用開關、把 Command 當作 Control 使用、用輔助鍵越過邊緣，以及連線位址。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這一頁關於設定檔的標題，旁邊是深色背景上的漫鍵標誌
product: 0.19.5
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

漫鍵啟動時會讀取檔案 `$XDG_CONFIG_HOME/roamkey/config.toml`，並載入其中列出的電腦。`$XDG_CONFIG_HOME` 預設為 `~/.config/`；在 Windows 上，設定位於 `%LOCALAPPDATA%\RoamKey\`。要建立這個檔案，請複製下面的範例。連線的各項選項也可以在設定視窗中設定。

## 範例設定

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

`position` 可以是 `left`、`right`、`top` 或 `bottom`。

![config.toml 中的 position 說明一台電腦在主控端的哪一側：把 right 寫成 left，它的圖塊就在另一側](/media/config-file.webp)

`release_bind` 中的按鍵符號，命名方式與 [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.5/input-event/src/scancode.rs) 相同。這些名稱可能會變動。

## 漫鍵自己寫入的鍵

在畫布上做好的排列，會儲存在 `[arrangement]` 表格中，每台電腦一個 `[[arrangement.cell]]`（`fp`、`x`、`y`、`name`、`os`）。主控端位於 `x = 0, y = 0`。每當排列改變，漫鍵就會重寫這個表格，而且每台電腦各自保留一份，由主控端更新。漫鍵執行期間請不要編輯它：這樣的變更不會生效，還會被覆寫。

當你使用主控端和加入功能時，漫鍵也會自己寫入一些鍵：

- 在最上層：`role`、`owner`、`owner_name`、`require_join_confirm`、`suspended`、`dismissed`、`discover_round`、`declined_rounds`、`handover_to`、`handover_approved`，以及 `[arrangement]` 表格；
- 在它自己建立的連線上：`fingerprint`、`managed`、`entered` 和 `cell`。

通常不需要手動寫入這些。它們的說明在 [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md#roles-and-joining-configuration-keys) 中。

## 共用的預設值

每個連線都有四個共用開關。剪貼簿文字和檔案是分開的：每台電腦的每個方向都有各自的開關。

| 鍵 | 位置 | 意義 |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | 你在這裡複製的文字會傳到這台電腦 |
| `clipboard_receive` | `[[clients]]` | 在這台電腦上複製的文字會套用到這裡 |
| `file_send` | `[[clients]]` | 你在這裡複製或拖曳的檔案可以傳到這台電腦 |
| `file_receive` | `[[clients]]` | 在這台電腦上複製或拖曳的檔案可以送到這裡 |

每個 `[authorized_fingerprints."<fingerprint>"]` 項目上也有同樣的四個鍵。在那裡，`*_send` 的意思是「透過它的連入連線傳給這台對方電腦」，`*_receive` 的意思是「來自這台對方電腦」。兩端如何配合，見[剪貼簿同步如何運作](/docs/clipboard-sync/)。

- **新連線。** 你新增的連線和你授權的電腦，一開始四個開關都是開啟的。設定視窗把它們顯示為**與對方電腦共用剪貼簿**、**接受對方電腦的剪貼簿**、**傳送檔案**和**接收檔案**。授權一台已經授權過的電腦，只會更新它的名稱；它的開關保持原來的值。
- **既有的項目。** 項目保持它在 `config.toml` 中的值。
- **手寫的檔案。** 缺少的剪貼簿鍵視為關閉。缺少的檔案鍵跟隨同一個項目的剪貼簿鍵：`file_send` 跟隨 `clipboard_send`，`file_receive` 跟隨 `clipboard_receive`。漫鍵第一次儲存這個檔案時，會把兩個檔案鍵明確寫出，不論是 true 還是 false，所以從那時起，檔案鍵就各自獨立。`authorized_fingerprints` 的簡短形式 `"<fingerprint>" = "name"` 所有開關都是關閉的。

關閉開關會立即生效，並在重新啟動後保留。

![設定視窗中一個連線的四個共用開關：兩個管剪貼簿，兩個管檔案，全部開啟](/media/window-sharing.en.webp)

## 在 Mac 上把 Command 當作 Control 使用

在 Mac 上，每個連出的對象都有一個選用的**把 Command 當作 Control 使用**開關，預設為關閉。當對方電腦執行 Windows 或 Linux 時很有用：Command+C、V、A 和 Z 到了對方那邊會變成 Ctrl+C、V、A 和 Z。

這是單向的別名，不是對調。實體的 Control 鍵仍然當作 Control，而 Command 不再當作那個連線對方的 Super 鍵或 Windows 鍵。在檔案中，請在 `[[clients]]` 項目上設定 `command_as_ctrl = true`。如果傳送的電腦不是執行 macOS，這個鍵會被忽略。

## 按住輔助鍵才能越過邊緣

每個連出的對象都有一個選用的**按住輔助鍵才能越過邊緣**開關。開啟時，除非按住所選的輔助鍵，否則游標移進那個連線的邊緣不會有任何作用。按住該鍵時，越過的行為和自動越過完全相同。左鍵或右鍵都可以。

在設定視窗中可以選擇 Control、Alt/Option、Shift 或 Super/Command/Windows。在檔案中，`[[clients]]` 項目上的設定是 `require_crossing_modifier = true` 以及 `crossing_modifier = "control"`、`"alt"`、`"shift"` 或 `"super"`。預設為關閉，所以既有的連線仍然維持自動越過。

在會回報邊緣處按住了哪些輔助鍵的後端上，漫鍵會在鎖定或隱藏游標之前先檢查這一點。這樣，被擋下的越過動作會停在本機螢幕的邊緣，不會出現短暫的抓取與釋放。開關關閉時，這項檢查會完全略過。

## 有多個位址的電腦

有多個位址的對方電腦，例如同時接網路線又連 Wi-Fi 的筆電，會透過 mDNS 廣播每一個介面的位址。漫鍵不需要任何設定就能探索到全部。讓它們競速、再使用最先連上的那個，可能會落到速度很慢的 Wi-Fi 路徑上，所以你可以自行選擇。

設定視窗中的**連線位址**下拉選單，會列出每個候選位址，包含它的 IP 位址、介面種類（有線或 Wi-Fi）和延遲。介面種類由對方電腦廣播；延遲則來自一個輕量的背景探測。下拉選單提供：

- **自動**：讓所有候選位址競速，並偏好透過 mDNS 廣播的主要介面。它絕不會自己切換。
- **最快**（預設）：優先選用可到達、延遲最低的候選位址，並停留在上面。只有在使用中的路徑中斷，或另一條路徑在持續一段時間內快上許多時，才會切換。切換代表重新連線，而重新連線會把游標丟回這台電腦。因此漫鍵會在游標最後一次進入那台對方電腦之後的 1 小時內不切換（反正到時連線也會被取代），而且每台對方電腦最多每 5 分鐘切換一次。這個模式在任何網路上都不需要設定就能運作。
- **指定的位址**：只在目前的網路上，把連線固定到那個 IP 位址。固定會一直保留（不會悄悄切換到別的位址）。它綁定在網路的指紋上（預設閘道的 MAC 位址），所以在家裡設定的固定位址，不會讓連線在另一個網路上失效。在那裡，漫鍵會退回基本的 `mode`。

`mode` 儲存在 `[[clients]]` 項目上。每個網路的固定位址，則儲存在 `network_locks` 表格中，以網路指紋為鍵，只存數字形式的 IP 位址。探索到的位址、延遲和介面標籤是即時狀態，不會儲存。
