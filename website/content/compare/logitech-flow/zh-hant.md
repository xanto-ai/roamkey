---
title: 漫鍵與 Logitech Flow 比較
description: Logitech Flow 搭配支援 Flow 的 Logitech 滑鼠，在 Windows 和 macOS 上運作。它和共用一台電腦鍵盤滑鼠的漫鍵相比如何。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這份比較的標題，旁邊是漫鍵標誌
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flow 是 Logi Options+ App 的功能。它讓支援 Flow 的 Logitech 滑鼠，以及隨之而來的支援 Flow 的 Logitech 鍵盤，在執行 Windows 或 macOS 的電腦之間移動[^flow]。漫鍵是免費的程式，共用接在一台電腦（主控端）上的鍵盤和滑鼠，也可以在 Linux 上執行。Logitech Flow 適合已經有相容的 Logitech 裝置、並且有兩三台電腦的人[^lplus]。漫鍵適合沒有支援 Flow 的裝置、有 Linux 電腦，或電腦更多的人。

![漫鍵：一般滑鼠、垂直滑鼠和觸控板輪流使用，用其中任何一個，游標都能越過邊緣到另一台電腦](/media/any-mouse.webp)

## 並排比較

| | 漫鍵 | Logitech Flow |
| --- | --- | --- |
| 價格與授權 | 免費。GPL-3.0-or-later。 | 價格：尚未查證。產品頁面提供下載，但沒有標示價格。需要相容 Flow 的 Logitech 滑鼠[^flow]。授權條款：尚未查證。 |
| 作業系統 | macOS 15 或更新版本（Apple 晶片）和 64 位元 Windows 10 或更新版本有安裝程式。Linux 需從原始碼建置，適用於 Wayland 桌面；在 X11 下，Linux 電腦可以被控制，但不能控制其他電腦。 | Flow 頁面列出 Windows 10 和更高版本，以及 macOS 14 和更高版本[^flow]。Logi Options+ 沒有 Linux 版本："There is currently no native Linux build."[^lplus] |
| 帳號或特殊硬體 | 不需要帳號。漫鍵共用接在主控端上的鍵盤和滑鼠。電腦數量不設上限。 | 一支支援 Flow 的 Logitech 滑鼠，在每台電腦上各用一個頻道配對；要讓鍵盤也跟著走，則需要一個支援 Flow 的 Logitech 鍵盤；每台電腦都要有 Logi Options+，而且都在同一個網路上[^flow]。最多三台電腦[^lplus]：兩台或三台，取決於滑鼠支援幾個 Easy-Switch 裝置[^lold]，而產品頁面說的是兩台[^flow]。建議用 Logi ID 登入以備份設定，而離線安裝程式不含 Flow，Logitech 將 Flow 列為依賴雲端的功能之一[^lplus]。Flow 是否需要登入：尚未查證。 |
| 剪貼簿與檔案 | 單次最多 100 MiB 的純文字。macOS 和 Windows 上的檔案和資料夾（Windows 上是新功能，還需要更多測試；Linux 尚未支援）。圖片和格式化文字不會同步。 | 文字、圖片和檔案可以用複製與貼上在電腦之間傳輸[^flow]。依一篇最後編輯於 2022 年 10 月、關於早期 Logitech Options 軟體的文章，不支援把檔案從一台電腦拖曳到另一台[^lold]。這一點對 Logi Options+ 是否仍然成立：尚未查證。 |
| 加密 | 一律開啟：鍵盤和滑鼠操作使用 DTLS，檔案使用 TLS。 | 關於早期 Logitech Options 軟體的文章指出，電腦會在 TCP 連接埠 59866 上建立安全的對等網路，經由它傳送的所有流量都經過加密[^lold]。這項說明是否也涵蓋 Logi Options+：尚未查證。 |
| 設定 | 在每台電腦上開啟漫鍵，在接著鍵盤和滑鼠的那台點選**設為主控端**。其他電腦會自己被找到；把每一台拖進排列裡，放到它在你桌上的位置。 | 依關於早期 Logitech Options 軟體的文章：與同一支滑鼠配對的電腦會被自動找到，Logitech 的雲端服務會協助探索路由器或防火牆後方的電腦，第一次連線需要網際網路，電腦則在介面中拖曳到定位[^lold]。Logi Options+ 的文章要求完全相同的 Wi-Fi 或有線網路子網路，並指出電腦睡眠或顯示鎖定畫面時，Flow 會暫停[^lplus]。 |
| 維護 | 0.19.2 版於 2026-12-25 發布。第一個公開版本是 0.19.0，於 2026-12-22 發布。 | 關於 Logi Options+ 的支援文章最後編輯於 2026-11-26[^lplusapi]。Logi Options+ 目前的版本和發布日期：尚未查證。 |

