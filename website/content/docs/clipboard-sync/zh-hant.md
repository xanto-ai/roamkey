---
title: 剪貼簿同步如何在你的電腦之間運作
description: 漫鍵的剪貼簿同步會傳送什麼、每個方向和每台電腦各自的開關、如何不讓密碼管理工具被同步，以及它的限制。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這一頁關於剪貼簿同步的標題，旁邊是深色背景上的漫鍵標誌
product: 0.19.5
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

在一台電腦上複製文字，在另一台貼上：漫鍵會在已連線的電腦之間雙向同步剪貼簿。它涵蓋單次最多 100 MiB 的純文字，在 macOS 和 Windows 上也包括檔案和資料夾。新連線預設開啟，每一對電腦的每個方向都可以個別關閉。

![在 Mac 上複製的文字，被貼到 Windows 電腦的視窗裡](/media/clipboard.en.webp)

## 同步什麼

- macOS、Windows 和 Linux 上的**文字**。你一複製，它就會傳送。
- macOS 和 Windows 上的**檔案和資料夾**。它們只在你貼上時才會傳送；見[複製與拖曳檔案](/docs/copying-files/)。

剪貼簿文字也會傳到排列中沒有緊鄰主控端的電腦。仍待接入的電腦什麼也收不到；見[新增電腦](/docs/adding-a-computer/)。

## 每個方向各有一個開關

每個方向都各自控制，兩端都必須允許，剪貼簿文字才會往那個方向流動。

| 方向 | `config.toml` 中的鍵 | 位置 | 在設定視窗中 |
| --- | --- | --- | --- |
| 送出 | `clipboard_send` | 每個 `[[clients]]` 項目 | **與對方電腦共用剪貼簿** |
| 收入 | `clipboard_receive` | 每個 `[authorized_fingerprints]` 項目 | **接受對方電腦的剪貼簿** |

`clipboard_send` 開啟時，你在這台電腦上複製的內容會傳到那台對方電腦。`clipboard_receive` 開啟時，來自那台對方電腦的剪貼簿文字會套用到這台電腦的剪貼簿。

![剪貼簿的每個方向各有一個開關：關掉其中一個，複製的內容在那個方向上就不再傳送，在另一個方向上仍然送達](/media/clipboard-direction.webp)

檔案有它自己的一組開關 `file_send` 和 `file_receive`，位在同樣兩個地方。文字依 `clipboard_*` 鍵判斷，檔案依 `file_*` 鍵判斷，所以關閉檔案不會影響文字同步，反過來也一樣。每個方向都會檢查兩端。

