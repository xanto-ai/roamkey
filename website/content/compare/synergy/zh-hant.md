---
title: 漫鍵與 Synergy 比較
description: 漫鍵和 Synergy 在價格、授權、系統、剪貼簿、檔案、加密和設定上有何不同，關於 Synergy 的每項說明都附有出處。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這份比較的標題，旁邊是漫鍵標誌
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergy 是讓多台電腦共用一套鍵盤滑鼠的商業程式。它以三個產品銷售：Synergy 1、Synergy 3 和 Synergy 4 Dragon，每個產品都有不同的方案，決定電腦數量和部分功能[^features]。漫鍵是免費軟體，只有一個下載檔，沒有方案之分。Synergy 適合想要一家測試每個版本並提供客戶支援的公司，或使用長期支援 Linux 發行版的人[^sdeskflow]。漫鍵適合想要免費、開放原始碼、適用於 Mac、Windows PC 和 Wayland Linux 桌面、而且加密一律開啟的程式的人。

關於名稱的說明：這家公司有幾年叫做 Symless，並在 2026 年 7 月改回 Synergy 這個名稱[^about]。網站仍然在 symless.com，頁尾寫的是 Synergy App Ltd[^shome]。下載頁面把第三個產品標示為 "Synergy 4 Dragon Beta"[^sdownload]。

![漫鍵：三台電腦配三個鍵盤和三個滑鼠；其中兩組離開了桌面，剩下的一組就足以供三台電腦使用](/media/one-desk.webp)

## 並排比較

| | 漫鍵 | Synergy |
| --- | --- | --- |
| 價格與授權 | 免費。GPL-3.0-or-later。沒有付費方案，電腦數量不設上限。 | 付費。個人授權是一次付費[^purchase]。2026-12-24 向來自美國的訪客顯示的價格（美元）：Synergy 3 Lite $49、Plus $59、Max $69；Synergy 1 Basic $29、Pro $39[^purchase]。2026-12-25，該頁面也向部分訪客提供每月 $5 的訂閱，涵蓋 Synergy 的所有產品[^purchase]。Synergy 4 Dragon 的價格：尚未查證。該頁面依訪客所在的國家選擇幣別，所以各地區的價格不同[^purchase]。方案決定電腦數量：Synergy 1 Basic 3 台、Pro 15 台；Synergy 3 Lite 3 台、Plus 5 台、Max 15 台；Synergy 4 Dragon Lite 2 台、Plus 5 台、Max 15 台[^features]。授權：Synergy 聲明 Synergy 1，以及 Synergy 3 和 Synergy 4 內的 Core，採用 GPL 2.0[^sdeskflow]；Deskflow wiki 在一份標示截至 2024 年 10 月內容正確的清單中，把 Synergy 3 列為專有軟體[^forks]。 |
| 作業系統 | macOS 15 或更新版本（Apple 晶片）和 64 位元 Windows 10 或更新版本有安裝程式。Linux 需從原始碼建置：GNOME 45 或更新版本、KDE Plasma 6.1 或更新版本，以及多數以 wlroots 為基礎的合成器。在 X11 下，Linux 電腦可以被控制，但不能控制其他電腦。 | Windows 10 和更新版本：Synergy 1 為 x64 和 Arm，Synergy 3 和 Synergy 4 Dragon 為 x64。三個產品都支援 macOS 12 和更新版本（Apple 晶片和 Intel）。Linux：Synergy 1 列出的範圍最廣，包括 x64 和 Arm 上的 Rocky 8 和 Ubuntu 22.04；Synergy 3 列出 deb、rpm、Arch 和 Flatpak，支援 x64 和 Arm；Synergy 4 Dragon 列出 Debian 13、Fedora 43 和更新版本、Ubuntu 26.04 和 Arch，支援 x64[^features]。三個產品都可以在 Wayland 和 X11 上運作[^sdeskflow]。購買頁面也提到了 Raspberry Pi OS[^purchase]。 |
| 帳號或特殊硬體 | 不需要帳號，也沒有授權金鑰。主控端是接著鍵盤和滑鼠的電腦，這些電腦在同一個區域網路上。 | 購買頁面上的系統需求：這些電腦在同一個網路上，而且每台都有自己的螢幕。使用時不需要網際網路連線。個人授權會在程式第一次以伺服器或用戶端啟動時啟用；對離線網路，帳號中提供離線序號[^purchase]。Synergy 4 Dragon 處於搶先體驗階段，在此期間不需要啟用[^features]。下載頁面有一個登入，可以查出你擁有哪個產品[^sdownload]。是否必須登入才能執行程式：尚未查證。 |
| 剪貼簿與檔案 | 單次最多 100 MiB 的純文字。macOS 和 Windows 上的檔案和資料夾（Windows 上是新功能，還需要更多測試；Linux 尚未支援）。圖片和格式化文字不會同步。 | 三個產品的每個方案都能複製貼上文字和圖片。檔案傳輸：Synergy 1 和 Synergy 3 沒有；Synergy 4 Dragon 只有 Plus 和 Max 方案有[^features]。 |
| 加密 | 一律開啟：鍵盤和滑鼠操作使用 DTLS，檔案使用 TLS。每台電腦都有自己的憑證。 | 視產品和方案而定。Synergy 1 Pro、Synergy 3 Plus 和 Max，以及 Synergy 4 Dragon 的每個方案都有 TLS，其中 Synergy 4 Dragon 預設開啟。Synergy 1 Basic 和 Synergy 3 Lite 不包含它[^features]。 |
| 設定 | 在每台電腦上開啟漫鍵，在接著鍵盤和滑鼠的那台點選**設為主控端**。其他電腦會自己被找到；把每一台拖進排列裡，放到它在你桌上的位置。 | Synergy 1 沒有自動探索：你要輸入 IP 位址。Synergy 3 和 Synergy 4 Dragon 會自動找到電腦[^features]。是否在介面中以拖曳來排列電腦：尚未查證。 |
| 維護 | 0.19.2 版於 2026-12-25 發布。第一個公開版本是 0.19.0，於 2026-12-22 發布。漫鍵不會自動更新：新版本需要手動安裝。 | 下載頁面在 2026-12-24 顯示：Synergy 1 v1.22.5（2026 年 12 月 16 日）、Synergy 3 v3.9.1（2026 年 10 月 29 日）、Synergy 4 Dragon Beta v4.2.0（2026 年 12 月 21 日）[^sdownload]。Synergy 聲明這三個產品都在開發中，並持續有新功能和修正[^sdeskflow]。 |

