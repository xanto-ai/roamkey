# 接口约定：极简首屏与主控端自动发现

- 需求：`specs/002-host-home-discovery/spec.md`；研究：`specs/002-host-home-discovery/research.md`；数据：`specs/002-host-home-discovery/data-model.md`
- 日期：2026-12-21
- 范围：界面与后台之间的请求和事件、局域网广播、命令行与环境变量、界面文字。名称在第一个实现任务完成后以代码为准，并回来更新本文。
- 网络协议（`roamkey-proto`）本 feature 不改，协议版本不变。
- 2026-12-21 修订（主控端的"允许"与"忽略"，research 的 R19）：G08 新增 `WaitingApproval`；新增请求 Q14、Q15；V06 新增字段 `awaiting_approval`；S02 改写；第 7 节新增文字；第 8 节补充输入与动作的变化。网络协议、局域网广播、配置文件格式、命令行都不变。
  - 编号说明：`specs/003-screen-arrangement/contracts/interfaces.md` 已经占用 Q09–Q13、V08–V10、S06–S11，所以本修订的两条请求编为 Q14、Q15，不新增事件编号与 S 编号。
- 2026-12-24 补充（`specs/013-drag-in-to-allow`）：界面不再有“允许”“忽略”两个按钮。Q14 `AllowDevice` 改由待接入卡片的菜单“接入”发出，Q15 `IgnoreDevice` 改由卡片的关闭按钮发出，两条请求在后台的含义不变；把卡片拖进排列时发的是新请求 Q17 `AllowDeviceAt`，见 `specs/013-drag-in-to-allow/contracts/interfaces.md` 第 2、3 节。

## 0. 修订一览（2026-12-21）

| 编号 | 名称 | 改动 | 所在文件 |
| --- | --- | --- | --- |
| G08 | `DeviceStatus` | 新增 `WaitingApproval`（等待你允许） | `roamkey-ipc/src/group.rs` |
| Q14 | `AllowDevice(指纹)` | 新增 | `roamkey-ipc/src/lib.rs` |
| Q15 | `IgnoreDevice(指纹)` | 新增 | `roamkey-ipc/src/lib.rs` |
| V06 | `DiscoveryFinished { new_devices, awaiting_approval }` | 新增字段 `awaiting_approval: u32`，`#[serde(default)]` | `roamkey-ipc/src/lib.rs` |
| S02 | 主控端为哪些电脑建连接 | 加上"用户允许过"这一条件 | — |
| — | `ClientConfig::entered` | 不改结构，只改文档注释：允许时新建的连接为真 | `roamkey-ipc/src/lib.rs` |
| — | `ClientManager::add_managed_connection` | 新增参数 `entered: bool` | `roamkey/src/client.rs` |
| — | 组状态的 `Request` | 新增 `AllowDevice(String)`、`IgnoreDevice(String)` | `roamkey/src/group.rs` |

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
| G08 | `DeviceStatus` | `Connected`、`Connecting`、`Offline`、`Disconnected`、`WaitingArrangement`、`WaitingConfirm`、`WaitingApproval`（2026-12-21 修订新增：归属于本机、用户还没有允许；这类项的 `handle`、`side` 都为空）。没有连接的项（`WaitingApproval`、`WaitingConfirm`）在对方广播撤回后的 10 秒内保持不变，期间不重发 V04；超过 10 秒才从列表里去掉（托管推导 T28） |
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
| Q14 | `AllowDevice(指纹)` | 允许这台电脑（2026-12-21 修订新增） | 只对 V04 里状态为 `WaitingApproval` 的指纹生效：记入"已允许"，随后新建自动连接（`entered` 为真）、落位、启用、保存；回 V04（先变为"连接中…"，连上后"已连接"）。四侧已满时为"等待排列"。对方的广播刚撤回、还在 10 秒宽限期内时也可以允许：记入"已允许"，这一项变为"连接中…"（`side` 为空），广播回来后才新建连接；一直不回来则这一项消失、"已允许"保留（T28） |
| Q15 | `IgnoreDevice(指纹)` | 忽略这台电脑（2026-12-21 修订新增） | 只对状态为 `WaitingApproval` 的指纹生效：记入忽略集合，不连接；回 V04（它从列表里消失）。下次 Q01 或 Q03 时清空 |

