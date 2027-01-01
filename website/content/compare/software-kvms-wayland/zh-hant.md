---
title: 哪些軟體 KVM 支援 Wayland？
description: 比較漫鍵、Deskflow、Lan Mouse、Input Leap 和 Barrier 在 Wayland 下的表现、合成器要求与已知限制。
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: 漫键把 Linux、macOS 和 Windows 電腦排列在主控端周围
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Wayland 是一組合成器工作階段，所以“支援 Wayland”并不保证在每个桌面上結果都一樣。漫键公開版本 0.19.2 的指南列出 GNOME 45 或更高版本、KDE Plasma 6.1 或更高版本，以及大多数 wlroots 合成器，包括 Sway 1.8 或更高版本、Hyprland 和 Wayfire。指南也记录了 X11、Sway 和 Wayfire 的限制[^rk]。

![漫键显示 Linux Desk 在 Studio Mac 主控端上方，Windows 電腦在左右两侧，Mac mini 在下方](/media/window-cross.en.webp)

## 目前比較

表格记录的是各项目官方頁面在 2027-01-01 给出的信息。“未核實”表示我们查看的頁面没有清楚回答这一列的問題，不代表功能一定不能使用。

| 程式 | Wayland 輸入 | 條件或限制 | Wayland 下的剪貼簿 |
| --- | --- | --- | --- |
| 漫键[^rk] | 支援 | GNOME 45+、KDE Plasma 6.1+，以及大多数 wlroots 合成器，包括 Sway 1.8+、Hyprland 和 Wayfire。X11 只能接收輸入。Sway 和部分 wlroots 会话可能漏掉修饰键事件；Wayfire 需要较新的版本和 `shortcuts-inhibit`。 | 未核實 |
| Deskflow[^deskflow] | 支援 | README 说明 Wayland 由 `libei` 和 `libportal` 提供支援。Linux 安装包需要 `libei` 1.3+ 和 `libportal` 0.8+；部分功能可能不可用或有問題。 | 未核實 |
| Lan Mouse[^lan] | 支援 | 支援矩阵列出了 wlroots、KDE 和 GNOME 后端。X11 只能接收輸入。Wayfire 需要较新的版本和 `shortcuts-inhibit`；缺少所需后端的 wlroots 会话可能漏掉修饰键事件。 | 未核實 |
| Input Leap[^input] | v3.0.0 加入 | 發布說明称加入了 Wayland 支援，并警告 XWayland 无法正常工作。其儲存庫已封存[^inputarchive]。 | 未核實 |
| Barrier[^barrier] | 未核實 | README 把 Wayland 写成未来的工作，并说截至 2021 年末没有预计完成日期。 | 未核實 |

## 漫键的 Wayland 支援意味着什么

漫键可以在 X11 上接收輸入，但公开指南没有把 X11 描述为发送端会话。对于 Wayland 桌面，指南列出 GNOME 45+、KDE Plasma 6.1+ 和大多数 wlroots 合成器作为支援对象。如果 Sway 或其他 wlroots 会话的接收端没有所需的 `libei` 支援，而发送设备没有使用 `layer-shell` 后端，Control、Shift、Alt 或 Super 事件可能会丢失。Wayfire 需要较新的版本，并要在設定中加入 `shortcuts-inhibit` 插件[^rk]。

同一份指南也說，画布、跨越多台電腦以及壁纸卡片在 Linux 上尚未測試。即使指针和鍵盤转发正常，也应在自己的桌面上单独确认这些部分。這次比較沒有核實 Wayland 下的剪貼簿行为。

![一台 Mac 笔记本、一台 Windows 顯示器和一个 Linux 终端由同一套鍵盤和滑鼠控制](/media/three-systems.webp)

## 其他選擇有什麼不同

- **Deskflow** 通过 `libei` 和 `libportal` 支援 Wayland，并列出了 Linux 所需的库版本。它的 README 也提醒部分 Wayland 功能可能不可用或有問題[^deskflow]。
- **Lan Mouse** 发布了后端矩阵，列出 wlroots 輸入捕获、GNOME 和 KDE 的 `libei`，以及用于輸入模拟的远程桌面 portal。它把 X11 后端标为只能接收輸入，Wayfire 的说明包含 `shortcuts-inhibit`[^lan]。
- **Input Leap** 在 v3.0.0 中宣布支援 Wayland，同时提示 XWayland 有問題。儲存庫现在已經封存，因此应核对准备安装的具体版本，不要假定还会有后续维护[^input][^inputarchive]。
- **Barrier** 的 README 仍把 Wayland 写成未来工作。頁面没有给出当前支援的合成器清单，所以本对比把它的 Wayland 輸入标为“未核實”[^barrier]。

## 應該先試哪一個？

- 如果你的桌面是 GNOME 45+、KDE Plasma 6.1+ 或列出的 wlroots 合成器，可以把漫键的限制和 Lan Mouse 的后端矩阵放在一起比较。两个项目都记录了 Wayland 路径和合成器特定的條件[^rk][^lan]。
- 如果你希望采用以 `libei` 和 `libportal` 为核心的方案，Deskflow 记录了这些相依套件和已知的 Wayland 問題[^deskflow]。
- 如果你已經有 Input Leap v3.0.0 构建，發布說明覆盖了 Wayland，但有 XWayland 警告。儲存庫已經封存，更应核对具体构建，而不是默认它会持续维护[^input][^inputarchive]。
- 如果 Wayland 是硬性要求，Barrier 自己的 README 没有给出今天可以相依套件的支援路径[^barrier]。

表中的程式都不會传送另一台電腦的画面。它們通过網路共享輸入，因此每台電腦上的合成器和輸入捕获權限仍会决定能否使用。使用漫键时，请在每台電腦安装同一個公開版本本，并从[Linux 指南](/guides/roamkey-on-linux/)开始。[Mac 和 Windows 比較](/compare/free-software-kvm-for-mac-and-windows/)介绍的是另一种系统组合。

[^rk]: 漫键 0.19.2 版公开指南中的操作系统支援与限制，<https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#os-support>。
[^deskflow]: Deskflow README 中的 Wayland 常见問題和 Linux 要求，<https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>。
[^lan]: Lan Mouse README 中的操作系统支援和详细后端矩阵，<https://github.com/feschber/lan-mouse#detailed-os-support>。
[^input]: Input Leap v3.0.0 發布說明，<https://github.com/input-leap/input-leap/releases/tag/v3.0.0>。
[^inputarchive]: Input Leap 儲存庫的封存通知，<https://github.com/input-leap/input-leap>。
[^barrier]: Barrier README 中的 Wayland 常见問題，<https://github.com/debauchee/barrier#faq---frequently-asked-questions>。
