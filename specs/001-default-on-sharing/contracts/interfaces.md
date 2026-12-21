# 接口约定：开箱即用——共享能力默认全开

本项目对外的接口有三类：界面与后台之间的请求和事件（`roamkey-ipc`）、命令行、配置文件。电脑之间的网络协议（`roamkey-proto`）本 feature 不改，协议版本不变。

字段含义与取值以 `specs/001-default-on-sharing/data-model.md` 为准，这里不重复定义。

## 1. 界面 → 后台的请求（`FrontendRequest`，定义在 `roamkey-ipc/src/lib.rs`）

新增，每行一条：

| 编号 | 请求 | 参数 | 后台的处理 | 对应需求 |
| --- | --- | --- | --- | --- |
| C01 | `SetClientFileSend` | 连接句柄、布尔 | 改 D02 的 `file_send`，立即生效，保存配置，回发该连接的状态 | FR-004 |
| C02 | `SetClientFileReceive` | 连接句柄、布尔 | 改 D02 的 `file_receive`，其余同上 | FR-004 |
| C03 | `SetIncomingPeerFileSend` | 指纹、布尔 | 改 D03 的 `file_send`，立即生效，保存配置，回发入站授权表 | FR-004 |
| C04 | `SetIncomingPeerFileReceive` | 指纹、布尔 | 改 D03 的 `file_receive`，其余同上 | FR-004 |
| C05 | `SetLaunchAtLogin` | 布尔 | 改 D01 的 `launch_at_login`，按新值登记或取消 D04，保存配置，回发 E01 | FR-010、FR-013 |

参数形式与现有的 `SetClientClipboardSend(ClientHandle, bool)`、`SetIncomingPeerClipboardSend(String, bool)` 相同。

行为有变化的现有请求：

| 编号 | 请求 | 变化 |
| --- | --- | --- |
| C06 | `Create` | 新建的连接四个共享开关为真（原来全为假） |
| C07 | `AuthorizeKey` | 新授权的入站条目四个共享开关为真（原来全为假） |
| C08 | `SetIncomingPeerClipboardSend`、`SetIncomingPeerClipboardReceive` | 改完立即保存配置。更正（2026-12-21，实施时核对代码）：现有代码本来就在改完后立即保存，起草时的"原来不落盘"说法不成立；这一条不需要改代码，只需在验收时确认"关闭后重启仍保持"（FR-004） |

## 2. 后台 → 界面的事件与状态

新增事件（`FrontendEvent`）：

| 编号 | 事件 | 内容 | 何时发出 | 对应需求 |
| --- | --- | --- | --- | --- |
| E01 | `LaunchAtLogin` | 布尔，当前是否开机自启 | 界面同步时；C05 处理完之后 | FR-013 |
| E02 | `LocalFileTransfer` | 布尔，本机是否支持文件传输 | 界面同步时 | FR-005 |
| E03 | `IncomingPeerFileTransfer` | 指纹；是否支持（未知时为空） | 入站对端完成握手时；断开时发一次"未知" | FR-005 |
| E04 | `FileTransferNotice` | 一个说明对象，见下 | 见下 | FR-005 |

E04 的两种说明：

| 取值 | 含义 | 何时发出 | 界面怎么做 |
| --- | --- | --- | --- |
| 对方不支持（带对方的名称） | 用户把文件拖向了一台不支持文件传输的电脑 | 松手时 | 显示一条提示；后台同时发系统通知 |
| 本机不支持（带来源的名称） | 别的电脑复制了文件，而本机收不了 | 收到文件通告时，同一批文件只发一次 | 显示一条提示 |

状态结构的变化：

| 编号 | 结构 | 新增字段 | 含义 |
| --- | --- | --- | --- |
| S01 | `ClientConfig` | `file_send`、`file_receive` | 见 D02 |
| S02 | `IncomingPeerConfig` | `file_send`、`file_receive` | 见 D03 |
| S03 | `ClientState` | `file_transfer_supported`，可为空的布尔 | 对方是否支持文件传输；未连接或尚未握手时为空 |

新增的构造函数：

| 编号 | 函数 | 含义 |
| --- | --- | --- |
| F01 | `ClientConfig::new_connection()` | 新建连接用的初始值：四个共享开关为真，其余同 `Default` |
| F02 | `IncomingPeerConfig::new_authorized(描述)` | 新授权入站条目用的初始值：四个共享开关为真 |

两个结构的 `Default` 保持不变（共享开关全为假）。

## 3. 命令行

| 编号 | 接口 | 变化 | 对应需求 |
| --- | --- | --- | --- |
| L01 | 全局参数 `--hidden` | 新增。启动后不显示主窗口，只留菜单栏或托盘图标。后台进程收到这个参数时忽略它 | FR-010 |
| L02 | 子命令 `firewall` | Windows 上改为按程序路径放行，同时覆盖 UDP 与 TCP。`--remove`、`--dry-run` 保留 | FR-006 |
| L03 | 环境变量 `ROAMKEY_HIDDEN` | 保留，效果等同 `--hidden` | FR-010 |

## 4. 配置文件

新增的键见 `data-model.md` 的 D01（`launch_at_login`、`firewall_prompted`）、D02 与 D03（`file_send`、`file_receive`）。

## 5. 用户可见文字（英文原文；翻译由 004 交付）

| 编号 | 位置 | 文字 |
| --- | --- | --- |
| X01 | 每台电脑一行，文件发送开关的标题 | Send files |
| X02 | 每台电脑一行，文件接收开关的标题 | Receive files |
| X03 | 文件开关的说明（对方不支持时） | This peer doesn't support file transfer yet |
| X04 | 文件开关的说明（本机不支持时） | This device doesn't support file transfer yet |
| X05 | 设置里的开机自启开关标题 | Launch at login |
| X06 | 设置里的开机自启开关说明 | Start RoamKey in the background when you sign in |
| X07 | 系统通知与提示：对方不支持 | “{name}” doesn't support file transfer yet. Keyboard, mouse and text clipboard keep working. |
| X08 | 提示：本机不支持 | {name} copied files, but this device doesn't support file transfer yet. |

修订（2026-12-21，看过第 2 轮的界面截图后）：X03、X04、X08 原先都用 this computer，对方和本机两句放在一起分不清。现有界面一直用 this peer 指对方、this device 指本机，改成同样的说法。含义不变。

权限引导页的文字由 `roamkey-gtk/resources/permissions_window.ui` 与 `roamkey-gtk/src/permissions_window.rs` 给出，要求：标题说明"还差几步系统授权"；每项写清名称、为什么需要、当前状态（已授予 / 未授予）和一个打开系统设置的按钮；全部授予后显示"正在重新启动"。
