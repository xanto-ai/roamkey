---
title: 漫键与 Apple Universal Control 对比
description: Universal Control 把一台 Mac 与同一 Apple 账户下的其他 Mac 和 iPad 连起来，漫键则把 Mac 与 Windows、Linux 电脑连起来。附资料来源的对比。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇对比的标题，旁边是漫键图标
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/logitech-flow, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Universal Control 是 macOS 和 iPadOS 内置的一项设置。有了它，一台 Mac 的键盘、鼠标或触控板，可以控制附近最多两台登录了同一个 Apple 账户的其他 Mac 或 iPad[^uc]。漫键是单独的程序，把 Mac 与 Windows 和 Linux 电脑连起来，不需要账户。Universal Control 适合只有 Mac 和 iPad 的人。漫键适合桌上 Mac 旁边放着 Windows 电脑或 Linux 电脑，或者几台 Mac 属于不同账户的情况。

![漫键：指针从 Mac 移到 Windows 电脑，用同一把键盘在那边打字，然后指针再移回来](/media/mac-windows.webp)

## 并排比较

| | 漫键 | Universal Control |
| --- | --- | --- |
| 价格与许可证 | 免费。GPL-3.0-or-later。 | 属于系统的一部分：在系统设置 > 显示器里打开，支持页面上的设置步骤不包含任何安装。支持页面没有提到价格[^uc]。许可条款：未核实。 |
| 操作系统 | 有面向 Apple 芯片、macOS 15 或更高版本的 macOS 安装包，以及 64 位 Windows 10 或更高版本的安装包。Linux 需要从源码构建，面向 Wayland 桌面；在 X11 下，Linux 电脑可以被控制，但不能控制其他电脑。没有手机或平板的版本。 | macOS Monterey 12.4 或更高版本，以及 iPadOS 15.4 或更高版本。Mac：2017 年或更新的 iMac 和 iMac Pro，以及 iMac (Retina 5K, 27-inch, Late 2015)；2016 年或更新的其他 Mac，MacBook Air (13-inch, 2017) 除外。iPad：所有 iPad Pro、iPad（第 6 代）或更新、iPad Air（第 3 代）或更新、iPad mini（第 5 代）或更新。页面只列出 Mac 和 iPad，没有列出 Windows 或 Linux[^uc]。 |
| 账户或特殊硬件 | 不需要账户。主控端就是接着键盘和鼠标的那台电脑。电脑在同一个局域网里，有线或 Wi-Fi 都行。电脑台数没有上限。 | 每台设备都登录同一个 Apple 账户，并启用双重认证。设备彼此相距 10 米（30 英尺）以内，并打开蓝牙、Wi-Fi 和接力（Handoff）。iPad 不能在共享它的蜂窝网络连接，Mac 也不能在共享它的互联网连接。一台 Mac 加上最多两台其他 Mac 或 iPad，一共三台设备[^uc]。 |
| 剪贴板与文件 | 纯文字，每次最多 4 KiB。macOS 和 Windows 上的文件和文件夹（Windows 上是新功能，需要更多测试；Linux 暂不支持）。图片和富文本不同步。 | 内容可以在设备之间复制。支持在设备之间拖放，例如在 Mac 之间拖文件，或把文件拖进 iPad 上的“文件”App；拖放不起作用的地方，可以用 Command-C 和 Command-V[^uc]。剪贴板究竟能带哪些内容，例如图片和文件：未核实。 |
| 加密 | 始终开启：键盘和鼠标操作用 DTLS，文件用 TLS。 | 未核实。支持页面没有提到加密[^uc]。 |
| 设置 | 在每台电脑上安装漫键，在接着键盘和鼠标的那台上点**设为主控端**。其他电脑会自己被找到；对每台点**允许**，再拖动方块，摆成和你桌面一致的位置。 | 把指针推过屏幕边缘，连接附近的设备；之后它可以自动重新连接。在“显示器”设置里，拖动设备的图片来排列它们；iPad 或另一台 Mac 可以放在左边、右边或下方，Mac 的显示器也可以放在上方[^uc]。 |
| 维护 | 0.19.0 版于 2026-12-22 发布，是第一个公开版本。漫键不会自动更新。 | macOS 和 iPadOS 的一项功能；支持页面没有给它单独的版本号，页面显示的发布日期是 2026 年 7 月 15 日[^uc]。 |

