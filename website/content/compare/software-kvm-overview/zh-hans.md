---
title: "软件 KVM 程序对比：漫键和另外九个"
description: 一张表对比漫键、Synergy、Deskflow、Input Leap、Barrier、Lan Mouse、Mouse Without Borders、Logitech Flow、Universal Control 和 ShareMouse。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇总览的标题，旁边是漫键图标
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

本页涵盖十种让一套键盘和鼠标在多台电脑上工作的办法。它们的区别在于运行的系统、价格和设置方式。表格把它们并排放在一起，表格之后的一节说明哪一种适合哪样的桌面。除漫键以外，关于每个程序的每条陈述，在脚注里都有来源，读取日期是 2026-12-24。厂商页面没有回答某个问题的地方，表格里写的是“未核实”。

![漫键：三台电脑原来配三套键盘和鼠标；拿走两套，剩下的一套就够三台用](/media/one-desk.webp)

## 所有程序放在一张表里

每个名称都链接到一个有完整对比的页面。

| 程序 | 价格与许可证 | 操作系统 | 账户或特殊硬件 | 剪贴板与文件 | 加密 | 设置 | 维护 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 漫键 | 免费；GPL-3.0-or-later | macOS、Windows、Linux（Wayland；X11 下只能被控制） | 不需要账户 | 文字每次最多 100 MiB；macOS 和 Windows 上的文件；不含图片 | 始终开启 | 自动找到，然后拖到相应位置 | 0.19.2，2026-12-25[^rk] |
| [Synergy](/compare/synergy/) | 付费，按产品和档次；Synergy 3 从 $49 到 $69，一次性付款，以美元计，为 2026-12-24 所显示的价格；2026-12-25 还向部分访问者提供每月 $5 的订阅[^spurchase] | Windows、macOS、Linux[^sfeatures] | 个人许可证在程序第一次启动时激活[^spurchase]；Synergy 4 Dragon 在抢先体验期间不需要激活[^sfeatures] | 文字和图片；文件传输只有 Synergy 4 Dragon 的 Plus 和 Max 有[^sfeatures] | TLS 取决于档次；Synergy 1 Basic 和 Synergy 3 Lite 没有[^sfeatures] | Synergy 3 和 Synergy 4 Dragon 自动发现；Synergy 1 要输入 IP 地址[^sfeatures] | Synergy 1 v1.22.5，Synergy 3 v3.9.1，Synergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | 免费；带 OpenSSL 例外的 GPL-2.0[^dreadme] | Windows、macOS、Linux、FreeBSD[^dreadme] | 未核实 | 剪贴板共享[^dreadme]；文件：未核实 | TLS，默认开启[^dreadme] | 在客户端输入服务端的地址[^dconfig]；没有自动发现[^dforks] | v1.27.0，2026-10-01[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | 免费；带 OpenSSL 例外条款的 GNU GPL 第 2 版[^illicense] | Windows 10 和 11，macOS 10.12 及更新版本，Linux，FreeBSD，OpenBSD[^ilreadme] | 未核实 | 剪贴板共享，在 Wayland 下的 Linux 上不支持[^ilreadme] | 未核实 | 把屏幕拖到网格上；在客户端输入服务端的地址[^ilreadme] | 仓库已于 2026 年 7 月 26 日归档[^ilreadme]；v3.0.3，2025-06-13[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | 免费；带 OpenSSL 例外的 GNU GPL 第 2 版[^blicense] | Windows 7、8、8.1、10 和 11，macOS，Linux，FreeBSD，OpenBSD；不支持 Wayland[^breadme] | 未核实 | 剪贴板共享[^breadme] | 从 v2.4.0 起是命令行下的默认设置[^b240] | 把屏幕拖到网格上；在客户端输入服务端的地址[^breadme] | v2.4.0 的说明称已不再维护[^b240]；v2.4.0，2021-11-01[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | 免费；GNU GPL 第 3 版[^lmlicense] | Linux（GNOME、KDE Plasma、基于 wlroots 的合成器）、Windows、macOS；X11 只能处于接收端[^lmreadme] | 账户：未核实 | 暂不支持剪贴板[^lmreadme] | 所有流量，使用 DTLS[^lmreadme] | 输入主机名，授权指纹[^lmreadme] | v0.12.0，2026-12-24[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | 免费，是 Microsoft PowerToys 的一部分[^pt]；MIT 许可证[^ptlicense] | Windows 11，或 Windows 10 2004 版或更新版本；要求里只列出了 Windows[^ptinstall] | 账户：未核实；最多 4 台电脑[^mwb] | 剪贴板；一次一个文件，最大 100 MB[^mwb] | 未核实 | 手动输入电脑名称和安全密钥[^mwb] | PowerToys v0.103.3551，2026-12-22[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | 价格：未核实；需要一只与 Flow 兼容的罗技鼠标[^flow] | Windows 10 及更高版本，macOS 14 及更高版本[^flow]；没有 Linux[^lplus] | 支持 Flow 的罗技鼠标[^flow]；最多 3 台电脑[^lplus] | 通过复制粘贴传输文字、图片和文件[^flow] | 一篇关于早期 Logitech Options 软件的文章称已加密[^lold]；Logi Options+：未核实 | 同一篇文章称，与同一只鼠标配对的电脑会被自动找到[^lold] | 版本：未核实；支持文章编辑于 2026-11-26[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | macOS 和 iPadOS 的一部分；支持页面没有提到价格[^uc] | macOS Monterey 12.4 或更高版本，iPadOS 15.4 或更高版本；只有 Mac 和 iPad[^uc] | 每台设备使用同一个 Apple 账户；最多 3 台设备[^uc] | 复制内容；设备之间拖放[^uc] | 未核实 | 把指针推过屏幕边缘[^uc] | 系统功能；支持页面没有给它单独的版本号[^uc] |
| [ShareMouse](/compare/sharemouse/) | 供个人使用的免费版[^smhome]；付费版本 Standard 和 Professional[^smshop]，价格：未核实 | Windows 10/11，macOS 14-15，26-27[^smdl]；没有 Linux[^smfaq] | 账户：未核实；2 台电脑，Professional 最多 9 台[^smshop] | 付费版本：带格式文字、位图、文件和文件夹[^smfeatures]；Free 版：没有[^smshop] | 设置密码后用 AES 128[^smnet]；只有付费版本有[^smshop] | 局域网里的其他安装会被自动添加[^smnet] | 7.0.33，发布于 12/15/2026[^smdl] |

价格是从美国的网络读取的，在其他地区可能不同。Synergy 有三个带档次的产品[^sfeatures]，ShareMouse 有三个版本[^smshop]，所以一个单元格装不下所有情况；链接的页面会为每条陈述写明产品、档次或版本。

## 哪一种适合谁

- **只有 Mac 和 iPad，在同一个 Apple 账户下，不超过三台设备：** Universal Control。它是 macOS 和 iPadOS 的一部分，支持 iPad[^uc]。
- **只有 Windows 电脑，不超过四台：** Mouse Without Borders，它是 Microsoft PowerToys 的一部分[^mwb]。
- **有支持 Flow 的罗技鼠标和键盘，用在 Windows 和 macOS 上：** Logitech Flow，Logi Options+ 应用的一项功能[^flow]。
- **想要有客户支持的公司，或者带优先支持和多台电脑安装协助的商业许可证：** Synergy[^sdeskflow]。
- **想要在许多系统上免费开源，包括 FreeBSD 和 Intel Mac，或者电脑已在运行相关程序：** Deskflow，它与 Input Leap、Barrier 和 Synergy 1 网络兼容[^dreadme]。
- **想要 Linux 发行版自带的软件包，并且不需要共享剪贴板：** Lan Mouse[^lmreadme]。
- **用 Windows 和 macOS，想在剪贴板里带格式文字和图片，并且可以接受付费版本：** ShareMouse[^smfeatures]。
- **已经装了 Input Leap 或 Barrier，而且够用：** 可以继续用，但请先读 Input Leap 的归档通知[^ilreadme]和 Barrier 的维护说明[^b240]。
- **Mac、Windows 电脑和 Wayland Linux 桌面一起用，要免费、加密始终开启、不用输入地址：** 漫键。

![漫键主控端窗口：中间是一台 Mac，周围连着四台电脑，其中两台是 Windows，一台是 Linux，另一台是 Mac](/media/window-cross.en.webp)

## 漫键不适合的情况

漫键并不适合每一张桌子，安装之前先知道这一点更好。

- 没有手机或平板的版本。
- 图片和富文本不同步；剪贴板能带的是纯文字和文件。
- 在 X11 下，Linux 电脑可以被控制，但不能作主控端。
- 目前没有 Linux 安装包，也没有面向 Intel Mac 的安装包；两者都要从源码构建。
- Linux 暂不支持复制文件，在 Windows 上它是新功能，需要更多测试。
- 漫键不会自动更新。

完整的列表见[系统支持](/docs/os-support/)。如果这个想法本身对你还很陌生，请从[什么是软件 KVM？](/guides/what-is-a-software-kvm/)开始。要试用漫键，请前往[下载页](/download/)。

[^rk]: 漫键 0.19.2 版的 README，<https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>；发布日期在发布页面上，<https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>。
[^spurchase]: Synergy 网站，购买页面，<https://symless.com/synergy/purchase>。
[^sfeatures]: Synergy 网站，各产品和档次的功能，<https://symless.com/synergy/features>。
[^sdownload]: Synergy 网站，下载页面，<https://symless.com/synergy/download>。
[^sdeskflow]: Synergy 网站，关于 Synergy 和 Deskflow 的页面，<https://symless.com/synergy/deskflow>。
[^dreadme]: Deskflow 仓库，README，<https://github.com/deskflow/deskflow>。
[^dconfig]: Deskflow 仓库，配置文档，<https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>。
[^dforks]: Deskflow wiki，“Project Forks”，<https://github.com/deskflow/deskflow/wiki/Project-Forks>。
[^dlatest]: GitHub 接口，Deskflow 的最新发布版本，<https://api.github.com/repos/deskflow/deskflow/releases/latest>。
[^ilreadme]: Input Leap 仓库，README 和归档通知，<https://github.com/input-leap/input-leap>。
[^illicense]: Input Leap 仓库，许可证文件，<https://github.com/input-leap/input-leap/blob/master/LICENSE>。
[^illatest]: GitHub 接口，Input Leap 的最新发布版本，<https://api.github.com/repos/input-leap/input-leap/releases/latest>。
[^breadme]: Barrier 仓库，README，<https://github.com/debauchee/barrier>。
[^blicense]: Barrier 仓库，许可证文件，<https://github.com/debauchee/barrier/blob/master/LICENSE>。
[^b240]: Barrier，v2.4.0 的发布说明，<https://github.com/debauchee/barrier/releases/tag/v2.4.0>。
[^blatest]: GitHub 接口，Barrier 的最新发布版本，<https://api.github.com/repos/debauchee/barrier/releases/latest>。
[^lmreadme]: Lan Mouse 仓库，README，<https://github.com/feschber/lan-mouse>。
[^lmlicense]: Lan Mouse 仓库，许可证文件，<https://github.com/feschber/lan-mouse/blob/main/LICENSE>。
[^lmlatest]: GitHub 接口，Lan Mouse 的最新发布版本，<https://api.github.com/repos/feschber/lan-mouse/releases/latest>。
[^pt]: Microsoft Learn，Microsoft PowerToys，<https://learn.microsoft.com/en-us/windows/powertoys/>。
[^mwb]: Microsoft Learn，Mouse Without Borders，<https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>。
[^ptinstall]: Microsoft Learn，安装 PowerToys，<https://learn.microsoft.com/en-us/windows/powertoys/install>。
[^ptlicense]: PowerToys 仓库，许可证文件，<https://github.com/microsoft/PowerToys/blob/main/LICENSE>。
[^ptlatest]: GitHub 接口，PowerToys 的最新发布版本，<https://api.github.com/repos/microsoft/PowerToys/releases/latest>。
[^flow]: Logitech，Flow 产品页面，<https://www.logitech.com/en-us/software/flow.html>。
[^lplus]: Logitech 支持，关于 Logi Options+ 的文章，<https://support.logi.com/hc/en-us/articles/1500006416522>。
[^lold]: Logitech 支持，关于早期 Logitech Options 软件的文章“Logitech Flow”，<https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>。
[^lplusapi]: Logitech 支持，通过帮助中心接口获取的 Logi Options+ 文章，<https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>。
[^uc]: Apple 支持，关于 Universal Control 的文章 102459，<https://support.apple.com/en-us/102459>。
[^smhome]: ShareMouse 网站，首页，<https://www.sharemouse.com/>。
[^smshop]: ShareMouse 网站，带版本对照表的购买页面，<https://www.sharemouse.com/shop/>。
[^smdl]: ShareMouse 网站，下载页面，<https://www.sharemouse.com/download/>。
[^smfaq]: ShareMouse 网站，常见问题，<https://www.sharemouse.com/faq/>。
[^smfeatures]: ShareMouse 网站，功能，<https://www.sharemouse.com/features/>。
[^smnet]: ShareMouse 文档，网络设置，<https://www.sharemouse.com/doc/settings/network/>。
