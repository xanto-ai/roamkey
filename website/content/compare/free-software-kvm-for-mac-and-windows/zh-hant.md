---
title: 可在 Mac 和 Windows 電腦之間使用的免費軟體 KVM
description: 哪些免費程式能讓一套鍵盤和滑鼠在 Mac 和 Windows 電腦之間共用，各自複製什麼、加密什麼，哪些名稱不適用，並附有資料來源。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這份比較的標題，旁邊是漫鍵標誌
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

漫鍵、Deskflow[^dreadme] 和 Lan Mouse[^lmreadme] 都是免費的開放原始碼軟體，同時支援 macOS 和 Windows。ShareMouse 也有適用於這個組合的免費版，僅限個人使用，不能共用剪貼簿[^smshop]。漫鍵可以在兩台電腦之間複製純文字和檔案；它的 Mac 安裝程式需要 Apple 晶片和 macOS 15 或更新版本。Deskflow 同樣能共用剪貼簿，也支援 Intel Mac[^dreadme]。Lan Mouse 目前還不能共用剪貼簿[^lmreadme]。

![漫鍵：游標從 Mac 移到 Windows 電腦，用同一個鍵盤在那裡輸入文字，然後游標再移回來](/media/mac-windows.webp)

## 適用於這個組合的免費程式

表格只看一台 Mac 和一台 Windows 電腦放在同一張桌子上時重要的幾點。「尚未查證」表示我們在 2026-12-24 讀到的頁面沒有回答這個問題。

| 程式 | 「免費」指什麼 | 在 Mac 上 | 在 PC 上 | 複製和貼上 | 加密 |
| --- | --- | --- | --- | --- | --- |
| 漫鍵 | 全部功能，GPL-3.0-or-later，在家裡和工作上都能用 | Apple 晶片上的 macOS 15 或更新版本；安裝程式已簽署並經公證 | 64 位元 Windows 10 或更新版本；安裝程式已簽署 | 純文字，每次最多 100 MiB，以及檔案；不含圖片 | 一律開啟[^rk] |
| [Deskflow](/compare/deskflow/) | 全部功能，附 OpenSSL 例外的 GPL-2.0[^dreadme] | Apple 晶片上 macOS 13 或更新版本，Intel 上 macOS 12 或更新版本；App 沒有經過公證[^dreadme] | Windows 10 v1809 或更新版本，另需 Visual C++ Redistributable[^dreadme] | 剪貼簿共用[^dreadme]；檔案：尚未查證 | TLS，預設開啟[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | 全部功能，GNU GPL 第 3 版[^lmlicense] | 有 Intel 和 ARM 的套件；App 沒有經過公證[^lmreadme]；最低 macOS 版本：尚未查證 | 安裝程式，或 `winget install lan-mouse`[^lmreadme]；最低 Windows 版本：尚未查證 | 目前還沒有[^lmreadme] | 所有流量，使用 DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/)，Free 版 | 個人使用，2 台電腦，每台一個螢幕[^smshop] | macOS 14-15 和 26-27[^smdl] | Windows 10 和 11[^smdl] | Free 版沒有[^smshop] | Free 版沒有：設定密碼後才會加密[^smnet]，而密碼功能只有付費版才有[^smshop] |

Input Leap 和 Barrier 是免費的[^illicense][^blicense]，也都寫明支援這兩種系統[^ilreadme][^breadme]，但兩者都不再繼續開發：Input Leap 的儲存庫已於 2026 年 7 月 26 日封存[^ilreadme]，Barrier 最後一份發行說明稱它已不再維護[^b240]。我們不會再用它們建立新的環境。如果你已經在用其中一個，請看[它們的頁面](/compare/input-leap-and-barrier/)。

## 常被提到，但並不合適的名稱

搜尋時你可能會遇到這四個名稱。它們各有各的用途，但沒有一個是免費的、能用任何滑鼠把 Mac 和 Windows 電腦連起來的程式。

- **Mouse Without Borders** 是免費的[^ptlicense]，但它的系統需求只列出 Windows[^ptinstall]。用於兩台 Windows 電腦時，它是[不錯的選擇](/compare/mouse-without-borders/)。
- **Universal Control** 連接 Mac 和 iPad[^uc]。Windows 電腦無法加入。
- **Synergy** 兩種系統都能執行，可以免費試用 30 天；之後是付費產品。例如 Synergy 3 Lite 售價 $49，一次付清[^spurchase]。
- **Logitech Flow** 可在 Windows 和 macOS 之間使用，但需要支援 Flow 的滑鼠[^flow]。如果你已經有這樣的滑鼠，可以先看看它。

## 你的兩台電腦該選哪一個