- 不属于当前角色的请求（例如被控端收到 `Discover`）：忽略并记一条日志，不改变状态。
- Q14、Q15 的指纹按 `normalize_fingerprint` 规范化后比较；对不上任何"等待你允许"的电脑时（对方已离开、已有连接、本机不是主控端），忽略并记一条日志（托管推导 T26）。
- 取名依据：与 Q04 `JoinHost(指纹)`、Q05 `DeclineHost(指纹)` 对称，用"动词 + 对象"、参数是指纹；对象叫 `Device`，与 G07 `DeviceTile`、G08 `DeviceStatus` 一致。
- "按 IP 手动添加"沿用现有的添加连接请求，不新增。

## 3. 后台发给界面的事件（`FrontendEvent` 新增）

| 编号 | 名称 | 何时发 |
| --- | --- | --- |
| V01 | `LocalIdentity(LocalIdentity)` | 同步时；名称或地址变化时 |
| V02 | `Role { role, owner: 可空的 OwnerInfo }` | 同步时；角色、归属或归属主控端的状态变化时 |
| V03 | `NearbyHosts { hosts: HostInfo 列表, prompt: JoinPrompt }` | 同步时；附近的主控端或待决定事项变化时。主控端一侧始终为空 |
| V04 | `Devices(DeviceTile 列表)` | 同步时；列表或任何一项的状态变化时。非主控端一侧始终为空 |
| V05 | `DiscoveryStarted` | 一轮发现开始 |
| V06 | `DiscoveryFinished { new_devices: 数量, awaiting_approval: 数量 }` | 一轮发现结束。`awaiting_approval`（2026-12-21 修订新增，`#[serde(default)]`）：`new_devices` 里此刻仍是 `WaitingApproval` 的个数，不会大于 `new_devices`。`new_devices` 只数这一轮新出现、并且结束时仍在 V04 列表里的电脑，按指纹去重；中途被忽略或已经离开的不算（2026-12-21 实测后修订，托管推导 T30） |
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
| S02 | 主控端只给广播里 `owner` 等于自己指纹、**并且用户允许过**的电脑建立自动连接。"允许过"指本次运行里对它发过 Q14，或配置里已有它的自动连接（2026-12-21 修订，修订前为"主控端只给广播里 `owner` 等于自己指纹的电脑建立自动连接"） |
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

- 2026-12-21 修订：命令行（`roamkey-cli`）不新增"允许""忽略"命令，因为它没有"加入""不加入主控端"这类同类命令（托管推导 T27）。本机多实例验证里发 Q14、Q15 的方式与发 Q01、Q03 相同（`quickstart.md` 第 3 节）。

四个变量都只在显式设置时起作用，正式使用不受影响。`scripts/dev-instance.sh` 默认给实例设置 L04：同一台电脑上的多份实例共用一个系统剪贴板，本 feature 之后自动加入的连接默认开着剪贴板与文件共享，不隔离的话实例之间会互相转发用户正在复制的内容并写回系统剪贴板（`specs/001-default-on-sharing/acceptance.md` 第 11 节）。

### L02 的脚本语法（以 `input-capture/src/dummy.rs` 头部的说明为准）

一行一条指令，`#` 之后是注释，空行忽略。解析失败的行记一条警告后跳过。

```text
wait <毫秒>                       # 等待；时钟从后端创建时算起
begin <left|right|top|bottom>     # 在这条边触边，开始采集
move <dx> <dy>                    # 相对移动
key <键码> <down|up>              # 键码是 input-event 扫描码的十进制数值
button <按键码> <down|up>
release                           # 后端自己结束这次采集
```

- 上层释放采集之后（例如连接还没建好时上层会立刻释放），到下一条 `begin` 之前的 `move`、`key`、`button`、`release` 都被跳过。所以连接是按需拨号时，脚本要先 `begin` 一次触发拨号，`wait` 几秒，再 `begin` 一次才开始真正发送。
- 脚本执行完后后端保持安静。设置了变量但文件读不出来时按空脚本处理，不回到"启动后触边一次"的旧行为。

### L03 的日志格式（以 `input-emulation/src/dummy.rs` 头部的说明为准）

