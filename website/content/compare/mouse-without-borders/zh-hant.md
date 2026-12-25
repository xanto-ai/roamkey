---
title: "Mouse Without Borders 與 Mac：漫鍵如何比較"
description: Mouse Without Borders 是 PowerToys 的一部分，而 PowerToys 的需求只列出 Windows。它和漫鍵在 macOS、Windows 和 Linux 上的比較，並附有資料來源。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這份比較的標題，旁邊是漫鍵標誌
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Borders 是 Microsoft PowerToys 內的一項工具，PowerToys 是 Microsoft 提供的一組免費、開放原始碼的公用程式[^pt]。它可以用一套鍵盤和滑鼠控制最多四台電腦[^mwb]，而 PowerToys 的系統需求只列出 Windows[^ptinstall]。漫鍵可在 macOS、Windows 和 Linux 上執行。如果桌上每台電腦都執行 Windows，而且不超過四台，Mouse Without Borders 很適合[^mwb]。漫鍵適合桌上還有 Mac 或 Linux 電腦，或是電腦超過四台的情況。

![漫鍵：游標從 Mac 移到 Windows 電腦，用同一個鍵盤在那裡輸入文字，然後游標再移回來](/media/mac-windows.webp)

## 並排比較

| | 漫鍵 | Mouse Without Borders |
| --- | --- | --- |
| 價格與授權 | 免費。GPL-3.0-or-later。 | 免費且開放原始碼，屬於 Microsoft PowerToys 的一部分[^pt]。PowerToys 採用 MIT 授權[^ptlicense]。 |
| 作業系統 | macOS 15 或更新版本（Apple 晶片）和 64 位元 Windows 10 或更新版本有安裝程式。Linux 需從原始碼建置，適用於 Wayland 桌面；在 X11 下，Linux 電腦可以被控制，但不能控制其他電腦。 | Windows 11，或 Windows 10 2004 版（20H1，組建 19041）或更新版本，處理器為 x64 或 ARM64。需求只列出 Windows；該頁面沒有提到 macOS 或 Linux[^ptinstall]。 |
| 帳號或特殊硬體 | 不需要帳號。主控端是接著鍵盤和滑鼠的電腦。電腦數量不設上限。 | 是否需要帳號：尚未查證；該頁面沒有提到。兩台電腦以安全金鑰連結：在一台電腦上產生，再連同第一台電腦的名稱，輸入到另一台。最多四台電腦[^mwb]。 |
| 剪貼簿與檔案 | 單次最多 100 MiB 的純文字。macOS 和 Windows 上任何大小的檔案和資料夾（Windows 上是新功能，還需要更多測試；Linux 尚未支援）。圖片和格式化文字不會同步。 | 剪貼簿是共用的，檔案可以在機器之間傳輸。檔案是透過剪貼簿複製的，上限為 100 MB。單一檔案可以複製貼上，也可以拖放，但拖放對網路檔案無效。資料夾和多個檔案必須先放進 zip 檔[^mwb]。透過剪貼簿傳圖片：尚未查證。 |
| 加密 | 一律開啟：鍵盤和滑鼠操作使用 DTLS，檔案使用 TLS。 | 尚未查證。文件說明了安全金鑰，但沒有說明連線是否加密[^mwb]。 |
| 設定 | 在每台電腦上開啟漫鍵，在接著鍵盤和滑鼠的那台點選**設為主控端**。其他電腦會自己被找到；把每一台拖進排列裡，放到它在你桌上的位置。 | 在 PowerToys 設定中進行。你要手動輸入另一台電腦的名稱和安全金鑰，再拖曳裝置圖示排好順序；排列方式是一列，或 2 乘 2 的網格。它可以安裝為服務，這樣也能控制鎖定畫面和以提升權限執行的程式；Microsoft 警告這會帶來額外的安全風險[^mwb]。自動探索：尚未查證。 |
| 維護 | 0.19.2 版於 2026-12-25 發布。第一個公開版本是 0.19.0，於 2026-12-22 發布。漫鍵不會自動更新。 | PowerToys 的最新版本是 "Release v0.103.3551"，發布於 2026-12-22[^ptlatest]。儲存庫沒有封存，最後一次推送是 2026-12-24[^ptrepo]。文件頁面最後更新於 2026-06-13[^mwb]。 |

