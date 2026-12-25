---
title: "在 Linux 上使用漫键：Wayland、X11 与从源码构建"
description: 漫键在 Linux 的 Wayland 和 X11 下能做什么、还有什么不能用，以及在没有安装包的情况下如何从源码构建。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇指南的标题，旁边是漫键图标
topic: t005
product: 0.19.2
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

漫键可以在 Linux 上运行，但目前没有安装包，需要从源码构建。在 Wayland 下，Linux 电脑既可以控制其他电脑，也可以被控制；在 X11 下只能被控制。剪贴板文字可用。Linux 暂不支持复制文件，排列多台电脑也还没有在那里测试过。

## Linux 上什么可用

| 功能 | 在 Linux 上 |
| --- | --- |
| 控制其他电脑 | Wayland 下可以，X11 下不可以 |
| 被其他电脑控制 | Wayland 和 X11 下都可以 |
| 剪贴板文字 | 支持 |
| 复制和拖拽文件 | 暂不支持 |
| 排列多台电脑 | 尚未测试 |
| 安装包 | 没有，需要从源码构建 |

三个系统的同一张表见[系统支持](/docs/os-support/)。

![接在中间那台 Windows 电脑上的一套键盘和鼠标，同时控制一台 Mac 笔记本和一台 Linux 电脑；含 Linux 的多台排列尚未测试](/media/three-systems.webp)

## 在 Wayland 下

支持这些桌面：

- GNOME 45 或更高版本
- KDE Plasma 6.1 或更高版本
- 大多数基于 wlroots 的合成器，包括 Sway 1.8 或更高版本、Hyprland 和 Wayfire

漫键会根据桌面自己选择如何读取和重放键鼠操作。在 GNOME 和 KDE Plasma 上它使用 libei，重放键鼠操作时也可以使用桌面的 `RemoteDesktop` portal。在 wlroots 合成器上，它用 layer-shell 协议读取，用 wlroots 的虚拟指针和键盘协议重放。

三个已知问题：

- **wlroots 合成器上的修饰键。** 不支持 libei 的 wlroots 合成器作为被控电脑时，只有发送键鼠操作的电脑使用 layer-shell 方式，才会处理 Ctrl、Shift、Alt 和 Super 这几个修饰键。发送方用别的方式时，这些键不起作用。
- **Wayfire。** 请使用较新的版本，并在 Wayfire 配置的插件列表里加入 `shortcuts-inhibit`。没有它，漫键无法读取键鼠操作。
- **排列多台电脑。** 画布、连续穿越多台电脑和壁纸方块在 Linux 上还没有测试过。它们在那里可能不像文中所述那样工作。

## 在 X11 下

在 X11 下，漫键可以重放键鼠操作，但不能读取。实际上，X11 电脑可以被运行 macOS、Windows 或 Wayland 下的 Linux 的主控端控制，而它自己的键盘和鼠标无法移到其他电脑上。X11 下的读取在计划之中，还没有完成。

## 从源码构建

漫键还不在 Arch、Fedora 或 nixpkgs 的软件仓库里。你需要 Rust，以及 GTK 4 和 libadwaita 的开发包。然后一条命令就能构建并安装：

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

程序会装到 `~/.cargo/bin`。Debian 和 Ubuntu、Arch、Fedora 和 Nix 的软件包名称见[从源码构建](/docs/building-from-source/)。

## 构建之后

- **启动。** 运行 `roamkey`。窗口会打开，步骤和其他系统相同，见[开始使用](/docs/getting-started/)。
- **防火墙。** 除非你选了别的端口，漫键使用 UDP 端口 4252，长文字使用同一端口号的 TCP。运行 `sudo roamkey firewall`。对于 ufw 或 firewalld，它会自己添加规则；对于 nftables 或 iptables，它只打印命令，由你自己运行。它只放行 UDP。要传长文字，请自己再放行同一端口号的 TCP。
- **登录时启动。** 漫键会注册自己在你登录时启动，用的是 `~/.config/autostart/` 里的一个文件。从源码目录的 `target` 目录里运行的副本绝不会被注册。
- **不带窗口。** `roamkey daemon` 让漫键在后台运行，例如作为 systemd 用户服务。见[命令行](/docs/command-line/)。
- **设置和日志。** 配置文件是 `~/.config/roamkey/config.toml`，日志在 `~/.local/state/roamkey/`。见[配置](/docs/configuration/)。

## 还不能用的

- **文件。** Linux 电脑不参与复制或拖拽文件。键盘、鼠标和剪贴板文字照常工作。在其他电脑的设置里，对 Linux 电脑无法使用**发送文件**和**接收文件**：它们是置灰的。
- **长文字，尚未测试。** 复制超过几千字节的文字是新功能，还没有在 Linux 上测试。它还有一些只适用于 Linux 的限制，列在[剪贴板同步](/docs/clipboard-sync/#long-text)里。
- **在 X11 下作主控端。** 见上文。
- **安装包。** 目前没有 Linux 安装包，漫键也不会自动更新。要升级，请退出漫键，构建新版本，并装到旧版本上。所有电脑请使用同一版本。
- **你的语言里的部分文字。** 桌面入口只有英语、德语和简体中文。

漫键的好几个部分还没有在 Linux 上测试过。如果有什么在你的桌面上不能用，请[在 GitHub 上提交 issue](https://github.com/xanto-ai/roamkey/issues)，并写明你的发行版、桌面，以及会话是 Wayland 还是 X11。目前最有帮助的，就是来自 Linux 桌面的反馈。