## 什麼時候 Logitech Flow 是更好的選擇

- **你已經在使用相容 Flow 的 Logitech 裝置。** 有了支援 Flow 的滑鼠，例如產品頁面主打的 MX 系列滑鼠，Logitech Flow 只要三個步驟就能設定好：在每台電腦上安裝 Logi Options+，把滑鼠與每一台配對，並把它們連到同一個網路[^flow]。
- **你要在電腦之間複製圖片。** Logitech Flow 以複製與貼上傳輸文字、圖片和檔案[^flow]。漫鍵同步純文字和檔案，不同步圖片。
- **你的電腦只有 Windows 和 macOS，而且是兩三台。** Logitech 說明 Flow 可以控制同一個區域網路上最多三台 Windows 和 macOS 電腦[^lplus]。
- **你的 Mac 執行 macOS 14。** Logitech Flow 的頁面列出 macOS 14 和更高版本[^flow]。漫鍵的安裝程式需要 Apple 晶片和 macOS 15 或更新版本。

## 什麼時候漫鍵是更好的選擇

- **你沒有支援 Flow 的裝置。** 漫鍵共用接在主控端上的鍵盤和滑鼠，它們一直接在那一台電腦上。
- **桌上有 Linux 電腦。** 漫鍵在 Linux 上從原始碼建置，並支援 Wayland 桌面。Logi Options+ 沒有 Linux 版本[^lplus]。
- **你有超過三台電腦。** 漫鍵對電腦數量沒有上限。你把它們放在畫布上，四邊都能放，游標可以連續越過好幾台。
- **你希望一切都留在區域網路內。** 漫鍵沒有帳號，只在區域網路上運作，中間沒有伺服器。
- **你想閱讀原始碼。** 漫鍵是依 GPL-3.0-or-later 授權的自由軟體，程式碼是公開的。

漫鍵也有它自己的限制：圖片和格式化文字不會同步，而複製檔案到 Windows 或從 Windows 複製是新功能。

## 如何換用

使用漫鍵時，鍵盤和滑鼠一直接在一台電腦，也就是主控端上，由漫鍵透過區域網路把它們的輸入帶到其他電腦。

1. 從[下載頁面](/download/)在每台電腦上安裝漫鍵。
2. 讓鍵盤和滑鼠繼續接在你坐得最多的那台電腦上。在那裡點選**設為主控端**。
3. 把其他每一台電腦拖進排列裡，放到它在你桌上的位置。

![尚未連線任何電腦時的漫鍵視窗：這台電腦的名稱和位址，以及「設為主控端」按鈕](/media/window-home.en.webp)

[開始使用](/docs/getting-started/)說明每一個步驟，[更換主控端](/docs/changing-the-host/)則說明另一台電腦如何接手這個角色。其他程式見[總覽](/compare/software-kvm-overview/)。

[^flow]: Logitech，Flow 產品頁面，<https://www.logitech.com/en-us/software/flow.html>。
[^lplus]: Logitech 支援，關於 Logi Options+ 的文章，<https://support.logi.com/hc/en-us/articles/1500006416522>。
[^lold]: Logitech 支援，關於早期 Logitech Options 軟體的文章 "Logitech Flow"，<https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>；它最後編輯的日期在說明中心介面中，<https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>。
[^lplusapi]: Logitech 支援，同一篇 Logi Options+ 文章，透過說明中心介面取得，<https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>。
