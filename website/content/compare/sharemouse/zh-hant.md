---
title: 漫鍵與 ShareMouse 比較
description: ShareMouse 是適用於 Windows 和 macOS 的商業軟體，另有供個人使用的免費版。它的各個版本與漫鍵相比如何，並附有資料來源。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這份比較的標題，旁邊是漫鍵標誌
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouse 是適用於 Windows 和 macOS 的商業軟體，分為 Free、Standard 和 Professional 三個版本[^shop][^dl]。漫鍵是適用於 macOS、Windows 和 Linux 的免費、開放原始碼軟體，只有一個版本。ShareMouse 適合使用 Windows 和 macOS、想要更豐富的剪貼簿、螢幕功能和沒有主控端的設定方式、並且願意為此購買付費版本的人。漫鍵適合想要一個免費程式、加密一律開啟、工作上和 Linux 上也能用的人。

![漫鍵：三台電腦配三個鍵盤和三個滑鼠；其中兩組離開了桌面，剩下的一組就足以供三台電腦使用](/media/one-desk.webp)

## 並排比較

| | 漫鍵 | ShareMouse |
| --- | --- | --- |
| 價格與授權 | 免費。GPL-3.0-or-later。沒有付費方案，電腦數量不設上限。 | 商業軟體，分三個版本：Free、Standard 和 Professional。付費版本是一次付費、終身有效的授權，包含 12 個月的維護；沒有退款政策[^shop]。Standard 和 Professional 的價格：尚未查證。Free 版供個人使用[^home]。電腦數量：Free 2 台、Standard 2 台、Professional 最多 9 台[^shop]。下載版可以試用所有功能 30 分鐘，重新啟動後再試用 30 分鐘[^dl]。 |
| 作業系統 | macOS 15 或更新版本（Apple 晶片）和 64 位元 Windows 10 或更新版本有安裝程式。Linux 需從原始碼建置，適用於 Wayland 桌面；在 X11 下，Linux 電腦可以被控制，但不能控制其他電腦。 | "ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27"[^dl]。不相容於 Linux，目前也沒有計畫；沒有 iPhone、iPad 或 Android 版本[^faq]。 |
| 帳號或特殊硬體 | 不需要帳號，也沒有授權金鑰。主控端是接著鍵盤和滑鼠的電腦。 | 是否需要帳號：尚未查證；我們讀過的頁面都沒有提到。付費版本在啟用授權時，需要短暫連上網際網路。ShareMouse 用於區域網路，無法跨網際網路使用[^faq]。 |
| 剪貼簿與檔案 | 單次最多 100 MiB 的純文字。macOS 和 Windows 上的檔案和資料夾（Windows 上是新功能，還需要更多測試；Linux 尚未支援）。圖片和格式化文字不會同步。 | 在付費版本中，剪貼簿可以帶 "formatted text, bitmaps, files and folders containing multiple files"[^features]。檔案和資料夾可以拖放[^drag]，Mac 和 Windows 之間也可以[^shop]。剪貼簿是在你於目標電腦上按下專用的貼上快速鍵時傳輸的，而不是在複製的那一刻[^clip]。Free 版沒有剪貼簿共用，也沒有檔案拖放[^shop]。 |
| 加密 | 一律開啟：鍵盤和滑鼠操作使用 DTLS，檔案使用 TLS。 | 加密隨選用的密碼保護提供[^features]。設定密碼會開啟網路資料的 AES 128（CBC 模式）加密：鍵盤輸入、滑鼠座標、剪貼簿傳輸和檔案傳送[^net]。密碼保護只有 Standard 和 Professional 才有[^shop]。 |
| 設定 | 在每台電腦上開啟漫鍵，在接著鍵盤和滑鼠的那台點選**設為主控端**。其他電腦會自己被找到；把每一台拖進排列裡，放到它在你桌上的位置。 | 預設情況下，ShareMouse 會自動把區域網路上其他的 ShareMouse 安裝都加入設定中[^net]。它自稱 "Zero configuration"，並會自己判斷螢幕的位置。沒有固定的主控端：任何一台電腦都可以控制其他電腦[^features]。手動排列螢幕：尚未查證。 |
| 維護 | 0.19.2 版於 2026-12-25 發布。第一個公開版本是 0.19.0，於 2026-12-22 發布。漫鍵不會自動更新。 | 下載頁面顯示 Windows 和 Mac 的版本都是 7.0.33，兩者都發布於 12/15/2026[^dl]。 |

## 什麼時候 ShareMouse 是更好的選擇

