---
title: 從命令列或以背景服務的方式執行漫鍵
description: 開啟視窗、命令列介面和常駐程式模式的 roamkey 指令、防火牆連接埠、systemd 服務，以及記錄檔的位置。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這一頁關於命令列的標題，旁邊是深色背景上的漫鍵標誌
product: 0.19.5
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

執行 `roamkey` 會開啟視窗。`roamkey cli` 可以使用命令列介面的指令，`roamkey daemon` 則讓漫鍵在背景持續執行、不開視窗，例如當作 systemd 服務。漫鍵一律把記錄寫入檔案，所以即使不是從終端機啟動，也有記錄可查。

## 開啟視窗

預設情況下，執行 `roamkey` 時會開啟 GTK 前端。接下來的步驟見[如何設定漫鍵](/docs/getting-started/)：在每台電腦上開啟漫鍵，在接著鍵盤和滑鼠的那台點選**設為主控端**，並把每一台你認得的電腦從**待接入的電腦**區塊拖進排列裡。

如果探索找不到某台電腦，請在**設定**中用 IP 位址新增；見[新增電腦](/docs/adding-a-computer/#add-a-computer-by-ip-address)。已授權的指紋可以保存在設定檔中；見[設定檔](/docs/configuration/)。

要不開主視窗就啟動，請執行 `roamkey --hidden`；見[登入時啟動](/docs/installation/#launch-at-login)。

## 命令列介面

傳入 `cli` 作為引數，就能使用命令列介面。要列出可用的指令：

```sh
roamkey cli help
```

![在終端機輸入的三個指令：roamkey cli help、roamkey firewall 和 roamkey daemon](/media/terminal-commands.webp)

要查看某個指令的用法：

```sh
roamkey cli <cmd> help
```

接入新電腦或選擇不接入，沒有對應的命令列指令，要在主控端視窗中進行。

已知限制：在 Windows 上，用 `roamkey cli` 送出的指令可能會遺失。

## 常駐程式模式

漫鍵可以用常駐程式模式啟動，讓它在背景持續執行，例如放在 systemd 服務中。請使用 `daemon` 子指令：

```sh
roamkey daemon
```

## 在 Windows 上

`roamkey.exe` 是圖形介面的應用程式，所以只有在你給它要做的事時，它才會輸出到終端機：`roamkey.exe cli list`、`roamkey.exe --help`、`roamkey.exe daemon`。在提示字元中單打 `roamkey.exe`，它會保持安靜並與終端機分離，所以關閉那個終端機不會把 App 一起關掉。設定 `ROAMKEY_LOG_LEVEL`（例如設為 `debug`），可以讓圖形介面的啟動仍然把記錄輸出到終端機。

和任何 Windows 圖形介面程式一樣，提示字元會立即返回，不會等指令執行完畢。

只有 `roamkey daemon` 在執行時，不會顯示 Windows 通知，因為那些通知是漫鍵 App 的通知區域氣球。

## 防火牆與連接埠

如果某台電腦仍然沒有出現，請確認你的防火牆已開放 UDP 連接埠 `4252`（或你選擇的連接埠）。在電腦之間複製檔案和長文字，也需要開放相同編號的 TCP 連接埠。自動探索另外還需要區域網路讓多點傳送（mDNS）通過。

在 Windows 上，漫鍵會自己加入防火牆規則；見[安裝漫鍵](/docs/installation/#windows)。在 Linux 上，請執行 `sudo roamkey firewall`。使用 ufw 或 firewalld 時，它會自己加入規則；使用 nftables 或 iptables 時，它只會印出指令，由你自己執行。它只開放 UDP。要傳長文字，請自行再開放相同編號的 TCP 連接埠。

## Systemd 服務

要讓漫鍵隨圖形工作階段自動啟動，請使用原始碼中的 [systemd 服務檔](https://github.com/xanto-ai/roamkey/blob/v0.19.5/service/roamkey.service)。把檔案複製到 `~/.config/systemd/user/`，並啟用服務：

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

請確認檔案中的 `ExecStart=/usr/bin/roamkey daemon` 指向實際的 `roamkey` 執行檔。如果執行檔不在 `/usr/bin` 之下，例如是你手動安裝的，請修改它。

在 Linux 的系統匣中選擇**結束漫鍵**，會停止正在執行的使用者服務，但不會停用它。因此已啟用的服務會在下次圖形工作階段時自動再次啟動。

## 記錄檔

漫鍵一律把記錄寫入檔案，同時也寫到 stderr。即使 App 是從 Dock、Finder、登入項目或「開始」功能表啟動、而 stderr 會被丟棄，也有記錄可以檢查。

| 系統 | 目錄 |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/`（預設為 `~/.local/state/roamkey/`） |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

背景服務寫入 `roamkey.log`，視窗寫入 `roamkey-gui.log`。每個檔案在達到 20 MiB 時輪替，並保留三個較舊的世代（`roamkey.log.1` 最新），所以記錄總共不會超過約 160 MiB。當機記錄會寫入同一個目錄中的 `panic.log`；在 Windows 上是 `%LOCALAPPDATA%\RoamKey\logs\panic.log`。

有兩個環境變數可以改變這些行為：

- `ROAMKEY_LOG_LEVEL` 設定篩選條件，使用 `env_logger` 語法。預設為 `info`，再加上處理越過邊緣和交接的程式碼（`roamkey::capture`、`roamkey::emulation`、`roamkey_input_capture`）的 `debug`。
- `ROAMKEY_LOG_FILE=0` 會關閉檔案，只記錄到 stderr。
