---
title: 在 macOS、Windows 和 Linux 上安装并升级漫键
description: 用 macOS 或 Windows 安装包或在 Linux 上安装漫键，设置权限和防火墙、让它登录时启动，以及从旧版本升级。
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: 这篇安装与升级说明的标题，旁边是深色背景上的漫键图标
product: 0.19.2
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

从[下载页](/download/)获取 macOS 或 Windows 的安装包并运行。Linux 目前没有安装包，需要从源码构建漫键。漫键不会自动更新：升级时，在每台电脑上退出漫键，把新版直接装到旧版上。设置、连接和授权都会保留。

## macOS

1. 下载 `.dmg`。它需要 Apple 芯片和 macOS 15 或更高版本。Intel Mac 请[从源码构建](/docs/building-from-source/)。
2. 打开 `.dmg`，把 `RoamKey.app` 拖进 `Applications`。
3. 启动应用。正式版用 Developer ID 签名并经过 Apple 公证，所以 macOS 打开它时不会出现针对未知开发者应用的警告。
4. 授予漫键需要的系统权限。“辅助功能”尚未允许时，会打开**设置漫键**窗口。它列出“辅助功能”和“输入监控”及各自的当前状态，每一项旁边都有一个**打开设置**按钮，点它会跳到系统设置里对应的面板。窗口会自动刷新，全部允许后，漫键会自己重启。

![Mac 上第一次打开漫键时的引导窗口，漫键请求的两项权限“辅助功能”和“输入监控”都还没有允许](/media/window-permissions.en.webp)

关于这些权限：

