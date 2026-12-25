---
title: "在 Linux 上使用漫鍵：Wayland、X11 與從原始碼建置"
description: 漫鍵在 Linux 的 Wayland 和 X11 下能做什麼、哪些功能還不能用，以及因為沒有套件，要如何從原始碼建置。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這份教學的標題，旁邊是漫鍵標誌
topic: t005
product: 0.19.2
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

漫鍵可在 Linux 上執行，但目前還沒有套件，需要從原始碼建置。在 Wayland 下，Linux 電腦可以控制其他電腦，也可以被控制；在 X11 下只能被控制。剪貼簿文字可用。Linux 尚未支援複製檔案，排列多台電腦也還沒有在 Linux 上測試。

## 在 Linux 上哪些功能可用

| 功能 | 在 Linux 上 |
| --- | --- |
| 控制其他電腦 | Wayland 下可以，X11 下不行 |
| 被控制 | Wayland 和 X11 下都可以 |
| 剪貼簿文字 | 支援 |
| 複製與拖曳檔案 | 尚未支援 |
| 排列多台電腦 | 尚未測試 |
| 安裝程式或套件 | 沒有，需從原始碼建置 |

三種系統的同一張表，在[系統支援](/docs/os-support/)中。

![接在中間那台 Windows 電腦上的一組鍵盤和滑鼠，同時控制一台 Mac 筆記型電腦和一台 Linux 電腦；含 Linux 的多台排列尚未測試](/media/three-systems.webp)

## 在 Wayland 下

支援這些桌面環境：

- GNOME 45 或更新版本
- KDE Plasma 6.1 或更新版本
- 多數以 wlroots 為基礎的合成器，包括 Sway 1.8 或更新版本、Hyprland 和 Wayfire

漫鍵會依桌面環境，自己選擇讀取和重播輸入的方式。在 GNOME 和 KDE Plasma 上，它使用 libei，而重播輸入時，也可以使用桌面的 `RemoteDesktop` portal。在 wlroots 合成器上，它用 layer-shell 協定讀取輸入，用 wlroots 的虛擬指標和虛擬鍵盤協定重播輸入。

三個已知問題：

- **wlroots 合成器上的輔助鍵。** 不支援 libei 的 wlroots 合成器，在作為被控制的電腦時，只有當送出輸入的電腦使用 layer-shell 方式，才會處理 Ctrl、Shift、Alt 和 Super 這幾個輔助鍵。換成其他傳送端，這些鍵就無法使用。
- **Wayfire。** 請使用較新的版本，並在 Wayfire 設定中把 `shortcuts-inhibit` 加入外掛清單。沒有它，漫鍵就無法讀取輸入。
- **排列多台電腦。** 畫布、連續越過多台電腦和桌布圖塊，都還沒有在 Linux 上測試。它們在那裡可能無法如說明運作。

## 在 X11 下

在 X11 下，漫鍵可以重播輸入，但無法讀取輸入。實際上，X11 電腦可以被執行 macOS、Windows 或 Wayland 下 Linux 的主控端控制，而它自己的鍵盤和滑鼠不能移到其他電腦上。在 X11 下讀取輸入列在開發計畫中，尚未完成。

## 從原始碼建置

漫鍵尚未收錄在 Arch、Fedora 或 nixpkgs 的套件庫中。你需要 Rust，以及 GTK 4 和 libadwaita 的開發套件。之後用一行指令就能建置並安裝：

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

程式會放在 `~/.cargo/bin`。Debian 和 Ubuntu、Arch、Fedora 和 Nix 的套件名稱，見[從原始碼建置](/docs/building-from-source/)。

## 建置之後

- **啟動。** 執行 `roamkey`。視窗會開啟，步驟和其他系統相同：見[開始使用](/docs/getting-started/)。
- **防火牆。** 除非你選了其他連接埠，漫鍵使用 UDP 連接埠 4252，長文字使用相同編號的 TCP 連接埠。請執行 `sudo roamkey firewall`。使用 ufw 或 firewalld 時，它會自己加入規則；使用 nftables 或 iptables 時，它只會印出指令，由你自己執行。它只開放 UDP。要傳長文字，請自行再開放相同編號的 TCP 連接埠。
- **登入時啟動。** 漫鍵會用 `~/.config/autostart/` 中的一個檔案，自己註冊為登入時啟動。從原始碼目錄的 `target` 目錄執行的那一份，絕不會被註冊。
- **不開視窗。** `roamkey daemon` 會讓漫鍵在背景執行，例如當作 systemd 使用者服務。見[命令列](/docs/command-line/)。
- **設定與記錄檔。** 設定檔是 `~/.config/roamkey/config.toml`，記錄檔在 `~/.local/state/roamkey/`。見[設定](/docs/configuration/)。

## 還不能用的部分

- **檔案。** Linux 電腦不參與複製或拖曳檔案。鍵盤、滑鼠和剪貼簿文字照常運作。在其他電腦的設定中，**傳送檔案**和**接收檔案**無法用於 Linux 電腦：它們是灰色的。
- **長文字，尚未測試。** 複製超過幾 KB 的文字是新功能，尚未在 Linux 上測試。它還有一些只適用於 Linux 的限制，列在[剪貼簿同步](/docs/clipboard-sync/#long-text)中。
- **在 X11 下當主控端。** 見上文。
- **套件。** 目前還沒有 Linux 套件，漫鍵也不會自動更新。要升級，請結束漫鍵，建置新版本，再安裝在舊版本上。所有電腦請使用相同的版本。
- **部分文字沒有你的語言。** 桌面項目只有英文、德文和簡體中文。

漫鍵有好幾個部分還沒有在 Linux 上測試。如果有功能在你的桌面環境上無法使用，請[在 GitHub 上開一個 issue](https://github.com/xanto-ai/roamkey/issues)，並寫明你的發行版、你的桌面環境，以及工作階段是 Wayland 還是 X11。來自 Linux 桌面的回報，現在最有幫助。
