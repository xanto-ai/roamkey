# Simplified Chinese: system notifications sent by the background service.

## While files arrive
notify-receiving =
    { $count ->
        [0] 正在接收来自“{ $name }”的文件…
        [1] 正在接收来自“{ $name }”的“{ $what }”…
       *[other] 正在接收来自“{ $name }”的 { $count } 个文件…
    }
notify-receiving-no-name =
    { $count ->
        [0] 正在接收来自另一台电脑的文件…
        [1] 正在接收来自另一台电脑的“{ $what }”…
       *[other] 正在接收来自另一台电脑的 { $count } 个文件…
    }
notify-receiving-sized =
    { $count ->
        [0] 正在接收来自“{ $name }”的文件（{ $size }）…
        [1] 正在接收来自“{ $name }”的“{ $what }”（{ $size }）…
       *[other] 正在接收来自“{ $name }”的 { $count } 个文件（{ $size }）…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] 正在接收来自另一台电脑的文件（{ $size }）…
        [1] 正在接收来自另一台电脑的“{ $what }”（{ $size }）…
       *[other] 正在接收来自另一台电脑的 { $count } 个文件（{ $size }）…
    }
notify-paste-ready =
    { $count ->
        [0] 文件已准备好，再按一次粘贴快捷键即可粘贴
        [1] “{ $what }”已准备好，再按一次粘贴快捷键即可粘贴
       *[other] { $count } 个文件已准备好，再按一次粘贴快捷键即可粘贴
    }

## Files that did not arrive
notify-failed-connection-lost =
    { $count ->
        [0] 没有收到文件：与“{ $name }”的连接中断了
        [1] 没有收到“{ $what }”：与“{ $name }”的连接中断了
       *[other] 没有收到 { $count } 个文件：与“{ $name }”的连接中断了
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] 没有收到文件：与另一台电脑的连接中断了
        [1] 没有收到“{ $what }”：与另一台电脑的连接中断了
       *[other] 没有收到 { $count } 个文件：与另一台电脑的连接中断了
    }
notify-failed-no-space =
    { $count ->
        [0] 没有收到文件：这台电脑的空间不够
        [1] 没有收到“{ $what }”：这台电脑的空间不够
       *[other] 没有收到 { $count } 个文件：这台电脑的空间不够
    }
notify-failed-not-writable = 不能放到这个文件夹：没有写入权限
notify-failed-path-too-long =
    { $count ->
        [0] 没有收到文件：目标位置的路径太长
        [1] 没有收到“{ $what }”：目标位置的路径太长
       *[other] 没有收到 { $count } 个文件：目标位置的路径太长
    }
notify-failed-contains-link =
    { $count ->
        [0] 没有传输文件：里面有符号链接，拖拽不能传链接。可以改用复制粘贴
        [1] 没有传输“{ $what }”：里面有符号链接，拖拽不能传链接。可以改用复制粘贴
       *[other] 没有传输 { $count } 个文件：里面有符号链接，拖拽不能传链接。可以改用复制粘贴
    }
notify-failed-return-lost =
    { $count ->
        [0] 拖回这台电脑的文件没有收到。请再拖一次，或改用复制粘贴
        [1] 拖回这台电脑的“{ $what }”没有收到。请再拖一次，或改用复制粘贴
       *[other] 拖回这台电脑的 { $count } 个文件没有收到。请再拖一次，或改用复制粘贴
    }
notify-failed-not-sent =
    { $count ->
        [0] 没有把文件发给“{ $name }”：那台电脑没有连接，或这台电脑关闭了向它发送文件
        [1] 没有把“{ $what }”发给“{ $name }”：那台电脑没有连接，或这台电脑关闭了向它发送文件
       *[other] 没有把 { $count } 个文件发给“{ $name }”：那台电脑没有连接，或这台电脑关闭了向它发送文件
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] 没有把文件发给另一台电脑：那台电脑没有连接，或这台电脑关闭了向它发送文件
        [1] 没有把“{ $what }”发给另一台电脑：那台电脑没有连接，或这台电脑关闭了向它发送文件
       *[other] 没有把 { $count } 个文件发给另一台电脑：那台电脑没有连接，或这台电脑关闭了向它发送文件
    }
notify-send-failed =
    { $count ->
        [0] 没有发出文件：文件读不出来或在发送时被改动
        [1] 没有发出“{ $what }”：文件读不出来或在发送时被改动
       *[other] 没有发出 { $count } 个文件：有文件读不出来或在发送时被改动
    }
notify-failed-other =
    { $count ->
        [0] 没有收到文件，详情请查看漫键日志
        [1] 没有收到“{ $what }”，详情请查看漫键日志
       *[other] 没有收到 { $count } 个文件，详情请查看漫键日志
    }

