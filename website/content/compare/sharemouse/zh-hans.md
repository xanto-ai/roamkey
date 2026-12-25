---
title: 漫键与 ShareMouse 对比
description: ShareMouse 是面向 Windows 和 macOS 的商业软件，有供个人使用的免费版。它的各个版本与漫键相比如何，附来源。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇对比的标题，旁边是漫键图标
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouse 是面向 Windows 和 macOS 的商业软件，分 Free、Standard 和 Professional 三个版本[^shop][^dl]。漫键是面向 macOS、Windows 和 Linux 的免费开源软件，只有一个版本。想要更丰富的剪贴板、显示器功能和不需要主控端的设置方式、并愿意为此购买付费版本的 Windows 和 macOS 用户，适合用 ShareMouse。想要一个免费、加密始终开启的程序，在工作中和 Linux 上也能用的人，适合用漫键。

![漫键：三台电脑原来配三套键盘和鼠标；拿走两套，剩下的一套就够三台用](/media/one-desk.webp)

## 并排比较

| | 漫键 | ShareMouse |
| --- | --- | --- |
| 价格与许可证 | 免费。GPL-3.0-or-later。没有付费档次，电脑台数没有上限。 | 商业软件，有三个版本：Free、Standard 和 Professional。付费版本是一次性付款，获得终身有效的许可证，并含 12 个月的维护；没有退款政策[^shop]。Standard 和 Professional 的价格：未核实。Free 版供个人使用[^home]。电脑台数：Free 2 台，Standard 2 台，Professional 最多 9 台[^shop]。下载的程序可以试用全部功能 30 分钟，重启后再试用 30 分钟[^dl]。 |
| 操作系统 | 有面向 Apple 芯片、macOS 15 或更高版本的 macOS 安装包，以及 64 位 Windows 10 或更高版本的安装包。Linux 需要从源码构建，面向 Wayland 桌面；在 X11 下，Linux 电脑可以被控制，但不能控制其他电脑。 | “ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27”[^dl]。与 Linux 不兼容，目前也没有这方面的计划；不支持 iPhone、iPad 或 Android[^faq]。 |
| 账户或特殊硬件 | 不需要账户，也不需要许可证密钥。主控端就是接着键盘和鼠标的那台电脑。 | 是否需要账户：未核实；我们读过的页面没有提到。付费版本在激活许可证时需要短暂联网。ShareMouse 面向局域网，不能跨互联网使用[^faq]。 |
| 剪贴板与文件 | 纯文字，每次最多 100 MiB。macOS 和 Windows 上的文件和文件夹（Windows 上是新功能，需要更多测试；Linux 暂不支持）。图片和富文本不同步。 | 在付费版本里，剪贴板可以带“formatted text, bitmaps, files and folders containing multiple files”[^features]。文件和文件夹可以拖放[^drag]，Mac 和 Windows 之间也可以[^shop]。剪贴板是在你于目标电脑上按下专用的粘贴热键时传输的，而不是在复制的那一刻[^clip]。Free 版没有剪贴板共享，也没有文件拖放[^shop]。 |
| 加密 | 始终开启：键盘和鼠标操作用 DTLS，文件用 TLS。 | 加密随可选的密码保护而来[^features]。设置密码会对网络数据启用 AES 128（CBC 模式）加密：键盘输入、鼠标坐标、剪贴板传输和文件传输[^net]。密码保护只在 Standard 和 Professional 里有[^shop]。 |
| 设置 | 在每台电脑上打开漫键，在接着键盘和鼠标的那台上点**设为主控端**。其他电脑会自己被找到；把每台拖进排列里，放到它在你桌上的位置。 | 默认情况下，ShareMouse 会自动把局域网里每一个其他的 ShareMouse 安装添加到设置里[^net]。它称自己“Zero configuration”，并会自己判断显示器的位置。没有固定的主控端：任何一台电脑都可以控制其他电脑[^features]。手动排列显示器：未核实。 |
| 维护 | 0.19.2 版于 2026-12-25 发布。第一个公开版本是 0.19.0，于 2026-12-22 发布。漫键不会自动更新。 | 下载页面显示 Windows 和 Mac 的版本都是 7.0.33，发布日期都是 12/15/2026[^dl]。 |