- **Apple 晶片的 Mac，而且要在兩台電腦之間複製檔案：** 漫鍵。它用平常的複製和貼上，在兩個方向上複製檔案和資料夾。這項功能在 Windows 上是新的，還需要更多測試。
- **Intel Mac，或低於 macOS 15 的系統：** Deskflow，Intel 上從 macOS 12 起，Apple 晶片上從 macOS 13 起[^dreadme]。漫鍵沒有適用於這些 Mac 的安裝程式。Lan Mouse 也有適用於 Intel Mac 的套件[^lmreadme]。
- **你經常複製很長的文字：** Deskflow。它的剪貼簿上限是一項以百萬位元組計的設定[^dconfig]。漫鍵每次複製最多可帶 100 MiB 的純文字，但複製長文字在漫鍵中是新功能，尚未在 Windows 上測試。
- **只需要游標和按鍵：** Lan Mouse 就能做到，只是沒有剪貼簿[^lmreadme]；ShareMouse 的 Free 版同樣可以，限個人使用[^smshop]。
- **工作用的電腦：** 漫鍵、Deskflow 或 Lan Mouse。免費的 ShareMouse 不適用於公司內使用，也不適用於能帶來收入的工作[^smfreeware]。

## 使用漫鍵時要知道的事

漫鍵是我們自己的程式。它是 Mousehop 的修改版，而 Mousehop 本身是 lan-mouse 的衍生版本[^rk]。用在這個組合上時，它有以下限制。圖片和格式化文字不會同步。它不會自動更新：每個新版本都要自己下載。2026-12-22 發布的 0.19.0 版是它的第一個公開版本，所以它的歷史比 Deskflow 短得多，後者可以追溯到 2001 年[^dreadme]。

好處是幾乎不用設定。在兩台電腦上都開啟它，把接著鍵盤和滑鼠的那台選為主控端，再把另一台拖進排列裡。通常不用輸入位址，沒有帳號，也沒有付費方案。

![漫鍵：點選「設為主控端」，再把兩台電腦的卡片拖進排列裡，它們就變成已連線的圖塊](/media/setup.en.webp)

[在 Mac 和 Windows 電腦之間共用鍵盤和滑鼠](/guides/share-keyboard-and-mouse-between-mac-and-windows/)介紹了具體步驟，包括 macOS 會詢問的權限。安裝程式在[下載頁面](/download/)。

[^rk]: RoamKey 0.19.2 版的 README，<https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>；加密在指南中有說明，<https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#encryption>。
[^dreadme]: Deskflow 儲存庫，README，<https://github.com/deskflow/deskflow>。
[^dconfig]: Deskflow 儲存庫，設定文件，<https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>。
[^lmreadme]: Lan Mouse 儲存庫，README，<https://github.com/feschber/lan-mouse>。
[^lmlicense]: Lan Mouse 儲存庫，授權檔案，<https://github.com/feschber/lan-mouse/blob/main/LICENSE>。
[^smshop]: ShareMouse 網站，附有版本比較表的商店頁面，<https://www.sharemouse.com/shop/>。
[^smdl]: ShareMouse 網站，下載頁面，<https://www.sharemouse.com/download/>。
[^smnet]: ShareMouse 文件，網路設定，<https://www.sharemouse.com/doc/settings/network/>。
[^smfreeware]: ShareMouse 網站，免費軟體政策，<https://www.sharemouse.com/shop/freeware/>。
[^ilreadme]: Input Leap 儲存庫，README 和封存通知，<https://github.com/input-leap/input-leap>。
[^illicense]: Input Leap 儲存庫，授權檔案，<https://github.com/input-leap/input-leap/blob/master/LICENSE>。
[^breadme]: Barrier 儲存庫，README，<https://github.com/debauchee/barrier>。
[^blicense]: Barrier 儲存庫，授權檔案，<https://github.com/debauchee/barrier/blob/master/LICENSE>。
[^b240]: Barrier，v2.4.0 的發行說明，<https://github.com/debauchee/barrier/releases/tag/v2.4.0>。
[^ptinstall]: Microsoft Learn，安裝 PowerToys，<https://learn.microsoft.com/en-us/windows/powertoys/install>。
[^ptlicense]: PowerToys 儲存庫，授權檔案，<https://github.com/microsoft/PowerToys/blob/main/LICENSE>。
[^uc]: Apple 支援，關於 Universal Control 的文章 102459，<https://support.apple.com/en-us/102459>。
[^spurchase]: Synergy 網站，購買頁面，<https://symless.com/synergy/purchase>。
[^flow]: Logitech，Flow 產品頁面，<https://www.logitech.com/en-us/software/flow.html>。
