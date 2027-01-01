---
title: 在 macOS、Windows 和 Linux 上安裝漫鍵，以及升級
description: 用 macOS 或 Windows 安裝程式、或在 Linux 上安裝漫鍵，設定權限與防火牆、讓它在登入時啟動，以及從舊版本升級。
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: 這一頁關於安裝與升級的標題，旁邊是深色背景上的漫鍵標誌
product: 0.19.5
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

請從[下載頁面](/download/)取得 macOS 或 Windows 的安裝程式並執行。Linux 目前還沒有套件，需要從原始碼建置漫鍵。漫鍵不會自動更新：要升級，請在每台電腦上結束漫鍵，把新版本直接安裝在舊版本上。設定、連線和授權都會保留。

## macOS

1. 下載 `.dmg`。它需要 Apple 晶片和 macOS 15 或更新版本。Intel 版 Mac 請[從原始碼建置](/docs/building-from-source/)。
2. 開啟 `.dmg`，把 `RoamKey.app` 拖曳到 `Applications`。
3. 啟動這個 App。正式版本以 Developer ID 簽署並經 Apple 公證，所以 macOS 開啟它時，不會出現針對未識別開發者 App 的警告。
4. 授予漫鍵所需的系統權限。「輔助使用」尚未允許時，會開啟一個**設定漫鍵**視窗。它列出「輔助使用」和「輸入監控」及其目前狀態，每一項都有一個**打開設定**按鈕，會跳到「系統設定」中對應的頁面。這個視窗會自動更新，全部允許後，漫鍵會自行重新啟動。

![Mac 上第一次開啟漫鍵時的引導視窗，漫鍵請求的兩項權限「輔助使用」和「輸入監控」都還沒有允許](/media/window-permissions.en.webp)

關於這些權限：