- 如果“辅助功能”已开启，但约十秒后“输入监控”仍显示“未允许”，窗口会提供**重启漫键**按钮。只有“辅助功能”漫键就能工作。
- 提前关闭窗口也没关系。下次启动时会再次检查，只要“辅助功能”仍缺，就会再次显示这个窗口。
- 第一次在访达里粘贴从另一台电脑复制来的文件时，macOS 还会询问是否允许漫键控制访达，见[复制和拖拽文件](/docs/copying-files/#copy-and-paste)。
- 开发版不是从 `.app` 包里运行的，它会请你退出再重新打开，而不是自己重启。

安装好的应用作为菜单栏应用运行，不会在 Dock 里保留图标。用菜单栏图标可以打开漫键窗口或退出漫键。

### 屏幕保护程序与锁定的 Mac

这台 Mac 正在控制另一台电脑时，漫键会阻止 macOS 启动空闲屏幕保护程序或关闭显示器。光标一回到这台 Mac，这个状态就结束。

如果被控的对方电脑休眠或断开后，Mac 仍然锁定了，漫键会释放读取，并在那台对方电脑上显示已确认的恢复状态。请使用直接连在这台 Mac 上的键盘：Shift 是无害的唤醒键。然后等待状态出现，只在对方仍显示**已锁定**时才输入 Mac 的密码。对话框里没有密码输入框，漫键也绝不会读取或传输密码。如果状态变成**无法获取 Mac 状态**，请把显示器切换到 Mac，或改用 Touch ID、Apple Watch 或你的硬件键鼠切换器。

## Windows

1. 下载 `-setup.exe` 并运行。它需要 64 位 Windows 10 或更高版本，为当前用户安装到 `%LOCALAPPDATA%\Programs\RoamKey`，不需要管理员权限。
2. 在安装程序的最后一页或从开始菜单启动漫键。

运行较新的安装包会替换已安装的版本，并先关闭漫键。卸载时会保留你的设置。

**通知区域。** 关闭漫键窗口不会退出漫键。它会隐藏到通知区域（“系统托盘”），并继续共享键鼠操作。

- 左键点托盘图标，可以显示或隐藏漫键窗口。
- 右键点它，有**打开漫键**和**退出漫键**。只有从这个菜单退出，才会停止共享键鼠操作。
- Windows 11 默认把新的托盘图标放进溢出弹出框（`^` 箭头）。把漫键图标从弹出框拖到任务栏上，它就一直可见；也可以在 设置 → 个性化 → 任务栏 → 其他系统托盘图标 里找到它。

**Windows 防火墙。** 漫键启动时，如果防火墙里还没有针对这个程序的规则，它会请求一次管理员确认，并添加一条允许 `roamkey.exe` 使用 TCP 和 UDP 的入站规则。如果你拒绝，漫键不会再问。以后想添加规则，可以在提升权限的命令行里运行 `roamkey firewall`；`roamkey firewall --remove` 会删除它，`--dry-run` 只打印命令。

**随 Windows 启动。** 漫键会注册自己在你登录时启动，不需要手动设置。见[登录时启动](#launch-at-login)。

## Linux

各发行版的软件仓库（Arch、Fedora、nixpkgs）里还没有漫键的软件包。请从源码构建，或使用 Nix flake，说明见 [flake README](https://github.com/xanto-ai/roamkey/blob/v0.19.2/nix/README.md)。步骤见[从源码构建漫键](/docs/building-from-source/)。

构建完成后，下面的可选命令会安装程序、应用图标、桌面入口，以及 firewalld 的一条规则。这条规则只涵盖 UDP；要传长文字，请自己再放行同一端口号的 TCP。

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

## 登录时启动

你登录时漫键会在后台启动，所以只作被控端的电脑重启后，不用谁去打开应用就能用。它以 `--hidden` 启动：没有主窗口，只有菜单栏或托盘图标。在 macOS 上，如果缺少某项系统权限，**设置漫键**窗口仍会出现。

这项功能默认开启。可以在设置窗口“通用”部分用**登录时启动**关闭它，也可以在 `config.toml` 里写 `launch_at_login = false`。每次启动时，后台服务都会把登录项与设置和当前的程序路径对照，如果应用被移动过，就会修正登录项。

![设置窗口的“通用”分组：语言、主机名和端口、证书指纹以及“登录时启动”](/media/window-general.en.webp)

| 系统 | 登录项在哪里 |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`，它用 `/usr/bin/open -g -a <bundle> --args --hidden` 打开 `.app` 包 |
| Windows | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 下的 `RoamKey` 值，运行 `"<path>\roamkey.exe" --hidden` |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop`（默认 `~/.config/autostart/`），运行 `roamkey --hidden` |

限制：

- Flatpak 版本不会注册为登录时启动，因为沙盒让桌面看不到它的配置目录和程序路径。如果需要，请使用你的桌面环境的自启动设置。
- 如果你在 `config.toml` 里手动把 `launch_at_login` 设为 `false`，登录项要到漫键下次启动时才会被移除。设置窗口里的开关则立即生效。
- 在 Windows 上，当程序路径含有非 ASCII 字符（例如中文用户名）时，漫键无法可靠地读取 `reg` 和 `netsh` 的输出。这时它每次启动都会重写登录项，并且即使规则已存在，一次性的防火墙提示也可能再次出现。其他一切照常工作。
- 从源码目录运行的构建（程序路径在 `target` 目录下，或者在 macOS 上位于 `.app` 包之外的任何位置）绝不会被注册。

`--hidden` 对任何一次启动都有效（`roamkey --hidden`），环境变量 `ROAMKEY_HIDDEN` 的效果相同。在 Windows 上，如果创建不出托盘图标，主窗口仍会显示，这样应用始终找得到。后台服务会忽略这个参数。

## 升级到新版本

漫键不会自动更新。退出漫键，把新版直接装到旧版上，其他电脑也同样操作。所有电脑请使用同一版本。

### 从手动设置连接的版本升级

你已有的连接和授权仍然有效，什么都不用重新设置。漫键根据配置里的内容选择显示哪个界面：

- 有出站连接的电脑，作为**主控端**打开，即使它同时也有已授权的入站电脑。
- 只有入站授权的电脑，作为**被控端**打开。
- 两者都没有的电脑，打开首页。

一台已授权的电脑，会被视为这台电脑已经属于的主控端：它会不经询问重新连接，其他任何主控端都必须先问你。当这样的主控端出现、连上并宣告自己是主控端时，漫键会把它记为这台电脑的主控端。

现在，主控端会主动与每条已启用的连接保持连接，包括你手动添加的。以前，要等指针第一次移向那一侧才建立连接。所以每个方块都能准确显示已连接或离线的状态。不是主控端的电脑，行为和以前一样。

可以退回旧版本。旧版本会忽略新的配置项，照常读取文件，但它一保存配置就会丢掉这些项。如果之后再次升级，角色会根据内容重新判断，连接上记录的指纹也要重新获取。这些配置项在 [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md) 里有说明。

### 从没有排列画布的版本升级

什么都不用重新设置。主控端第一次启动时，漫键会根据现有内容建立排列：主控端放在中间，每条连接放到它原来所在方位（`position`）的格子里。如果两条连接的方位相同，第二条会自动安置。排列会立即保存。

已有的连接视为已接入，所以不用拖进来就会连接。你选过不接入、之后也没有接入的电脑会再询问一次，因为这个选择以前只在漫键运行期间保留。

漫键仍会把 `position` 写成紧挨着主控端的那一侧，对不紧挨着主控端的电脑则保持不变。所以没有画布的版本仍然能在原来的方位找到紧挨着主控端的电脑。退回这样的版本会有下面这些后果：

- 不紧挨着主控端的电脑在那里无法安置。每台都会出现在它上次紧挨主控端的那一侧，可能压在另一台电脑上，而同一侧的两台电脑里只有一台会启用。
- `[arrangement]` 表和其他新的配置项会被忽略，旧版本一保存配置就会丢失。再次升级时，排列会像上面说的那样根据 `position` 重新建立，所以原来更靠外的电脑要重新移动。
- 如果你退回的是用**允许**和**忽略**来询问新电脑、但还没有画布的版本，你选了不接入的电脑在重启后会再询问一次。随更换主控端而来、还没连上的电脑，在那里会显示“等待你允许”。

## 从 Mousehop 升级

漫键和 Mousehop 使用不同的协议标识，不能互相连接。请在你所有的电脑上一起把 Mousehop 换成漫键。

漫键把设置保存在 `$XDG_CONFIG_HOME/roamkey/`（Windows 上是 `%LOCALAPPDATA%\RoamKey\`）。上一个发行版 Mousehop 用的是 `mousehop` 目录。启动时，满足两个条件，漫键就会导入 Mousehop 的设置：

- 漫键还没有自己的配置：没有 `roamkey.pem`，并且 `config.toml` 不存在或为空。
- Mousehop 目录存在。

然后漫键会复制 Mousehop 的 `config.toml` 和它的证书，证书改名为 `roamkey.pem`。Mousehop 目录保持不动。如果复制失败，已复制的部分文件会被删除，下次启动时再次尝试导入。如果你传入了 `--config`，或者漫键已经有证书或非空的 `config.toml`，就不会导入任何东西。

因为证书被带了过来，指纹保持不变，连接和授权也保留原来的设置。见[共享的默认设置](/docs/configuration/#sharing-defaults)。
