---
title: 漫键与 Lan Mouse 对比
description: 漫键是 Mousehop 的修改版，而 Mousehop 是 Lan Mouse 的分支。两个程序有哪些共同点、哪里不同，以及各适合什么样的桌面。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇对比的标题，旁边是漫键图标
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

漫键和 Lan Mouse 有共同的根：漫键是 Mousehop 的修改版，而 Mousehop 本身是 lan-mouse 的分支[^roamkey]。漫键与这两个项目都没有隶属关系，也未获其背书，并且无法与它们互连。主要区别在于在此之上增加了什么。漫键能自己找到电脑，可以把任意多台电脑排在画布上，并同步剪贴板文字和文件；Lan Mouse 在几个 Linux 发行版里有软件包，目前还不支持剪贴板[^lmreadme]。想要原版项目、尤其是在 Linux 上使用的人，适合用 Lan Mouse。Mac 与 Windows 电脑混用、同时还需要复制粘贴的桌面，适合用漫键。

## 两者的共同点

两者都是 GPL 第 3 版下的自由软件[^lmlicense]。两者都用 DTLS 加密键盘和鼠标操作，而且 Lan Mouse 的 README 带有和漫键指南相同的说明：目前还没有针对计时侧信道攻击的防护措施[^lmreadme]。两者列出的 Linux 桌面相同，并且在两者里，X11 下的 Linux 电脑都只能处于接收端[^lmreadme]。两者都有命令行界面和后台模式[^lmreadme]。

## 并排比较

| | 漫键 | Lan Mouse |
| --- | --- | --- |
| 价格与许可证 | 免费。GPL-3.0-or-later。 | 免费开源。许可证文件是 GNU GPL 第 3 版[^lmlicense]，`Cargo.toml` 里写的是 `GPL-3.0-or-later`[^lmcargo]。 |
| 操作系统 | 有面向 Apple 芯片、macOS 15 或更高版本的 macOS 安装包，以及 64 位 Windows 10 或更高版本的安装包。Linux 需要从源码构建：GNOME 45 或更高版本、KDE Plasma 6.1 或更高版本，以及大多数基于 wlroots 的合成器。在 X11 下，Linux 电脑可以被控制，但不能控制其他电脑。 | GNOME >= 45；KDE Plasma >= 6.1；大多数基于 wlroots 的合成器，包括 Sway (>= 1.8)、Hyprland 和 Wayfire；Windows；macOS。X11 只有键鼠模拟，所以只能处于接收端。README 说 macOS 应用没有经过 Apple 公证。它还提到另一位作者做的、面向 Android 和 iOS 的概念验证应用，可以用作遥控器[^lmreadme]。Windows 和 macOS 的最低版本：未核实。 |
| 账户或特殊硬件 | 不需要账户。主控端就是接着键盘和鼠标的那台电脑。 | 是否需要账户：未核实。连接的建立方式是授权另一台电脑的证书指纹，在界面里用 **Authorize**[^lmreadme]。 |
| 剪贴板与文件 | 纯文字，每次最多 4 KiB。macOS 和 Windows 上的文件和文件夹（Windows 上是新功能，需要更多测试；Linux 暂不支持）。图片和富文本不同步。 | 暂不支持剪贴板：“Clipboard support”是 README 里路线图上尚未完成的一项[^lmreadme]。文件传输：未核实；README 没有提到。 |
| 加密 | 始终开启：键盘和鼠标操作用 DTLS，文件用 TLS。 | 所有网络流量都经过加密，使用 WebRTC.rs 的 DTLS 实现[^lmreadme]。 |
| 设置 | 在接着键盘和鼠标的电脑上点**设为主控端**。其他电脑会自己被找到；对每台点**允许**。把方块拖到任意一侧，数量不限。按 IP 地址添加电脑是备用办法。 | 在界面里点 **Add**，输入另一台电脑的主机名；接收的电脑授权指纹。配置文件 `$XDG_CONFIG_HOME/lan-mouse/config.toml` 里有左、右、上、下几个位置。有命令行界面和后台模式 `lan-mouse daemon`。防火墙里必须放行 UDP 端口 4242 或你选定的端口[^lmreadme]。自动发现：未核实。 |
| 维护 | 0.19.0 版于 2026-12-22 发布，是第一个公开版本。 | 在 2026-12-24 15:23 UTC，GitHub 上的最新发布版本是 v0.11.0，发布于 2026-06-12[^lmlatest]；再前一个 v0.10.0 是 2024-11-07 的[^lmreleases]。仓库里还有一个标签 v0.12.0[^lmtags]，指向 2026-12-24 12:48 UTC 的一次提交，提交说明是“chore: Release”[^lmcommits]，而 crates.io 显示最新的稳定版本是 0.12.0[^lmcrates]。当时 GitHub 上的发布列表里没有 v0.12.0[^lmreleases]。仓库没有归档，最近一次推送在 2026-12-24[^lmrepo]。 |

