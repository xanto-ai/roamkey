---
title: 漫鍵與 Deskflow 比較
description: 漫鍵和 Deskflow 都是免費的開放原始碼軟體。這一頁比較系統、剪貼簿、加密、設定與維護，並附上 Deskflow 的資料來源。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這份比較的標題，旁邊是漫鍵標誌
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

漫鍵和 Deskflow 都是共用一套鍵盤滑鼠、免費且開放原始碼的程式，而且 Deskflow 和漫鍵一樣，預設就會加密連線[^dreadme]。主要的差別在於涵蓋範圍與設定方式。Deskflow 列出更多系統，包括 FreeBSD 和 Intel 版 Mac，並聲明與 Input Leap、Barrier 和 Synergy 1 在網路上相容[^dreadme]。漫鍵會自己找到其他電腦，並有 macOS 和 Windows 的已簽署安裝程式。Deskflow 適合需要那些系統或相容性的人。漫鍵適合使用 Mac、Windows PC 和 Wayland Linux 桌面、又不想輸入位址的人。

![漫鍵：游標從 Mac 移到 Windows 電腦，用同一個鍵盤在那裡輸入文字，然後游標再移回來](/media/mac-windows.webp)

## 並排比較

| | 漫鍵 | Deskflow |
| --- | --- | --- |
| 價格與授權 | 免費。GPL-3.0-or-later。沒有付費方案。 | 免費且開放原始碼，授權為 GPL-2.0，附有 OpenSSL 例外條款[^dreadme]。 |
| 作業系統 | macOS 15 或更新版本（Apple 晶片）和 64 位元 Windows 10 或更新版本有安裝程式。Linux 需從原始碼建置：GNOME 45 或更新版本、KDE Plasma 6.1 或更新版本，以及多數以 wlroots 為基礎的合成器。在 X11 下，Linux 電腦可以被控制，但不能控制其他電腦。 | Windows 10 v1809 或更高版本。專案為 Apple 晶片建置的版本需要 macOS 13 或更高版本；Intel 版 Mac 或本機建置則需要 macOS 12 或更高版本。Linux 的伺服器和用戶端需要 libei 1.3+ 和 libportal 0.8+，介面需要 Qt 6.7+；不符合這些條件的系統，README 建議使用 Flatpak。正式支援 FreeBSD。支援 Wayland，並附註 "Some features may be unavailable or broken on Wayland"[^dreadme]。 |
| 帳號或特殊硬體 | 不需要帳號。主控端是接著鍵盤和滑鼠的電腦。 | 尚未查證。我們讀過的頁面都沒有提到帳號或特殊硬體。 |
| 剪貼簿與檔案 | 單次最多 100 MiB 的純文字。macOS 和 Windows 上的檔案和資料夾（Windows 上是新功能，還需要更多測試；Linux 尚未支援）。圖片和格式化文字不會同步。 | 支援剪貼簿共用[^dreadme]。有一項設定限制剪貼簿大小（以 MB 計），另一項可以關閉剪貼簿共用[^dconfig]。v1.27.0 的發行說明列出了 Wayland 的剪貼簿支援[^d127]。支援哪些格式，例如文字和圖片：尚未查證。複製或拖曳檔案：尚未查證。 |
| 加密 | 一律開啟：鍵盤和滑鼠操作使用 DTLS，檔案使用 TLS。每台電腦都有自己的憑證。 | 預設啟用 TLS 加密[^dreadme]。設定 `tlsEnabled` 的預設值是 `true`[^dconfig]。 |
| 設定 | 在每台電腦上開啟漫鍵，在接著鍵盤和滑鼠的那台點選**設為主控端**。其他電腦會自己被找到；把每一台拖進排列裡。安裝程式已簽署，macOS 版 App 並經 Apple 公證。 | 有一個介面和一個純文字設定檔；用戶端要輸入伺服器的 IP 位址或主機名稱[^dconfig]。沒有自動探索，而且依據一份標示截至 2024 年 10 月內容正確的 wiki 頁面，專案並不打算開發它[^forks]。它可以不開介面、從命令列執行[^dwiki]。README 指出，macOS 會把未簽署的 App 回報為已損毀，因為專案沒有使用 Apple 憑證來公證；Windows 則需要另外安裝 Microsoft Visual C++ Redistributable[^dreadme]。用拖曳來排列電腦：尚未查證。 |
| 維護 | 0.19.2 版於 2026-12-25 發布。第一個公開版本是 0.19.0，於 2026-12-22 發布。漫鍵不會自動更新。 | 最新版本是 v1.27.0，發布於 2026-10-01[^dlatest]。持續建置的預先發行版本 "Continuous v1.27.0.38" 的日期為 2026-12-23[^dreleases]。儲存庫沒有封存，最後一次推送是 2026-12-23[^drepo]。 |

