# Implementation Plan: 极简首屏与主控端自动发现

**Branch**: `002-host-home-discovery`（仅作 feature 标识；实际在当前分支 `fix/macos-stale-modifiers-double-click` 上开发） | **Date**: 2026-12-21 | **Spec**: `specs/002-host-home-discovery/spec.md`

**Input**: Feature specification from `specs/002-host-home-discovery/spec.md`（已由用户确认，2026-12-21「1 现在开发」）

## Summary

每台电脑打开后是同一个小窗口；在接键盘鼠标的那台上点一下"设为主控端"，同一网络里的其他电脑自己出现、自己连上、自己排好位置。被控的电脑只认第一次加入的那台主控端，随时可以断开。原有的全部设置收进"设置"窗口。

做法：

- 后台新增"角色"（待命、主控端、被控端）并保存；旧配置按内容推断角色，不做数据迁移。
- 局域网广播里带上身份、计算机名、角色和归属。被控端按信任规则决定是否加入，主控端只连接归属于自己的电脑，并在握手时核对对方身份。
- 信任规则、位置规则、主控端与被控端的状态变化都写成不接触网络和系统的纯逻辑，先用单元测试验证，再接到现有的发现、监听、连接上。
- 界面新建一个主窗口承载三种画面；现有主窗口改作设置窗口，内容原样保留。
- 引入统一的可翻译文字写法，本 feature 提供英文和简体中文。

决定与理由见 `research.md`，字段见 `data-model.md`，接口见 `contracts/interfaces.md`，验证步骤见 `quickstart.md`。

2026-12-21 修订（用户答复「2允许和忽略 都要支持 和mac最新蓝牙交互学习」）：主控端不再自动连接新出现的电脑，而是在主控窗口里列出来，由用户点"允许"或"忽略"；允许过的电脑以后直接连上。实施安排见文末"增补：主控端的允许与忽略"。

## Technical Context

**Language/Version**: Rust 1.95.0（`rust-toolchain.toml` 固定）

**Primary Dependencies**: tokio、serde / toml、`mdns-sd` 0.19、webrtc-dtls、gtk4 0.9（特性 `v4_6`）、libadwaita 0.7（特性 `v1_1`，本 feature 不提高）。新增：`fluent-bundle`、`unic-langid`、`sys-locale`（只用于界面包）。

**Storage**: 用户配置目录下的 `config.toml`

**Testing**: `cargo test --workspace`（测试写在源文件内）；本机多份隔离实例（`scripts/dev-instance.sh`）加前后台通信脚本；界面用 `roamkey-gtk/examples/ui_snapshot.rs` 出图

**Target Platform**: macOS、Windows 必须支持；Linux 保持可用

**Project Type**: 桌面应用（后台进程加 GTK 界面进程）加命令行

**Performance Goals**: 待命电脑在主控端设立后 10 秒内出现（SC-002）；两台电脑从打开到可用不超过 30 秒、1 次点击（SC-001）

**Constraints**: 不改网络协议；传输加密配置不变；Linux 发布环境的界面库停在 libadwaita 1.1；白天的验证不得停掉或干扰用户正在使用的 Mousehop

**Scale/Scope**: 43 个作者文件（新增 14、修改 29；另有自动生成的 `Cargo.lock`）。比首版多出的：`input-capture/src/error.rs`、`roamkey/src/file_transfer/mod.rs`、T063 改的 `input-emulation/src/clipboard.rs`，以及收尾阶段补入的 `roamkey/src/network.rs`（T066、T070）、`roamkey-gtk/examples/ui_selftest.rs`（T065）和三个托盘/菜单栏文件（"打开"改为指向主窗口，起草时漏列）；22 条验收场景

## Constitution Check

*依据 `.specify/memory/constitution.md` v1.0.0。*

