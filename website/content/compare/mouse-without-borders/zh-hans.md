---
title: "Mouse Without Borders 与 Mac：漫键如何比较"
description: Mouse Without Borders 是 PowerToys 的一部分，而 PowerToys 的要求只列出了 Windows。它与漫键在 macOS、Windows 和 Linux 上的比较，附来源。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇对比的标题，旁边是漫键图标
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Borders 是 Microsoft PowerToys 里的一个工具，PowerToys 是微软出品的一套免费开源工具[^pt]。它可以用一套键盘和鼠标控制最多四台电脑[^mwb]，而 PowerToys 的系统要求只列出了 Windows[^ptinstall]。漫键可在 macOS、Windows 和 Linux 上运行。如果桌上的每台电脑都运行 Windows，并且不超过四台，Mouse Without Borders 很合适[^mwb]。桌上还有 Mac 或 Linux 电脑、或者电脑超过四台的人，适合用漫键。

![漫键：指针从 Mac 移到 Windows 电脑，用同一把键盘在那边打字，然后指针再移回来](/media/mac-windows.webp)

## 并排比较

| | 漫键 | Mouse Without Borders |
| --- | --- | --- |
| 价格与许可证 | 免费。GPL-3.0-or-later。 | 免费开源，是 Microsoft PowerToys 的一部分[^pt]。PowerToys 采用 MIT 许可证[^ptlicense]。 |
| 操作系统 | 有面向 Apple 芯片、macOS 15 或更高版本的 macOS 安装包，以及 64 位 Windows 10 或更高版本的安装包。Linux 需要从源码构建，面向 Wayland 桌面；在 X11 下，Linux 电脑可以被控制，但不能控制其他电脑。 | x64 或 ARM64 处理器上的 Windows 11，或 Windows 10 2004 版（20H1，build 19041）或更新版本。要求里只列出了 Windows；页面没有提到 macOS 或 Linux[^ptinstall]。 |
| 账户或特殊硬件 | 不需要账户。主控端就是接着键盘和鼠标的那台电脑。电脑台数没有上限。 | 是否需要账户：未核实；页面没有提到。两台电脑用一个安全密钥连接：它在一台电脑上生成，再连同第一台电脑的名称，输入到另一台电脑上。最多四台电脑[^mwb]。 |
| 剪贴板与文件 | 纯文字，每次最多 100 MiB。macOS 和 Windows 上任意大小的文件和文件夹（Windows 上是新功能，需要更多测试；Linux 暂不支持）。图片和富文本不同步。 | 剪贴板是共享的，文件会在机器之间传输。文件通过剪贴板复制，上限是 100 MB。复制粘贴只支持单个文件，拖放也是，而拖放对网络文件不起作用。文件夹和多个文件必须先放进 zip 文件[^mwb]。通过剪贴板传图片：未核实。 |
| 加密 | 始终开启：键盘和鼠标操作用 DTLS，文件用 TLS。 | 未核实。文档介绍了安全密钥，没有说明连接是否加密[^mwb]。 |
| 设置 | 在每台电脑上打开漫键，在接着键盘和鼠标的那台上点**设为主控端**。其他电脑会自己被找到；把每台拖进排列里，放到它在你桌上的位置。 | 在 PowerToys 设置里进行。你手动输入另一台电脑的名称和安全密钥，再把设备图标拖成顺序；布局是一行，或 2 乘 2 的网格。它可以安装为服务，这样也能控制锁屏和以提升权限运行的程序；微软警告说，这会带来额外的安全风险[^mwb]。自动发现：未核实。 |
| 维护 | 0.19.2 版于 2026-12-25 发布。第一个公开版本是 0.19.0，于 2026-12-22 发布。漫键不会自动更新。 | PowerToys 的最新发布版本是“Release v0.103.3551”，发布于 2026-12-22[^ptlatest]。仓库没有归档，最近一次推送在 2026-12-24[^ptrepo]。文档页面最后更新于 2026-06-13[^mwb]。 |

## Mouse Without Borders 更合适的情况

- **每台电脑都运行 Windows。** Mouse Without Borders 来自微软，不收费，是 PowerToys 的一部分[^pt]。
- **你想同时在所有电脑上打字。** 一个快捷键会把同样的输入发给每台电脑，另一个快捷键可以锁定所有电脑[^mwb]。
- **你需要锁屏或提升权限的程序。** 安装为服务后，Mouse Without Borders 可以控制锁屏和以提升权限运行的程序[^mwb]。
- **你有 ARM64 处理器的 Windows 电脑。** PowerToys 列出了 x64 和 ARM64[^ptinstall]。漫键的 Windows 安装包是 x64 构建。
- **你的电脑不超过四台，一次只传一个文件。** 在这些限制之内，剪贴板和最大 100 MB 的单个文件都能处理[^mwb]。

## 漫键更合适的情况

- **桌上有 Mac 或 Linux 电脑。** 漫键有 macOS 和 Windows 的安装包，在 Linux 上从源码构建。这样一套键盘和鼠标就能跨这三个系统使用。设置方法见指南[在 Mac 和 Windows 之间共享键盘和鼠标](/guides/share-keyboard-and-mouse-between-mac-and-windows/)。
- **你有超过四台电脑。** 漫键对电脑台数没有上限。你把它们摆在画布上，四面都能放，指针可以连续穿过好几台。
- **你要复制文件夹或许多文件。** 在 macOS 和 Windows 之间，漫键可以复制一个或多个文件以及整个文件夹，大小不限；它们在你粘贴时发送。在 Windows 上这是新功能，需要更多测试。见[复制文件](/docs/copying-files/)。
- **你想确知连接是加密的。** 漫键始终用 DTLS 加密键盘和鼠标操作，用 TLS 加密文件，每台电脑有自己的证书。
- **你不想输入名称和密钥。** 主控端会自己在局域网里找到其他电脑，新电脑在你把它拖进排列里之前什么也得不到。

漫键也有自己的限制：图片和带格式的文字不同步，与 Windows 电脑互相复制文件是新功能。

## 如何切换

如果每台电脑都运行 Windows，而且现在的设置满足你的需要，就不必更换。当桌上加入了一台 Mac，就在每台电脑上都装漫键，包括 Windows 电脑。

1. 从[下载页](/download/)下载安装包。Windows 安装包不需要管理员权限。首次启动时，如果 Windows 防火墙里还没有漫键的规则，漫键会请求一次管理员确认并添加规则。
2. 在接着键盘和鼠标的电脑上点**设为主控端**，再把其他每台拖进排列里。在 Mac 上，macOS 会先请你允许“辅助功能”和“输入监控”。

![漫键：主控端窗口：画布上有一台已连接的电脑，下面是两台新电脑的卡片，正等着接入](/media/window-allow.en.webp)

每一步见[开始使用](/docs/getting-started/)，其他程序见[总览](/compare/software-kvm-overview/)。

[^pt]: Microsoft Learn，Microsoft PowerToys，<https://learn.microsoft.com/en-us/windows/powertoys/>。
[^mwb]: Microsoft Learn，Mouse Without Borders，<https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>。
[^ptinstall]: Microsoft Learn，安装 PowerToys，<https://learn.microsoft.com/en-us/windows/powertoys/install>。
[^ptlicense]: PowerToys 仓库，许可证文件，<https://github.com/microsoft/PowerToys/blob/main/LICENSE>。
[^ptlatest]: GitHub 接口，PowerToys 的最新发布版本，<https://api.github.com/repos/microsoft/PowerToys/releases/latest>。
[^ptrepo]: GitHub 接口，PowerToys 仓库，<https://api.github.com/repos/microsoft/PowerToys>。
