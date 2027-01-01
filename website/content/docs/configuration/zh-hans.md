---
title: "漫键配置文件 config.toml 详解"
description: config.toml 在哪里、可以照抄的示例、四个共享开关、把 Command 当作 Control、按住修饰键才能越过边缘，以及连接地址。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇配置文件说明的标题，旁边是深色背景上的漫键图标
product: 0.19.5
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

漫键启动时会读取文件 `$XDG_CONFIG_HOME/roamkey/config.toml`，并载入其中列出的电脑。`$XDG_CONFIG_HOME` 默认是 `~/.config/`；在 Windows 上，设置保存在 `%LOCALAPPDATA%\RoamKey\`。要创建这个文件，可以复制下面的示例。连接的各项选项也可以在设置窗口里设置。

## 示例配置

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position` 可以是 `left`、`right`、`top` 或 `bottom`。

![config.toml 里的 position 说明一台电脑在主控端的哪一侧：把 right 写成 left，它的方块就在另一侧](/media/config-file.webp)

`release_bind` 里的按键符号，命名方式与 [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.5/input-event/src/scancode.rs) 里相同。这些名称随时可能改变。

## 漫键自己写入的配置项

在画布上做出的排列，保存在 `[arrangement]` 表里，每台电脑对应一个 `[[arrangement.cell]]`（`fp`、`x`、`y`、`name`、`os`）。主控端在 `x = 0, y = 0`。排列每次改变，漫键都会重写这张表；每台电脑各自保存一份，由主控端刷新。漫键运行时不要编辑它：这样的修改不会生效，还会被覆盖。

当你使用主控端和加入功能后，漫键还会自己写入一些配置项：

- 在顶层：`role`、`owner`、`owner_name`、`require_join_confirm`、`suspended`、`dismissed`、`discover_round`、`declined_rounds`、`handover_to`、`handover_approved` 和 `[arrangement]` 表；
- 在它自己创建的连接上：`fingerprint`、`managed`、`entered` 和 `cell`。

通常不需要手动写这些。它们在 [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md#roles-and-joining-configuration-keys) 里有说明。

## 共享的默认设置

每条连接有四个共享开关。剪贴板文字和文件是分开的：对每台电脑，每个方向都有自己的开关。

| 配置项 | 位置 | 含义 |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | 你在这里复制的文字会发给这台电脑 |
| `clipboard_receive` | `[[clients]]` | 在这台电脑上复制的文字会应用到这里 |
| `file_send` | `[[clients]]` | 你在这里复制或拖拽的文件可以发给这台电脑 |
| `file_receive` | `[[clients]]` | 在这台电脑上复制或拖拽的文件可以到达这里 |

每个 `[authorized_fingerprints."<fingerprint>"]` 条目里也有同样的四个配置项。在那里，`*_send` 表示“通过它的入站连接发给这台对方电脑”，`*_receive` 表示“来自这台对方电脑”。两端如何配合，见[剪贴板同步如何工作](/docs/clipboard-sync/)。

- **新连接。** 你添加的连接和你授权的电脑，四个开关一开始都是开着的。设置窗口里它们显示为**与对方电脑共享剪贴板**、**接受对方电脑的剪贴板**、**发送文件**和**接收文件**。授权一台已经授权过的电脑，只会更新它的名称，它的开关保持原来的值。
- **已有的条目。** 条目保持它在 `config.toml` 里的值。
- **手写的文件。** 缺少剪贴板配置项时视为关闭。缺少文件配置项时，跟随同一条目的剪贴板配置项：`file_send` 跟随 `clipboard_send`，`file_receive` 跟随 `clipboard_receive`。漫键第一次保存这个文件时，会把两个文件配置项明确写出来，写成 true 或 false，此后文件配置项就各自独立了。`authorized_fingerprints` 的简写形式 `"<fingerprint>" = "name"` 里，所有开关都是关闭的。

关闭某个开关会立即生效，并且重启后仍保持。

![设置窗口里一个连接的四个共享开关：两个管剪贴板，两个管文件，全部开启](/media/window-sharing.en.webp)

## 在 Mac 上把 Command 当作 Control

在 Mac 上，每个出站的客户端都有一个可选的**把 Command 当作 Control 使用**开关，默认关闭。对方电脑运行 Windows 或 Linux 时它很有用：Command+C、V、A、Z 到了那边就是 Ctrl+C、V、A、Z。

这是单向的别名，不是互换。键盘上的 Control 键仍然是 Control，而 Command 在这个客户端上不再充当对方的 Super 键或 Windows 键。在文件里，在 `[[clients]]` 条目上设置 `command_as_ctrl = true`。如果发送的电脑运行的不是 macOS，这个配置项会被忽略。

## 按住修饰键才能越过边缘

每个出站的客户端都有一个可选的**按住修饰键才能越过边缘**开关。打开后，除非按住所选的修饰键，否则移向那个客户端的边缘不会有任何作用。按住这个键时，越过边缘的表现与自动越过完全一样。左边或右边的键都可以。

在设置窗口里选择 Control、Alt/Option、Shift 或 Super/Command/Windows。在文件里，`[[clients]]` 条目上的设置是 `require_crossing_modifier = true` 和 `crossing_modifier = "control"`、`"alt"`、`"shift"` 或 `"super"`。默认是关闭，所以已有的客户端仍然自动越过。

在能报告边缘处按住了哪些修饰键的后端上，漫键会在锁定或隐藏指针之前先检查这一点。被拦下的越过动作就停在本机屏幕的边缘，没有短暂的抓取与释放。开关关闭时，完全不做这项检查。

## 有多个地址的电脑

一台有多个地址的对方电脑，例如同时接着网线又连着 Wi-Fi 的笔记本电脑，会通过 mDNS 广播每个接口的地址。漫键不需要任何设置就能发现全部地址。让它们竞速、用最先连上的那个，可能会落到较慢的 Wi-Fi 路径上，所以你可以自己选择。

设置窗口里的**连接地址**下拉菜单会列出每个候选地址，以及它的 IP 地址、接口类型（有线或 Wi-Fi）和延迟。接口类型由对方电脑广播；延迟来自一个轻量的后台探测。下拉菜单提供：

- **自动**：让所有候选地址竞速，优先选 mDNS 广播的主接口。它绝不会自己切换。
- **最快**（默认）：优先选可达且延迟最低的候选地址，并一直用它。只有当前路径断了，或另一条路径在持续一段时间里快得多时，才会切换。切换就意味着重新连接，而重新连接会把指针甩回这台电脑。所以在指针最后一次进入那台对方电脑之后的一小时内，漫键不会切换（连接本来就要被替换的情况除外），并且对每台对方电脑最多每五分钟切换一次。这个模式在任何网络上都不需要配置就能工作。
- **指定某个地址**：只在当前网络上把连接固定到那个 IP 地址。固定会一直保持（不会悄悄故障转移）。它与网络的指纹（默认网关的 MAC 地址）绑定，所以在家里设置的固定，不会让连接在另一个网络上失效。在那里，漫键会退回到基本的 `mode`。

`mode` 保存在 `[[clients]]` 条目上。每个网络的固定设置保存在 `network_locks` 表里，以网络指纹为键，只含数字形式的 IP 地址。发现到的地址、延迟和接口标签都是实时状态，不会保存。
