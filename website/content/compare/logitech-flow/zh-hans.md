---
title: 漫键与 Logitech Flow 对比
description: Logitech Flow 配合 Windows 和 macOS 上支持 Flow 的罗技鼠标工作。它与共享一台电脑的键盘和鼠标的漫键相比如何。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇对比的标题，旁边是漫键图标
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flow 是 Logi Options+ 应用的一项功能。它让一只支持 Flow 的罗技鼠标，以及随它一起的一个支持 Flow 的罗技键盘，在运行 Windows 或 macOS 的电脑之间切换[^flow]。漫键是免费的程序，共享接在一台电脑（主控端）上的键盘和鼠标，也能在 Linux 上运行。已经有兼容的罗技设备、并且有两三台电脑的人，适合用 Logitech Flow[^lplus]。没有支持 Flow 的设备、有 Linux 电脑、或者电脑更多的人，适合用漫键。

![漫键：普通鼠标、垂直鼠标和触控板轮流换上，用哪一个，指针都能越过边缘到另一台电脑](/media/any-mouse.webp)

## 并排比较

| | 漫键 | Logitech Flow |
| --- | --- | --- |
| 价格与许可证 | 免费。GPL-3.0-or-later。 | 价格：未核实。产品页面提供下载，没有标明价格。需要一只与 Flow 兼容的罗技鼠标[^flow]。许可条款：未核实。 |
| 操作系统 | 有面向 Apple 芯片、macOS 15 或更高版本的 macOS 安装包，以及 64 位 Windows 10 或更高版本的安装包。Linux 需要从源码构建，面向 Wayland 桌面；在 X11 下，Linux 电脑可以被控制，但不能控制其他电脑。 | Flow 页面列出 Windows 10 及更高版本和 macOS 14 及更高版本[^flow]。Logi Options+ 没有 Linux 版本：“There is currently no native Linux build.”[^lplus] |
| 账户或特殊硬件 | 不需要账户。漫键共享接在主控端上的键盘和鼠标。电脑台数没有上限。 | 一只支持 Flow 的罗技鼠标，在每台电脑上用各自的通道配对；要让键盘跟着走，还需要一个支持 Flow 的罗技键盘；每台电脑上都装 Logi Options+，并且都在同一个网络里[^flow]。最多三台电脑[^lplus]：两台或三台，取决于鼠标支持多少个 Easy-Switch 设备[^lold]，产品页面说的是两台[^flow]。建议用 Logi ID 登录来备份设置，而离线安装包不含 Flow，罗技把它算作依赖云端的功能[^lplus]。Flow 是否要求登录：未核实。 |
| 剪贴板与文件 | 纯文字，每次最多 100 MiB。macOS 和 Windows 上的文件和文件夹（Windows 上是新功能，需要更多测试；Linux 暂不支持）。图片和富文本不同步。 | 文字、图片和文件可以通过复制粘贴在电脑之间传输[^flow]。根据一篇关于早期 Logitech Options 软件、最后编辑于 2022 年 10 月的文章，不支持把文件从一台电脑拖到另一台[^lold]。这一点对 Logi Options+ 是否仍然成立：未核实。 |
| 加密 | 始终开启：键盘和鼠标操作用 DTLS，文件用 TLS。 | 关于早期 Logitech Options 软件的文章说，电脑之间会在 TCP 端口 59866 上建立一个安全的对等网络，通过它发送的所有流量都经过加密[^lold]。这一说法是否也适用于 Logi Options+：未核实。 |
| 设置 | 在每台电脑上打开漫键，在接着键盘和鼠标的那台上点**设为主控端**。其他电脑会自己被找到；把每台拖进排列里，放到它在你桌上的位置。 | 根据关于早期 Logitech Options 软件的文章：与同一只鼠标配对的电脑会被自动找到，罗技的一项云服务帮助发现路由器或防火墙后面的电脑，第一次连接需要访问互联网，电脑在界面里被拖到相应位置[^lold]。Logi Options+ 的文章要求处于完全相同的 Wi-Fi 或有线网络子网，并说电脑休眠或显示锁屏时 Flow 会暂停[^lplus]。 |
| 维护 | 0.19.2 版于 2026-12-25 发布。第一个公开版本是 0.19.0，于 2026-12-22 发布。 | 关于 Logi Options+ 的支持文章最后编辑于 2026-11-26[^lplusapi]。Logi Options+ 的当前版本和发布日期：未核实。 |

## Logitech Flow 更合适的情况

- **你已经在用与 Flow 兼容的罗技设备。** 有了支持 Flow 的鼠标（例如产品页面主推的 MX 系列鼠标），Logitech Flow 分三步设置：在每台电脑上安装 Logi Options+，把鼠标与每台电脑配对，并让它们连到同一个网络[^flow]。
- **你要在电脑之间复制图片。** Logitech Flow 通过复制粘贴传输文字、图片和文件[^flow]。漫键同步纯文字和文件，不同步图片。
- **你的电脑只有 Windows 和 macOS，而且是两三台。** 罗技把 Flow 描述为可以控制同一局域网里最多三台 Windows 和 macOS 电脑[^lplus]。
- **你的 Mac 运行 macOS 14。** Logitech Flow 页面列出 macOS 14 及更高版本[^flow]。漫键的安装包需要 Apple 芯片上的 macOS 15 或更高版本。

## 漫键更合适的情况

- **你没有支持 Flow 的设备。** 漫键共享接在主控端上的键盘和鼠标，它们始终连接在那一台电脑上。
- **桌上有 Linux 电脑。** 漫键在 Linux 上从源码构建，支持 Wayland 桌面。Logi Options+ 没有 Linux 版本[^lplus]。
- **你有超过三台电脑。** 漫键对电脑台数没有上限。你把它们摆在画布上，四面都能放，指针可以连续穿过好几台。
- **你想让一切都留在局域网里。** 漫键没有账户，只在局域网里工作，中间没有服务器。
- **你想读源代码。** 漫键是 GPL-3.0-or-later 许可证下的自由软件，代码是公开的。

漫键也有自己的限制：图片和带格式的文字不同步，与 Windows 电脑互相复制文件是新功能。

## 如何切换

用漫键时，键盘和鼠标仍连接在一台电脑（主控端）上，漫键通过局域网把它们的操作带到其他电脑。

1. 从[下载页](/download/)在每台电脑上安装漫键。
2. 让键盘和鼠标继续连在你最常坐的那台电脑上，在那里点**设为主控端**。
3. 把其他每台电脑拖进排列里，放到它在你桌上的位置。

![尚未连接任何电脑时的漫键窗口：这台电脑的名称和地址，以及“设为主控端”按钮](/media/window-home.en.webp)

[开始使用](/docs/getting-started/)介绍了每一步，[更换主控端](/docs/changing-the-host/)说明如何让另一台电脑接过这个角色。其他程序见[总览](/compare/software-kvm-overview/)。

[^flow]: Logitech，Flow 产品页面，<https://www.logitech.com/en-us/software/flow.html>。
[^lplus]: Logitech 支持，关于 Logi Options+ 的文章，<https://support.logi.com/hc/en-us/articles/1500006416522>。
[^lold]: Logitech 支持，关于早期 Logitech Options 软件的文章“Logitech Flow”，<https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>；它最后编辑的日期在帮助中心接口里，<https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>。
[^lplusapi]: Logitech 支持，同一篇 Logi Options+ 文章，通过帮助中心接口获取，<https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>。