| 原则 | 设计前 | 设计后 | 说明 |
| --- | --- | --- | --- |
| 一、只做被要求的事 | 通过 | 通过 | 拖拽排列、壁纸、多台串联、换主控端留给 003。修掉"每 30 秒注销再注册"是让在线状态可用所必需的（research R04）。可脚本控制的 dummy 后端只为验证，不改变正式行为 |
| 二、不同系统分别对待 | 通过 | 通过 | 计算机名的取法按系统分别写；Windows 部分无法实测，列在 research 的未确认事项里 |
| 三、数据通路不绕行 | 通过 | 通过 | 不改 `roamkey-proto`；键鼠仍然只走 采集 → 连接 → 回放 |
| 四、条件编译收紧 | 通过 | 通过 | 系统专属的取名代码放在模块级 `cfg` 下 |
| 五、异步不阻塞 | 通过 | 通过 | 取计算机名调用外部命令只在启动和每轮发现时做，放在 `spawn_blocking` |
| 六、Rust 惯用写法 | 通过 | 通过 | — |
| 七、文档与代码同步 | 通过 | 通过 | `README.md`、`DOC.md` 各有一条任务 |

没有需要说明理由的违反项。

## Project Structure

### Documentation (this feature)

```text
specs/002-host-home-discovery/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── interfaces.md
├── checklists/
│   └── requirements.md
├── tasks.md
├── acceptance.md          # 验收记录（实施后写）
└── acceptance/            # 截图与样本（实施后生成）
```

### Source Code (repository root)

本范围的全部作者文件，逐个列出。"新"为新增，"改"为修改。

```text
roamkey-ipc/src/
├── lib.rs                         改  请求 Q01–Q08、事件 V01–V07；出站连接新增 fingerprint、managed；声明 group 模块
└── group.rs                       新  共用类型 G01–G08；位置规则 G09、G10 及单元测试

roamkey/src/
├── roles.rs                       新  是否加入某台主控端的判断（research R06），纯函数加单元测试
├── group.rs                       新  主控端与被控端的状态逻辑（research R05、R07–R10）：输入是广播、连接、用户请求和时钟，输出是要执行的动作；不接触网络与系统；单元测试
├── identity.rs                    新  计算机名、局域网主地址、系统类型（research R03）
├── discovery.rs                   改  广播新增的内容与新的实例名；带出端口与下线；有变化才重新注册；重新查询（research R04、R10）
├── config.rs                      改  role、owner、owner_name、require_join_confirm、suspended；出站连接的 fingerprint、managed；旧配置的角色推断（research R01、R02）
├── client.rs                      改  按指纹查找；自动连接的地址与端口随广播更新
├── listen.rs                      改  按指纹关闭已有连接（research R09）
├── connect.rs                     改  拨号时核对对方指纹（research R07）
├── network.rs                     改  本机网络状态的快照：系统查询只在这里做，并且不在主循环上（T066、T070）
├── service.rs                     改  把广播、连接事件和 Q01–Q08 交给状态逻辑，执行它给出的动作；同步时发 V01–V07；每 5 秒检查名称与地址
├── file_transfer/mod.rs           改  按指纹中止进行中的文件传输（T064，第 2 轮后补入）
└── lib.rs                         改  声明 roles、group、identity 模块

input-capture/src/
├── dummy.rs                       改  按脚本文件触边、移动、按键（L02）
├── error.rs                       改  剪贴板被测试隔离关闭时的错误类型
└── clipboard.rs                   改  设置了 ROAMKEY_NO_CLIPBOARD 时不监视系统剪贴板（L04）

input-emulation/src/
├── dummy.rs                       改  把收到的事件写进文件（L03）
└── clipboard.rs                   改  设置了 ROAMKEY_NO_CLIPBOARD 时不写入系统剪贴板（L04）

scripts/
└── dev-instance.sh                改  把测试用的环境变量传给实例；默认隔离系统剪贴板

roamkey-gtk/
├── Cargo.toml                     改  新增三个依赖
├── resources/i18n/en.ftl          新  英文文字
├── resources/i18n/zh-CN.ftl       新  简体中文文字
├── resources/style.css            新  方块、光圈、卡片的样式
├── resources/main_window.ui       新  主窗口：首屏、主控端、被控端三个页面
├── resources/window.ui            改  改作设置窗口：标题、去掉顶部的大图标页、加入"加入前需要我确认"
├── resources/resources.gresource.xml  改  登记新增的资源
├── src/i18n.rs                    新  `tr!` 与语言选择
├── src/main_window.rs             新  主窗口的对外接口：按 V01–V07 更新画面，发出 Q01–Q08
├── src/main_window/imp.rs         新  主窗口的模板子控件与信号
├── src/device_tile.rs             新  电脑方块（颜色、名称、状态点、菜单）
├── src/radar.rs                   新  发现动画
├── src/window.rs                  改  设置窗口：展开指定电脑的一行；Q07 的发送与 V07 的显示
├── src/window/imp.rs              改  "加入前需要我确认"的模板子控件与信号
├── src/lib.rs                     改  创建主窗口与设置窗口；分发 V01–V07；托盘与菜单的"打开"指向主窗口
├── src/linux_tray.rs              改  托盘的"打开"指向主窗口（接收的窗口类型放宽）
├── src/macos_status_item.rs       改  菜单栏的"打开"指向主窗口（接收的窗口类型放宽）
├── src/windows_tray.rs            改  托盘的"打开"指向主窗口（接收的窗口类型放宽）
├── examples/ui_selftest.rs        新  界面自测：逐个点按钮，核对发出的请求与画面切换（T065）
└── examples/ui_snapshot.rs        改  新画面的截图入口

deny.toml                          改  许可证白名单补上 Unicode-3.0
README.md                          改  新的使用步骤、角色与信任规则、设置的位置、升级说明
DOC.md                             改  发现、加入与信任的说明
```