## 什麼時候 Mouse Without Borders 是更好的選擇

- **每台電腦都執行 Windows。** Mouse Without Borders 來自 Microsoft，不用花錢，而且是 PowerToys 的一部分[^pt]。
- **你想同時在所有電腦上打字。** 一個快速鍵會把相同的輸入送給每一台電腦，另一個快速鍵會把全部鎖定[^mwb]。
- **你需要鎖定畫面或提升權限的程式。** 安裝為服務後，Mouse Without Borders 可以控制鎖定畫面和以提升權限執行的程式[^mwb]。
- **你有 ARM64 處理器的 Windows PC。** PowerToys 列出 x64 和 ARM64[^ptinstall]。漫鍵的 Windows 安裝程式是 x64 版本。
- **你的電腦不超過四台，而且一次只傳一個檔案。** 在這些限制之內，剪貼簿和最大 100 MB 的單一檔案都涵蓋了[^mwb]。

## 什麼時候漫鍵是更好的選擇

- **桌上有 Mac 或 Linux 電腦。** 漫鍵有 macOS 和 Windows 的安裝程式，在 Linux 上則從原始碼建置。這樣一套鍵盤滑鼠就能跨這三種系統使用。教學[讓 Mac 和 Windows 電腦共用一套鍵盤滑鼠](/guides/share-keyboard-and-mouse-between-mac-and-windows/)說明了設定方式。
- **你有超過四台電腦。** 漫鍵對電腦數量沒有上限。你把它們放在畫布上，四邊都能放，游標可以連續越過好幾台。
- **你要複製資料夾或許多檔案。** 在 macOS 和 Windows 之間，漫鍵可以複製一個或多個、任何大小的檔案，以及整個資料夾；它們在你貼上時才會傳送。在 Windows 上這是新功能，還需要更多測試。見[複製檔案](/docs/copying-files/)。
- **你想確定連線有加密。** 漫鍵一律以 DTLS 加密鍵盤和滑鼠操作，以 TLS 加密檔案，每台電腦都有自己的憑證。
- **你不想輸入名稱和金鑰。** 主控端會自己在區域網路上找到其他電腦，而新的電腦在你把它拖進排列裡之前什麼也收不到。

漫鍵也有它自己的限制：圖片和格式化文字不會同步，而複製檔案到 Windows 或從 Windows 複製是新功能。

## 如何換用

如果每台電腦都執行 Windows，而且現在的設定符合你的需求，就不需要更換。當有 Mac 加入桌面時，漫鍵要裝在每一台電腦上，包括 Windows PC。

1. 從[下載頁面](/download/)下載安裝程式。Windows 安裝程式不需要系統管理員權限。第一次啟動時，如果 Windows 防火牆還沒有漫鍵的規則，漫鍵會要求一次系統管理員確認，並加入一條。
2. 在接著鍵盤和滑鼠的電腦上點選**設為主控端**，再把其他每一台拖進排列裡。在 Mac 上，macOS 會先請你允許「輔助使用」和「輸入監控」。

![漫鍵：主控端視窗：畫布上有一台已連線的電腦，下方是兩台新電腦的卡片，正等著接入](/media/window-allow.en.webp)

[開始使用](/docs/getting-started/)有每一個步驟，[總覽](/compare/software-kvm-overview/)則列出其他程式。

[^pt]: Microsoft Learn，Microsoft PowerToys，<https://learn.microsoft.com/en-us/windows/powertoys/>。
[^mwb]: Microsoft Learn，Mouse Without Borders，<https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>。
[^ptinstall]: Microsoft Learn，安裝 PowerToys，<https://learn.microsoft.com/en-us/windows/powertoys/install>。
[^ptlicense]: PowerToys 儲存庫，授權檔案，<https://github.com/microsoft/PowerToys/blob/main/LICENSE>。
[^ptlatest]: GitHub 介面，PowerToys 的最新版本，<https://api.github.com/repos/microsoft/PowerToys/releases/latest>。
[^ptrepo]: GitHub 介面，PowerToys 儲存庫，<https://api.github.com/repos/microsoft/PowerToys>。
