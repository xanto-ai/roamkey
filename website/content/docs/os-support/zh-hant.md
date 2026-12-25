---
title: "漫鍵在 macOS、Windows 和 Linux 上：各系統支援什麼"
description: 漫鍵支援哪些系統和 Linux 桌面環境、各自能做什麼、已知問題，以及漫鍵在每個桌面環境上使用的後端。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這一頁關於支援系統的標題，旁邊是深色背景上的漫鍵標誌
product: 0.19.2
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

漫鍵可在 macOS、Windows 和 Linux 上執行。macOS 和 Windows 有安裝程式，Linux 需要從原始碼建置。Linux 在受支援的 Wayland 桌面下可以當主控端，在 X11 下只能被控制。複製檔案可在 macOS 和 Windows 上使用，Linux 尚未支援。沒有手機或平板的版本。

## 各系統支援的功能

| 功能 | macOS | Windows | Linux |
| --- | --- | --- | --- |
| 控制其他電腦 | 支援 | 支援 | 支援 Wayland，不支援 X11 |
| 被控制 | 支援 | 支援 | 支援 Wayland 與 X11 |
| 剪貼簿文字 | 支援 | 支援 | 支援 |
| 複製與拖曳檔案 | 支援 | 新功能，仍需測試 | 尚未支援 |
| 排列多台電腦 | 支援 | 支援 | 尚未測試 |

剪貼簿同步涵蓋單次最多 100 MiB 的純文字，以及檔案。圖片和格式化文字不會同步。

![接在中間那台 Windows 電腦上的一組鍵盤和滑鼠，同時控制一台 Mac 筆記型電腦和一台 Linux 電腦；含 Linux 的多台排列尚未測試](/media/three-systems.webp)

## 支援的系統與桌面環境

- **macOS**：安裝程式需要 Apple 晶片和 macOS 15 或更新版本。Intel 版 Mac 請從原始碼建置漫鍵。
- **Windows**：安裝程式需要 64 位元 Windows 10 或更新版本。
- **Linux**：GNOME 45 或更新版本、KDE Plasma 6.1 或更新版本，以及多數以 wlroots 為基礎的合成器，包括 Sway 1.8 或更新版本、Hyprland 和 Wayfire。目前還沒有 Linux 套件，見[從原始碼建置漫鍵](/docs/building-from-source/)。

安裝方式見[安裝漫鍵](/docs/installation/)。

## 已知問題

- **X11** 目前只有輸入模擬。在 X11 下的電腦只能用在接收端：它可以被控制，但不能控制其他電腦。
- **Sway 和其他以 wlroots 為基礎的合成器。** 接收端沒有 libei 的合成器，目前在用戶端不處理輔助鍵事件。這時，如果傳送端的電腦沒有使用 `layer-shell` 後端，Ctrl、Shift、Alt 和 Super 鍵就無法使用。
- **Wayfire。** 請使用較新版本的 [Wayfire](https://github.com/WayfireWM/wayfire)（必須比 10 月 23 日更新），並在你的 Wayfire 設定中，把 `shortcuts-inhibit` 加入外掛清單。否則輸入擷取無法運作。
- **Windows。** 如果那台機器沒有接上真正的滑鼠，在向 Windows 系統傳送輸入時，滑鼠游標是看不見的。
- **排列電腦。** 畫布、連續越過多台電腦和桌布圖塊，在 Linux 上尚未測試，可能無法如這裡所述運作。排列的其他限制見[排列你的電腦](/docs/arranging-computers/#limits)。
- **長文字。** 複製超過幾 KB 的文字是新功能。目前只在 macOS 上測試過，尚未在 Windows 或 Linux 上測試，在 Linux 上還有一些自己的限制；見[長文字](/docs/clipboard-sync/#long-text)。
- **檔案。** 複製和拖曳檔案的限制見[複製與拖曳檔案](/docs/copying-files/)。

## 手機與平板

漫鍵是適用於 macOS、Windows 和 Linux 的桌面軟體。沒有手機或平板的版本。

## 擷取與模擬後端

要送出事件，電腦需要輸入擷取後端。要接收事件，電腦需要輸入模擬後端和輸入擷取後端。漫鍵會依目前的桌面環境或合成器，自動選擇合適的後端。

### 輸入模擬

| 桌面環境 | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | 支援 | | | | | |
| Wayland (KDE) | | 支援 | 支援 | | | |
| Wayland (GNOME) | | 支援 | 支援 | | | |
| Windows | | | | 支援 | | |
| macOS | | | | | 支援 | |
| X11 | | | | | | 支援 |

- `wlroots` 使用 [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) 和 [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1) 協定。多數以 wlroots 為基礎的合成器都有這兩項協定。
- `libei` 使用 [libei](https://gitlab.freedesktop.org/libinput/libei)。GNOME 45 或更新版本，以及 KDE Plasma 6.1 或更新版本可用。
- `xdp` 使用 [freedesktop remote-desktop portal](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop)。GNOME 和 Plasma 可用。
- `x11`、`windows` 和 `macos` 分別是 X11 工作階段、Windows 和 macOS 的後端。

### 輸入擷取

| 桌面環境 | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | 支援 | | | | |
| Wayland (KDE) | 支援 | 支援 | | | |
| Wayland (GNOME) | | 支援 | | | |
| Windows | | | 支援 | | |
| macOS | | | | 支援 | |
| X11 | | | | | 尚未支援 |

- `layer-shell` 使用 [layer-shell 協定](https://wayland.app/protocols/wlr-layer-shell-unstable-v1)，在顯示器的邊緣建立一個 1 像素寬的視窗來擷取游標。
- `libei` 使用 [libei](https://gitlab.freedesktop.org/libinput/libei)。GNOME 45 或更新版本，以及 KDE Plasma 6.1 或更新版本可用。
- `windows` 和 `macos` 分別是 Windows 和 macOS 上輸入擷取的後端。
- `x11` 擷取目前還不能用，正在開發中。
- 在 Hyprland 上，漫鍵會自動優先使用 `layer-shell` 擷取，因為那裡的螢幕熱插拔可能會干擾透過 portal 的擷取。明確指定後端時，仍以指定的為準。
- 執行目前版本的電腦會交換完整的螢幕配置。進入螢幕、從螢幕返回，以及放置游標，這時都會依照真實的外緣，即使螢幕呈階梯狀排列或位於負座標也一樣。較舊的對方電腦仍使用包住所有顯示器的矩形。
- 在 `layer-shell` 上，當漫鍵把游標交還給這台電腦、作為本機的備用做法時，如果合成器支援虛擬指標輸入，它會在釋放指標鎖定後，把游標放在目前的顯示器邊緣。其他合成器則使用指標鎖定的位置提示。
