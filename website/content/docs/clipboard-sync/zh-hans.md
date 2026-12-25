---
title: 剪贴板同步如何在你的电脑之间工作
description: 漫键的剪贴板同步发送什么、每个方向每台电脑各有的开关、如何把密码管理器排除在外，以及它的限制。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇剪贴板同步说明的标题，旁边是深色背景上的漫键图标
product: 0.19.2
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

在一台电脑上复制文字，在另一台上粘贴：漫键在已连接的电脑之间双向同步剪贴板。它支持每次最多 100 MiB 的纯文字，在 macOS 和 Windows 上还支持文件和文件夹。新连接默认开启，每对电脑的每个方向都可以单独关闭。

![在 Mac 上复制的文字，粘贴到了 Windows 电脑的窗口里](/media/clipboard.en.webp)

## 同步哪些内容

- macOS、Windows 和 Linux 上的**文字**。你一复制，它就会发送。
- macOS 和 Windows 上的**文件和文件夹**。它们只在你粘贴时才发送，见[复制和拖拽文件](/docs/copying-files/)。

剪贴板文字也会到达排列里不紧挨着主控端的电脑。仍待接入的电脑什么也收不到，见[添加电脑](/docs/adding-a-computer/)。

## 每个方向一个开关

每个方向各有自己的控制，两端都允许，剪贴板文字才会往那个方向流动。

| 方向 | `config.toml` 里的配置项 | 位置 | 设置窗口里的名称 |
| --- | --- | --- | --- |
| 出站 | `clipboard_send` | 每个 `[[clients]]` 条目 | **与对方电脑共享剪贴板** |
| 入站 | `clipboard_receive` | 每个 `[authorized_fingerprints]` 条目 | **接受对方电脑的剪贴板** |

打开 `clipboard_send` 后，你在这台电脑上复制的内容会发给那台对方电脑。打开 `clipboard_receive` 后，来自那台对方电脑的剪贴板文字会应用到这台电脑的剪贴板上。

![剪贴板的每个方向各有一个开关：关掉其中一个，这个方向就不再传送，另一个方向照常送达](/media/clipboard-direction.webp)

文件有自己的一对开关 `file_send` 和 `file_receive`，位置相同。文字由 `clipboard_*` 配置项判断，文件由 `file_*` 配置项判断，所以关闭文件不影响文字同步，反过来也一样。每个方向都会检查两端。

手写的 `config.toml` 里，缺少剪贴板配置项视为关闭，缺少文件配置项则跟随剪贴板配置项。新连接的默认值见[共享的默认设置](/docs/configuration/#sharing-defaults)。

## 来自被控电脑的剪贴板

只被控制的电脑，没有指向控制它那台电脑的 `[[clients]]` 条目。它仍然可以发送自己的剪贴板：它的复制内容沿着控制端已有的入站连接传回去。所以中间的一台电脑可以驱动其他电脑，不必把每台电脑都配置成其他每台电脑的客户端。两端都要允许：

- **被控电脑**：在控制端的 `[authorized_fingerprints]` 条目上设置 `clipboard_send = true`（在设置窗口里是**把剪贴板发回对方电脑**）。
- **控制端**：在那台电脑的 `[[clients]]` 条目上设置 `clipboard_receive = true`（在设置窗口里是**接受对方电脑的剪贴板**）。

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

控制端会应用这段文字，并转发给它的其他剪贴板对端，所以所有电脑最终有相同的剪贴板。被控电脑上的复制，只有在控制端已连接时才会发送。断开期间所做的复制不会排队。

## 让应用不进入剪贴板

排除列表标出那些剪贴板内容绝不能传出去的应用，例如密码管理器、敏感的编辑器或 Apple 信息。漫键检查复制那一刻位于最前面的应用。

在设置窗口里，打开**剪贴板隐私 → 管理**。那里有一个可搜索的选择器，列出这台电脑上当前正在运行的应用（带名称和图标），还有一份当前被排除的应用列表，每个都可以一键移除。

![“剪贴板隐私”窗口，里面有两个不共享剪贴板的应用，以及用来再添加一个的选择器](/media/window-clipboard-privacy.en.webp)

在 `config.toml` 里，这份列表是 `clipboard_suppress_apps`，每个系统一个位置：

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

每台电脑只读写它自己系统对应的位置，其他位置保持原样。所以同一份配置文件可以用在好几台电脑上，例如通过 dotfiles 仓库，而不会出现某台电脑把它的标识写进错误位置的情况。

## macOS 上的自动排除

除了你的列表，macOS 上的漫键还会排除带有类型 [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/) 的剪贴板内容。这是 1Password、Bitwarden、KeePassXC 和大多数现代密码管理器使用的社区约定，所以不用在列表里添加条目，它们的复制内容也会被排除。

## 三台或更多电脑

漫键发送的每一次复制，都带着复制来源那台电脑的证书指纹。漫键会把每次复制的来源和内容记住 1 秒，不会再次转发同一份。所以有三台或更多电脑时，复制的内容不会回到出发的地方：A 到 B 再到 C，不会回到 A。

## 长文字

复制长文字是新功能。目前只在 macOS 上测试过，还没有在 Windows 或 Linux 上测试。

短文字会随复制的通告一起传送。超过几千字节的文字，由另一台电脑立即取回，走的是文件所用的同一条加密 TCP 连接。它需要满足这些条件：

- **两台电脑都需要支持长文字的版本。** 版本较旧的电脑仍能收到短文字。
- **TCP 端口必须能连通。** 它与键鼠操作所用的 UDP 端口号相同，默认是 `4252`，见[防火墙与端口](/docs/command-line/#firewall-and-ports)。
- **只看剪贴板的开关。** 长文字遵循 `clipboard_send` 和 `clipboard_receive`，而不是文件的开关。

文字超过上限、某台已连接电脑的版本太旧而不支持长文字，或者一段长文字没有传到时，都会有通知告诉你。传输较慢时，会先有一条通知说正在接收这段文字，接着再有一条说现在可以粘贴了。在 Windows 和 Linux 上，这些通知需要漫键的窗口进程正在运行；只有后台服务在运行时不会显示，日志里也只会写有一条提示没有显示，不会写出它的文字。

在 Linux 上，长文字还有一些自己的限制：

- 剪贴板里有长文字时，漫键每秒会完整读取它两次，因为 Linux 没有提供低开销的办法来察觉变化。
- 再次复制同一段长文字，不会再次发送。请在中间先复制点别的内容。
- 排除列表是在读完文字之后才检查的，所以在列表里的应用中复制长文字后，不要马上切换到别的应用。
- 在 X11 下，有些程序可能无法粘贴非常长的文字。起决定作用的是 X 服务器的最大请求大小，通常在 16 MiB 左右。

## 限制

- **只有文字和文件**，而且文件只在 macOS 和 Windows 上。图片和富文本（RTF、HTML）不同步，同时带有多种格式的剪贴板也不同步。
- **文字每次最多 100 MiB。** 更长的文字不会发送，并会有通知告诉你。你复制所在那台电脑的剪贴板不受影响。
- **只支持 UTF-8。** 无效的字节序列会被拒绝。
- **非常快的连续复制可能算作一次。** 漫键通过按间隔检查剪贴板来发现变化，因为 macOS 没有对应的原生事件。在一次检查之内、间隔极短的两次复制，可能会被合并。
- **早期版本的连接。** 在还不会询问新电脑的版本里由主控端自动创建的连接，要等指针移到那台电脑上一次之后，才会收到剪贴板文字。见[漫键如何加密连接](/docs/encryption/#connections-from-earlier-versions)。
