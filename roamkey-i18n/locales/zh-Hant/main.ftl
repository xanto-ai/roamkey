# Traditional Chinese: main window, arrangement canvas, choosing and joining a host.

## Home screen
home-make-host = 設為主控端
home-hint = 主控端是連接鍵盤和滑鼠的電腦
home-status-waiting = 正在等待主控端…
home-no-network = 未連線到網路
home-discovering = 正在尋找附近的電腦…
home-found-count =
    { $n ->
       *[other] 找到 { $n } 台電腦
    }
home-found-awaiting =
    { $n ->
       *[other] 找到 { $n } 台新電腦，拖到排列裡即可接入
    }
home-found-some-awaiting =
    { $n ->
       *[other] 找到 { $n } 台新電腦，其中 { $m } 台待接入
    }
home-none-new = 附近沒有新的電腦了
home-troubleshoot-title = 沒有找到其他電腦
home-troubleshoot-1 = 確認它們和這台電腦在同一個網路
home-troubleshoot-2 = 確認它們已經開啟漫鍵
home-troubleshoot-3 = 也可以依 IP 位址手動新增
home-discover-button = 搜尋

## Host screen
host-pending-title = 待接入的電腦
host-pending-admit = 接入
host-pending-dismiss = 不接入
host-pending-card-label = { $name }，待接入。拖到排列裡接入，或按 Return 鍵開啟選單
host-pending-drag-hint = 拖到上面的排列裡放開即可接入；在別處放開就取消
host-pending-drop-hint = 放開，就接入並放在虛線框的位置
host-connected-count = 已連線 { $n } 台
host-stop = 不再當主控端
host-badge = 主控端
host-owner-line = { $name } · { $addr }
host-details = 詳細資訊…
host-name-disambiguated = { $name }（{ $suffix }）

## Controlled (client) screen
controlled-status = 已連線到主控端
controlled-hint = 可共用鍵盤、滑鼠、剪貼簿和檔案
controlled-host-offline = 主控端已離線
controlled-disconnect = 中斷連線

## Choosing and joining a host
choose-host-prompt = 附近有多台主控端，請選擇一台
choose-join = 加入
stranger-host-prompt = 「{ $name }」想控制這台電腦。要改為加入它嗎？
stranger-host-decline = 不加入
reconnect-host = 重新連線到「{ $name }」

## Settings
settings-open = 設定
settings-ask-before-join = 加入前需要我確認
settings-ask-before-join-hint = 開啟後，主控端要控制這台電腦時會先在這裡詢問

## Main window and computer status
app-title = 漫鍵
device-status-connected = 已連線
device-status-connecting = 連線中…
device-status-offline = 離線
device-status-disconnected = 已中斷連線
device-status-waiting-confirm = 等待對方確認
controlled-connecting = 等待主控端連線
controlled-approve-hint = 請在「{ $name }」上把這台電腦拖進排列裡
device-status-waiting-approval = 待接入
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas
arrange-hint = 拖曳電腦，擺成和桌面上一樣的位置
arrange-step-left = 左移一格
arrange-step-right = 右移一格
arrange-step-up = 上移一格
arrange-step-down = 下移一格
arrange-identify = 識別
arrange-remove = 移除
arrange-no-room = 這一邊沒有可以放的位置
arrange-fit = 符合視窗大小
arrange-remove-title = 移除「{ $name }」？
arrange-remove-explain = 它會回到起始畫面。下次點選「搜尋」後它會再次出現，把它拖進排列裡就能加回來。
arrange-remove-cancel = 取消
device-unreachable = 途中的電腦已離線，暫時無法到達

## Canvas tiles, for screen readers
tile-label = { $name }，在主控端{ $position }，{ $status }
tile-label-no-position = { $name }，{ $status }
tile-label-host = { $name }，主控端
tile-position-right-below =
    { $n ->
       *[other] 右側 { $n } 格、下方 { $m } 格
    }
tile-position-right-above =
    { $n ->
       *[other] 右側 { $n } 格、上方 { $m } 格
    }
tile-position-left-below =
    { $n ->
       *[other] 左側 { $n } 格、下方 { $m } 格
    }
tile-position-left-above =
    { $n ->
       *[other] 左側 { $n } 格、上方 { $m } 格
    }
tile-position-right =
    { $n ->
        [1] 右側
       *[other] 右側 { $n } 格
    }
tile-position-left =
    { $n ->
        [1] 左側
       *[other] 左側 { $n } 格
    }
tile-position-below =
    { $n ->
        [1] 下方
       *[other] 下方 { $n } 格
    }
tile-position-above =
    { $n ->
        [1] 上方
       *[other] 上方 { $n } 格
    }

## Taking over as host
takeover-button = 改由這台電腦當主控端
takeover-in-progress = 正在接管…
takeover-failed-no-answer = 接管失敗：主控端沒有回應
takeover-failed-denied = 接管失敗：主控端拒絕了
takeover-host-offline = 主控端不在線上。可以先中斷連線，再設為主控端
takeover-host-too-old = 主控端的漫鍵版本較舊，不支援接管
takeover-busy = 主控端正在移交給另一台電腦
follow-host-prompt = 原主控端已交給「{ $name }」。要加入它嗎？