## Lan Mouse 更合适的情况

- **你想要 Linux 上的软件包。** Lan Mouse 在官方 Arch 仓库、nixpkgs 和 Fedora 的 Terra 仓库里都有，在 Windows 上可以用 winget 安装[^lmreadme]。漫键目前没有 Linux 安装包，需要从源码构建。
- **Linux 是你的主要系统。** Lan Mouse 覆盖许多 Linux 桌面，尤其是 Sway 和 Hyprland 这样基于 wlroots 的合成器，它的 README 还介绍了 systemd 服务[^lmreadme]。漫键列出的桌面相同，但它较新的部分在那里有限制：Linux 暂不支持复制文件，排列多台电脑也还没有在 Linux 上测试过。
- **你想要原版项目。** 这份代码是从 Lan Mouse 开始的，它的仓库在我们核对的当天有一个新标签 v0.12.0，指向当天的一次提交[^lmtags][^lmcommits]。没有那项工作就没有漫键。
- **你不需要共享剪贴板。** 如果你只要移动指针和打字，Lan Mouse 能做到，并且所有流量都加密[^lmreadme]。

## 漫键更合适的情况

- **你想要在电脑之间复制粘贴。** 漫键同步剪贴板文字（每次最多 4 KiB），并能在 macOS 和 Windows 之间复制文件和文件夹。在 Lan Mouse 里，剪贴板支持仍是路线图上尚未完成的一项[^lmreadme]。
- **你不想输入主机名。** 在漫键里，主控端会自己在局域网里找到其他电脑，新电脑在你点**允许**之前什么也得不到。
- **你想自由摆放电脑。** 漫键有一块画布，你可以把方块拖到任意一侧，指针可以连续穿过好几台电脑。Lan Mouse 的配置文件有四个位置：左、右、上、下[^lmreadme]。
- **你用 Mac。** 漫键的 macOS 应用用 Developer ID 签名并经过 Apple 公证。Lan Mouse 的 README 说它的 macOS 应用没有经过公证[^lmreadme]。
- **你想要自己语言的界面。** 漫键有 18 种语言，切换时不用重启。

## 如何切换

漫键无法与 lan-mouse 互连，所以每台电脑要同时更换[^roamkey]。

1. 在所有电脑上安装漫键：[下载页](/download/)有安装包，Linux 见[从源码构建](/docs/building-from-source/)。
2. 在接着键盘和鼠标的电脑上点**设为主控端**，再对其他每台点**允许**，见[开始使用](/docs/getting-started/)。

漫键使用自己的端口，默认是 4252：键鼠操作用 UDP，文件用同一端口号的 TCP。如果你手动建过防火墙规则，请检查它。[在 Linux 上使用漫键](/guides/roamkey-on-linux/)更详细地介绍了 Linux，[总览](/compare/software-kvm-overview/)里有其他程序。

[^roamkey]: 漫键 0.19.0 版的 README，“Credits and license”一节，<https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>。
[^lmreadme]: Lan Mouse 仓库，README，<https://github.com/feschber/lan-mouse>。
[^lmlicense]: Lan Mouse 仓库，许可证文件，<https://github.com/feschber/lan-mouse/blob/main/LICENSE>。
[^lmcargo]: Lan Mouse 仓库，`Cargo.toml`，<https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>。
[^lmlatest]: GitHub 接口，Lan Mouse 的最新发布版本，<https://api.github.com/repos/feschber/lan-mouse/releases/latest>。
[^lmreleases]: GitHub 接口，Lan Mouse 的发布版本，<https://api.github.com/repos/feschber/lan-mouse/releases>。
[^lmtags]: GitHub 接口，Lan Mouse 的标签，<https://api.github.com/repos/feschber/lan-mouse/tags>。
[^lmcommits]: GitHub 接口，Lan Mouse 的提交，<https://api.github.com/repos/feschber/lan-mouse/commits>。
[^lmcrates]: crates.io 接口，lan-mouse 这个 crate，<https://crates.io/api/v1/crates/lan-mouse>。
[^lmrepo]: GitHub 接口，Lan Mouse 仓库，<https://api.github.com/repos/feschber/lan-mouse>。
