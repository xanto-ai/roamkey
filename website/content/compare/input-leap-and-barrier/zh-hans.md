---
title: 漫键与 Input Leap、Barrier 对比
description: Input Leap 已归档，Barrier 已不再维护。这两个程序各覆盖什么（每条陈述都附来源），以及漫键有哪些不同做法。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇对比的标题，旁边是漫键图标
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier 和 Input Leap 是同一家族的免费开源程序：Barrier 派生自 Synergy 1.9 的代码库[^breadme]，Input Leap 则是 Barrier 原来的维护者们对 Barrier 做的分支[^ilreadme]。与漫键相比，如今主要的区别在于维护情况。Input Leap 的仓库已于 2026 年 7 月 26 日归档，只读[^ilreadme]，Barrier v2.4.0 的说明则写明 Barrier 已不再维护[^b240]。对已经在用它们的人，或者使用较新程序不覆盖的系统的人，两者仍是一种选择。漫键适合在当前的 Mac、Windows 电脑和 Wayland Linux 桌面上搭建新环境的人。

![漫键：三台电脑原来配三套键盘和鼠标；拿走两套，剩下的一套就够三台用](/media/one-desk.webp)

## 并排比较

| | 漫键 | Input Leap | Barrier |
| --- | --- | --- | --- |
| 价格与许可证 | 免费。GPL-3.0-or-later。 | 免费开源。许可证文件是带有允许 OpenSSL 的例外条款的 GNU GPL 第 2 版[^illicense]。 | 免费开源。许可证文件是带 OpenSSL 例外的 GNU GPL 第 2 版[^blicense]。 |
| 操作系统 | 有面向 Apple 芯片、macOS 15 或更高版本的 macOS 安装包，以及 64 位 Windows 10 或更高版本的安装包。Linux 需要从源码构建，面向 Wayland 桌面；在 X11 下，Linux 电脑可以被控制，但不能控制其他电脑。 | Windows 10 和 11；macOS 10.12 及更新版本；Linux；FreeBSD；OpenBSD。不支持 32 位 Windows[^ilreadme]。v3.0.0 加入了对 Wayland 的支持，并注明 XWayland 无法正常工作[^il300]。 | Windows 7、8、8.1、10 和 11；macOS，界面需要 10.12 Sierra 或更新版本；Linux；FreeBSD；OpenBSD。不支持 32 位 Windows。不支持 Wayland：“As of late 2021, there is no expected completion date for Wayland support”[^breadme]。 |
| 账户或特殊硬件 | 不需要账户。主控端就是接着键盘和鼠标的那台电脑。 | 未核实。我们读过的页面对两者都没有提到。 | 未核实。我们读过的页面对两者都没有提到。 |
| 剪贴板与文件 | 纯文字，每次最多 100 MiB。macOS 和 Windows 上的文件和文件夹（Windows 上是新功能，需要更多测试；Linux 暂不支持）。图片和富文本不同步。 | 支持剪贴板共享，但目前在 Wayland 下的 Linux 上不支持。拖放在 Linux 上不起作用[^ilreadme]。v3.0.0 加入了剪贴板大小限制，并在 X11 下，在复制和粘贴 png、tiff、jpg 和 webp 图片时做格式转换[^il300]。 | 支持剪贴板共享。拖放在 Linux 上不起作用[^breadme]。v2.4.0 加入了 `--drop-target`，它“improves drag and drop support on Windows when Barrier is being run as a portable app”[^b240]。 |
| 加密 | 始终开启：键盘和鼠标操作用 DTLS，文件用 TLS。 | 未核实。我们读过的 README 和发布说明没有说明默认是否开启加密。 | 从 v2.4.0 起，命令行下默认加密：`--enable-crypto` 成了默认，`--disable-crypto` 可以关闭它。SSL 连接用 SHA256 指纹确认。验证客户端身份默认是关闭的[^b240]。 |
| 设置 | 在每台电脑上打开漫键，在接着键盘和鼠标的那台上点**设为主控端**。其他电脑会自己被找到；把每台拖进排列里，放到它在你桌上的位置。 | 在服务端，把新的屏幕拖到网格上；屏幕名称必须完全一致，包括大小写。在客户端，输入服务端的 IP 地址，或者在提示时使用 Bonjour 或自动配置。`--config` 用来加载配置文件[^ilreadme]。 | 步骤相同：在服务端把屏幕拖到网格上，在客户端输入服务端的 IP 地址或使用 Bonjour 自动配置，并用 `--config` 加载配置文件[^breadme]。 |
| 维护 | 0.19.2 版于 2026-12-25 发布。第一个公开版本是 0.19.0，于 2026-12-22 发布。 | 仓库页面写道：“This repository was archived by the owner on Jul 26, 2026. It is now read-only.”[^ilreadme] 最新发布版本是 v3.0.3，发布于 2025-06-13[^illatest]。默认分支的最后一次提交：2025-11-27[^ilcommits]。 | v2.4.0 的说明写道：“Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project.”[^b240] 最新发布版本是 v2.4.0，发布于 2021-11-01[^blatest]。默认分支的最后一次提交：2022-02-04[^bcommits]。仓库本身没有归档[^brepo]。 |