每行一个 JSON 对象，写完立即落盘。固定字段：`t_ms`（进程内第一个 dummy 回放后端创建以来的毫秒）、`handle`（`terminate` 时为 `null`）、`kind`。

| `kind` | 其余字段 |
| --- | --- |
| `create`、`destroy`、`terminate` | 无 |
| `motion` | `dx`、`dy` |
| `button` | `button`、`state` |
| `scroll` | `axis`、`value`、`momentum` |
| `scroll_discrete` | `axis`、`value` |
| `key` | `key`、`state` |
| `modifiers` | `depressed`、`latched`、`locked`、`group` |
| `clipboard_text` | `len`（只记长度，不记内容） |
| `clipboard_files` | `count` |

### L04 的范围

- 设置后剪贴板监视与剪贴板写入都不创建，日志里出现一条 `clipboard disabled by ROAMKEY_NO_CLIPBOARD (test isolation)`；实例脚本在启动后检查这一条，没有就报错并停掉实例。
- 还需要堵上的一条路径：macOS 上收到对端的文件并准备粘贴时，后台会直接写系统剪贴板并发出粘贴键，这条路径不经过上面两处。隔离实例之间不会触发它（没有监视就不会有文件通告），但隔离实例连上没有隔离的对端时可能触发，所以设置了 L04 时要忽略对端的文件通告（T063）。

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
| 陌生主控端 | “{name}”想控制这台电脑。要改为加入它吗？ | “{name}” wants to control this computer. Join it instead? |
| 不加入 | 不加入 | Don't Join |
| 重新连接 | 重新连接到“{name}” | Reconnect to “{name}” |
| 设置入口 | 设置 | Settings |
| 设置项 | 加入前需要我确认 | Ask before joining a host |
| 设置项说明 | 开启后，主控端要控制这台电脑时会先在这里询问 | When on, this computer asks you before a host can control it |

2026-12-21 修订新增与改写的文字（research R19.4 第 9 条；托管推导 T21、T24、T25）：

| 位置 | 中文 | 英文 | 键名建议 |
| --- | --- | --- | --- |
| "发现了新电脑"一栏的标题 | 发现了新电脑 | New computers found | `host-approval-title` |
| 一栏的说明（后果句） | 允许后，它可以接收你的键盘和鼠标操作，并与这台电脑互通剪贴板和文件。只允许你认得的电脑。 | Once allowed, it receives your keyboard and mouse input and shares the clipboard and files with this computer. Only allow computers you recognize. | `host-approval-explain` |
| 每一行的主按钮 | 允许 | Allow | `host-approval-allow` |
| 每一行的次按钮 | 忽略 | Ignore | `host-approval-ignore` |
| 方块与列表里的状态 | 等待你允许 | Waiting for you to allow it | `device-status-waiting-approval` |
| 发现结果：都在等允许 | 找到 {n} 台新电脑，等待你允许 | Found {n} new computers waiting for you to allow them | `home-found-awaiting` |
| 发现结果：部分在等允许 | 找到 {n} 台新电脑，其中 {m} 台等待你允许 | Found {n} new computers, {m} waiting for you to allow them | `home-found-some-awaiting` |
| 被控端：主控端在线但没连上（改写，原为"正在连接主控端…"） | 等待主控端连接 | Waiting for the host to connect | `controlled-connecting`（键名不变，只改文字） |
| 被控端：上一行下面的说明 | 如果“{name}”上出现了提示，请点“允许” | If “{name}” shows a prompt, click Allow there | `controlled-approve-hint` |

- 英文的单复数按 Fluent 的 `[one]`、`*[other]` 写，与现有的 `home-found-count` 一致。
- （2026-12-21 实测后补充）"发现结果：都在等允许 / 部分在等允许"这两句只在还有等待的行时显示；等待的电脑都被允许或忽略之后，界面改用 `home-found-count`（"找到 {n} 台电脑"），`n` 不变（T30）。有等待的行时，不显示"附近没有新的电脑了"与排查提示。
- （同上）点了"允许"或"忽略"的那一行，两个按钮变灰；5 秒内这一行没有随 V04 变化时恢复可点（`main_window.rs` 的 `APPROVAL_GREY_TIME`、`approval_clickable`，T29）。界面不新增文字。
- 每一行的次要文字沿用方块的写法（`device_tile::subtitle`：系统 · 地址），不另设键。

