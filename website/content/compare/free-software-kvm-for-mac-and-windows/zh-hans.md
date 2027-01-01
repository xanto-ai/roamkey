---
title: Mac 和 Windows 电脑之间能用的免费软件 KVM
description: 哪些免费程序能让一套键盘和鼠标在 Mac 和 Windows 电脑之间共用，各自能复制什么、是否加密，哪些常见的名字其实不合适，均附来源。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇对比的标题，旁边是漫键图标
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

漫键、Deskflow[^dreadme] 和 Lan Mouse[^lmreadme] 都是免费的开源软件，同时支持 macOS 和 Windows。ShareMouse 也有适用于这一组合的免费版，仅限个人使用，不能共享剪贴板[^smshop]。漫键可以在两台电脑之间复制纯文本和文件；它的 Mac 安装包需要 Apple 芯片和 macOS 15 或更高版本。Deskflow 同样能共享剪贴板，还支持 Intel Mac[^dreadme]。Lan Mouse 目前还不能共享剪贴板[^lmreadme]。

![漫键：指针从 Mac 移到 Windows 电脑，用同一把键盘在那边打字，然后指针再移回来](/media/mac-windows.webp)

## 适用于这一组合的免费程序

表格只看一台 Mac 和一台 Windows 电脑放在同一张桌子上时重要的几点。“未核实”表示我们在 2026-12-24 读到的页面没有回答这个问题。

| 程序 | “免费”指什么 | 在 Mac 上 | 在 PC 上 | 复制和粘贴 | 加密 |
| --- | --- | --- | --- | --- | --- |
| 漫键 | 全部功能，GPL-3.0-or-later，在家里和工作中都能用 | Apple 芯片上的 macOS 15 或更高版本；安装包有签名并经过公证 | 64 位 Windows 10 或更高版本；安装包有签名 | 纯文本，每次最多 100 MiB，以及文件；不含图片 | 始终开启[^rk] |
| [Deskflow](/compare/deskflow/) | 全部功能，带 OpenSSL 例外的 GPL-2.0[^dreadme] | Apple 芯片上 macOS 13 或更高版本，Intel 上 macOS 12 或更高版本；应用没有经过公证[^dreadme] | Windows 10 v1809 或更高版本，另需 Visual C++ Redistributable[^dreadme] | 剪贴板共享[^dreadme]；文件：未核实 | TLS，默认开启[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | 全部功能，GNU GPL 第 3 版[^lmlicense] | 有 Intel 和 ARM 的安装包；应用没有经过公证[^lmreadme]；最低 macOS 版本：未核实 | 安装程序，或 `winget install lan-mouse`[^lmreadme]；最低 Windows 版本：未核实 | 目前还没有[^lmreadme] | 所有流量，使用 DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/)，Free 版 | 个人使用，2 台电脑，每台一块屏幕[^smshop] | macOS 14-15 和 26-27[^smdl] | Windows 10 和 11[^smdl] | Free 版没有[^smshop] | Free 版没有：设置密码后才会加密[^smnet]，而密码功能只有付费版才有[^smshop] |

Input Leap 和 Barrier 是免费的[^illicense][^blicense]，也都写明支持这两种系统[^ilreadme][^breadme]，但两者都不再继续开发：Input Leap 的仓库已于 2026 年 7 月 26 日归档[^ilreadme]，Barrier 最后一份发布说明称它已不再维护[^b240]。我们不会再用它们搭建新的环境。如果你已经在用其中一个，请看[它们的页面](/compare/input-leap-and-barrier/)。

## 常被提到，但并不合适的名字

搜索时你可能会碰到这四个名字。它们各有各的用途，但没有一个是免费的、能用任意鼠标把 Mac 和 Windows 电脑连起来的程序。

- **Mouse Without Borders** 是免费的[^ptlicense]，但它的系统要求里只列出了 Windows[^ptinstall]。用于两台 Windows 电脑时，它是[不错的选择](/compare/mouse-without-borders/)。
- **Universal Control** 连接 Mac 和 iPad[^uc]。Windows 电脑无法加入。
- **Synergy** 在两种系统上都能运行，可以免费试用 30 天；之后是付费产品。例如 Synergy 3 Lite 售价 $49，一次性付款[^spurchase]。
- **Logitech Flow** 可在 Windows 和 macOS 之间使用，但需要支持 Flow 的鼠标[^flow]。如果你已经有这样的鼠标，可以先看看它。

## 你的两台电脑该选哪一个