- 如果「輔助使用」已開啟，但「輸入監控」在約 10 秒後仍顯示「尚未允許」，視窗會提供一個**重新啟動漫鍵**按鈕。只有「輔助使用」，漫鍵就能運作。
- 提早關閉視窗沒有關係。下次啟動時會再檢查，只要「輔助使用」仍然缺少，就會再次顯示這個視窗。
- 第一次在 Finder 中貼上從另一台電腦複製的檔案時，macOS 還會詢問是否允許漫鍵控制 Finder；見[複製和拖曳檔案](/docs/copying-files/#copy-and-paste)。
- 不是從 `.app` 套件執行的開發版本，會請你結束後再重新打開，而不是自己重新啟動。

安裝好的 App 以選單列 App 的形式執行，不會顯示 Dock 圖示。請從選單列的項目開啟漫鍵視窗或結束漫鍵。

### 螢幕保護程式與已鎖定的 Mac

當這台 Mac 正在控制對方電腦時，漫鍵會避免 macOS 啟動閒置時的螢幕保護程式或關閉顯示器。游標一回到這台 Mac，這項作用就會結束。

如果被控制的對方電腦進入睡眠或中斷連線後，Mac 還是鎖定了，漫鍵會釋放擷取，並在那台對方電腦上顯示已確認的復原狀態。請使用直接接在 Mac 上的鍵盤：Shift 是無害的喚醒鍵。接著等待狀態出現，只有在對方電腦仍回報「Mac 已鎖定」時，才輸入 Mac 的密碼。這個對話框沒有密碼欄位，漫鍵也絕不會讀取或傳輸密碼。如果狀態變成「無法取得 Mac 狀態」，請把顯示器切換到 Mac，或改用 Touch ID、Apple Watch 或你的硬體輸入切換器。

## Windows

1. 下載 `-setup.exe` 並執行。它需要 64 位元 Windows 10 或更新版本，為目前的使用者安裝到 `%LOCALAPPDATA%\Programs\RoamKey`，不需要系統管理員權限。
2. 從安裝程式的最後一頁，或從「開始」功能表啟動漫鍵。

執行較新的安裝程式會取代已安裝的版本，並先關閉漫鍵。解除安裝會保留你的設定。

**通知區域。** 關閉漫鍵視窗並不會結束漫鍵。它會隱藏到通知區域（「系統匣」），並繼續共用輸入。

- 在系統匣圖示上按左鍵，可以顯示或隱藏漫鍵視窗。
- 按右鍵會出現**打開漫鍵**和**結束漫鍵**。只有從這個選單結束，才會停止共用輸入。
- Windows 11 預設會把新的系統匣圖示放進溢出的彈出視窗（`^` 箭頭）。請把漫鍵圖示從彈出視窗拖曳到工作列上，讓它保持顯示，或到「設定」→「個人化」→「工作列」→「其他系統匣圖示」中找到它。

**Windows 防火牆。** 漫鍵啟動時，如果防火牆還沒有這個程式的規則，它會要求一次系統管理員確認，並加入一條允許 `roamkey.exe` 使用 TCP 和 UDP 的輸入規則。如果你拒絕，漫鍵不會再問。之後要加入規則，請在提升權限的提示字元中執行 `roamkey firewall`；`roamkey firewall --remove` 會刪除它，`--dry-run` 則會列出指令。

**隨 Windows 啟動。** 漫鍵會自己註冊在你登入時啟動，不需要手動設定。見[登入時啟動](#launch-at-login)。

## Linux

漫鍵尚未被收錄到各發行版的套件庫（Arch、Fedora、nixpkgs）。請從原始碼建置，或使用 Nix flake，說明在 [flake README](https://github.com/xanto-ai/roamkey/blob/v0.19.5/nix/README.md) 中。步驟見[從原始碼建置漫鍵](/docs/building-from-source/)。

建置之後，下面的選用指令會安裝程式、App 圖示、桌面項目，以及 firewalld 的規則。這條規則只涵蓋 UDP；要傳長文字，請自行再開放相同編號的 TCP 連接埠。

```sh
# install roamkey (replace path/to/ with the correct path)
sudo cp path/to/roamkey /usr/local/bin/

# install app icon
sudo mkdir -p /usr/local/share/icons/hicolor/scalable/apps
sudo cp roamkey-gtk/resources/com.roamkey.RoamKey.svg /usr/local/share/icons/hicolor/scalable/apps

# update icon cache
gtk-update-icon-cache /usr/local/share/icons/hicolor/

# install desktop entry
sudo mkdir -p /usr/local/share/applications
sudo cp roamkey/com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

## 登入時啟動

漫鍵會在你登入時於背景啟動，所以只被控制的機器在重新開機後，不用任何人開啟 App 就已就緒。它以 `--hidden` 啟動：沒有主視窗，只有選單列或系統匣圖示。在 macOS 上，如果缺少系統權限，**設定漫鍵**視窗仍會出現。

它預設是開啟的。可以用設定視窗「一般」區塊中的**登入時啟動**關閉它，也可以在 `config.toml` 中設定 `launch_at_login = false`。每次啟動時，背景服務都會把登入項目與設定和目前的程式路徑比對，如果 App 被移動過，就會修正這個項目。

![設定視窗的「一般」群組：語言、主機名稱與連接埠、憑證指紋以及「登入時啟動」](/media/window-general.en.webp)

| 系統 | 登入項目所在位置 |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`，它用 `/usr/bin/open -g -a <bundle> --args --hidden` 開啟 `.app` 套件 |
| Windows | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 下的值 `RoamKey`，執行 `"<path>\roamkey.exe" --hidden` |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop`（預設為 `~/.config/autostart/`），執行 `roamkey --hidden` |

限制：

- Flatpak 版本不會自己註冊為登入時啟動，因為沙箱讓桌面看不到它的設定目錄和程式路徑。如果想要這項功能，請使用你的桌面環境的自動啟動設定。
- 如果你手動在 `config.toml` 中把 `launch_at_login` 設為 `false`，登入項目要等到漫鍵下次啟動時才會移除。設定視窗中的開關則會立即生效。
- 在 Windows 上，當程式路徑含有非 ASCII 字元（例如中文的使用者名稱）時，漫鍵無法可靠地讀取 `reg` 和 `netsh` 的輸出。這時它每次啟動都會重寫登入項目，而且即使規則已經存在，一次性的防火牆提示也可能再次出現。一切仍然正常運作。
- 從原始碼目錄執行的建置（程式路徑在 `target` 目錄之下，或在 macOS 上位於 `.app` 套件之外的任何地方），絕不會被註冊。

`--hidden` 在任何啟動方式下都有效（`roamkey --hidden`），環境變數 `ROAMKEY_HIDDEN` 也有相同的效果。在 Windows 上，如果無法建立系統匣圖示，主視窗仍會顯示，讓 App 保持可以接觸。背景服務會忽略這個旗標。

## 升級到新版本

漫鍵不會自動更新。請結束漫鍵，把新版本直接安裝在舊版本上，其他電腦也照做。所有電腦請使用相同的版本。

### 從手動設定連線的版本升級

你已有的連線和授權會繼續運作，不需要重新設定任何東西。漫鍵會根據設定的內容挑選畫面：

- 有連出連線的電腦會以**主控端**開啟，即使它同時也有已授權的連入電腦。
- 只有連入授權的電腦，會以**被控制**開啟。
- 兩者都沒有的電腦，會停在首頁畫面。

已授權的電腦視為這台電腦已經屬於的主控端：它會不經詢問就重新連線，其他任何主控端都必須先問你。當這樣的主控端出現、連線並宣告自己是主控端時，漫鍵會把它記錄為這台電腦的主控端。

現在，主控端會主動對每一個已啟用的連線保持連線，包括你手動新增的。以前，連線是在游標第一次移向那一側時才建立的。因此每個圖塊都會準確顯示已連線或離線的狀態。不是主控端的電腦，行為和以前一樣。

可以回到舊版本。舊版本會忽略新的設定鍵，照常讀取檔案，但它一儲存設定就會丟掉這些鍵。如果之後再次升級，角色會根據內容重新判斷，連線上記錄的指紋也會重新學習。這些鍵的說明在 [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md) 中。

### 從沒有排列畫布的版本升級

不需要重新設定任何東西。主控端第一次啟動時，漫鍵會依現有的內容建立排列：主控端位於中間，每個連線則放在它原本所在那一側的格子（`position`）。如果兩個連線原本在同一側，第二個會自動放置。排列會立即儲存。

已經存在的連線視為已接入，所以不必拖進來就會連線。你曾經選了不接入、之後也沒有接入的電腦，會再被詢問一次，因為過去這個選擇只在漫鍵執行期間保留。

漫鍵會繼續把 `position` 寫成緊鄰主控端的那一側，對於沒有緊鄰主控端的電腦則保持不變。因此沒有畫布的版本，仍然能在原來的那些側找到緊鄰主控端的電腦。回到這樣的版本會有這些後果：

- 沒有緊鄰主控端的電腦，在那裡無法擺放。每一台都會出現在它最後一次緊鄰主控端的那一側，可能疊在另一台電腦上，而且同一側的兩台電腦中，只有一台會被啟用。
- `[arrangement]` 表格和其他新的鍵會被忽略，並且在舊版本一儲存設定時就會遺失。當你再次升級時，排列會如上所述依 `position` 重新建立，所以更外圍的電腦必須重新移動。
- 如果你回到用**允許**和**忽略**來詢問新電腦、但還沒有畫布的版本，你選了不接入的電腦在重新啟動後會再被詢問。在更換主控端時一起過來、但還沒有連線的電腦，在那裡會顯示「等待你允許」。

## 從 Mousehop 升級

漫鍵和 Mousehop 使用不同的協定識別碼，無法互相連線。請一次把你所有電腦上的 Mousehop 都換成漫鍵。

漫鍵把設定放在 `$XDG_CONFIG_HOME/roamkey/`（在 Windows 上是 `%LOCALAPPDATA%\RoamKey\`）。前一個版本 Mousehop 使用 `mousehop` 目錄。漫鍵啟動時，如果滿足兩個條件，就會匯入 Mousehop 的設定：

- 漫鍵還沒有它自己的設定：沒有 `roamkey.pem`，而且 `config.toml` 不存在或是空的。
- Mousehop 目錄存在。

漫鍵接著會複製 Mousehop 的 `config.toml` 和它的憑證，並把憑證改名為 `roamkey.pem`。Mousehop 目錄不會被動到。如果複製失敗，不完整的檔案會被移除，下次啟動時會再次嘗試匯入。如果你傳入了 `--config`，或漫鍵已經有憑證或非空的 `config.toml`，就不會匯入任何東西。

因為憑證會被帶過來，指紋保持不變，連線和授權也保留原來的設定。見[共用的預設值](/docs/configuration/#sharing-defaults)。