## ShareMouse 更合适的情况

- **你想在剪贴板里带格式文字、图片和文件夹。** ShareMouse 的付费版本可以带格式文字、位图、文件和文件夹[^features]。漫键同步纯文字和文件，不同步图片或富文本。
- **你想用任何一个键盘来控制。** ShareMouse 没有固定的主控端，任何一台电脑都可以控制其他电脑[^features]。在漫键里，只有主控端的键盘和鼠标能移到其他电脑上；要换另一台电脑，用**改由这台电脑做主控端**。
- **你想让它自己完成设置。** ShareMouse 会自己添加局域网里的其他安装[^net]，并判断显示器的位置[^features]。
- **你需要它的显示器功能。** 版本对照表列出了：让多台电脑共用一台显示器，同时锁定各台电脑并同时启动它们的屏幕保护程序，以及向远程 Windows 电脑发送 CTRL-ALT-DEL，这些在 Professional 版里[^shop]。
- **你的 Mac 运行 macOS 14。** ShareMouse 列出了 macOS 14-15 和 26-27[^dl]。漫键的安装包需要 Apple 芯片上的 macOS 15 或更高版本。
- **你想要便携版。** ShareMouse 的下载页面提供 Windows 和 Mac 的便携版（Portable Edition）[^dl]。

## 漫键更合适的情况

- **你在工作中使用。** 漫键对所有人只有一种许可证。ShareMouse 的 Free 版面向个人用户[^home]；屏幕总数超过两块、在公司或组织里使用、用到付费功能，或者你靠这项工作获得收入时，就需要付费版本[^freeware]。
- **你想在任何情况下都有加密。** 漫键始终用 DTLS 加密键盘和鼠标操作，用 TLS 加密文件。在 ShareMouse 里，设置了密码才会开始加密[^net]，而密码保护属于付费版本[^shop]。
- **桌上有 Linux 电脑。** 漫键在 Linux 上从源码构建，支持 Wayland 桌面。ShareMouse 与 Linux 不兼容[^faq]。
- **你有很多台电脑。** 漫键对电脑台数没有上限。ShareMouse Professional 最多允许 9 台，另外两个版本是 2 台[^shop]。
- **你想读源代码。** 漫键是 GPL-3.0-or-later 许可证下的自由软件，代码是公开的。

漫键也有自己的限制：图片和带格式的文字不同步，与 Windows 电脑互相复制文件是新功能。

## 如何切换

漫键有主控端，所以请先决定哪台电脑接着键盘和鼠标。

1. 从[下载页](/download/)在每台电脑上安装漫键。
2. 在接着键盘和鼠标的电脑上点**设为主控端**。
3. 把每台你认识的电脑的卡片拖进排列里。在此之前，新电脑什么也得不到。
4. 拖动方块，直到它们和你的桌面一致。

以后想改用另一个键盘操作，就在那台电脑上点**改由这台电脑做主控端**；排列保持不变。见[更换主控端](/docs/changing-the-host/)和[剪贴板同步](/docs/clipboard-sync/)。其他程序见[总览](/compare/software-kvm-overview/)。

![漫键被控电脑的窗口：已连接到主控端，带有“断开”和“改由这台电脑做主控端”按钮](/media/window-member.en.webp)

[^home]: ShareMouse 网站，首页，<https://www.sharemouse.com/>。
[^shop]: ShareMouse 网站，带版本对照表的购买页面，<https://www.sharemouse.com/shop/>。
[^freeware]: ShareMouse 网站，Free 版的条款，<https://www.sharemouse.com/shop/freeware/>。
[^dl]: ShareMouse 网站，下载页面，<https://www.sharemouse.com/download/>。
[^faq]: ShareMouse 网站，常见问题，<https://www.sharemouse.com/faq/>。
[^features]: ShareMouse 网站，功能，<https://www.sharemouse.com/features/>。
[^clip]: ShareMouse 网站，剪贴板共享，<https://www.sharemouse.com/features/clipboard-sharing/>。
[^drag]: ShareMouse 文档，拖放，<https://www.sharemouse.com/doc/drag-drop/>。
[^net]: ShareMouse 文档，网络设置，<https://www.sharemouse.com/doc/settings/network/>。
