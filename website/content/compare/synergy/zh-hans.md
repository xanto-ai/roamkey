---
title: 漫键与 Synergy 对比
description: 漫键和 Synergy 在价格、许可证、系统、剪贴板、文件、加密和设置上有什么不同，关于 Synergy 的每条陈述都附来源。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇对比的标题，旁边是漫键图标
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergy 是在电脑之间共享一套键盘和鼠标的商业程序。它作为三个产品销售：Synergy 1、Synergy 3 和 Synergy 4 Dragon，每个产品都有档次，决定电脑台数和部分功能[^features]。漫键是自由软件，只有一个下载，没有档次。想要一家会测试每个版本并提供客户支持的公司、或者使用长期支持版 Linux 发行版的人，适合用 Synergy[^sdeskflow]。想要一个免费开源、适用于 Mac、Windows 电脑和 Wayland Linux 桌面、加密始终开启的程序的人，适合用漫键。

关于名称的说明：这家公司曾有几年叫 Symless，并在 2026 年 7 月把名称改回了 Synergy[^about]。网站仍然是 symless.com，页脚写的是 Synergy App Ltd[^shome]。下载页面把第三个产品标为“Synergy 4 Dragon Beta”[^sdownload]。

![漫键：三台电脑原来配三套键盘和鼠标；拿走两套，剩下的一套就够三台用](/media/one-desk.webp)

## 并排比较

| | 漫键 | Synergy |
| --- | --- | --- |
| 价格与许可证 | 免费。GPL-3.0-or-later。没有付费档次，电脑台数没有上限。 | 付费。个人许可证是一次性付款[^purchase]。2026-12-24 向来自美国的访问者显示的价格，以美元计：Synergy 3 Lite $49，Plus $59，Max $69；Synergy 1 Basic $29，Pro $39[^purchase]。2026-12-25，该页面还向部分访问者提供每月 $5 的订阅，涵盖 Synergy 的所有产品[^purchase]。Synergy 4 Dragon 的价格：未核实。该页面按访问者所在的国家选择货币，所以各地区价格不同[^purchase]。档次决定电脑台数：Synergy 1 Basic 3 台，Pro 15 台；Synergy 3 Lite 3 台，Plus 5 台，Max 15 台；Synergy 4 Dragon Lite 2 台，Plus 5 台，Max 15 台[^features]。许可证：Synergy 声明，Synergy 1，以及 Synergy 3 和 Synergy 4 里的 Core，采用 GPL 2.0[^sdeskflow]；Deskflow wiki 在一份标注截至 2024 年 10 月仍然准确的列表里，把 Synergy 3 列为专有软件[^forks]。 |
| 操作系统 | 有面向 Apple 芯片、macOS 15 或更高版本的 macOS 安装包，以及 64 位 Windows 10 或更高版本的安装包。Linux 需要从源码构建：GNOME 45 或更高版本、KDE Plasma 6.1 或更高版本，以及大多数基于 wlroots 的合成器。在 X11 下，Linux 电脑可以被控制，但不能控制其他电脑。 | Windows 10 及更高版本：Synergy 1 支持 x64 和 Arm，Synergy 3 和 Synergy 4 Dragon 支持 x64。三个产品都支持 Apple 芯片和 Intel 上的 macOS 12 及更高版本。Linux：Synergy 1 列出的范围最广，包括 Rocky 8 和 Ubuntu 22.04，支持 x64 和 Arm；Synergy 3 列出 deb、rpm、Arch 和 Flatpak，支持 x64 和 Arm；Synergy 4 Dragon 列出 Debian 13、Fedora 43 及更高版本、Ubuntu 26.04 和 Arch，支持 x64[^features]。三个产品在 Wayland 和 X11 上都能用[^sdeskflow]。购买页面还提到了 Raspberry Pi OS[^purchase]。 |
| 账户或特殊硬件 | 不需要账户，也不需要许可证密钥。主控端就是接着键盘和鼠标的那台电脑，电脑都在同一个局域网里。 | 购买页面上的系统要求：电脑在同一个网络里，并且各有自己的屏幕。使用时不要求联网。个人许可证在程序第一次作为服务端或客户端启动时激活；对于离线网络，账户里提供离线序列号[^purchase]。Synergy 4 Dragon 处于抢先体验阶段，在此期间不需要激活[^features]。下载页面有一个登录入口，用来查看你拥有哪个产品[^sdownload]。运行程序是否必须登录：未核实。 |
| 剪贴板与文件 | 纯文字，每次最多 100 MiB。macOS 和 Windows 上的文件和文件夹（Windows 上是新功能，需要更多测试；Linux 暂不支持）。图片和富文本不同步。 | 三个产品的每个档次都能复制粘贴文字和图片。文件传输：Synergy 1 和 Synergy 3 没有；Synergy 4 Dragon 只有 Plus 和 Max 档次有[^features]。 |
| 加密 | 始终开启：键盘和鼠标操作用 DTLS，文件用 TLS。每台电脑有自己的证书。 | 取决于产品和档次。TLS 在 Synergy 1 Pro、Synergy 3 Plus 和 Max，以及 Synergy 4 Dragon 的每个档次里，其中 Synergy 4 Dragon 默认开启。Synergy 1 Basic 和 Synergy 3 Lite 不含 TLS[^features]。 |
| 设置 | 在每台电脑上打开漫键，在接着键盘和鼠标的那台上点**设为主控端**。其他电脑会自己被找到；把每台拖进排列里，放到它在你桌上的位置。 | Synergy 1 没有自动发现：你要输入 IP 地址。Synergy 3 和 Synergy 4 Dragon 会自动找到电脑[^features]。电脑是否在界面里通过拖动来排列：未核实。 |
| 维护 | 0.19.2 版于 2026-12-25 发布。第一个公开版本是 0.19.0，于 2026-12-22 发布。漫键不会自动更新：新版本需要手动安装。 | 2026-12-24 的下载页面显示：Synergy 1 v1.22.5（2026 年 12 月 16 日）、Synergy 3 v3.9.1（2026 年 10 月 29 日）、Synergy 4 Dragon Beta v4.2.0（2026 年 12 月 21 日）[^sdownload]。Synergy 声明这三个产品都在开发，并持续获得新功能和修复[^sdeskflow]。 |