- **Apple 芯片的 Mac，并且要在两台电脑之间复制文件：** 漫键。它用平常的复制和粘贴，在两个方向上复制文件和文件夹。这一功能在 Windows 上是新的，还需要更多测试。
- **Intel Mac，或低于 macOS 15 的系统：** Deskflow，Intel 上从 macOS 12 起，Apple 芯片上从 macOS 13 起[^dreadme]。漫键没有适用于这些 Mac 的安装包。Lan Mouse 也有适用于 Intel Mac 的安装包[^lmreadme]。
- **你经常复制很长的文字：** Deskflow。它的剪贴板上限是一项以兆字节计的设置[^dconfig]。漫键每次复制最多可带 100 MiB 的纯文字，但复制长文字在漫键里是新功能，还没有在 Windows 上测试过。
- **只需要指针和按键：** Lan Mouse 就能做到，只是没有剪贴板[^lmreadme]；ShareMouse 的 Free 版同样可以，限个人使用[^smshop]。
- **工作用的电脑：** 漫键、Deskflow 或 Lan Mouse。免费的 ShareMouse 不适用于公司内使用，也不适用于能带来收入的工作[^smfreeware]。

## 用漫键时要知道的事

漫键是我们自己的程序。它是 Mousehop 的修改版，而 Mousehop 本身是 lan-mouse 的分支[^rk]。用在这一组合上时，它有以下限制。图片和富文本不同步。它不会自动更新：每个新版本都要自己下载。2026-12-22 发布的 0.19.0 版是它的第一个公开版本，所以它的历史比 Deskflow 短得多，后者可以追溯到 2001 年[^dreadme]。

好处是几乎不用设置。在两台电脑上都打开它，把接着键盘和鼠标的那台选为主控端，再把另一台拖进排列里。通常不用输入地址，没有账户，也没有付费档次。

![漫键：点击“设为主控端”，再把两台电脑的卡片拖进排列里，它们就变成已连接的方块](/media/setup.en.webp)

[在 Mac 和 Windows 电脑之间共用键盘和鼠标](/guides/share-keyboard-and-mouse-between-mac-and-windows/)介绍了具体步骤，包括 macOS 会询问的权限。安装包在[下载页面](/download/)。

[^rk]: RoamKey 0.19.2 版的 README，<https://github.com/xanto-ai/roamkey/blob/v0.19.5/README.md>；加密在指南中有说明，<https://github.com/xanto-ai/roamkey/blob/v0.19.5/docs/GUIDE.md#encryption>。
[^dreadme]: Deskflow 仓库，README，<https://github.com/deskflow/deskflow>。
[^dconfig]: Deskflow 仓库，配置文档，<https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>。
[^lmreadme]: Lan Mouse 仓库，README，<https://github.com/feschber/lan-mouse>。
[^lmlicense]: Lan Mouse 仓库，许可证文件，<https://github.com/feschber/lan-mouse/blob/main/LICENSE>。
[^smshop]: ShareMouse 网站，带版本对照表的购买页面，<https://www.sharemouse.com/shop/>。
[^smdl]: ShareMouse 网站，下载页面，<https://www.sharemouse.com/download/>。
[^smnet]: ShareMouse 文档，网络设置，<https://www.sharemouse.com/doc/settings/network/>。
[^smfreeware]: ShareMouse 网站，免费软件政策，<https://www.sharemouse.com/shop/freeware/>。
[^ilreadme]: Input Leap 仓库，README 和归档通知，<https://github.com/input-leap/input-leap>。
[^illicense]: Input Leap 仓库，许可证文件，<https://github.com/input-leap/input-leap/blob/master/LICENSE>。
[^breadme]: Barrier 仓库，README，<https://github.com/debauchee/barrier>。
[^blicense]: Barrier 仓库，许可证文件，<https://github.com/debauchee/barrier/blob/master/LICENSE>。
[^b240]: Barrier，v2.4.0 的发布说明，<https://github.com/debauchee/barrier/releases/tag/v2.4.0>。
[^ptinstall]: Microsoft Learn，安装 PowerToys，<https://learn.microsoft.com/en-us/windows/powertoys/install>。
[^ptlicense]: PowerToys 仓库，许可证文件，<https://github.com/microsoft/PowerToys/blob/main/LICENSE>。
[^uc]: Apple 支持，关于 Universal Control 的文章 102459，<https://support.apple.com/en-us/102459>。
[^spurchase]: Synergy 网站，购买页面，<https://symless.com/synergy/purchase>。
[^flow]: Logitech，Flow 产品页面，<https://www.logitech.com/en-us/software/flow.html>。
