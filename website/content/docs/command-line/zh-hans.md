---
title: 从命令行或作为后台服务运行漫键
description: 用于打开窗口、命令行界面和守护进程模式的 roamkey 命令，防火墙端口，systemd 服务，以及日志的位置。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇命令行说明的标题，旁边是深色背景上的漫键图标
product: 0.19.2
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

运行 `roamkey` 会打开窗口。`roamkey cli` 提供命令行界面的命令，`roamkey daemon` 让漫键在后台不带窗口地持续运行，例如作为 systemd 服务。漫键总是把日志写进文件，所以即使没有通过终端启动，也有记录可查。

## 打开窗口

默认情况下，运行 `roamkey` 会打开 GTK 前端。接下来的步骤见[如何设置漫键](/docs/getting-started/)：在每台电脑上打开漫键，在接着键盘和鼠标的那台上按**设为主控端**，并把你认识的每台电脑从**待接入的电脑**区域拖进排列里。

如果发现不了某台电脑，可以在**设置**里按 IP 地址添加，见[添加电脑](/docs/adding-a-computer/#add-a-computer-by-ip-address)。已授权的指纹可以保存在配置文件里，见[配置文件](/docs/configuration/)。

要不带主窗口启动，运行 `roamkey --hidden`，见[登录时启动](/docs/installation/#launch-at-login)。

## 命令行界面

把 `cli` 作为参数传入，就能使用命令行界面。列出可用的命令：

```sh
roamkey cli help
```

![在终端里输入的三条命令：roamkey cli help、roamkey firewall 和 roamkey daemon](/media/terminal-commands.webp)

查看某个具体命令的用法：

```sh
roamkey cli <cmd> help
```

接入新电脑或选择不接入，没有对应的命令行操作，要在主控端窗口里进行。

一个已知限制：在 Windows 上，用 `roamkey cli` 发送的命令可能丢失。

## 守护进程模式

漫键可以用守护进程模式启动，让它在后台持续运行，例如放进 systemd 服务。使用 `daemon` 子命令：

```sh
roamkey daemon
```

## 在 Windows 上

`roamkey.exe` 是图形界面应用，所以只有在你给它一件事做时，它才会往终端输出：`roamkey.exe cli list`、`roamkey.exe --help`、`roamkey.exe daemon`。在命令行里只敲 `roamkey.exe`，它会保持安静并脱离终端，所以关掉那个终端不会带走应用。设置 `ROAMKEY_LOG_LEVEL`（例如设为 `debug`），可以让图形界面的启动也往终端输出日志。

和任何 Windows 图形界面程序一样，命令行会立即返回，不会等命令执行完。

只有 `roamkey daemon` 在运行时，不会显示 Windows 通知，因为那些通知是漫键应用的托盘气泡。

## 防火墙与端口

如果某台电脑仍然没有出现，请确认防火墙里放行了 UDP 端口 `4252`（或你选定的端口）。在电脑之间复制文件和长文字还需要放行同一端口号的 TCP。自动发现另外还需要局域网里的多播（mDNS）能够通过。

在 Windows 上，漫键会自己添加防火墙规则，见[安装漫键](/docs/installation/#windows)。在 Linux 上，运行 `sudo roamkey firewall`。对于 ufw 或 firewalld，它会自己添加规则；对于 nftables 或 iptables，它只打印命令，由你自己运行。它只放行 UDP。要传长文字，请自己再放行同一端口号的 TCP。

## Systemd 服务

要让漫键随图形会话自动启动，请使用源码里的 [systemd 服务文件](https://github.com/xanto-ai/roamkey/blob/v0.19.2/service/roamkey.service)。把文件复制到 `~/.config/systemd/user/`，然后启用服务：

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

请确认文件里的 `ExecStart=/usr/bin/roamkey daemon` 指向实际的 `roamkey` 二进制文件。如果二进制文件不在 `/usr/bin` 下，例如你是手动安装的，请修改它。

在 Linux 托盘里选择**退出漫键**，会停止正在运行的用户服务，但不会停用它。因此已启用的服务会在下一个图形会话里自动再次启动。

## 日志

漫键总是既把日志写进文件，也输出到 stderr。即使应用是从 Dock、访达、登录项或开始菜单启动的（那里的 stderr 会被丢弃），也有记录可以查看。

| 系统 | 目录 |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/`（默认 `~/.local/state/roamkey/`） |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

后台服务写入 `roamkey.log`，窗口写入 `roamkey-gui.log`。每个文件在达到 20 MiB 时轮转，并保留三份较旧的（`roamkey.log.1` 最新），所以日志总共不会超过约 160 MiB。崩溃信息写入同一目录里的 `panic.log`；在 Windows 上是 `%LOCALAPPDATA%\RoamKey\logs\panic.log`。

有两个环境变量可以改变这些行为：

- `ROAMKEY_LOG_LEVEL` 设置过滤规则，使用 `env_logger` 语法。默认是 `info`，外加处理越过边缘和交接的代码（`roamkey::capture`、`roamkey::emulation`、`roamkey_input_capture`）的 `debug`。
- `ROAMKEY_LOG_FILE=0` 关闭文件日志，只输出到 stderr。