- **你想在剪貼簿中放格式化文字、圖片和資料夾。** ShareMouse 的付費版本可以傳送格式化文字、點陣圖、檔案和資料夾[^features]。漫鍵同步純文字和檔案，不同步圖片或格式化文字。
- **你想從任何一個鍵盤操作。** ShareMouse 沒有固定的主控端，任何一台電腦都可以控制其他電腦[^features]。在漫鍵中，只有主控端的鍵盤和滑鼠會移到其他電腦；另一台電腦要用**改由這台電腦當主控端**來接手。
- **你想讓它自己設定好。** ShareMouse 會自己加入區域網路上的其他安裝[^net]，並判斷螢幕的位置[^features]。
- **你需要它的螢幕功能。** 版本比較表列出在 Professional 版中，可以讓一台螢幕在多台電腦之間共用、鎖定電腦並一起啟動它們的螢幕保護程式，以及對遠端 Windows 電腦傳送 CTRL-ALT-DEL[^shop]。
- **你的 Mac 執行 macOS 14。** ShareMouse 列出 macOS 14-15 和 26-27[^dl]。漫鍵的安裝程式需要 Apple 晶片和 macOS 15 或更新版本。
- **你想要可攜版。** ShareMouse 的下載頁面為 Windows 和 Mac 提供可攜版（Portable Edition）[^dl]。

## 什麼時候漫鍵是更好的選擇

- **你在工作上使用。** 漫鍵對所有人只有一種授權。ShareMouse 的 Free 版供個人使用者使用[^home]；如果螢幕合計超過兩個、在公司或組織中使用、使用了付費功能，或是你靠這份工作賺取收入，就需要付費版本[^freeware]。
- **你希望在任何情況下都有加密。** 漫鍵一律以 DTLS 加密鍵盤和滑鼠操作，以 TLS 加密檔案。在 ShareMouse 中，設定密碼後才開始加密[^net]，而密碼保護屬於付費版本[^shop]。
- **桌上有 Linux 電腦。** 漫鍵在 Linux 上從原始碼建置，並支援 Wayland 桌面。ShareMouse 不相容於 Linux[^faq]。
- **你有很多電腦。** 漫鍵對電腦數量沒有上限。ShareMouse Professional 最多允許 9 台，另外兩個版本則是 2 台[^shop]。
- **你想閱讀原始碼。** 漫鍵是依 GPL-3.0-or-later 授權的自由軟體，程式碼是公開的。

漫鍵也有它自己的限制：圖片和格式化文字不會同步，而複製檔案到 Windows 或從 Windows 複製是新功能。

## 如何換用

漫鍵有主控端，所以請先決定哪一台電腦接著鍵盤和滑鼠。

1. 從[下載頁面](/download/)在每台電腦上安裝漫鍵。
2. 在接著鍵盤和滑鼠的電腦上點選**設為主控端**。
3. 把每一台你認得的電腦的卡片拖進排列裡。在那之前，新的電腦什麼也收不到。
4. 拖曳圖塊，直到它們符合你的桌面。

之後如果要改用另一個鍵盤操作，請在那台電腦上點選**改由這台電腦當主控端**；排列會保持不變。見[更換主控端](/docs/changing-the-host/)和[剪貼簿同步](/docs/clipboard-sync/)。其他程式見[總覽](/compare/software-kvm-overview/)。

![漫鍵被控制電腦的視窗：已連線到主控端，有「中斷連線」和「改由這台電腦當主控端」按鈕](/media/window-member.en.webp)

[^home]: ShareMouse 網站，首頁，<https://www.sharemouse.com/>。
[^shop]: ShareMouse 網站，附有版本比較表的商店頁面，<https://www.sharemouse.com/shop/>。
[^freeware]: ShareMouse 網站，Free 版的條款，<https://www.sharemouse.com/shop/freeware/>。
[^dl]: ShareMouse 網站，下載頁面，<https://www.sharemouse.com/download/>。
[^faq]: ShareMouse 網站，常見問題，<https://www.sharemouse.com/faq/>。
[^features]: ShareMouse 網站，功能，<https://www.sharemouse.com/features/>。
[^clip]: ShareMouse 網站，剪貼簿共用，<https://www.sharemouse.com/features/clipboard-sharing/>。
[^drag]: ShareMouse 文件，拖放，<https://www.sharemouse.com/doc/drag-drop/>。
[^net]: ShareMouse 文件，網路設定，<https://www.sharemouse.com/doc/settings/network/>。