- 计算机名相同时，名称后补“（地址最后一段）”，例如“办公室的电脑（.23）”。
- 中文稿里包住计算机名的引号用中文弯引号（“ ”），与英文稿一致；键名以 `roamkey-gtk/resources/i18n/en.ftl` 为准，一行文字一个键，“移到左侧 / 右侧 / 上方 / 下方”是四个键。

### 界面文字的用法（第 1 轮完成后补记，以 `roamkey-gtk/src/i18n.rs` 为准）

- `use crate::i18n::tr;`，然后 `tr!("home-make-host")`、`tr!("home-found-count", n = 3)`、`tr!("stranger-host-prompt", name = host_name)`。
- 语言按系统语言列表的第一项选：简体中文用中文稿，其余（包括繁体中文）用英文稿。
- 测试里固定语言：`i18n::set_language_for_tests("zh-CN")`（对整个进程生效）；并行测试用 `i18n::translate_in(Language::ZhCn, key, Some(&args))`。
- 同名电脑的后缀：`tr!("host-name-disambiguated", name = …, suffix = ".23")`，后缀由调用方给出带点的文本。

## 8. 后台内部：状态逻辑的输入与动作（第 1 轮完成后补记，以 `roamkey/src/group.rs`、`roamkey/src/roles.rs` 为准）

状态逻辑不接触网络与系统。接线的一方（`roamkey/src/service.rs`）负责把发生的事喂给它，并按顺序执行它返回的动作。

**创建与驱动**

1. `GroupState::new(local, settings, authorized, clients)`，随后立刻调用一次 `handle(Input::Tick, now)` 并执行返回的动作（发布第一次广播）。
2. 每发生一件事调用一次 `handle(input, now)`；另外每 500 毫秒调用一次 `Input::Tick`。`now` 是调用方给的单调毫秒数。
3. 执行了改动连接或授权名单的动作之后，回传全量的 `Input::Clients(…)`、`Input::Authorized(…)`。用户在设置窗口或命令行里做的改动同样要回传。
4. 界面连上时调用 `sync()`，它返回 V01–V04、V07（正在发现时加 V05）。平时的界面事件只在内容变化时才给出。

**输入（`Input`）**

| 输入 | 含义 |
| --- | --- |
| `Tick` | 时钟 |
| `Request(Request)` | Q01–Q08、Q14、Q15；用 `Request::from_frontend(&FrontendRequest)` 转换，不是这十条的返回空 |
| `AdvertSeen(Advert)` | 解析好的一条广播（只有带 `v=1` 的才交给它） |
| `AdvertRemoved { fingerprint }` | 库报告的下线 |
| `Clients(Vec<KnownClient>)` | 全量的出站连接 |
| `ClientFingerprintMismatch { handle }` | 拨号时对方指纹对不上（S03） |
| `IncomingConnected { fingerprint }`、`IncomingDisconnected { fingerprint }` | 入站连接的建立与断开 |
| `Authorized(Vec<AuthorizedEntry>)` | 全量的授权名单 |
| `LocalIdentity(LocalIdentity)` | 本机名称或地址变化 |

- `Advert`：`fingerprint`、`name`、`hostname`（可空，取自 SRV 记录的目标主机名）、`os`（可空）、`role`、`owner`（可空）、`join`（`Auto` / `Ask` / `Off`）、`addresses`（主地址排第一）、`port`、`disputed`（布尔：网络上有几条广播都声称这个指纹且互相矛盾）。
- `KnownClient`：`handle`、`fingerprint`（配置里记的，可空）、`peer_fingerprint`（对方连上时实际出示的，可空）、`managed`、`hostname`、`addresses`、`port`、`side`、`active`、`connected`。
- `GroupSettings`：`role`、`owner`、`owner_name`、`require_join_confirm`、`suspended`（数据模型 E01）。

**动作（`Action`）**

