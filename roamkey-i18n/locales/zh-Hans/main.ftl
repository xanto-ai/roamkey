# Simplified Chinese: main window, arrangement canvas, choosing and joining a host.

## Home screen
home-make-host = 设为主控端
home-hint = 主控端连接键盘和鼠标
home-status-waiting = 正在等待主控端…
home-no-network = 未连接网络
home-discovering = 正在寻找附近的电脑…
home-found-count =
    { $n ->
       *[other] 找到 { $n } 台电脑
    }
home-found-awaiting =
    { $n ->
       *[other] 找到 { $n } 台新电脑，拖到排列里即可接入
    }
home-found-some-awaiting =
    { $n ->
       *[other] 找到 { $n } 台新电脑，其中 { $m } 台待接入
    }
home-none-new = 附近没有新的电脑了
home-troubleshoot-title = 没有找到其他电脑
home-troubleshoot-1 = 确认它们和这台电脑在同一个网络
home-troubleshoot-2 = 确认它们已经打开漫键
home-troubleshoot-3 = 也可以按 IP 手动添加
home-discover-button = 发现

## Host screen
host-pending-title = 待接入的电脑
host-pending-admit = 接入
host-pending-dismiss = 不接入
host-pending-card-label = { $name }，待接入。拖到排列里接入，或按回车打开菜单
host-pending-drag-hint = 拖到上面的排列里松手即可接入；在别处松手就取消
host-pending-drop-hint = 松手，就接入并放在虚线框的位置
host-connected-count = 已连接 { $n } 台
host-stop = 退出主控端
host-badge = 主控端
host-owner-line = { $name } · { $addr }
host-details = 详情…
host-name-disambiguated = { $name }（{ $suffix }）

## Controlled (client) screen
controlled-status = 已连接到主控端
controlled-hint = 可共享键鼠、剪贴板和文件
controlled-host-offline = 主控端已离线
controlled-disconnect = 断开

## Choosing and joining a host
choose-host-prompt = 附近有多台主控端，请选择一台
choose-join = 加入
stranger-host-prompt = “{ $name }”想控制这台电脑。要改为加入它吗？
stranger-host-decline = 不加入
reconnect-host = 重新连接到“{ $name }”

## Settings
settings-open = 设置
settings-ask-before-join = 加入前需要我确认
settings-ask-before-join-hint = 开启后，主控端要控制这台电脑时会先在这里询问

## Main window and computer status
app-title = 漫键
device-status-connected = 已连接
device-status-connecting = 连接中…
device-status-offline = 离线
device-status-disconnected = 已断开
device-status-waiting-confirm = 等待对方确认
controlled-connecting = 等待主控端连接
controlled-approve-hint = 请在“{ $name }”上把这台电脑拖进排列里
device-status-waiting-approval = 待接入
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas
arrange-hint = 拖动电脑，摆成和桌面上一样的位置
arrange-step-left = 左移一格
arrange-step-right = 右移一格
arrange-step-up = 上移一格
arrange-step-down = 下移一格
arrange-identify = 识别
arrange-remove = 移除
arrange-no-room = 这边没有可以放的位置
arrange-fit = 适合窗口
arrange-remove-title = 移除“{ $name }”？
arrange-remove-explain = 它会回到首屏。下次点“发现”后它会再次出现，把它拖进排列里就能加回来。
arrange-remove-cancel = 取消
device-unreachable = 要经过的电脑离线，暂时到不了

## Canvas tiles, for screen readers
tile-label = { $name }，在主控端{ $position }，{ $status }
tile-label-no-position = { $name }，{ $status }
tile-label-host = { $name }，主控端
tile-position-right-below = 右侧 { $n } 格、下方 { $m } 格
tile-position-right-above = 右侧 { $n } 格、上方 { $m } 格
tile-position-left-below = 左侧 { $n } 格、下方 { $m } 格
tile-position-left-above = 左侧 { $n } 格、上方 { $m } 格
tile-position-right =
    { $n ->
        [1] 右侧
       *[other] 右侧 { $n } 格
    }
tile-position-left =
    { $n ->
        [1] 左侧
       *[other] 左侧 { $n } 格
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
takeover-button = 改由这台电脑做主控端
takeover-in-progress = 正在接管…
takeover-failed-no-answer = 接管失败：主控端没有回应
takeover-failed-denied = 接管失败：主控端拒绝了
takeover-host-offline = 主控端不在线。可以先断开，再设为主控端
takeover-host-too-old = 主控端的漫键版本较旧，不支持接管
takeover-busy = 主控端正在移交给另一台电脑
follow-host-prompt = 原主控端已交给“{ $name }”。要加入它吗？
