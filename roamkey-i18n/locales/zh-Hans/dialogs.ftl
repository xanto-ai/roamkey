# Simplified Chinese: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)
perm-title = 设置漫键
perm-accessibility-title = 辅助功能
perm-accessibility-hint = 让漫键在你从另一台电脑控制这台 Mac 时，能移动指针并输入文字。
perm-open-settings = 打开设置
perm-input-monitoring-title = 输入监控
perm-input-monitoring-hint = 让漫键跟踪这台 Mac 的键盘和鼠标，以便把它们移到你的其他电脑上。
perm-restart-explain = “辅助功能”已开启，漫键只需要这一项就能工作。重启漫键即可开始使用；“输入监控”可以以后再开。
perm-restart = 重启漫键
perm-headline-missing =
    { $n ->
       *[other] 漫键还需要 { $n } 项权限
    }
perm-summary-waiting = macOS 只允许你自己开启这些权限。对每一项尚未允许的权限，点“打开设置”，然后打开漫键的开关。
perm-footer-waiting = 此窗口会自动更新。全部允许后，漫键会自动重启。
perm-headline-all-allowed = 已全部允许
perm-summary-checking = 正在再次检查…
perm-headline-all-set = 全部就绪
perm-summary-relaunching = 所有权限都已允许。漫键正在重启，让它们生效…
perm-headline-restarting = 正在重启漫键
perm-summary-relaunching-ax = “辅助功能”已开启。漫键正在重启，让它生效…
perm-summary-reopen-all = 所有权限都已允许。请退出漫键并重新打开，让它们生效。
perm-footer-cannot-restart = 这份漫键无法自己重启。
perm-headline-almost-done = 马上就好
perm-summary-reopen-ax = “辅助功能”已开启。请退出漫键并重新打开，让它生效。
perm-allowed = 已允许
perm-not-allowed = 未允许

## Lock recovery window (macOS only)
lock-hide = 隐藏
lock-hide-tooltip = 隐藏此说明；不会改变 Mac 的锁定状态
lock-locked-title = Mac 已锁定
lock-locked-instructions = 漫键已暂停转发，并把键盘交还给了 Mac。请使用直接连在这台 Mac 上的键盘：按一下 Shift 唤醒屏幕（不会输入任何字符），然后稍等。如果此窗口仍显示已锁定，请用这个键盘输入 Mac 的密码，再按 Return。
lock-locked-assurance = 这里不会输入任何内容。漫键绝不会读取、保存或发送你的密码。
lock-locked-status = 等待确认已解锁…
lock-unavailable-title = 无法获取 Mac 状态
lock-unavailable-instructions = 漫键已无法确认 Mac 的锁定状态。看到这条消息时，不要输入密码。请把显示器切换到 Mac，使用 Touch ID 或 Apple Watch，或使用你的硬件键鼠切换器。
lock-unavailable-assurance = 漫键绝不会索要或传输你的 Mac 密码。
lock-unavailable-status = 等待 Mac 重新连接…
lock-unlocked-title = Mac 已解锁
lock-unlocked-instructions = 把指针移过设置好的屏幕边缘，即可开始新的转发。
lock-unlocked-assurance = 之前的转发没有自动恢复。
lock-unlocked-status = 已确认解锁
lock-peer-source = 来自 { $addr } 的已验证状态

## Windows for adding and confirming a computer
authorize-title = 未授权的电脑
authorize-explain = 有一台未授权的电脑正在尝试连接。要授权它吗？
fingerprint-sha256 = SHA-256 指纹
fingerprint-title = 添加证书指纹
fingerprint-explain = 证书指纹是用来识别一台电脑的唯一标识。
fingerprint-where = 你可以在要连接的那台电脑的 `通用` 部分找到它。
fingerprint-description = 描述
fingerprint-confirm = 确认

## Clipboard privacy window
privacy-suppressed-hint = 当这台电脑最前面的应用与下面的某一项相符时，它的剪贴板内容不会发送给其他电脑。
privacy-empty = 还没有不共享剪贴板的应用，请在下方添加。
privacy-add-title = 添加应用
privacy-add-button = 加入不共享名单
privacy-app-picker-title = 应用
privacy-pick-hint = 选择一个正在运行的应用，不共享它的剪贴板。
privacy-remove-tooltip = 从不共享名单中移除
