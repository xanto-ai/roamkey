---
title: 漫键 0.19.5
description: 显示服务重启后恢复控制 Mac，并让指针停留在真实显示器上，不再落到看不见的虚拟屏幕。
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: 文字“漫键 0.19.5”，旁边是漫键图标
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

漫键 0.19.5 于 2026 年 12 月 30 日发布。它修复了两个 macOS 问题，这些问题可能让被控 Mac 无法进入，或让指针落到你看不见的显示器上。它之前的公开版本是 0.19.2。

![被控端 Mac 窗口显示 Studio Mac 已连接到 MacBook，并有“断开连接”和“改为主控端”按钮](/media/window-member.en.webp)

## 显示服务重启后仍可控制 Mac

如果 Mac 屏幕变黑，macOS 要求输入密码，但 Mac 没有重启，漫键可能会继续运行，却失去与这台 Mac 显示器的有效连接。之后指针会拒绝进入它，退出漫键或安装新版本也不会替换遗留的后台进程。

在 0.19.5 中，后台进程会随启动它的应用一起结束，漫键启动时也会替换遗留的进程。请在要把指针移入的 Mac 上安装此版本，特别是那台 Mac 曾出现这个问题时。

## 指针只停留在看得见的显示器上

有些远程控制程序会在显示器旁边添加虚拟显示器。以前的漫键可能把指针送到那里，点击有效，却什么也看不见。漫键 0.19.5 改为只使用真实显示器和 AirPlay 显示器。没有显示器的 Mac 仍会使用它的虚拟显示器，因此仍然可以被控制。

## 升级所有电脑

请在所有电脑上安装 0.19.5，让它们使用同一版本。这次没有新的 Windows 行为，但所有电脑保持同一版本可以避免主控端和被控电脑之间出现差异。

macOS 安装包已通过 Apple 公证。Windows 安装包、主程序和卸载程序均已签名并带时间戳。请从[下载页](/download/)下载安装包，或查看 [GitHub 上的发布页](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]。覆盖旧版本安装时，漫键会保留设置和连接。

[^release]: 漫键 0.19.5 的发布说明和安装包，<https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>。