## Universal Control 更合适的情况

- **你只有 Mac 和 iPad。** Universal Control 是 macOS 和 iPadOS 的一部分，在每台设备的设置里打开即可[^uc]。
- **其中一台设备是 iPad。** Universal Control 支持 iPad[^uc]。漫键是桌面软件，没有平板或手机的版本。
- **你要在设备之间拖放文件和照片。** Universal Control 支持用鼠标或触控板在设备之间拖放，例如把文件拖进 iPad 上的“文件”App[^uc]。漫键只在运行 macOS 或 Windows 的电脑之间拖拽文件，而且不能从一台被控电脑拖到另一台。
- **你的 Mac 比较旧。** 在 Apple 列出的 Mac 上，Universal Control 从 macOS Monterey 12.4 起就能用[^uc]。漫键的安装包需要 Apple 芯片和 macOS 15 或更高版本。
- **你想用其中任何一个键盘。** 设备连接后，其中任何一台的键盘、鼠标或触控板都能用在所有设备上[^uc]。在漫键里，只有主控端的键盘和鼠标能移到其他电脑上。
- **你的设备不超过三台。** Universal Control 涵盖一台 Mac 加最多两台其他设备[^uc]。

## 漫键更合适的情况

- **桌上有 Windows 电脑或 Linux 电脑。** 漫键有 macOS 和 Windows 的安装包，在 Linux 上从源码构建，所以一套键盘和鼠标可以跨这些系统使用。设置方法见指南[在 Mac 和 Windows 之间共享键盘和鼠标](/guides/share-keyboard-and-mouse-between-mac-and-windows/)。
- **你的 Mac 登录了不同的账户。** 例如一台公司的 Mac 和一台你自己的 Mac。漫键没有账户：电脑只要在同一个局域网里即可。
- **你有超过三台电脑。** 漫键对电脑台数没有上限。你把它们摆在画布上，四面都能放，指针可以连续穿过好几台。
- **你不想依赖蓝牙。** Universal Control 需要打开蓝牙、Wi-Fi 和接力，并且设备彼此相距 10 米以内[^uc]。漫键在任何局域网里都能工作，有线或 Wi-Fi 都行。
- **你在 Windows 上使用 Mac 键盘。** 对 Windows 或 Linux 电脑打开**把 Command 当作 Control 使用**后，Command+C、V、A、Z 到了那边就是 Ctrl+C、V、A、Z。

![漫键：主控端窗口：中间是一台 Mac，周围连着四台电脑，其中两台是 Windows，一台是 Linux，另一台是 Mac](/media/window-cross.en.webp)

漫键也有自己的限制：剪贴板文字每次最多 4 KiB，图片不同步，并且每台电脑上都要安装这个应用。

## 如何切换

Universal Control 是一项系统设置，在系统设置 > 显示器里[^uc]。

1. 从[下载页](/download/)在每台电脑上安装漫键。在每台 Mac 上，首次启动时 macOS 会请你允许“辅助功能”和“输入监控”，**设置漫键**窗口会带你完成。
2. 在接着键盘和鼠标的电脑上点**设为主控端**。
3. 对每台你认识的电脑点**允许**，再拖动方块，摆成和你桌面一致的位置。

细节见[开始使用](/docs/getting-started/)，各系统支持什么见[系统支持](/docs/os-support/)。其他程序见[总览](/compare/software-kvm-overview/)。

[^uc]: Apple 支持，关于 Universal Control 的文章 102459，<https://support.apple.com/en-us/102459>。