**Structure Decision**: 沿用现有工作区结构，不新增包。后台新增三个模块，其中 `roles.rs` 与 `group.rs` 不接触网络与系统，是本 feature 的核心，也是白天在本机就能充分验证的部分；`service.rs` 只做接线。界面新增一个主窗口，现有窗口保留为设置窗口。`Cargo.lock` 是生成文件，随依赖变化。

## 实施编排

写代码按难度交给子代理（用户 2026-12-21 要求）。主 Agent 负责本文、`tasks.md`、审查、集成、验收和提交，不修改业务代码。

| 轮次 | 工作包 | 文件 | 执行者 | 依据 |
| --- | --- | --- | --- | --- |
| 1 | 类型与核心逻辑 | `roamkey-ipc/src/lib.rs`、`roamkey-ipc/src/group.rs`、`roamkey/src/roles.rs`、`roamkey/src/group.rs`、`roamkey/src/lib.rs` | Opus | 信任规则与状态变化是本 feature 最容易错、后果最重的部分 |
| 1 | 可翻译文字的基础 | `roamkey-gtk/Cargo.toml`、`roamkey-gtk/src/i18n.rs`、两份 `.ftl`、`deny.toml` | Sonnet | 方案已定，照着做 |
| 1 | 可脚本控制的 dummy 后端与剪贴板隔离 | `input-capture/src/dummy.rs`、`input-capture/src/clipboard.rs`、`input-emulation/src/dummy.rs`、`input-emulation/src/clipboard.rs`、`scripts/dev-instance.sh` | Sonnet | 独立、简单 |
| 2 | 发现与身份 | `roamkey/src/discovery.rs`、`roamkey/src/identity.rs` | Sonnet | 改动集中在一个文件，规则明确 |
| 2 | 配置与信任落点 | `roamkey/src/config.rs`、`roamkey/src/client.rs`、`roamkey/src/listen.rs`、`roamkey/src/connect.rs` | Opus | 旧配置兼容、握手校验、关闭连接都不能出错 |
| 2 | 主窗口与控件 | `main_window.ui`、`main_window.rs`、`main_window/imp.rs`、`device_tile.rs`、`radar.rs`、`style.css`、`ui_snapshot.rs` | Opus | 新画面多、状态多，需要边做边看图 |
| 3 | 后台接线 | `roamkey/src/service.rs`、`roamkey/src/file_transfer/mod.rs`（T064） | Opus | 依赖前两轮的全部后台工作包 |
| 3 | 界面接线与设置窗口 | `roamkey-gtk/src/lib.rs`、`window.ui`、`window.rs`、`window/imp.rs`、`resources.gresource.xml` | Sonnet | 依赖主窗口；照现有写法接线 |
| 4 | 文档 | `README.md`、`DOC.md` | Sonnet | 简单 |
| 4 | 只读复核 | 全部改动与验收记录 | Opus（未参与实施） | 方法要求由未参与实施者复核 |

