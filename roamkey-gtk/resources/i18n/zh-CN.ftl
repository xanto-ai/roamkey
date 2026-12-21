# 简体中文文字。来源：specs/002-host-home-discovery/contracts/interfaces.md 第 7 节。
# 一行文字一个键；键必须与 en.ftl 完全一致。

## 首屏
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
       *[other] 找到 { $n } 台新电脑，等待你允许
    }
home-found-some-awaiting =
    { $n ->
       *[other] 找到 { $n } 台新电脑，其中 { $m } 台等待你允许
    }
home-none-new = 附近没有新的电脑了
home-troubleshoot-title = 没有找到其他电脑
home-troubleshoot-1 = 确认它们和这台电脑在同一个网络
home-troubleshoot-2 = 确认它们已经打开漫键
home-troubleshoot-3 = 也可以按 IP 手动添加
home-discover-button = 发现

## 主控端画面
host-approval-title = 发现了新电脑
host-approval-explain = 允许后，它可以接收你的键盘和鼠标操作，并与这台电脑互通剪贴板和文件。只允许你认得的电脑。
host-approval-allow = 允许
host-approval-ignore = 忽略
host-connected-count = 已连接 { $n } 台
host-stop = 退出主控端
host-badge = 主控端
host-waiting-arrange = 已发现，等待排列
host-waiting-reason = 这台电脑四周的位置已经用完
host-move-left = 移到左侧
host-move-right = 移到右侧
host-move-top = 移到上方
host-move-bottom = 移到下方
host-details = 详情…
# 计算机名相同时，名称后补"（地址最后一段）"，例如"办公室的电脑（.23）"。
host-name-disambiguated = { $name }（{ $suffix }）

## 被控端画面
controlled-status = 已连接到主控端
controlled-hint = 可共享键鼠、剪贴板和文件
controlled-host-offline = 主控端已离线
controlled-disconnect = 断开

## 选择与加入主控端
choose-host-prompt = 附近有多台主控端，请选择一台
choose-join = 加入
stranger-host-prompt = “{ $name }”想控制这台电脑。要改为加入它吗？
stranger-host-decline = 不加入
reconnect-host = 重新连接到“{ $name }”

## 设置
settings-open = 设置
settings-ask-before-join = 加入前需要我确认
settings-ask-before-join-hint = 开启后，主控端要控制这台电脑时会先在这里询问

## 第 2 轮新增（主窗口）
app-title = 漫键
device-status-connected = 已连接
device-status-connecting = 连接中…
device-status-offline = 离线
device-status-disconnected = 已断开
device-status-waiting-arrangement = 等待排列
device-status-waiting-confirm = 等待对方确认
controlled-connecting = 等待主控端连接
controlled-approve-hint = 如果“{ $name }”上出现了提示，请点“允许”
device-status-waiting-approval = 等待你允许
os-macos = macOS
os-windows = Windows
os-linux = Linux