## Input Leap 或 Barrier 更合适的情况

- **它们对你已经够用。** 如果你的设置今天还能运行，没有什么逼你改变。在你指望其中任何一个再用好几年之前，请先读表里引用的 Input Leap 的归档通知[^ilreadme]和 Barrier 的维护说明[^b240]。
- **你有较旧的系统。** Barrier 列出了 Windows 7、8 和 8.1[^breadme]，Input Leap 列出了 macOS 10.12 及更新版本[^ilreadme]。漫键的安装包需要 64 位 Windows 10 或更高版本，或者 Apple 芯片上的 macOS 15 或更高版本。
- **你使用 FreeBSD 或 OpenBSD。** 两个程序都列出了它们[^ilreadme][^breadme]。漫键覆盖 macOS、Windows 和 Linux。
- **你想用发行版自带的软件包。** Barrier 的 README 指向了许多发行版里的软件包列表[^breadme]。漫键目前没有 Linux 安装包，需要从源码构建。
- **你在 X11 下复制图片。** Input Leap v3.0.0 在 X11 下加入了对剪贴板里 png、tiff、jpg 和 webp 图片的转换[^il300]。漫键同步纯文字和文件，不同步图片。

## 漫键更合适的情况

- **你想要一个有当前发布版本的程序。** 漫键 0.19.2 于 2026-12-25 发布。Input Leap 和 Barrier 的状态，见上面表格里的维护一行[^ilreadme][^b240]。
- **你的 Linux 桌面运行 Wayland。** 在 GNOME 45 或更高版本、KDE Plasma 6.1 或更高版本和大多数基于 wlroots 的合成器上，漫键在 Wayland 下既能控制也能被控制，Linux 上的剪贴板文字也能用。Barrier 不支持 Wayland[^breadme]，Input Leap 目前在 Wayland 下的 Linux 上不共享剪贴板[^ilreadme]。
- **你不想输入屏幕名称和地址。** 在漫键里，主控端会自己在局域网里找到其他电脑。新电脑在你把它拖进排列里之前什么也得不到。
- **你在 Mac 和 Windows 电脑之间复制文件。** 漫键可以在 macOS 和 Windows 之间复制文件和文件夹；在 Windows 上这是新功能，需要更多测试。见[复制文件](/docs/copying-files/)。
- **你想要不用开关的加密。** 漫键始终用 DTLS 加密键盘和鼠标操作，用 TLS 加密文件。[加密](/docs/encryption/)说明了这能防住什么。

## 如何切换

如果你想尽量接近现有的做法，请先看 Deskflow：它的 README 声明，从 v1.17.0.96 起，Deskflow 与 Input Leap 和 Barrier 网络兼容[^dreadme]。见[漫键与 Deskflow 对比](/compare/deskflow/)。

用漫键的话，每台电脑都必须运行漫键，所以所有电脑要一起换：

1. 从[下载页](/download/)在每台电脑上安装漫键。
2. 在接着键盘和鼠标的电脑上点**设为主控端**，再把其他每台拖进排列里。细节见[开始使用](/docs/getting-started/)。

不需要屏幕名称：每台电脑都以它自己的名称出现。所有程序见[总览](/compare/software-kvm-overview/)。

![漫键：画布上并排的三台电脑，各自带着名称，主控端在中间](/media/window-three.en.webp)

[^ilreadme]: Input Leap 仓库，README 和归档通知，<https://github.com/input-leap/input-leap>。
[^illicense]: Input Leap 仓库，许可证文件，<https://github.com/input-leap/input-leap/blob/master/LICENSE>。
[^il300]: Input Leap，v3.0.0 的发布说明，<https://github.com/input-leap/input-leap/releases/tag/v3.0.0>。
[^illatest]: GitHub 接口，Input Leap 的最新发布版本，<https://api.github.com/repos/input-leap/input-leap/releases/latest>。
[^ilcommits]: GitHub 接口，Input Leap 的提交，<https://api.github.com/repos/input-leap/input-leap/commits>。
[^breadme]: Barrier 仓库，README，<https://github.com/debauchee/barrier>。
[^blicense]: Barrier 仓库，许可证文件，<https://github.com/debauchee/barrier/blob/master/LICENSE>。
[^b240]: Barrier，v2.4.0 的发布说明，<https://github.com/debauchee/barrier/releases/tag/v2.4.0>。
[^blatest]: GitHub 接口，Barrier 的最新发布版本，<https://api.github.com/repos/debauchee/barrier/releases/latest>。
[^bcommits]: GitHub 接口，Barrier 的提交，<https://api.github.com/repos/debauchee/barrier/commits>。
[^brepo]: GitHub 接口，Barrier 仓库，<https://api.github.com/repos/debauchee/barrier>。
[^dreadme]: Deskflow 仓库，README，<https://github.com/deskflow/deskflow>。