## 什麼時候 Deskflow 是更好的選擇

- **你需要漫鍵沒有涵蓋的系統。** Deskflow 列出 Windows、macOS、Linux 和源自 BSD 的系統，正式支援 FreeBSD，也支援 macOS 12 起的 Intel 版 Mac[^dreadme]。漫鍵只有 Apple 晶片 Mac 和 64 位元 Windows 的安裝程式。
- **你有些電腦已經在執行相關的程式。** 從 v1.17.0.96 起，Deskflow 與 Input Leap、Barrier 和 Synergy 1 在網路上相容；Synergy 3 目前還不相容[^dreadme]。使用漫鍵時，每台電腦都必須執行漫鍵。
- **你不想在 Linux 上從原始碼建置。** 對不符合函式庫需求的 Linux 系統，Deskflow 的 README 建議使用 Flatpak[^dreadme]。漫鍵目前還沒有 Linux 套件。
- **你想自己設定剪貼簿的上限。** Deskflow 有一項剪貼簿大小上限的設定，以 MB 計算[^dconfig]。在漫鍵中，文字的上限固定為單次 100 MiB，更長的文字不會傳送。
- **你重視悠久的歷史。** Deskflow 最早是 Chris Schoeneman 在 2001 年以 Synergy 之名建立的[^dreadme]。它是 Synergy 的官方上游專案，Synergy 以貢獻程式碼和提供資金的方式贊助它[^drel]。

## 什麼時候漫鍵是更好的選擇

- **你不想輸入位址。** 在漫鍵中，主控端會自己在區域網路上找到其他電腦，而新的電腦在你把它拖進排列裡之前什麼也收不到。依 Deskflow 的 wiki，它沒有自動探索[^forks]。
- **你想要不用額外步驟就能開啟的安裝程式。** 漫鍵的 macOS App 以 Developer ID 簽署並經 Apple 公證，Windows 安裝程式已簽署，也不需要系統管理員權限。Deskflow 的部分，請見它的 README 中關於公證和 Visual C++ Redistributable 的說明[^dreadme]。
- **你的 Linux 桌面執行 Wayland。** 在 GNOME 45 或更新版本、KDE Plasma 6.1 或更新版本和多數以 wlroots 為基礎的合成器上，漫鍵在 Wayland 下可以控制其他電腦，也可以被控制，剪貼簿文字也可以使用。Deskflow 的 README 指出支援 Wayland，並指出有些功能在 Wayland 上可能無法使用或有問題[^dreadme]。漫鍵在 Linux 上也有它自己的限制：還不能複製檔案，長文字和排列多台電腦也都尚未在那裡測試。

![漫鍵：主控端視窗：畫布上有一台已連線的電腦，下方是兩台新電腦的卡片，正等著接入](/media/window-allow.en.webp)

## 如何換用

Deskflow 的設定方式是一個伺服器加上多個用戶端，每個用戶端要輸入伺服器的位址[^dconfig]。漫鍵沒有位址要輸入：你只要選擇主控端，也就是接著鍵盤和滑鼠的那台電腦，它就會找到其他電腦。

1. 從[下載頁面](/download/)在每台電腦上安裝漫鍵；在 Linux 上則[從原始碼建置](/docs/building-from-source/)。
2. 依照[開始使用](/docs/getting-started/)：**設為主控端**，然後把其他電腦拖進來。

如果找不到某台電腦，漫鍵也可以用 IP 位址新增它；見[新增電腦](/docs/adding-a-computer/)。其他程式見[總覽](/compare/software-kvm-overview/)。

[^dreadme]: Deskflow 儲存庫，README，<https://github.com/deskflow/deskflow>。
[^dconfig]: Deskflow 儲存庫，設定文件，<https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>。
[^d127]: Deskflow，v1.27.0 發行說明，<https://github.com/deskflow/deskflow/releases/tag/v1.27.0>。
[^forks]: Deskflow wiki，"Project Forks"，<https://github.com/deskflow/deskflow/wiki/Project-Forks>。
[^dwiki]: Deskflow wiki，首頁，<https://github.com/deskflow/deskflow/wiki>。
[^drel]: Deskflow wiki，"Relationship with Synergy"，<https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>。
[^dlatest]: GitHub 介面，Deskflow 的最新版本，<https://api.github.com/repos/deskflow/deskflow/releases/latest>。
[^dreleases]: GitHub 介面，Deskflow 的版本，<https://api.github.com/repos/deskflow/deskflow/releases>。
[^drepo]: GitHub 介面，Deskflow 儲存庫，<https://api.github.com/repos/deskflow/deskflow>。
