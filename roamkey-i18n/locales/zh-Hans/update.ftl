# Simplified Chinese: new versions of RoamKey.

## Card in the main window: titles
update-available = 漫键有新版 { $version }
update-behind = 有电脑还是旧版
update-preparing = 正在准备升级到漫键 { $version }
update-waiting-files = 正在等文件传完
update-blocked-one = “{ $name }”没有准备好
update-blocked-here = 这台电脑没有准备好
update-blocked-some = 有 { $n } 台电脑没有准备好
update-countdown =
    { $n ->
       *[other] { $n } 秒后开始安装
    }
update-installing = 正在安装漫键 { $version }
update-done = 漫键已升级到 { $version }
update-one-more-step = 已升级，还差一步
update-not-all = 有电脑没有升成
update-not-done = 这次没有升成

## Card in the main window: explanations below the title
update-this-has = 这台电脑现在是 { $version }
update-this-is-new = 这台电脑已经是 { $version }
update-count = { $m } 台电脑里有 { $n } 台会升级
update-on-host = 请到主控端“{ $name }”上升级
update-by-hand = 要手动升级的电脑，请点“下载页面”取安装包
update-keep-working = 可以照常使用，准备好后会自动安装
update-keep-working-all = 可以照常使用，所有电脑都准备好后才会安装
update-files-moving = 文件全部传完后，会接着升级
update-nothing-installed = 还没有开始安装
update-will-reopen = 漫键会自动关掉再打开，键鼠会停一小会儿
update-started-by = 由主控端“{ $name }”发起
update-all-done = { $n } 台电脑都升好了

## Card in the main window: list of computers
update-this-computer = 这台电脑
update-plan-update = 会升级
update-plan-current = 已是新版
update-plan-offline = 离线，这次不升级
update-plan-too-old = 版本太旧，需要手动升级
update-plan-platform = 这个系统需要手动升级，做法见“下载页面”
update-plan-disk-image = 请先把漫键移到“应用程序”文件夹，再从那里打开
update-plan-not-writable = 漫键所在的位置不能改动，需要手动升级
update-plan-not-installed = 不是用安装包装的，需要手动升级
update-plan-there = 请在那台电脑上升级
update-stage-idle = 等待中
update-stage-downloading = 正在下载 { $n }%
update-stage-checking = 正在检查下载的内容
update-stage-ready = 已准备好
update-stage-installing = 正在安装
update-stage-done = 已升级
update-rolled-back = 没有升成，已恢复旧版
update-needs-permission = 已升级，但键鼠还不能用。请到那台电脑上，按漫键的提示重新允许
update-needs-permission-here = 已升级，但键鼠还不能用。请按漫键的提示重新允许

## Why something did not work
update-error-no-info = GitHub、Gitee 和 roamkey.ai 都没有回应，请检查网络连接
update-error-bad-info = 取到的新版信息不可信，没有采用。请稍后再试
update-error-not-offered = 这个版本已经撤下，不能再安装
update-error-download = 没有下载完，请检查网络连接
update-error-corrupt = 下载到的文件不对，没有安装
update-error-publisher = 下载到的程序不是漫键官方发布的，没有安装
update-error-no-space = 空间不够
update-error-not-writable = 没有权限替换漫键，需要手动升级
update-error-system-too-old = 系统版本太旧，装不了这个版本
update-error-install = 没能装上，现在用的还是旧版
update-error-did-not-start = 新版打不开，已恢复旧版
update-error-busy = 正在进行另一次升级
update-error-interrupted = 中途漫键被关掉，或电脑关机了
update-error-offline = 电脑离线了
update-error-missing = 升级后还没有连接回来。请看看它是否开着、漫键是否已打开
update-error-other = 出了意外的问题，请重试

## Card in the main window: buttons
update-start = 升级
update-start-all = 全部升级
update-skip = 这个版本不再提醒
update-whats-new = 更新内容
update-details = 详情
update-less = 收起
update-page = 下载页面
update-retry = 重试
update-without-failed = 先升其他电脑
update-cancel = 取消
update-dismiss = 知道了

## Settings window, "About" group
update-auto-title = 自动检查新版
update-auto-hint = 每天访问一次 GitHub、Gitee 和 roamkey.ai，不发送关于你的信息。
update-check-title = 新版
update-check-button = 检查新版
update-view = 查看
update-check-never = 还没有检查过
update-checking = 正在检查…
update-up-to-date = 已是最新版
update-check-failed = 没查到新版信息

## System notifications, once per version while the window is closed
update-notify-available = 漫键有新版 { $version }，打开漫键即可升级
update-notify-on-host = 漫键有新版 { $version }，请到主控端“{ $name }”上升级
