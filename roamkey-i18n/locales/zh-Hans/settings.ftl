# Simplified Chinese: settings window, release shortcut and language setting.

language-save-failed = 没能保存语言设置
language-title = 语言
language-follow-system = 跟随系统

## Settings window, warnings at the top
settings-capture-status-title = 读取与执行键鼠操作的状态
settings-capture-disabled-title = 读取本机键鼠操作已停用
settings-capture-disabled-hint = 由这台控制别的电脑，或由别的电脑控制这台的连接，都需要它。
settings-emulation-disabled-title = 在本机执行键鼠操作已停用
settings-emulation-disabled-hint = 别的电脑控制这台电脑的连接需要它。
settings-reenable = 重新启用
settings-relaunch-required-title = 需要重启漫键
settings-relaunch-required-hint = “辅助功能”权限已授予——重启漫键后，读取和执行键鼠操作才会生效。
settings-relaunch = 重启
settings-grant-hint = 授予“辅助功能”权限后才能启用。
settings-grant = 授予
settings-relaunch-manually = 请退出漫键并重新打开。

## Settings window, "General" group
settings-general-title = 通用
settings-hostname-port-title = 主机名和端口
settings-hostname-unknown = 无法确定主机名
settings-fingerprint-title = 证书指纹
settings-launch-at-login = 登录时启动
settings-launch-at-login-hint = 登录后在后台启动漫键
settings-port-failed = 端口没有改成：{ $detail }

## Settings window, "Outgoing Auto-Release" group
settings-auto-release-title = 控制别的电脑时自动释放
settings-auto-release-hint = 备用的释放方式：对方电脑无法告诉这台电脑光标已到它的屏幕边缘时（通常是因为对方屏幕已锁定）才会用到。对会自己释放的电脑没有影响；无论哪种情况，释放光标的快捷键都仍然有效。
settings-release-threshold-title = 自动释放前的推动距离
settings-release-threshold-hint = 光标进入对方屏幕后，一直往进入的那条边缘推多少像素，才会自动释放。
settings-threshold-disabled = 已关闭
settings-threshold-px = { $n } px
settings-threshold-off = 关闭

## Settings window, "Outgoing Connections" group
settings-outgoing-title = 控制别的电脑的连接
settings-add = 添加
settings-no-connections-title = 还没有连接
settings-no-connections-hint = 点“+”按钮，添加一台要控制的电脑。

## Settings window, "Incoming Connections" group
settings-incoming-title = 别的电脑控制这台的连接
settings-authorize = 授权
settings-no-devices-title = 还没有登记的电脑
settings-no-devices-hint = 点“授权”按钮，授权一台新电脑。

## Settings window, "Network Discovery" group
settings-discovery-title = 网络发现
settings-discovery-hint = 广播（并读取）Bonjour 记录，让其他电脑能在有多个网络连接的电脑上选出系统首选的网络接口。如果网络里的防火墙拦截了 mDNS 多播，请关闭。
settings-mdns-title = mDNS 发现
settings-mdns-hint = 用 _roamkey._udp.local. 提示服务顺序。

## Settings window, "Clipboard Privacy" group
settings-clipboard-privacy-title = 剪贴板隐私
settings-clipboard-privacy-hint = 这个列表里的应用，剪贴板永远不会与其他电脑共享，适合密码管理器等你不想同步剪贴板的工具。
settings-suppressed-apps = 不共享剪贴板的应用
settings-apps-count =
    { $n ->
       *[other] { $n } 个应用
    }
settings-manage = 管理

## Settings window, "Release Shortcut" group
shortcut-title = 释放快捷键
shortcut-hint = 另一台电脑正在控制键盘和鼠标时，按住这组快捷键，可以释放光标，交还给这台电脑。点一下显示快捷键的按钮，再按新的组合即可更改。
shortcut-release-title = 释放鼠标
shortcut-release-hint = 默认：Ctrl + Shift + Alt + Super。
shortcut-button-tooltip = 点击后按下一组按键，设置释放快捷键。按 Esc 取消。
shortcut-click-to-set = 点击设置
shortcut-press = 按下快捷键…

## Settings window, "About" group
settings-about-title = 关于
settings-version-title = 版本
settings-version-value = { $version } · 构建 { $commit }
settings-copy-version-tooltip = 复制完整版本信息
settings-built-title = 构建日期
settings-source-title = 源代码

## Messages shown for a few seconds in the settings window or the main window
settings-mac-unlocked = Mac 已解锁。把指针移过设置好的屏幕边缘，即可继续转发。
settings-local-unsupported = { $name } 复制了文件，但这台电脑还不支持文件传输。
settings-local-unsupported-no-name = 另一台电脑复制了文件，但这台电脑还不支持文件传输。