同一轮内的工作包文件互不重叠。`resources.gresource.xml` 归第 3 轮；第 2 轮的主窗口工作包需要登记资源才能出图时，可以只新增自己的几行，并在交接结果里写明。

## 验证安排

| 验收场景 | 白天在本机能做到的 | 需要夜里 3:00 之后或其他条件的 |
| --- | --- | --- |
| US1 场景 1 | 首屏截图；本机实例的名称、地址事件与系统实际值对照 | Windows 实机 |
| US1 场景 2 | 地址选择规则的单元测试；本机（同时有局域网与隧道两个地址）实测选出的是局域网地址 | — |
| US1 场景 3 | "未连接网络"画面的截图；地址变化后发出事件的单元测试 | 真实断网再联网 |
| US2 场景 1、3 | 两份、三份隔离实例：一份设为主控端后，其余在 10 秒内出现在它的电脑列表里，全程只发一条请求 | 真实的两台、三台电脑 |
| US2 场景 2 | 可脚本控制的 dummy 后端：从主控端右边缘进入后，被控端收到键鼠事件 | 真实鼠标穿越；被控端窗口的显示 |
| US2 场景 4 | 单独一份实例设为主控端，15 秒后收到"发现结束、0 台"，截图显示排查提示 | — |
| US2 场景 5 | 两份实例：退出主控端后两边的角色事件 | — |
| US3 场景 1、2 | 三份实例：先两份连好，再起第三份并发"发现"；没有新电脑时再发一次 | — |
| US4 场景 1–5 | 三份实例分别扮演自己的主控端、被控端、别人的主控端；信任规则的单元测试 | 三台真实 Mac |
| US4 场景 6 | 核对改动没有触碰加密配置；指纹校验的单元测试 | 抓包确认（需要管理员权限，本轮不做） |
| US5 场景 1–3 | 位置规则的单元测试；五份实例依次加入后的列表；移到另一侧后用 dummy 后端从新的一侧进入 | 真实鼠标 |
| US6 场景 1 | 用上一版实际保存的三份配置样本启动，核对角色与连接 | 三台真实 Mac 升级后互连（还需要系统授权，见研究记录 Q22） |
| US6 场景 2 | 设置窗口截图，逐项对照升级前的设置清单 | — |
| US6 场景 3 | 两份实例都关闭发现，用现有的添加连接请求按地址添加，核对出现在列表里并可用 | — |

做不到的场景在验收记录里如实写"未测"和原因，不以单元测试通过代替。

## Complexity Tracking

无。

## 增补：主控端的允许与忽略（2026-12-21 修订）

依据：spec 的 User Story 7、FR-007（改写）、FR-026–FR-034、SC-001、SC-003、SC-007；research 的 R19；data-model 的 E07；contracts 第 0 节。任务是 `tasks.md` 的 T073–T099。

### 涉及的文件

全部是修改，没有新文件。网络协议、广播、配置格式不变。

