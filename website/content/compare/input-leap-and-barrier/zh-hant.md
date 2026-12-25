---
title: 漫鍵與 Input Leap、Barrier 比較
description: Input Leap 已封存，Barrier 已不再維護。這兩個程式涵蓋什麼（每項說明都附有出處），以及漫鍵的做法有何不同。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這份比較的標題，旁邊是漫鍵標誌
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier 和 Input Leap 是同一系的免費、開放原始碼程式：Barrier 是從 Synergy 1.9 的程式碼分支出來的[^breadme]，Input Leap 則是由維護過 Barrier 的人，從 Barrier 分支出來的[^ilreadme]。它們與漫鍵目前最主要的差別在於維護。Input Leap 的儲存庫已於 2026 年 7 月 26 日封存並設為唯讀[^ilreadme]，而 Barrier v2.4.0 的發行說明指出，Barrier 已不再維護[^b240]。對已經在使用它們的人，或是使用較新程式沒有涵蓋的系統的人，兩者仍是一個選項。漫鍵適合在目前的 Mac、Windows PC 和 Wayland Linux 桌面上建立新設定的人。

![漫鍵：三台電腦配三個鍵盤和三個滑鼠；其中兩組離開了桌面，剩下的一組就足以供三台電腦使用](/media/one-desk.webp)

## 並排比較

| | 漫鍵 | Input Leap | Barrier |
| --- | --- | --- | --- |
| 價格與授權 | 免費。GPL-3.0-or-later。 | 免費且開放原始碼。授權檔案是 GNU GPL 第 2 版，附有允許使用 OpenSSL 的例外條款[^illicense]。 | 免費且開放原始碼。授權檔案是 GNU GPL 第 2 版，附有 OpenSSL 例外條款[^blicense]。 |
| 作業系統 | macOS 15 或更新版本（Apple 晶片）和 64 位元 Windows 10 或更新版本有安裝程式。Linux 需從原始碼建置，適用於 Wayland 桌面；在 X11 下，Linux 電腦可以被控制，但不能控制其他電腦。 | Windows 10 和 11；macOS 10.12 和更新版本；Linux；FreeBSD；OpenBSD。不支援 32 位元 Windows[^ilreadme]。Wayland 支援隨 v3.0.0 加入，並附註 XWayland 無法正常運作[^il300]。 | Windows 7、8、8.1、10 和 11；macOS，其介面需要 10.12 Sierra 或更新版本；Linux；FreeBSD；OpenBSD。不支援 32 位元 Windows。不支援 Wayland："As of late 2021, there is no expected completion date for Wayland support"[^breadme]。 |
| 帳號或特殊硬體 | 不需要帳號。主控端是接著鍵盤和滑鼠的電腦。 | 尚未查證。我們讀過的頁面都沒有提到這兩者。 | 尚未查證。我們讀過的頁面都沒有提到這兩者。 |
| 剪貼簿與檔案 | 單次最多 100 MiB 的純文字。macOS 和 Windows 上的檔案和資料夾（Windows 上是新功能，還需要更多測試；Linux 尚未支援）。圖片和格式化文字不會同步。 | 支援剪貼簿共用，但目前在 Linux 的 Wayland 下不行。拖放在 Linux 上無法使用[^ilreadme]。v3.0.0 加入了剪貼簿大小上限，並且在 X11 下，複製與貼上 png、tiff、jpg 和 webp 圖片時會進行轉換[^il300]。 | 支援剪貼簿共用。拖放在 Linux 上無法使用[^breadme]。v2.4.0 加入了 `--drop-target`，它 "improves drag and drop support on Windows when Barrier is being run as a portable app"[^b240]。 |
| 加密 | 一律開啟：鍵盤和滑鼠操作使用 DTLS，檔案使用 TLS。 | 尚未查證。我們讀過的 README 和發行說明，都沒有說明加密預設是否開啟。 | 自 v2.4.0 起，命令列上預設啟用加密：`--enable-crypto` 成為預設值，`--disable-crypto` 則會關閉它。SSL 連線以 SHA256 指紋確認。驗證用戶端身分預設是關閉的[^b240]。 |
| 設定 | 在每台電腦上開啟漫鍵，在接著鍵盤和滑鼠的那台點選**設為主控端**。其他電腦會自己被找到；把每一台拖進排列裡，放到它在你桌上的位置。 | 在伺服器上，把新的螢幕拖到網格上；螢幕名稱必須完全相符，包括大小寫。在用戶端上，輸入伺服器的 IP 位址，或在提示時使用 Bonjour 或自動設定。`--config` 會載入設定檔[^ilreadme]。 | 步驟相同：在伺服器上把螢幕拖到網格上，在用戶端輸入伺服器的 IP 位址或使用 Bonjour 自動設定，並用 `--config` 載入設定檔[^breadme]。 |
| 維護 | 0.19.2 版於 2026-12-25 發布。第一個公開版本是 0.19.0，於 2026-12-22 發布。 | 儲存庫頁面寫著："This repository was archived by the owner on Jul 26, 2026. It is now read-only."[^ilreadme] 最新版本是 v3.0.3，發布於 2025-06-13[^illatest]。預設分支的最後一次提交：2025-11-27[^ilcommits]。 | v2.4.0 的發行說明寫著："Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project."[^b240] 最新版本是 v2.4.0，發布於 2021-11-01[^blatest]。預設分支的最後一次提交：2022-02-04[^bcommits]。儲存庫本身沒有封存[^brepo]。 |