## 什麼時候 Synergy 是更好的選擇

- **你想要程式背後有一家公司。** Synergy 自稱是建立在開放原始碼專案 Deskflow 之上的商業產品。公司會在發布前測試版本並提供客戶支援，而它的商業授權還包含優先支援、鎖定設定，以及協助在許多電腦上安裝[^sdeskflow]。漫鍵的錯誤和問題則請提交到 GitHub 上的 issue 清單。
- **你使用長期支援的 Linux 發行版。** Synergy 1 支援這類發行版，例如 Ubuntu 22.04 和 Rocky Linux 8[^sdeskflow]。漫鍵目前還沒有 Linux 套件，需從原始碼建置。
- **你的 Linux 電腦執行 X11。** Synergy 聲明三個產品在 X11 上和在 Wayland 上都能運作[^sdeskflow]。使用漫鍵時，X11 下的 Linux 電腦只能被控制。
- **你有 Intel 版 Mac 或較舊的 macOS。** Synergy 列出 macOS 12 和更新版本，Apple 晶片和 Intel 都有[^features]。漫鍵的安裝程式需要 Apple 晶片和 macOS 15 或更新版本；Intel 版 Mac 上的漫鍵要從原始碼建置。
- **你要在電腦之間複製圖片。** Synergy 的每個方案都能複製貼上文字和圖片[^features]。漫鍵同步純文字和檔案，不同步圖片。
- **你想先試用，再一次付費。** 個人授權是一次付費，有不需要信用卡的 30 天免費試用，以及 30 天內退款[^purchase]。
- **你重視悠久的歷史。** Synergy 在 2001 年首次發布，公司在 2008 年接手它[^about]。

## 什麼時候漫鍵是更好的選擇

- **你不想付費，也不想挑選方案。** 漫鍵是免費的，所有功能都在同一個下載檔中：加密、剪貼簿同步、檔案複製，以及任意數量的電腦。在 Synergy 中，方案決定電腦數量，而在 Synergy 1 和 Synergy 3 中，也決定是否包含 TLS[^features]。
- **你要在 Mac 和 Windows PC 之間複製檔案。** 漫鍵用複製與貼上，在 macOS 和 Windows 之間複製檔案和資料夾；在 Windows 上這是新功能，還需要更多測試。Synergy 1 和 Synergy 3 沒有列出檔案傳輸[^features]。見[複製檔案](/docs/copying-files/)。
- **你不想要帳號，也不想啟用。** 漫鍵沒有需要登入的東西，也沒有需要啟用的東西。Synergy 1 或 Synergy 3 的個人授權會在程式第一次啟動時啟用[^purchase]；Synergy 4 Dragon 在搶先體驗期間不需要啟用[^features]。
- **你的公司出錢買軟體。** 漫鍵對所有人只有一種授權，沒有另外的商業版本。對 Synergy，購買頁面指出，當公司為 Synergy 付費、報銷、部署或管理它時，需要商業授權；而當你用自己的錢購買時，即使你把 Synergy 用在工作上，個人授權也是適合的[^purchase]。

漫鍵也有在這裡重要的限制。0.19.0 版是它的第一個公開版本，圖片和格式化文字不會同步，在 Linux 上還沒有套件，也還不能複製檔案。完整清單見[系統支援](/docs/os-support/)。

## 如何換用

1. 在每台共用鍵盤和滑鼠的電腦上安裝漫鍵。安裝程式在[下載頁面](/download/)；[安裝](/docs/installation/)有詳細說明。
2. 在每台電腦上開啟漫鍵，在接著鍵盤和滑鼠的那台點選**設為主控端**。把每一台你認得的電腦拖進排列裡。[開始使用](/docs/getting-started/)說明每一個步驟。
3. 拖曳圖塊，直到它們符合你的桌面。

![漫鍵：點選「設為主控端」，再把兩台電腦的卡片拖進排列裡，它們就變成已連線的圖塊](/media/setup.en.webp)

漫鍵不需要授權金鑰，也不需要帳號，所以沒有其他需要設定的東西。要與其他程式比較，請見[軟體 KVM 程式總覽](/compare/software-kvm-overview/)。

[^features]: Synergy 網站，各產品與方案的功能，<https://symless.com/synergy/features>。
[^purchase]: Synergy 網站，購買頁面，<https://symless.com/synergy/purchase>。
[^sdownload]: Synergy 網站，下載頁面，<https://symless.com/synergy/download>。
[^sdeskflow]: Synergy 網站，關於 Synergy 與 Deskflow 的頁面，<https://symless.com/synergy/deskflow>。
[^about]: Synergy 網站，關於頁面，<https://symless.com/synergy/about>。
[^shome]: Synergy 網站，首頁，<https://symless.com/synergy>。
[^forks]: Deskflow wiki，"Project Forks"，<https://github.com/deskflow/deskflow/wiki/Project-Forks>。
