---
title: 漫键与 Deskflow 对比
description: 漫键和 Deskflow 都是免费的开源软件。本页比较两者的系统支持、剪贴板、加密、设置和维护情况，Deskflow 的各项内容都附有来源。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇对比的标题，旁边是漫键图标
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

漫键和 Deskflow 都是共享一套键盘和鼠标的免费开源程序，而且 Deskflow 和漫键一样，默认加密连接[^dreadme]。主要区别在于覆盖范围与设置方式之间的取舍。Deskflow 列出的系统更多，包括 FreeBSD 和 Intel Mac，并声明与 Input Leap、Barrier 和 Synergy 1 的网络兼容[^dreadme]。漫键能自己找到其他电脑，并有 macOS 和 Windows 的签名安装包。需要那些系统或那种兼容性的人，适合用 Deskflow。有 Mac、Windows 电脑和 Wayland Linux 桌面、又不想输入地址的人，适合用漫键。

![漫键：指针从 Mac 移到 Windows 电脑，用同一把键盘在那边打字，然后指针再移回来](/media/mac-windows.webp)

## 并排比较

| | 漫键 | Deskflow |
| --- | --- | --- |
| 价格与许可证 | 免费。GPL-3.0-or-later。没有付费档次。 | 免费开源，采用带 OpenSSL 例外的 GPL-2.0[^dreadme]。 |
| 操作系统 | 有面向 Apple 芯片、macOS 15 或更高版本的 macOS 安装包，以及 64 位 Windows 10 或更高版本的安装包。Linux 需要从源码构建：GNOME 45 或更高版本、KDE Plasma 6.1 或更高版本，以及大多数基于 wlroots 的合成器。在 X11 下，Linux 电脑可以被控制，但不能控制其他电脑。 | Windows 10 v1809 或更高版本。项目为 Apple 芯片提供的构建需要 macOS 13 或更高版本；Intel Mac 或本地构建需要 macOS 12 或更高版本。Linux 的服务端和客户端需要 libei 1.3+ 和 libportal 0.8+，界面需要 Qt 6.7+；不满足这些条件的系统，README 建议使用 Flatpak。官方支持 FreeBSD。支持 Wayland，并注明“Some features may be unavailable or broken on Wayland”[^dreadme]。 |
| 账户或特殊硬件 | 不需要账户。主控端就是接着键盘和鼠标的那台电脑。 | 未核实。我们读过的页面既没有提到账户，也没有提到特殊硬件。 |
| 剪贴板与文件 | 纯文字，每次最多 100 MiB。macOS 和 Windows 上的文件和文件夹（Windows 上是新功能，需要更多测试；Linux 暂不支持）。图片和富文本不同步。 | 支持剪贴板共享[^dreadme]。有一项设置限制剪贴板的大小（以兆字节计），另一项可以关闭剪贴板共享[^dconfig]。v1.27.0 的说明列出了对 Wayland 剪贴板的支持[^d127]。支持哪些格式，例如文字和图片：未核实。复制或拖拽文件：未核实。 |
| 加密 | 始终开启：键盘和鼠标操作用 DTLS，文件用 TLS。每台电脑有自己的证书。 | 默认启用 TLS 加密[^dreadme]。设置项 `tlsEnabled` 的默认值是 `true`[^dconfig]。 |
| 设置 | 在每台电脑上打开漫键，在接着键盘和鼠标的那台上点**设为主控端**。其他电脑会自己被找到；把每台拖进排列里。安装包有签名，macOS 应用经过 Apple 公证。 | 有界面，也有纯文本配置文件；要给客户端指定服务端的 IP 地址或主机名[^dconfig]。没有自动发现，而且根据一个标注截至 2024 年 10 月仍然准确的 wiki 页面，项目也不打算开发[^forks]。它可以不带界面、从命令行运行[^dwiki]。README 说，macOS 会把未签名的应用报告为已损坏，因为项目没有使用 Apple 证书做公证；Windows 则需要另外安装 Microsoft Visual C++ Redistributable[^dreadme]。通过拖动来排列电脑：未核实。 |
| 维护 | 0.19.2 版于 2026-12-25 发布。第一个公开版本是 0.19.0，于 2026-12-22 发布。漫键不会自动更新。 | 最新发布版本是 v1.27.0，发布于 2026-10-01[^dlatest]。一个持续更新的预发布构建“Continuous v1.27.0.38”，日期是 2026-12-23[^dreleases]。仓库没有归档，最近一次推送在 2026-12-23[^drepo]。 |