## 什麼時候 Input Leap 或 Barrier 是更好的選擇

- **它們對你已經夠用。** 如果你的設定現在能運作，沒有什麼迫使你更換。在你把任何一個當作往後多年的依靠之前，請先閱讀表格中引用的 Input Leap 封存公告[^ilreadme]和 Barrier 的維護說明[^b240]。
- **你有較舊的系統。** Barrier 列出 Windows 7、8 和 8.1[^breadme]，Input Leap 列出 macOS 10.12 和更新版本[^ilreadme]。漫鍵的安裝程式需要 64 位元 Windows 10 或更新版本，或 Apple 晶片上的 macOS 15 或更新版本。
- **你使用 FreeBSD 或 OpenBSD。** 兩個程式都列出了它們[^ilreadme][^breadme]。漫鍵涵蓋 macOS、Windows 和 Linux。
- **你想要發行版提供的套件。** Barrier 的 README 指向許多發行版中的套件清單[^breadme]。漫鍵目前還沒有 Linux 套件，需從原始碼建置。
- **你在 X11 下複製圖片。** Input Leap v3.0.0 加入了 X11 下剪貼簿中 png、tiff、jpg 和 webp 圖片的轉換[^il300]。漫鍵同步的是純文字和檔案，不同步圖片。

## 什麼時候漫鍵是更好的選擇

- **你想要一個有最新版本的程式。** 漫鍵 0.19.2 於 2026-12-25 發布。Input Leap 和 Barrier 的狀況，請看上方表格的維護列[^ilreadme][^b240]。
- **你的 Linux 桌面執行 Wayland。** 在 GNOME 45 或更新版本、KDE Plasma 6.1 或更新版本和多數以 wlroots 為基礎的合成器上，漫鍵在 Wayland 下可以控制其他電腦，也可以被控制，剪貼簿文字在 Linux 上也可以使用。Barrier 不支援 Wayland[^breadme]，而 Input Leap 目前在 Linux 的 Wayland 下不共用剪貼簿[^ilreadme]。
- **你不想輸入螢幕名稱和位址。** 在漫鍵中，主控端會自己在區域網路上找到其他電腦。新的電腦在你把它拖進排列裡之前什麼也收不到。
- **你要在 Mac 和 Windows PC 之間複製檔案。** 漫鍵可以在 macOS 和 Windows 之間複製檔案和資料夾；在 Windows 上這是新功能，還需要更多測試。見[複製檔案](/docs/copying-files/)。
- **你想要不用開關的加密。** 漫鍵一律以 DTLS 加密鍵盤和滑鼠操作，以 TLS 加密檔案。[加密](/docs/encryption/)說明了這能防範什麼。

## 如何換用

如果你想盡量維持現有的做法，請先看看 Deskflow：它的 README 指出，從 v1.17.0.96 起，Deskflow 與 Input Leap 和 Barrier 在網路上相容[^dreadme]。見[漫鍵與 Deskflow 比較](/compare/deskflow/)。

使用漫鍵時，每台電腦都必須執行漫鍵，所以所有電腦要一起更換：

1. 從[下載頁面](/download/)在每台電腦上安裝漫鍵。
2. 在接著鍵盤和滑鼠的電腦上點選**設為主控端**，再把其他每一台拖進排列裡。[開始使用](/docs/getting-started/)有詳細說明。

不需要螢幕名稱：每台電腦都以它自己的名稱出現。所有程式見[總覽](/compare/software-kvm-overview/)。

![漫鍵：畫布上並排的三台電腦，各自標示名稱，主控端在中間](/media/window-three.en.webp)

[^ilreadme]: Input Leap 儲存庫，README 和封存公告，<https://github.com/input-leap/input-leap>。
[^illicense]: Input Leap 儲存庫，授權檔案，<https://github.com/input-leap/input-leap/blob/master/LICENSE>。
[^il300]: Input Leap，v3.0.0 發行說明，<https://github.com/input-leap/input-leap/releases/tag/v3.0.0>。
[^illatest]: GitHub 介面，Input Leap 的最新版本，<https://api.github.com/repos/input-leap/input-leap/releases/latest>。
[^ilcommits]: GitHub 介面，Input Leap 的提交，<https://api.github.com/repos/input-leap/input-leap/commits>。
[^breadme]: Barrier 儲存庫，README，<https://github.com/debauchee/barrier>。
[^blicense]: Barrier 儲存庫，授權檔案，<https://github.com/debauchee/barrier/blob/master/LICENSE>。
[^b240]: Barrier，v2.4.0 發行說明，<https://github.com/debauchee/barrier/releases/tag/v2.4.0>。
[^blatest]: GitHub 介面，Barrier 的最新版本，<https://api.github.com/repos/debauchee/barrier/releases/latest>。
[^bcommits]: GitHub 介面，Barrier 的提交，<https://api.github.com/repos/debauchee/barrier/commits>。
[^brepo]: GitHub 介面，Barrier 儲存庫，<https://api.github.com/repos/debauchee/barrier>。
[^dreadme]: Deskflow 儲存庫，README，<https://github.com/deskflow/deskflow>。
