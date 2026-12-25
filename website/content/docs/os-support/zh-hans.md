---
title: "漫键在 macOS、Windows 和 Linux 上：各系统支持什么"
description: 漫键支持哪些系统和 Linux 桌面、每个系统能做什么、已知问题，以及漫键在各个桌面上使用的后端。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇系统支持说明的标题，旁边是深色背景上的漫键图标
product: 0.19.2
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

漫键可在 macOS、Windows 和 Linux 上运行。macOS 和 Windows 有安装包，Linux 需要从源码构建。在 Linux 上，受支持的 Wayland 桌面里的电脑可以作主控端，而在 X11 下只能被控制。复制文件在 macOS 和 Windows 上可用，Linux 暂不支持。没有手机或平板的版本。

## 各系统支持什么

| 功能 | macOS | Windows | Linux |
| --- | --- | --- | --- |
| 控制其他电脑 | 支持 | 支持 | Wayland 下支持，X11 下不支持 |
| 被其他电脑控制 | 支持 | 支持 | Wayland 和 X11 下都支持 |
| 剪贴板文字 | 支持 | 支持 | 支持 |
| 复制和拖拽文件 | 支持 | 新功能，需要测试 | 暂不支持 |
| 排列多台电脑 | 支持 | 支持 | 尚未测试 |

剪贴板同步支持每次最多 100 MiB 的纯文字，以及文件。图片和富文本不同步。

![接在中间那台 Windows 电脑上的一套键盘和鼠标，同时控制一台 Mac 笔记本和一台 Linux 电脑；含 Linux 的多台排列尚未测试](/media/three-systems.webp)

## 支持的系统和桌面

- **macOS**：安装包需要 Apple 芯片和 macOS 15 或更高版本。Intel Mac 请从源码构建漫键。
- **Windows**：安装包需要 64 位 Windows 10 或更高版本。
- **Linux**：GNOME 45 或更高版本、KDE Plasma 6.1 或更高版本，以及大多数基于 wlroots 的合成器，包括 Sway 1.8 或更高版本、Hyprland 和 Wayfire。目前没有 Linux 安装包，见[从源码构建漫键](/docs/building-from-source/)。

安装方法见[安装漫键](/docs/installation/)。

## 已知问题

- **X11** 目前只有键鼠模拟（执行）功能。X11 下的电脑只能用在接收端：可以被控制，但不能控制其他电脑。
- **Sway 和其他基于 wlroots 的合成器。** 接收端没有 libei 的合成器，目前在客户端一侧不处理修饰键事件。发送端的电脑没有使用 `layer-shell` 后端时，Ctrl、Shift、Alt 和 Super 键就不起作用。
- **Wayfire。** 请使用较新的 [Wayfire](https://github.com/WayfireWM/wayfire) 版本（必须比 10 月 23 日更新），并在 Wayfire 配置的插件列表里加入 `shortcuts-inhibit`。否则无法读取键鼠操作。
- **Windows。** 向 Windows 系统发送键鼠操作时，如果那台电脑没有接真正的鼠标，鼠标光标是看不见的。
- **排列电脑。** 画布、穿越多台电脑和壁纸方块在 Linux 上还没有测试过，可能不像文中所述那样工作。排列的其他限制见[排列你的电脑](/docs/arranging-computers/#limits)。
- **长文字。** 复制超过几千字节的文字是新功能。目前只在 macOS 上测试过，还没有在 Windows 或 Linux 上测试，在 Linux 上还有一些自己的限制，见[长文字](/docs/clipboard-sync/#long-text)。
- **文件。** 复制和拖拽文件的限制见[复制和拖拽文件](/docs/copying-files/)。

## 手机和平板

漫键是面向 macOS、Windows 和 Linux 的桌面软件。没有手机或平板的版本。

## 读取与模拟后端

发送事件的电脑需要一个键鼠读取后端。接收事件的电脑需要一个键鼠模拟后端和一个键鼠读取后端。漫键根据当前的桌面环境或合成器，自动选择合适的后端。

### 键鼠模拟

| 桌面 | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | 支持 | | | | | |
| Wayland (KDE) | | 支持 | 支持 | | | |
| Wayland (GNOME) | | 支持 | 支持 | | | |
| Windows | | | | 支持 | | |
| macOS | | | | | 支持 | |
| X11 | | | | | | 支持 |

- `wlroots` 使用协议 [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) 和 [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1)。大多数基于 wlroots 的合成器都有这两个协议。
- `libei` 使用 [libei](https://gitlab.freedesktop.org/libinput/libei)。GNOME 45 或更高版本、KDE Plasma 6.1 或更高版本上可用。
- `xdp` 使用 [freedesktop remote-desktop portal](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop)。GNOME 和 Plasma 上可用。
- `x11`、`windows` 和 `macos` 分别是 X11 会话、Windows 和 macOS 的后端。

### 键鼠读取

| 桌面 | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | 支持 | | | | |
| Wayland (KDE) | 支持 | 支持 | | | |
| Wayland (GNOME) | | 支持 | | | |
| Windows | | | 支持 | | |
| macOS | | | | 支持 | |
| X11 | | | | | 暂不支持 |

- `layer-shell` 通过 [layer-shell 协议](https://wayland.app/protocols/wlr-layer-shell-unstable-v1)，在显示器的边缘创建一个一像素宽的窗口来捕获光标。
- `libei` 使用 [libei](https://gitlab.freedesktop.org/libinput/libei)。GNOME 45 或更高版本、KDE Plasma 6.1 或更高版本上可用。
- `windows` 和 `macos` 是 Windows 和 macOS 上的键鼠读取后端。
- `x11` 读取暂不可用，正在开发中。
- 在 Hyprland 上，漫键会自动优先选择 `layer-shell` 读取，因为那里显示器的热插拔可能干扰通过 portal 进行的读取。明确指定的后端仍然优先。
- 运行当前版本的电脑会交换完整的显示器布局。进入屏幕、从屏幕返回以及放置光标，因此都遵循真实的外侧边缘，显示器错落排列或位于负坐标时也一样。较旧的对方电脑仍使用包围所有显示器的矩形。
- 在 `layer-shell` 上，当漫键把指针作为本地后备方案交还给这台电脑时，如果合成器有虚拟指针输入，它会在释放指针锁之后，把光标放在当前显示器的边缘。其他合成器使用指针锁的位置提示。