```text
roamkey-ipc/src/
├── group.rs              改  DeviceStatus 新增 WaitingApproval（G08）
└── lib.rs                改  请求 Q14 AllowDevice、Q15 IgnoreDevice；V06 新增 awaiting_approval；ClientConfig::entered 的注释

roamkey/src/
├── group.rs              改  "等待你允许"的判定；已允许、忽略两个内存集合；只为已允许的电脑 CreateClient；发现结束的计数；单元测试（含改写现有测试）
├── client.rs             改  add_managed_connection 新增参数 entered
└── service.rs            改  把 Q14、Q15 交给组状态；执行 CreateClient 时 entered 为真；现有测试的调用补参数

roamkey-gtk/
├── src/device_tile.rs    改  WaitingApproval 的状态文字与状态点
├── resources/main_window.ui  改  主控端画面新增"发现了新电脑"一栏
├── src/main_window/imp.rs    改  这一栏的模板子控件
├── src/main_window.rs    改  画这一栏、发出 Q14 与 Q15；方块区与"等待排列"一栏不画等待允许的电脑；发现结果文字；被控端"等待主控端连接"与提示行
├── resources/style.css   改  这一栏每一行的样式
├── resources/i18n/en.ftl     改  新文字（contracts 第 7 节的修订表）
├── resources/i18n/zh-CN.ftl  改  同上
├── examples/ui_snapshot.rs   改  新画面
└── examples/ui_selftest.rs   改  点"允许""忽略"核对发出的请求

README.md                 改  使用步骤里多一步"允许"；Security of automatic joining 一节按修订改写
DOC.md                    改  发现、加入与信任的说明里加上"允许 / 忽略"
```

不改：`roamkey/src/roles.rs`（被控端的加入规则不变）、`roamkey/src/discovery.rs`、`roamkey/src/config.rs`（`entered` 已能读写）、`roamkey-cli/`（托管推导 T27）、`roamkey-gtk/src/lib.rs`（新请求经由 `connect_request` 原路发出；`needs_settings_window` 用 `{ .. }` 匹配 V06，新字段不影响）。

### 工作包

| 顺序 | 工作包 | 文件 | 执行者 | 任务 | 理由 |
| --- | --- | --- | --- | --- | --- |
| 1 | 后台：类型、组状态、接线 | `roamkey-ipc/src/group.rs`、`roamkey-ipc/src/lib.rs`、`roamkey/src/group.rs`、`roamkey/src/client.rs`、`roamkey/src/service.rs` | Opus | T074–T078 | 这是信任边界本身（只为允许过的电脑建连接），并要改写一批现有的组状态测试；放在一个包里，是因为 `service.rs` 对 `FrontendRequest` 的匹配是逐个列举的，类型一改它就编译不过，拆开的话前一个包无法单独跑测试 |
| 2 | 界面 | `roamkey-gtk/src/device_tile.rs`、`roamkey-gtk/resources/main_window.ui`、`roamkey-gtk/src/main_window/imp.rs`、`roamkey-gtk/src/main_window.rs`、`roamkey-gtk/resources/style.css`、两份 `.ftl`、`roamkey-gtk/examples/ui_snapshot.rs`、`roamkey-gtk/examples/ui_selftest.rs` | Sonnet | T079–T084 | 照现有"选择主控端"卡片里每台一行的写法做；要边做边出图 |
| 3 | 文档 | `README.md`、`DOC.md` | Sonnet | T085、T086 | 简单 |
| 4 | 只读复核 | 包 1、包 2 的全部改动与验收记录 | Opus（未参与包 1、包 2） | T097 | 重点看还有没有不经"允许"就新建连接或共享数据的路径 |
| — | 验证、质量门、验收记录、提交 | `acceptance.md` 等 | 主 Agent | T073、T087–T096、T098、T099 | — |

### 先后与并行

