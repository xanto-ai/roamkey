# 接口约定：极简首屏与主控端自动发现

- 需求：`specs/002-host-home-discovery/spec.md`；研究：`specs/002-host-home-discovery/research.md`；数据：`specs/002-host-home-discovery/data-model.md`
- 日期：2026-12-21
- 范围：界面与后台之间的请求和事件、局域网广播、命令行与环境变量、界面文字。名称在第一个实现任务完成后以代码为准，并回来更新本文。
- 网络协议（`roamkey-proto`）本 feature 不改，协议版本不变。

## 1. 共用类型（放在 `roamkey-ipc/src/group.rs`）

| 编号 | 名称 | 内容 |
| --- | --- | --- |
| G01 | `Role` | `Standby`、`Host`、`Member` |
| G02 | `DeviceOs` | `Macos`、`Windows`、`Linux` |
| G03 | `LocalIdentity` | `name`、`address`（可空）、`fingerprint`、`os` |
| G04 | `OwnerInfo` | `fingerprint`、`name`、`address`（可空）、`status`（`Connected` 已连接 / `Online` 在线未连接 / `Offline` 离线） |
| G05 | `HostInfo` | `fingerprint`、`name`、`address`（可空）、`os`（可空） |
| G06 | `JoinPrompt` | `None`、`Choose`（请选择一台）、`Confirm { fingerprint }`（是否改为加入它）、`Reconnect { fingerprint }`（是否重新连接） |
| G07 | `DeviceTile` | 见数据模型 E05 |
| G08 | `DeviceStatus` | `Connected`、`Connecting`、`Offline`、`Disconnected`、`WaitingArrangement`、`WaitingConfirm` |
| G09 | `next_free_side(已占用的各侧) -> 可空的一侧` | 按右、左、下、上取第一个空位 |
| G10 | `move_to_side(各台当前的一侧, 要移动的那台, 目标一侧) -> 新的各侧` | 目标空着就移过去，有电脑就对调 |

## 2. 界面发给后台的请求（`FrontendRequest` 新增）

| 编号 | 名称 | 作用 | 结果 |
| --- | --- | --- | --- |
| Q01 | `BecomeHost` | 设为主控端 | 角色变为主控端，保存；开始一轮发现；回 V02、V04、V05 |
| Q02 | `ExitHost` | 退出主控端 | 角色变为待命，停用自动连接，保存；回 V02、V04 |
| Q03 | `Discover` | 再找一遍 | 开始一轮发现；回 V05，结束时回 V06 |
| Q04 | `JoinHost(指纹)` | 加入（或重新连接到）这台主控端 | 写入授权，记下归属，清除 `suspended`，保存；回 V02、V03 |
| Q05 | `DeclineHost(指纹)` | 不加入这台 | 本次运行期间不再就它询问；回 V03 |
| Q06 | `DisconnectFromHost` | 断开 | 移除授权，关闭连接，`suspended` 为真，角色变为待命，保存；回 V02、V03 |
| Q07 | `SetRequireJoinConfirm(布尔)` | 加入前需要我确认 | 保存；回 V07 |
| Q08 | `MoveDevice(连接编号, 一侧)` | 移到另一侧 | 按 G10 调整，保存；回 V04 以及各连接的状态更新 |

- 不属于当前角色的请求（例如被控端收到 `Discover`）：忽略并记一条日志，不改变状态。
- "按 IP 手动添加"沿用现有的添加连接请求，不新增。

## 3. 后台发给界面的事件（`FrontendEvent` 新增）

| 编号 | 名称 | 何时发 |
| --- | --- | --- |
| V01 | `LocalIdentity(LocalIdentity)` | 同步时；名称或地址变化时 |
| V02 | `Role { role, owner: 可空的 OwnerInfo }` | 同步时；角色、归属或归属主控端的状态变化时 |
| V03 | `NearbyHosts { hosts: HostInfo 列表, prompt: JoinPrompt }` | 同步时；附近的主控端或待决定事项变化时。主控端一侧始终为空 |
| V04 | `Devices(DeviceTile 列表)` | 同步时；列表或任何一项的状态变化时。非主控端一侧始终为空 |
| V05 | `DiscoveryStarted` | 一轮发现开始 |
| V06 | `DiscoveryFinished { new_devices: 数量 }` | 一轮发现结束 |
| V07 | `RequireJoinConfirm(布尔)` | 同步时；设置变化时 |

- 同步（界面连上后台时）必须把 V01、V02、V03、V04、V07 全部发一遍，界面不依赖历史事件。
- 发现进行中界面才连上：同步时补发 V05。

## 4. 局域网广播

见数据模型 E04。读取方的规则：