## Synergy 更合适的情况

- **你想要程序背后有一家公司。** Synergy 称自己是建立在开源项目 Deskflow 之上的商业产品。公司在版本发布之前会测试它们，并提供客户支持，它的商业许可证还增加了优先支持、锁定设置，以及在许多台电脑上安装时的协助[^sdeskflow]。对于漫键，问题和疑问请提交到 GitHub 的 issue 列表。
- **你使用长期支持版的 Linux 发行版。** Synergy 1 支持这类发行版，例如 Ubuntu 22.04 和 Rocky Linux 8[^sdeskflow]。漫键目前没有 Linux 安装包，需要从源码构建。
- **你的 Linux 电脑运行 X11。** Synergy 声明三个产品在 X11 和 Wayland 上都能用[^sdeskflow]。用漫键的话，X11 下的 Linux 电脑只能被控制。
- **你有 Intel Mac 或较旧的 macOS。** Synergy 列出了 Apple 芯片和 Intel 上的 macOS 12 及更高版本[^features]。漫键的安装包需要 Apple 芯片和 macOS 15 或更高版本；Intel Mac 上的漫键需要从源码构建。
- **你要在电脑之间复制图片。** Synergy 的每个档次都能复制粘贴文字和图片[^features]。漫键同步纯文字和文件，不同步图片。
- **你想先试用，再一次性付款。** 个人许可证是一次性付款，有 30 天的免费试用（不需要银行卡），并支持 30 天内退款[^purchase]。
- **你看重悠久的历史。** Synergy 在 2001 年首次发布，公司在 2008 年接手了它[^about]。

## 漫键更合适的情况

- **你不想付费，也不想选档次。** 漫键是免费的，所有功能都在一个下载里：加密、剪贴板同步、复制文件和任意台数的电脑。在 Synergy 里，档次决定电脑台数，在 Synergy 1 和 Synergy 3 里还决定是否包含 TLS[^features]。
- **你要在 Mac 和 Windows 电脑之间复制文件。** 漫键可以通过复制粘贴在 macOS 和 Windows 之间复制文件和文件夹；在 Windows 上这是新功能，需要更多测试。Synergy 1 和 Synergy 3 没有列出文件传输[^features]。见[复制文件](/docs/copying-files/)。
- **你不想要账户，也不想激活。** 漫键没有需要登录的账户，也没有需要激活的东西。Synergy 1 或 Synergy 3 的个人许可证在程序第一次启动时激活[^purchase]；Synergy 4 Dragon 在抢先体验期间不需要激活[^features]。
- **软件由你的公司出钱。** 漫键对所有人只有一种许可证，没有单独的商业版。对于 Synergy，购买页面说，公司付款、报销、部署或管理 Synergy 时需要 Business 许可证；如果你用自己的钱购买，即使用 Synergy 来工作，个人许可证也是合适的[^purchase]。

漫键也有在这里值得一提的限制。0.19.0 版是它的第一个公开版本，图片和富文本不同步，在 Linux 上还没有安装包，也还不能复制文件。完整列表见[系统支持](/docs/os-support/)。

## 如何切换

1. 在每台共享键盘和鼠标的电脑上安装漫键。安装包在[下载页](/download/)上；细节见[安装](/docs/installation/)。
2. 在每台电脑上打开漫键，在接着键盘和鼠标的那台上点**设为主控端**。把每台你认识的电脑拖进排列里。每一步见[开始使用](/docs/getting-started/)。
3. 拖动方块，直到它们和你的桌面一致。

![漫键：点击“设为主控端”，再把两台电脑的卡片拖进排列里，它们就变成已连接的方块](/media/setup.en.webp)

漫键不需要许可证密钥和账户，所以没有别的要设置的。要与其他程序比较，见[软件 KVM 程序总览](/compare/software-kvm-overview/)。

[^features]: Synergy 网站，各产品和档次的功能，<https://symless.com/synergy/features>。
[^purchase]: Synergy 网站，购买页面，<https://symless.com/synergy/purchase>。
[^sdownload]: Synergy 网站，下载页面，<https://symless.com/synergy/download>。
[^sdeskflow]: Synergy 网站，关于 Synergy 和 Deskflow 的页面，<https://symless.com/synergy/deskflow>。
[^about]: Synergy 网站，关于页面，<https://symless.com/synergy/about>。
[^shome]: Synergy 网站，首页，<https://symless.com/synergy>。
[^forks]: Deskflow wiki，“Project Forks”，<https://github.com/deskflow/deskflow/wiki/Project-Forks>。