## Deskflow 更合适的情况

- **你需要漫键没有覆盖的系统。** Deskflow 列出了 Windows、macOS、Linux 和 BSD 衍生系统，官方支持 FreeBSD，并支持 macOS 12 起的 Intel Mac[^dreadme]。漫键只有面向 Apple 芯片 Mac 和 64 位 Windows 的安装包。
- **你的一些电脑已经在运行相关的程序。** 从 v1.17.0.96 起，Deskflow 与 Input Leap、Barrier 和 Synergy 1 网络兼容；Synergy 3 暂不兼容[^dreadme]。用漫键的话，每台电脑都必须运行漫键。
- **你不想在 Linux 上从源码构建。** 对于不满足库要求的 Linux 系统，Deskflow 的 README 建议使用 Flatpak[^dreadme]。漫键目前没有 Linux 安装包。
- **你想自己设定剪贴板的上限。** Deskflow 有一项设置用来限制剪贴板的大小，以兆字节计[^dconfig]。漫键里文字的上限固定为每次 100 MiB，更长的文字不会发送。
- **你看重悠久的历史。** Deskflow 最初是 Chris Schoeneman 在 2001 年创建的 Synergy[^dreadme]。它是 Synergy 的官方上游项目，Synergy 通过贡献代码和提供资金支持它[^drel]。

## 漫键更合适的情况

- **你不想输入地址。** 在漫键里，主控端会自己在局域网里找到其他电脑，新电脑在你把它拖进排列里之前什么也得不到。据它的 wiki 所说，Deskflow 没有自动发现[^forks]。
- **你想要不用额外步骤就能打开的安装包。** 漫键的 macOS 应用用 Developer ID 签名并经过 Apple 公证，Windows 安装包有签名，不需要管理员权限。关于 Deskflow，请看它的 README 里关于公证和 Visual C++ Redistributable 的说明[^dreadme]。
- **你的 Linux 桌面运行 Wayland。** 在 GNOME 45 或更高版本、KDE Plasma 6.1 或更高版本和大多数基于 wlroots 的合成器上，漫键在 Wayland 下既能控制也能被控制，剪贴板文字也能用。Deskflow 的 README 说它支持 Wayland，并且有些功能在 Wayland 上可能不可用或有问题[^dreadme]。漫键在 Linux 上也有自己的限制：还不能复制文件，长文字和排列多台电脑也都还没有在那里测试过。

![漫键：主控端窗口：画布上有一台已连接的电脑，下面是两台新电脑的卡片，正等着接入](/media/window-allow.en.webp)

## 如何切换

Deskflow 的设置方式是一个服务端加几个客户端，每个客户端都要给定服务端的地址[^dconfig]。漫键不用输入地址：你选好主控端，也就是接着键盘和鼠标的那台电脑，它会自己找到其他电脑。

1. 在每台电脑上安装漫键，从[下载页](/download/)获取，或者在 Linux 上[从源码构建](/docs/building-from-source/)。
2. 按照[开始使用](/docs/getting-started/)操作：先**设为主控端**，再把其他电脑拖进来。

如果某台电脑找不到，漫键也可以按 IP 地址添加，见[添加电脑](/docs/adding-a-computer/)。其他程序见[总览](/compare/software-kvm-overview/)。

[^dreadme]: Deskflow 仓库，README，<https://github.com/deskflow/deskflow>。
[^dconfig]: Deskflow 仓库，配置文档，<https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>。
[^d127]: Deskflow，v1.27.0 的发布说明，<https://github.com/deskflow/deskflow/releases/tag/v1.27.0>。
[^forks]: Deskflow wiki，“Project Forks”，<https://github.com/deskflow/deskflow/wiki/Project-Forks>。
[^dwiki]: Deskflow wiki，首页，<https://github.com/deskflow/deskflow/wiki>。
[^drel]: Deskflow wiki，“Relationship with Synergy”，<https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>。
[^dlatest]: GitHub 接口，Deskflow 的最新发布版本，<https://api.github.com/repos/deskflow/deskflow/releases/latest>。
[^dreleases]: GitHub 接口，Deskflow 的发布版本，<https://api.github.com/repos/deskflow/deskflow/releases>。
[^drepo]: GitHub 接口，Deskflow 仓库，<https://api.github.com/repos/deskflow/deskflow>。