- 自己的广播（`fp` 等于本机指纹）忽略。
- 没有 `v`、或 `v` 不认识的：只用于给手动连接补充地址。
- `fp` 不是合法指纹的：忽略并记日志。

## 5. 信任与连接

| 编号 | 约定 |
| --- | --- |
| S01 | 被控端只把用户同意的、或按规则自动加入的那一台主控端写入授权名单 |
| S02 | 主控端只给广播里 `owner` 等于自己指纹的电脑建立自动连接 |
| S03 | 主控端拨号时核对对方证书指纹等于期望的指纹，不一致即断开，并把那台显示为离线、记一条警告日志 |
| S04 | "断开"之后，主控端已有的连接在 2 秒内被关闭，之后的握手被拒绝 |
| S05 | 传输所用的加密配置不变 |

## 6. 命令行与环境变量

| 编号 | 名称 | 作用 |
| --- | --- | --- |
| L01 | 环境变量 `ROAMKEY_DEVICE_NAME` | 仅供测试：覆盖计算机名 |
| L02 | 环境变量 `ROAMKEY_DUMMY_SCRIPT` | 仅供测试：dummy 采集后端从这个文件逐行读取指令（在哪条边触边、移动、按键、离开） |
| L03 | 环境变量 `ROAMKEY_DUMMY_LOG` | 仅供测试：dummy 回放后端把收到的事件逐行写进这个文件 |
| L04 | 环境变量 `ROAMKEY_NO_CLIPBOARD` | 仅供测试：不监视、也不写入系统剪贴板，收到对端的文件通告时也不向系统剪贴板发布 |

四个变量都只在显式设置时起作用，正式使用不受影响。`scripts/dev-instance.sh` 默认给实例设置 L04：同一台电脑上的多份实例共用一个系统剪贴板，本 feature 之后自动加入的连接默认开着剪贴板与文件共享，不隔离的话实例之间会互相转发用户正在复制的内容并写回系统剪贴板（`specs/001-default-on-sharing/acceptance.md` 第 11 节）。

## 7. 界面文字（中文稿与英文稿，键名在实现时确定）

| 位置 | 中文 | 英文 |
| --- | --- | --- |
| 首屏主按钮 | 设为主控端 | Make This the Host |
| 首屏提示语 | 主控端连接键盘和鼠标 | The host is the computer with the keyboard and mouse |
| 首屏状态 | 正在等待主控端… | Waiting for a host… |
| 没有网络 | 未连接网络 | Not connected to a network |
| 发现中 | 正在寻找附近的电脑… | Looking for nearby computers… |
| 发现结果 | 找到 {n} 台电脑 | Found {n} computers |
| 没有新增 | 附近没有新的电脑了 | No new computers nearby |
| 排查提示标题 | 没有找到其他电脑 | No other computers found |
| 排查提示 1 | 确认它们和这台电脑在同一个网络 | Make sure they are on the same network as this computer |
| 排查提示 2 | 确认它们已经打开漫键 | Make sure RoamKey is open on them |
| 排查提示 3 | 也可以按 IP 手动添加 | You can also add one by IP address |
| 发现按钮 | 发现 | Discover |
| 已连接数量 | 已连接 {n} 台 | {n} connected |
| 退出主控端 | 退出主控端 | Stop Being the Host |
| 主控端标记 | 主控端 | Host |
| 等待排列 | 已发现，等待排列 | Found, waiting to be arranged |
| 等待排列的原因 | 这台电脑四周的位置已经用完 | All four sides of this computer are taken |
| 移到一侧 | 移到左侧 / 右侧 / 上方 / 下方 | Move to Left / Right / Top / Bottom |
| 详情 | 详情… | Details… |
| 被控端状态 | 已连接到主控端 | Connected to the host |
| 被控端说明 | 可共享键鼠、剪贴板和文件 | Keyboard, mouse, clipboard and files are shared |
| 主控端离线 | 主控端已离线 | The host is offline |
| 断开 | 断开 | Disconnect |
| 选择主控端 | 附近有多台主控端，请选择一台 | There are several hosts nearby. Choose one |
| 加入 | 加入 | Join |
| 陌生主控端 | "{name}"想控制这台电脑。要改为加入它吗？ | “{name}” wants to control this computer. Join it instead? |
| 不加入 | 不加入 | Don't Join |
| 重新连接 | 重新连接到"{name}" | Reconnect to “{name}” |
| 设置入口 | 设置 | Settings |
| 设置项 | 加入前需要我确认 | Ask before joining a host |
| 设置项说明 | 开启后，主控端要控制这台电脑时会先在这里询问 | When on, this computer asks you before a host can control it |

- 计算机名相同时，名称后补"（地址最后一段）"，例如"办公室的电脑（.23）"。