## Files dropped on an app that did not take them; they are kept
notify-failed-cannot-drop = 这里放不了文件，已保存到接收文件夹
notify-failed-moved-away = 光标已离开松手的位置，没有放入应用。文件已保存到接收文件夹
notify-failed-input-changed = 传输期间有新的点击、按键或窗口切换，没有放入应用。文件已保存到接收文件夹
notify-failed-not-accepted = 应用没有确认接收，文件已保存到接收文件夹。请先看看应用里有没有，需要时再拖入一次
notify-failed-elevated = 这个窗口以管理员身份运行，不能直接放入。文件已保存到接收文件夹
notify-failed-folder-gone = 原来的文件夹不在了，没有放进去。文件已保存到接收文件夹
notify-failed-not-placed = 没能放进原来的文件夹。文件已保存到接收文件夹
notify-failed-no-room = 那个文件夹所在的磁盘空间不足，没能放进去。文件已保存到接收文件夹

## The transfer window (macOS)
notify-window-waiting = 正在等待另一台电脑发送…
notify-window-received = 已收到 { $done }
notify-window-received-of = 已收到 { $done }，共 { $total }
notify-window-placing = 正在放入“{ $folder }”…
notify-window-done-folder =
    { $count ->
        [0] 文件已放到“{ $folder }”
        [1] “{ $what }”已放到“{ $folder }”
       *[other] { $count } 个文件已放到“{ $folder }”
    }
notify-window-done-app =
    { $count ->
        [0] 文件已放入应用
        [1] “{ $what }”已放入应用
       *[other] { $count } 个文件已放入应用
    }
notify-window-pasted =
    { $count ->
        [0] 文件已收到并粘贴
        [1] “{ $what }”已收到并粘贴
       *[other] { $count } 个文件已收到并粘贴
    }
notify-window-cancelled =
    { $count ->
        [0] 已取消接收文件
        [1] 已取消接收“{ $what }”
       *[other] 已取消接收 { $count } 个文件
    }
notify-window-cancel = 取消
notify-window-reveal = 在访达中显示
notify-window-close = 关闭

## Links that were left out
notify-links-skipped =
    { $count ->
       *[other] 有 { $count } 个链接没有传输（符号链接不能传到 Windows）
    }
notify-links-skipped-rest =
    { $count ->
       *[other] 有 { $count } 个链接没有传输（符号链接不能传到 Windows），其余文件已收到
    }
notify-links-not-sent =
    { $count ->
       *[other] 有 { $count } 个链接没有发出（符号链接和目录联接不能传到别的电脑）
    }
notify-links-not-sent-rest =
    { $count ->
       *[other] 有 { $count } 个链接没有发出（符号链接和目录联接不能传到别的电脑），其余文件已发出
    }

## Files that were renamed
notify-renamed-head =
    { $count ->
       *[other] 有 { $count } 个名字在这台电脑上不能用，已自动改名：
    }
notify-renamed-item = { $from } → { $to }
notify-renamed-more =
    { $count ->
       *[other] 另有 { $count } 个，完整清单见漫键日志
    }
notify-renamed-more-short =
    { $count ->
       *[other] 另有 { $count } 个
    }

## Long text
notify-text-too-long = 这段文字太长，无法复制到其他电脑（{ $size }，上限 { $limit }）。请存成文件，再复制文件。
notify-text-peer-outdated = “{ $name }”的漫键版本太旧，收不到长文字，请先升级。短文字不受影响。
notify-text-peer-outdated-no-name = 另一台电脑的漫键版本太旧，收不到长文字，请先升级。短文字不受影响。
notify-text-failed = 在“{ $name }”上复制的长文字没有传过来，请重新复制一次。
notify-text-failed-no-name = 在另一台电脑上复制的长文字没有传过来，请重新复制一次。
notify-text-receiving = 正在接收“{ $name }”的长文字（{ $size }）…
notify-text-receiving-no-name = 正在接收另一台电脑的长文字（{ $size }）…
notify-text-ready = 长文字已收到，可以粘贴了。

## Other
notify-peer-unsupported = “{ $name }”还不支持文件传输。键盘、鼠标和文字剪贴板仍可正常使用。
notify-peer-unsupported-no-name = 另一台电脑还不支持文件传输。键盘、鼠标和文字剪贴板仍可正常使用。
notify-unnamed-files = 文件

## Keys not delivered
notify-keys-undelivered = 有 { $count } 次按键没有送到“{ $name }”，请核对那边的内容。
notify-keys-undelivered-no-name = 有 { $count } 次按键没有送到另一台电脑，请核对那边的内容。