在手寫的 `config.toml` 中，缺少的剪貼簿鍵視為關閉，缺少的檔案鍵則跟隨剪貼簿鍵。新連線的預設值見[共用的預設值](/docs/configuration/#sharing-defaults)。

## 來自被控制電腦的剪貼簿

只被控制的電腦，沒有控制它的那台電腦的 `[[clients]]` 項目。它仍然可以傳送自己的剪貼簿：它的複製內容會沿著控制端既有的連入連線傳回去。因此位於中間的一台電腦可以帶動其他電腦，你不必把每一台電腦都設定成其他每一台的用戶端。兩端都要允許：

- **被控制的電腦**：在控制端的 `[authorized_fingerprints]` 項目上設定 `clipboard_send = true`（在設定視窗中：**把剪貼簿傳回對方電腦**）。
- **控制端**：在那台電腦的 `[[clients]]` 項目上設定 `clipboard_receive = true`（在設定視窗中：**接受對方電腦的剪貼簿**）。

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

控制端會套用這段文字，並轉送給它其他的剪貼簿對方電腦，所以所有電腦最後都有相同的剪貼簿。被控制電腦上的複製內容，只有在控制端已連線時才會送出。在未連線時所做的複製不會排隊等待。

## 讓 App 不進入剪貼簿

不共用清單會標記出剪貼簿內容絕不能傳出去的應用程式，例如密碼管理工具、敏感內容的編輯器或 Apple 訊息。漫鍵會檢查複製當下位於最前方的 App。

在設定視窗中，開啟**剪貼簿隱私 → 管理**。那裡有一個可搜尋的選擇器，列出這台電腦上目前正在執行的 App，附有名稱和圖示，還有一份目前不共用的 App 清單，每一個都可以一鍵移除。

![「剪貼簿隱私」視窗，內有兩個不共用剪貼簿的 App，以及用來再新增一個的選擇器](/media/window-clipboard-privacy.en.webp)

在 `config.toml` 中，這份清單是 `clipboard_suppress_apps`，每種系統各有一個欄位：

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

每台電腦只讀取和寫入它自己系統的欄位，並保持其他欄位不變。因此同一個設定檔可以用在好幾台電腦上，例如透過 dotfiles 儲存庫，而不會有某台電腦把它的識別碼寫進錯誤的欄位。

## macOS 上的自動排除

除了你的清單之外，macOS 上的漫鍵也會略過帶有 [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/) 類型的剪貼簿內容。這是 1Password、Bitwarden、KeePassXC 和多數現代密碼管理工具使用的社群慣例，所以它們的複製內容即使清單中沒有項目，也會被排除。

## 三台或更多電腦

漫鍵送出的每一次複製，都帶有它來源電腦的憑證指紋。漫鍵會把每次複製的來源和內容記住 1 秒，不會再把同一筆傳出去。因此有三台或更多電腦時，複製的內容不會回到它起始的地方：A 到 B 到 C，不會再回到 A。

## 長文字

複製長文字是新功能。目前只在 macOS 上測試過，尚未在 Windows 或 Linux 上測試。

短文字會隨著複製的宣告一起傳送。超過幾 KB 的文字，會由另一台電腦立即取回，使用的是檔案所用的同一條加密 TCP 連線。它需要符合這些條件：

- **兩台電腦都需要支援長文字的版本。** 版本較舊的電腦仍能收到短文字。
- **TCP 連接埠必須能連通。** 它和輸入所用的 UDP 連接埠編號相同，預設為 `4252`；見[防火牆與連接埠](/docs/command-line/#firewall-and-ports)。
- **只看剪貼簿的開關。** 長文字依照 `clipboard_send` 和 `clipboard_receive`，而不是檔案的開關。

文字超過上限、某台已連線電腦的版本太舊而不支援長文字，或一段長文字沒有傳到時，都會有通知告訴你。傳輸較慢時，會先有一則通知說正在接收這段文字，接著再有一則說現在可以貼上了。在 Windows 和 Linux 上，這些通知需要漫鍵的視窗處理程序正在執行；只有背景服務在執行時不會顯示，記錄檔也只會寫有一則提示沒有顯示，不會寫出它的文字。

在 Linux 上，長文字還有一些自己的限制：

- 剪貼簿中有長文字時，漫鍵每秒會完整讀取它兩次，因為 Linux 沒有提供低負擔的方式來察覺變化。
- 再次複製同一段長文字，不會再次傳送。請在中間先複製別的內容。
- 排除清單是在讀完文字之後才檢查的，所以在清單中的 App 裡複製長文字後，請不要馬上切換到別的 App。
- 在 X11 下，有些程式可能無法貼上非常長的文字。決定因素是 X 伺服器的最大請求大小，通常在 16 MiB 左右。

## 限制

- **只有文字和檔案**，而且檔案只限 macOS 和 Windows。圖片和格式化文字（RTF、HTML）不會同步，同時含有多種格式的剪貼簿也不會。
- **文字單次最多 100 MiB。** 更長的文字不會傳送，並會有通知告訴你。你複製內容的那台電腦的剪貼簿不受影響。
- **只支援 UTF-8。** 無效的位元組序列會被拒絕。
- **非常快的複製可能被算成一次。** 漫鍵以固定間隔檢查剪貼簿來發現變化，因為 macOS 沒有原生的事件可用。在一次檢查之內、極快連續做的兩次複製，可能會被合併。
- **舊版本的連線。** 在還不會詢問新電腦的版本中，由主控端自動建立的連線，在游標移到那台電腦上一次之前，收不到剪貼簿文字。見[漫鍵如何加密連線](/docs/encryption/#connections-from-earlier-versions)。