| 动作 | 接线方要做的事 |
| --- | --- |
| `Unauthorize { fingerprint }` | 从授权名单移除 |
| `CloseIncoming { fingerprint }` | 关闭这个指纹已建立的全部入站连接，键鼠与文件传输都关（S04） |
| `Authorize { fingerprint, name }` | 按 `IncomingPeerConfig::new_authorized(name)` 加一条授权 |
| `CreateClient { fingerprint, name, hostname, addresses, port, side }` | 用 `ClientConfig::new_connection()` 新建出站连接：记下指纹，`managed` 为真，位置为 `side`，并启用 |
| `ClaimClient { handle, fingerprint }` | 只把指纹记到这条旧的手动连接上 |
| `UpdateClientAddress { handle, addresses, port }` | 更新地址与端口（只会用于自动连接） |
| `SetClientActive { handle, active }` | 启用或停用连接 |
| `SetClientSide { handle, side }` | 改位置，等同于现有的更新位置请求 |
| `StoreSettings(GroupSettings)` | 把这些值放进配置 |
| `SaveConfig` | 写配置文件 |
| `UpdateAdvert(AdvertContent)` | 用新内容（`role`、`owner`、`join`）重新发布本机广播 |
| `RestartDiscoveryQuery` | 重新发起一次发现查询 |
| `Notify(Box<FrontendEvent>)` | 发给界面 |

**计时常量**：时钟间隔 500 毫秒；一轮发现最长 15 秒、连续 4 秒没有新电脑即结束；离线宽限 10 秒；等待新建连接生效 5 秒；加入前的观察期 3 秒（`roles::OBSERVATION_MS`）。

**2026-12-21 修订（主控端的"允许"与"忽略"）对本节的改动**

- `Request` 新增 `AllowDevice(String)`、`IgnoreDevice(String)`，`Request::from_frontend` 对应 Q14、Q15。`Input::Request` 的说明改为"Q01–Q08、Q14、Q15"。
- `service.rs` 的 `handle_frontend_request` 里交给组状态的那一支（约 1263 行，逐个列举的 `request @ (…)`）加上 `FrontendRequest::AllowDevice(_)`、`FrontendRequest::IgnoreDevice(_)`。
- `Action::CreateClient` 的字段不变；它的前提改为"只为已允许的电脑"（S02）。`service.rs` 执行它时调用 `add_managed_connection(…, entered: true)`。
- `ClientManager::add_managed_connection(fingerprint, hostname, addresses, port, pos, entered)`：新增最后一个参数，写进 `ClientConfig::entered`。现有测试里需要"未进入的自动连接"的地方传 `false`。
- `GroupState` 新增内存集合"已允许"（最多 32 个）；`user_removed` 改名为 `dismissed`；新增的“已允许”集合叫 `approved`（上限常量 `MAX_APPROVED = 32`），注释写明两种来源（用户删掉的自动连接、用户点了忽略）。规则见 data-model E07 与 research R19.4。
- `DiscoveryFinished` 由 `update_round` 给出时带上 `awaiting_approval`。
- （2026-12-21 实测后补充，research R20）`tiles` 里没有连接的项与 `awaits_approval` 按 `Peer::online(now)`（正在广播，或撤回不到 `OFFLINE_GRACE_MS`）判断；`reconcile_host` 新建连接仍要求 `peer.present`，不放宽。已允许、广播已撤回、还在宽限期内的项显示为 `Connecting`、`side` 为空。
- （同上）执行 `Action::CreateClient` 经由 `service.rs` 的 `create_allowed_client`，它固定以 `entered = true` 调用 `add_managed_connection`。
- （同上）`discovery.rs` 新增 `RequeryAfterGone`（`gone(now)`、`poll(now) -> bool`、`cancel()`；`REQUERY_DELAY_MS = 1_500`、`REQUERY_MIN_GAP_MS = 10_000`）与 `Discovery::enabled()`。`service.rs` 在收到 `DiscoveryEvent::Gone` 且发现功能开着时调用 `gone`，在组状态的定时处理里 `poll`，为真时调用 `Discovery::rediscover()`；关闭发现功能时 `cancel`。这次查询不是 Q03：不开始新的一轮、不清空 `dismissed`、不发 V05（托管推导 T31）。
- 没有新增的 `Input`、`Action`；组状态新增的常量只有 `MAX_APPROVED`（32），再查询的两个计时常量在 `discovery.rs`（见上一条）。