- 包 1 先做。包 1 改了 `roamkey-ipc` 之后、包 2 合并之前，`roamkey-gtk` 编译不过（`DeviceStatus` 的逐个列举匹配、`DiscoveryFinished { new_devices }` 的结构模式）。包 1 的执行者只跑 `cargo test -p roamkey-ipc -p roamkey`、`cargo build -p roamkey -p roamkey-cli`，不处理界面包。
- 想缩短时间时：包 1 的执行者先完成并交出 T074、T075（只动 `roamkey-ipc` 两个文件），主 Agent 合并后即可同时启动包 2；包 1 继续做 T076–T078。包 1 余下的文件（`roamkey/src/*`）与包 2 的文件（`roamkey-gtk/*`）不重叠，可以并行。
- 包 3 只依赖 spec 与 research，可以与包 1、包 2 同时做，但要在包 2 出图之后再核对一遍界面文字是否一致。
- 包 4 在包 1、包 2 都合并、主 Agent 的本机验证做完之后。
- 与 `specs/003-screen-arrangement` 的先后：003 第 2a 轮的"组状态"工作包同样改 `roamkey-ipc/src/group.rs`、`roamkey-ipc/src/lib.rs`、`roamkey/src/group.rs`，第 3 轮还要改主窗口。建议本修订的包 1、包 2 在 003 第 2a 轮开始之前合并，003 在此基础上改；否则两边会在同样的函数（`reconcile_host`、`tiles`、`user_removed`）上冲突。需要 003 跟着改的条目由主 Agent 另行整理。

### 验证安排

| 验收场景 | 白天在本机能做到的 | 需要夜里 3:00 之后或其他条件的 |
| --- | --- | --- |
| US7 场景 1、2、8 | 三份隔离实例：A 设为主控端，B、C 出现为"等待你允许"、没有连接、没有位置；向 A 发 Q14 允许 B，5 秒内 B 已连接、`entered = true` 写进配置；C 仍在等；截图 | 真机上看提示的样子与点按钮 |
| US7 场景 3、4、10 | 向 A 发 Q15 忽略 C：C 从列表消失，重启 C 后不再出现；发 Q03 后 C 重新为"等待你允许"、发现结果里 `awaiting_approval = 1`；向 A 发 Q02 后列表为空，再发 Q01 时 C 又出现 | — |
| US7 场景 5 | A、B 停 10 分钟不发 Q14：B 一直是"等待你允许"、没有连接；停掉 B 后它从列表消失，再起 B 后重新出现 | — |
| US7 场景 6、11 | 已允许的 B：重启 B、改 B 的端口、重启 A、A 退出再设为主控端，都不出现"等待你允许"；用修订前留下的配置（有 `managed = true`、没有 `entered`）启动 A，B 直接连上，`entered` 仍为假 | 真机换地址 |
| US7 场景 7（SC-007） | 第四份实例 X 用自己的指纹、广播 `owner = A`：不对 X 发 Q14，核对 X 的回放日志里没有任何键鼠与剪贴板记录；A 的 dummy 采集在四条边各触边一次都不进入 X；A 的配置与授权名单里都没有 X；X 主动连 A 被拒绝 | — |
| US7 场景 9 | B 加入 A、A 未允许：B 的角色事件为被控端、归属 A、状态 `Online`；截图显示"等待主控端连接"与提示行 | — |
| US2 场景 1、3，US3 场景 1，US4 场景 1，US5 场景 1、3（改写后） | 按 `quickstart.md` 修订后的第 3 节，在原步骤里插入 Q14 后重跑 | 真机 |
| SC-001、SC-003 | 本机实例：数发出的请求（2 条、2 条 / 1 条） | 真机计时 30 秒 |

## 增补后的规模

修订涉及 16 个作者文件（全部是修改）：`roamkey-ipc` 2 个、`roamkey` 3 个、`roamkey-gtk` 9 个、`README.md`、`DOC.md`。

## D03　恢复 Windows 窗口显示比例（2026-12-27）

- 延续 R11，按 R22 修复。主线程统筹并直接处理同一启动路径的连续改动、交叉构建和验收，不拆分互相依赖的代码。没有数据、协议或接口变化。
- `roamkey-gtk/Cargo.toml` 开启现有 Windows 依赖的 DPI 接口。
- `roamkey-gtk/src/windows_dpi.rs` 识别整数缩放后端，探测系统比例，尊重已有覆盖，限制临时开关的生命周期，内含回归测试。
- `roamkey-gtk/src/lib.rs` 从 Windows 界面入口在 GTK 启动前接入。后台进程已独立启动。
- 验证规则与 Windows 构建，再按 D03-B 检查桌面；无可用 Windows 桌面时明确记录缺口。
