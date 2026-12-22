# Implementation Plan: 屏幕排列画布

**Branch**: `003-screen-arrangement`（仅作 feature 标识；实际在当前分支 `fix/macos-stale-modifiers-double-click` 上开发） | **Date**: 2026-12-21 | **Spec**: `specs/003-screen-arrangement/spec.md`

**Input**: Feature specification from `specs/003-screen-arrangement/spec.md`（已由用户确认，2026-12-21「1 现在开发」）

**修订**：行号已于 2026-12-21 对照提交 `840d646` 复查。2026-12-21 按交叉核对（21 条）修订：第 1 轮改为等 002 提交后开始；第 1 轮采集抽象层包加 `capture.rs`；新增"2a 收口""3 收口"两条串行任务；文件清单加 `roamkey/src/identity.rs`、`roamkey-gtk/examples/ui_selftest.rs`；壁纸解码不开 WebP；Windows 电脑可以当主控端。决定与依据见 research R14。

**修订（2026-12-21，跟随 002 的"允许与忽略"）**：用户答复「1b 2允许和忽略 都要支持 和mac最新蓝牙交互学习」修订了 `specs/002-host-home-discovery`：主控端上新电脑要用户点"允许"才连接。003 跟着改：被允许之后才落位；"忽略"并入持久的 `dismissed`；移除后点"发现"要重新允许；换主控端时排列成员视为已允许（新配置键 `handover_approved`）；"发现了新电脑"一栏放在画布下方并保留。决定与依据见 research R15；编排的变化见增补 13、14。

## Summary

主控窗口变成一块画布：每台电脑是一个带着自己壁纸色调和名字的方块，按桌面上的实际摆放拖动，松手自动对齐到宫格，鼠标的穿越方向 1 秒内跟着变。电脑可以排成任意形状、不限台数，鼠标能一台接一台地穿过去再原路回来。排列属于整组电脑，换一台当主控端不用重排。

做法：

- 排列的规则（落位、对调、补位、方向键）写成不接触系统的纯函数，界面预览和后台共用一份，先用单元测试定死（research R01、R02）。
- 多台串联：被控端只报告"光标碰到了哪条边、在边上的哪个位置"，由主控端查排列决定是回本机、转到下一台还是不动；键盘鼠标始终只来自主控端（R08）。
- 排列和编组的通知经已加密的键鼠连接推给每台被控端；新增两个能力位，旧版本对端照旧按 002 的方式工作（R05）。
- 换主控端由原主控端亲自答应并通知其余成员（R06）；移除用"发现轮次"防止被立刻加回（R07）。
- 002 修订后主控端只连用户允许过的电脑：允许之后才落位；移除即撤销允许；换主控端时继承的排列成员视为已允许（R15）。
- 壁纸缩成 8×5 共 40 个平均色块放进局域网广播（R10）；识别用各系统原生的不抢焦点的窗口（R11）。
- 主控端画面的"中间一格加四侧"整体换成自绘画布（R12）；002 修订的"发现了新电脑"一栏保留在画布下方（R15）。

决定与理由见 `research.md`，字段见 `data-model.md`，接口见 `contracts/interfaces.md`，验证步骤见 `quickstart.md`。

## Technical Context

**Language/Version**: Rust 1.95.0（`rust-toolchain.toml` 固定）

**Primary Dependencies**: tokio、serde / toml、`mdns-sd` 0.19、webrtc-dtls、gtk4 0.9（特性 `v4_6`）、libadwaita 0.7（特性 `v1_1`，本 feature 不提高）。新增直接依赖（都已在锁文件里，经别的包引入）：

- 后台 `image` 0.25（所有系统；关默认特性，只开 `jpeg`、`png`、`bmp`，不开 `webp`）。锁文件里 `image` 0.25.10 现在只带 `png`、`tiff`；`jpeg` 要用的 `zune-jpeg` 0.5.15、`zune-core` 0.5.1 已因 `tiff` 0.11.3 在锁文件里，所以不新增包，只在 `image` 一项的依赖列表里多两条。许可证 `MIT OR Apache-2.0 OR Zlib`，在 `deny.toml` 允许范围内。
- macOS 上后台与界面的 `objc2` 0.6、`objc2-foundation` 0.3、`objc2-app-kit` 0.3（新开的特性可能带出新的可选依赖，以锁文件的差异为准）。
- Windows 上后台的 `windows` 加特性 `Win32_UI_WindowsAndMessaging`。
- 本机没有装 `cargo-deny`：改依赖的任务（T034、T041）由执行者对照 `Cargo.lock` 的差异，逐个到本机 cargo 缓存里查新增或新引用的包的 `license` 字段，与 `deny.toml` 的允许名单人工核对，结果写进交接说明。

**Storage**: 用户配置目录下的 `config.toml`（新增 `[arrangement]` 等键，见 data-model）

**Testing**: `cargo test --workspace`（测试写在源文件内）；本机多份隔离实例（`scripts/dev-instance.sh`）加 dummy 后端的虚拟桌面；界面用 `roamkey-gtk/examples/ui_snapshot.rs` 出图并测重绘耗时

**Target Platform**: macOS、Windows 必须支持；Linux 保持可用（采集后端不改，走退化路径）

**Project Type**: 桌面应用（后台进程加 GTK 界面进程）加命令行

**Performance Goals**: 松手到新的穿越方向生效不超过 1 秒（SC-002）；16 台时拖动跟手（SC-003，截图工具测每帧重绘耗时）；穿越到隔着一台的电脑与直接相邻的没有可察觉的差别（SC-005）；壁纸变化 1 分钟内更新（FR-006）

**Constraints**:

- 协议标识不变，只追加事件编号与能力位，与旧版本对端共存（contracts 第 5.6 节）。
- Linux 发布环境的界面库停在 libadwaita 1.1。
- 白天的验证不得停掉或干扰用户正在使用的 Mousehop；需要停掉它的放在夜里 3:00 之后。
- **只对会在 macOS 上被编译检查到的代码负责**：本机只能编译 macOS、交叉检查 Windows，没有办法编译检查 Linux 专属的代码。因此：
  - Linux 的采集后端（libei、layer-shell、X11）一律不改，走上层通用的"抓取后立即放开"退化路径；不改它们会构造的 `CaptureEvent` 变体的形状。
  - Linux 上才需要的新逻辑，只要用到的是标准库和跨平台的库，就写成所有系统都会编译的普通函数，用运行时的 `cfg!(target_os = "linux")` 选择是否调用，并在 macOS 上做单元测试，而不是放进 `#[cfg(target_os = "linux")]` 的块里（例：读 GNOME、KDE 的壁纸设置；识别窗口在 Linux 上改发系统通知）。
  - 需要系统专属库的 macOS、Windows 代码放在模块级 `cfg` 下：macOS 的由本机编译，Windows 的由三种 Windows 编译检查覆盖。
- **第 1 轮在 002 提交之后开始**。另有执行者正在收尾 002，`git status`（2026-12-21）显示 002 尚未提交的改动涉及本范围的这些文件：
  - 已跟踪、有修改：`roamkey-ipc/src/lib.rs`、`input-capture/src/dummy.rs`、`input-emulation/src/dummy.rs`、`roamkey/src/client.rs`、`config.rs`、`connect.rs`、`discovery.rs`、`lib.rs`、`listen.rs`、`network.rs`、`service.rs`、`scripts/dev-instance.sh`、`roamkey-gtk/Cargo.toml`、`roamkey-gtk/src/lib.rs`、`roamkey-gtk/examples/ui_snapshot.rs`、`README.md`、`DOC.md`。
  - 未跟踪（002 新增）：`roamkey-ipc/src/group.rs`、`roamkey/src/group.rs`、`identity.rs`、`roles.rs`、`roamkey-gtk/src/device_tile.rs`、`main_window.rs`、`main_window/imp.rs`、`roamkey-gtk/resources/main_window.ui`、`style.css`、`resources/i18n/`、`roamkey-gtk/examples/ui_selftest.rs`。
  - 第 1 轮要改的 `roamkey-ipc/src/lib.rs` 就在其中：如果 002 在第 1 轮之后整文件提交，会把 `pub mod arrangement; pub mod thumb;` 一并带进去，而这两个新文件仍未跟踪，002 那次提交单独构建会失败。所以等 002 提交后由 T002 复查基线与本文件清单，再开第 1 轮。
- **002 的"允许与忽略"修订正在由别的执行者实现**（2026-12-21 起，002 的 T074–T084）。它改的 `roamkey-ipc/src/group.rs`、`roamkey-ipc/src/lib.rs`、`roamkey/src/group.rs`、`roamkey/src/client.rs`、`roamkey/src/service.rs`、`roamkey-gtk/src/device_tile.rs`、`roamkey-gtk/src/main_window.rs`、`main_window/imp.rs`、`resources/main_window.ui`、`style.css`、两份 `.ftl`、`examples/ui_snapshot.rs`、`examples/ui_selftest.rs` 都在本范围内。本文与 `tasks.md` 里这些文件的行号是 002 修订之前的位置；凡是标着"以 002 修订后的代码为起点，开工前复查行号"的任务，开工前按 `grep` 重新核对（增补 13、14）。

**Scale/Scope**: 48 个作者文件（新增 9、修改 39）；26 条验收场景；90 条任务

## Constitution Check

*依据 `.specify/memory/constitution.md` v1.0.0。*

| 原则 | 设计前 | 设计后 | 说明 |
| --- | --- | --- | --- |
| 一、只做被要求的事 | 通过 | 通过 | 不做"推过边缘自动确定方位"（spec 已排除，C17）；不做从一台被控端拖文件到另一台被控端（已知限制）；不做"Shift 加方向键平移画布"（不在需求里）。改 `network.rs` 只为广播的体积预算；给 dummy 后端加虚拟桌面只为验证 |
| 二、不同系统分别对待 | 通过 | 通过 | 只报告的边界、取壁纸、识别窗口都按系统分别写（research R08、R10、R11）。Linux 采集后端不改、走退化路径，Linux 全部记为未测；Windows 上需要看界面的场景记为未测并写明原因 |
| 三、数据通路不绕行 | 通过 | 通过（见说明） | 键鼠仍只走采集 → 连接 → 回放，被控端只报告碰边、不转发输入。新协议内容放在 `roamkey-proto`、共用类型放在 `roamkey-ipc`。序列化格式**新增**事件与能力位、不改已有事件；按项目以往的做法（`FilePreview` 等）以能力位协商代替升协议标识，见 Complexity Tracking。换目标时按"对端实际收到的按键"补发抬起，避免卡键；被控端仍是"进入时先放开本机采集"，不会同时采集和回放 |
| 四、条件编译收紧 | 通过 | 通过 | macOS、Windows 专属代码放在模块级 `cfg`；Linux 才调用的逻辑写成普通函数、运行时选择（见 Constraints）。新增能力不加功能开关：它们不是新后端 |
| 五、异步不阻塞 | 通过 | 通过 | 取壁纸、解码、调用 `gsettings` 放在 `spawn_blocking`；写配置沿用现有的阻塞线程池；macOS 取壁纸地址那一步在后台主线程的本地任务里做 |
| 六、Rust 惯用写法 | 通过 | 通过 | 新错误类型用 `thiserror`（`ProtocolError` 新增两个变体） |
| 七、文档与代码同步 | 通过 | 通过 | `README.md`、`DOC.md` 各有一条任务（新用法、升级与回滚说明、测试用环境变量 L05–L08） |
| 质量门：意外断开时释放按键 | 通过 | 通过 | 换目标、退回、对端断开都走现有的离开清理；有状态表的单元测试 |

没有需要说明理由的违反项（协议版本的处理见 Complexity Tracking）。

## Project Structure

### Documentation (this feature)

```text
specs/003-screen-arrangement/
├── spec.md
├── research.md
├── plan.md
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
roamkey-proto/src/
└── lib.rs                         改  能力位 CAP_GRID_V1、CAP_GROUP_V1；事件 32–34（定长）、35–36（变长）；新错误类型

roamkey-ipc/src/
├── arrangement.rs                 新  排列的纯函数（G11–G13）及单元测试
├── thumb.rs                       新  壁纸色块、蒙层、专属渐变色（G14、G16）及单元测试
├── group.rs                       改  DeviceTile、LocalIdentity 新字段；TakeOverStatus；指纹字节与文本的转换；第 3 轮删除四侧规则
└── lib.rs                         改  声明 arrangement、thumb；请求 Q09–Q13、事件 V08–V10；第 3 轮删除 Q08

input-event/src/
├── dummy_desktop.rs               新  测试用虚拟桌面
└── lib.rs                         改  声明 dummy_desktop

input-capture/src/
├── lib.rs                         改  EdgeReport、set_report_only、release_to_edge、pressed_keys_snapshot
├── macos.rs                       改  只报告、不接管的边界
├── windows.rs                     改  set_report_only 交给事件线程
├── windows/event_thread.rs        改  只报告的边界；Begin 补上比例
├── windows/display_util.rs        改  桌面外接矩形与比例的计算
└── dummy.rs                       改  订阅虚拟桌面的碰边；新脚本指令；释放落点写日志

input-emulation/src/
└── dummy.rs                       改  虚拟光标、碰边、把光标放到边上；新日志记录

roamkey/
├── Cargo.toml                     改  image；macOS 的 objc2 系列；Windows 特性
└── src/
    ├── route.rs                   新  路由表与"下一步去哪"（主控端）
    ├── exit_edges.rs              新  出口边界的规划与限速（被控端）
    ├── wallpaper.rs               新  各系统取壁纸
    ├── capture.rs                 改  第 1 轮补 EdgeReport 分支；抓取边界与当前目标分开；换目标状态表；ExitEdges 的发送；EdgeExit 的处理；编组帧放行与转交
    ├── emulation.rs               改  ExitEdges 的接收与确认；EdgeExit 的发送；编组帧转交
    ├── connect.rs                 改  事件 35、36 的收发分派
    ├── listen.rs                  改  同上
    ├── group.rs                   改  格子取代四侧；允许后才落位；移除；换主控端（继承的已允许）；跟随；识别；推送
    ├── roles.rs                   改  跟随新主控端；被移除后的轮次规则
    ├── identity.rs                改  LocalIdentity 字面量补 wallpaper（2a 收口）
    ├── config.rs                  改  [arrangement]、dismissed（含忽略）、handover_approved 等新键；旧配置迁移
    ├── discovery.rs               改  Advert 字面量补字段（2a 收口）；wp、r 键；体积预算；补宣告
    ├── network.rs                 改  按网卡分组返回地址
    ├── client.rs                  改  KnownClient、ConfigClient 字面量补字段（2a 收口、2b 配置包）；"启用"与"本机边界"分开；剪贴板分发覆盖不相邻的成员
    ├── service.rs                 改  2a 收口的临时接法；ConfigClient 字面量（2b 配置包）；第 3 轮后台接线
    └── lib.rs                     改  声明 route、exit_edges、wallpaper

roamkey-gtk/
├── Cargo.toml                     改  macOS 的 objc2 系列
├── resources/style.css            改  画布、接缝、虚线框、拎起、离线的样式
├── resources/main_window.ui       改  主控端画面换成画布容器，画布下方保留"发现了新电脑"一栏；被控端加"改由这台电脑做主控端"
├── resources/i18n/en.ftl          改  新文字；删 002 的四侧与等待排列文字（保留 002 修订的"允许""忽略"文字）
├── resources/i18n/zh-CN.ftl       改  同上
├── src/arrangement_canvas.rs      新  画布对外接口
├── src/arrangement_canvas/imp.rs  新  画布的绘制、拖动、缩放、键盘
├── src/identify_overlay.rs        新  识别窗口（macOS 原生面板、Windows 原生窗口、其他系统发通知）
├── src/device_tile.rs             改  壁纸背景、蒙层、渐变色改调 thumb.rs、新菜单
├── src/main_window.rs             改  测试字面量补字段（2a 收口）；画布接线（保留"发现了新电脑"一栏与 Q14、Q15）；被控端的接管；V08–V10；Q09–Q13
├── src/main_window/imp.rs         改  模板子控件
├── src/lib.rs                     改  V08–V10 不给设置窗口（2a 收口）；声明新模块；分发 V08–V10；识别窗口
├── examples/ui_snapshot.rs        改  字面量补字段（2a 收口）；新画面；16 台重绘耗时的测量入口
└── examples/ui_selftest.rs        改  字面量补字段（2a 收口）；四侧菜单的自测改为 ArrangeStep

scripts/
└── dev-instance.sh                改  传 L05–L08 给实例

README.md                          改  排列、换主控端、识别、升级与回滚
DOC.md                             改  多台串联与编组的协议说明；测试用环境变量
```

**Structure Decision**: 沿用现有工作区结构，不新增包。核心是三块不接触系统的纯逻辑：排列（`roamkey-ipc/src/arrangement.rs`）、路由与换目标（`roamkey/src/route.rs`、`exit_edges.rs`）、组状态（`roamkey/src/group.rs`、`roles.rs`），白天在本机就能充分验证。`service.rs` 只做接线。`Cargo.lock` 是生成文件，随依赖变化；`deny.toml` 预计不用改（新增的直接依赖与它们用到的包都已在依赖树里），许可证按 Technical Context 的做法人工核对，若有不在允许名单里的再补。

## 实施编排

写代码按难度交给子代理（用户 2026-12-21 要求：难的给 Opus，简单的给 Sonnet）。主 Agent 负责文档、审查、集成、验收和提交，不修改业务代码。

| 轮次 | 工作包 | 文件 | 执行者 | 任务 |
| --- | --- | --- | --- | --- |
| 0 | 002 提交后复查基线 | 本目录的文档 | 主 Agent | T001、T002 |
| 1 | 协议（多跳的 3 个定长事件与能力位；编组的 2 个变长帧与能力位） | `roamkey-proto/src/lib.rs` | Opus | T003、T004 |
| 1 | 排列规则 | `roamkey-ipc/src/arrangement.rs`（新）、`roamkey-ipc/src/lib.rs`（只声明 `arrangement`、`thumb` 两个模块） | Opus | T005、T006 |
| 1 | 壁纸色块、蒙层与专属渐变色 | `roamkey-ipc/src/thumb.rs`（新） | Sonnet | T007 |
| 1 | 采集抽象层与 macOS 的"只报告"边界 | `input-capture/src/lib.rs`、`input-capture/src/macos.rs`、`roamkey/src/capture.rs`（只加一条 `CaptureEvent::EdgeReport{..}` 分支） | Opus | T008–T010 |
| 2a | 主控端换目标（含编组帧的放行与转交） | `roamkey/src/route.rs`（新）、`roamkey/src/capture.rs`、`roamkey/src/lib.rs`（只声明 `route`、`exit_edges`） | Opus | T011–T013 |
| 2a | 被控端出口（含编组帧转交） | `roamkey/src/exit_edges.rs`（新）、`roamkey/src/emulation.rs` | Opus | T014、T015 |
| 2a | 测试用虚拟桌面 | `input-event/src/dummy_desktop.rs`（新）、`input-event/src/lib.rs`、`input-emulation/src/dummy.rs`、`input-capture/src/dummy.rs`、`scripts/dev-instance.sh` | Sonnet | T016–T020 |
| 2a | 变长帧的收发分派 | `roamkey/src/connect.rs`、`roamkey/src/listen.rs` | Sonnet | T021、T022 |
| 2a | 组状态（格子取代四侧、移除、换主控端、跟随；并入 002 修订的"已允许"与"忽略"）。**排在 002 修订合并之后**（增补 13） | `roamkey-ipc/src/group.rs`、`roamkey-ipc/src/lib.rs`、`roamkey/src/roles.rs`、`roamkey/src/group.rs`（除 `roles.rs` 外都以 002 修订后的代码为起点，开工前复查行号） | Opus | T023–T026 |
| 2a 收口（串行，上面五个包都合并之后） | 补齐编译不过的地方 | `roamkey/src/service.rs`、`roamkey/src/discovery.rs`、`roamkey/src/identity.rs`、`roamkey/src/client.rs`、`roamkey-gtk/src/lib.rs`、`roamkey-gtk/src/main_window.rs`、`roamkey-gtk/examples/ui_snapshot.rs`、`roamkey-gtk/examples/ui_selftest.rs`（`service.rs`、`client.rs`、`main_window.rs` 与两个示例以 002 修订后的代码为起点，开工前复查行号） | Sonnet | T027 |
| 2b | Windows 的"只报告"边界与进入比例 | `input-capture/src/windows/event_thread.rs`、`input-capture/src/windows/display_util.rs`、`input-capture/src/windows.rs` | Sonnet | T028–T030 |
| 2b | 配置（含 `handover_approved`；`dismissed` 同时装"忽略"） | `roamkey/src/config.rs`；`roamkey/src/client.rs`、`roamkey/src/service.rs`（只补 `ConfigClient` 字面量的 `cell`；以 002 修订后的代码为起点，开工前复查行号） | Sonnet | T031 |
| 2b | 广播（壁纸、发现轮次、体积预算） | `roamkey/src/network.rs`、`roamkey/src/discovery.rs` | Sonnet | T032、T033 |
| 2b | 取壁纸 | `roamkey/Cargo.toml`、`roamkey/src/wallpaper.rs`（新）、`roamkey/src/lib.rs`（只声明 `wallpaper`） | Opus | T034–T036 |
| 2b | 画布（不画"等待你允许"的电脑） | `roamkey-gtk/src/lib.rs`（只声明 `arrangement_canvas`、`identify_overlay` 两个模块）、`roamkey-gtk/src/arrangement_canvas.rs`（新）、`roamkey-gtk/src/arrangement_canvas/imp.rs`（新）、`roamkey-gtk/resources/style.css`（以 002 修订后的代码为起点） | Opus | T037–T040 |
| 2b | 识别窗口 | `roamkey-gtk/Cargo.toml`、`roamkey-gtk/src/identify_overlay.rs`（新） | Opus | T041、T042 |
| 3 | 后台接线（路由表、出口推送、排列推送、接管、移除、识别、壁纸、不相邻电脑的剪贴板），最后改掉 `service.rs` 里提到 `MoveDevice` 的那一支 | `roamkey/src/client.rs`、`roamkey/src/service.rs`（都以 002 修订后的代码为起点，开工前复查行号） | Opus | T043、T044 |
| 3 | 方块外观与界面接线（主控端画面换成画布、画布下方保留 002 修订的"发现了新电脑"一栏及其"允许""忽略"、被控端的"改由这台电脑做主控端"、识别事件、文字、自测示例），以及删除过渡期保留的四侧类型（不删 `WaitingApproval`）。界面文件都以 002 修订后的代码为起点，开工前复查行号 | `roamkey-gtk/src/device_tile.rs`、`roamkey-gtk/resources/main_window.ui`、`roamkey-gtk/src/main_window/imp.rs`、`roamkey-gtk/src/main_window.rs`、`roamkey-gtk/src/lib.rs`、两份 `.ftl`、`roamkey-gtk/examples/ui_snapshot.rs`、`roamkey-gtk/examples/ui_selftest.rs`、`roamkey-ipc/src/group.rs`、`roamkey-ipc/src/lib.rs`、`roamkey/src/group.rs` | Opus | T045–T056 |
| 3 收口（串行，第 3 轮两个包都合并之后） | 删除中间轮次加的 `#[allow(dead_code)]` | 带 `003-R3` 标记的文件（预计 `roamkey/src/lib.rs`、`roamkey-gtk/src/lib.rs`、`roamkey/src/capture.rs`、`emulation.rs`、`config.rs`、`discovery.rs`） | Sonnet | T057 |
| 4 | 文档 | `README.md`、`DOC.md` | Sonnet | T084、T085 |
| 4 | 只读复核 | 全部改动与验收记录 | Opus（未参与实施） | T089 |

**相对主 Agent 原定编排的增补**（读代码后发现的）：

1. 新模块的声明：`roamkey-ipc/src/lib.rs` 第 1 轮由"排列规则"包声明 `arrangement`、`thumb` 两个模块（"壁纸色块"包不碰这个文件）；`roamkey/src/lib.rs` 第 2a 轮由"主控端换目标"包声明 `route`、`exit_edges`，第 2b 轮由"取壁纸"包声明 `wallpaper`；`roamkey-gtk/src/lib.rs` 第 2b 轮由"画布"包声明 `arrangement_canvas`、`identify_overlay` 两个模块。"被控端出口"包要等 `mod exit_edges;` 先加上、"识别窗口"包要等 `mod identify_overlay;` 先加上才能编译（同一轮内的先后，只差几分钟）。原表里第 3 轮的 `roamkey/src/lib.rs` 由此没有剩余的改动，从第 3 轮移出（第 3 收口删 `allow` 时再动）。
2. `input-capture/src/windows.rs` 加进 Windows 包：Windows 后端对 `Capture` 接口的实现在这个文件里，`set_report_only` 要从这里交给事件线程。
3. `roamkey/src/network.rs` 加进广播包：现在的 `local_addresses_with_kind` 把各网卡的地址打平了，做不到"每块网卡带全部 IPv4 和第一个 IPv6"。
4. `scripts/dev-instance.sh` 加进虚拟桌面包：新的测试用环境变量 L05–L08 要传给实例。
5. 第 2a 轮的组状态包对 `roamkey-ipc` 只做加法（保留 `side`、`WaitingArrangement`、四侧规则与 `MoveDevice`），否则 002 的界面在第 3 轮之前无法使用。删除放在第 3 轮界面包的最后（T054–T056），这时界面已不再用它们；这三个文件与同一轮的后台包不重叠。T054–T056 在后台包（T044）合并之后再做：T044 会把 `service.rs` 里交给组状态的那一支改成不逐个列举、不再提到 `MoveDevice`，之后删变体才不会让 `service.rs` 编译不过。
6. 原表第 3 轮界面包里的 `roamkey-gtk/src/i18n.rs` 与 `resources.gresource.xml` 预计不用改：新文字只加在两份 `.ftl` 里（`i18n.rs` 的键集合一致测试会自动覆盖），画布不新增资源文件。若实施中确实需要，由界面包改并在交接结果里写明。
7. `roamkey/src/client.rs`（T043）：现在的 `send_targets_for`（`client.rs` 约 910 行）本来就按"启用"（`active`）过滤，而现在"启用"与"在本机屏幕边缘上建了边界"是一回事（`Service::activate_client` 启用即建边界，并停用同一侧的另一条；`client_at` 按 `active` 与 `pos` 查）。真正的改动是把这两者拆开：新增每条连接的"本机边界位置"（可空），`client_at` 按它查；不相邻的成员照样启用、保持连接，只是没有本机边界。剪贴板分发对象因此自然覆盖不相邻的成员，同时保留 002 的数据门槛（`awaits_first_entry`）。research R09 已按此改写。
8. **2a 收口（T027）**：第 2a 轮各包"只做加法"仍会让下列逐个列举的 match 与字面量构造编译不过。清单由 `grep` 逐处核实（行号已于 2026-12-21 对照提交 `840d646` 复查，T002）：
   - `roamkey/src/service.rs`：`handle_capture_event` 对 `ICaptureEvent` 逐个列举（约 2057 行；`CaptureBegin`（约 2069 行）按 `{handle, handover, returning_files}` 解构，没有 `..`，其中 `returning_files` 只在 macOS 上有；新增 `EdgeReport`、`Group` 两个变体）；`handle_emulation_event` 对 `EmulationEvent` 逐个列举（约 1463 行；`Entered`（约 1468 行）解构没有 `..`；新增 `ExitEdgesChanged`、`Group`）；`send_leave_event` 的调用（约 2118 行，新增两个参数）；`handle_frontend_request` 对 `FrontendRequest` 逐个列举（约 925 行；约 1143–1150 行的 `request @ (…)` 分支逐个列出了 `BecomeHost` 等与 `MoveDevice`，新增 Q09–Q13 要加进去或另写分支）；`action_effects`（约 225 行）与 `run_group_action`（约 2443 行）对 `Action` 逐个列举（删 `SetClientSide`、`CreateClient` 改 `cell`、新增 5 个动作）；`LocalIdentity` 字面量（约 802 行）；测试里的 `KnownClient`（约 2995 行）、`AdvertContent`（约 3163 行），以及测试里 `Action::SetClientSide`、`Action::CreateClient` 的构造（约 3042、3072 行，删 `SetClientSide`、`CreateClient` 改 `cell` 后编译不过）。另外 `Destroy` 改为不释放后，`deactivate_client`、`remove_client` 要在 `destroy` 之后补发 `peer_removed`，否则停用正在被控制的那台电脑不会释放控制。
   - `roamkey/src/discovery.rs`：`Advert` 字面量（约 549、1563 行；约 648 行是 `..chosen.clone()` 的结构更新写法，加字段后仍能编译）、`AdvertContent` 字面量（约 1075、1145 行）、测试里的 `LocalIdentity` 字面量（约 1692 行）。
   - `roamkey/src/identity.rs`：`LocalIdentity` 字面量（约 38、51 行）。
   - `roamkey/src/client.rs`：`KnownClient` 的构造（约 890 行）。
   - `roamkey-gtk/src/lib.rs`：`needs_settings_window`（约 666 行）与 `dispatch_event` 对 `FrontendEvent` 逐个列举（约 686–762 行，新增 V08–V10）。
   - `roamkey-gtk/src/main_window.rs`：测试里的 `DeviceTile` 字面量（约 931 行）。
   - `roamkey-gtk/examples/ui_snapshot.rs`：`LocalIdentity`、`DeviceTile` 字面量（约 436、519 行）。
   - `roamkey-gtk/examples/ui_selftest.rs`：同上（约 243、270 行）。
   - 核实过、不需要改的：`roamkey/src/group.rs` 与 `roamkey-ipc` 里的字面量和测试（与改动同包）；`main_window.rs` 的 `handle_event` 与 `group.rs` 的 `Request::from_frontend` 有通配分支；`roamkey-cli` 只用 `if let`；`capture.rs`、`emulation.rs`、`connect.rs`、`listen.rs` 里对 `ProtoEvent` 的 match 都有通配分支（第 1 轮新增事件不受影响）；`JoinContext` 只在 `group.rs`、`roles.rs` 里构造。
9. **第 1 轮的 `roamkey/src/capture.rs`（T010）**：T008 给 `CaptureEvent` 加 `EdgeReport` 后，`capture.rs` 约 1890 行的 `let (proto_event, …) = match &event` 逐个列举了 `Begin`、`Input`、`FileDrop`、`AutoRelease`、`HostInputState`，没有通配分支。第 1 轮没有别的包动这个文件，所以并进采集抽象层包，只加一条分支。
10. **中间轮次的未使用代码**：第 2a、2b 轮新增、到第 3 轮才有人调用的代码会产生 `dead_code` 告警，违反"相对基线不新增告警"。约定：新模块（`route`、`exit_edges`、`wallpaper`、`arrangement_canvas`、`identify_overlay`）在 `mod` 声明上加 `#[allow(dead_code)]`；已有文件里新增的条目（例如 `capture.rs` 的 `CaptureRequest::SetRoutes`、`emulation.rs` 的 `report_edge`、`config.rs` 与 `discovery.rs` 的新入口）加在条目上。两种都在后面写注释 `// 003-R3`。第 3 收口（T057）按这个标记全部删掉，删后仍有告警的就是真没用上的代码，要删掉或接上。`roamkey-ipc`、`input-capture`、`input-event` 的新内容是 `pub` 的，不会告警。
11. **第 2b 轮的配置包也改 `client.rs`、`service.rs`**：T031 给 `ConfigClient` 加 `cell` 后，`client.rs` 的测试（约 977、1103 行）与 `service.rs`（约 1393 行）里的 `ConfigClient` 字面量编译不过。第 2b 轮没有别的包动这两个文件，所以由配置包顺带补 `cell: None`；第 3 轮由 T043、T044 接上真实值。
12. **`ui_selftest.rs` 的四侧自测（T053）**：`roamkey-gtk/examples/ui_selftest.rs` 用到了 `side` 和 `MoveDevice`（约 277、454、471 行），原表没有任务覆盖；`cargo test` 与 `clippy --all-targets` 会编译示例。第 3 轮界面包新增 T053 改写它（四侧菜单的自测改为 `ArrangeStep`）。
13. **组状态包排在 002 修订合并之后（2026-12-21）**：002 的"允许与忽略"修订（002 的 T074–T078）改的 `roamkey-ipc/src/group.rs`、`roamkey-ipc/src/lib.rs`、`roamkey/src/group.rs` 正是第 2a 轮组状态包（T023–T026）的文件，改的是同一批函数（`reconcile_host`、`tiles`、`set_clients`、`update_round`、改名后的 `dismissed`）。两边同时改必然冲突，所以组状态包在 002 修订的后台包与界面包（002 的 T074–T084）都合并之后才开工，以修订后的代码为起点。第 2a 轮的其他四个包（主控端换目标、被控端出口、测试用虚拟桌面、变长帧的收发分派）不碰这些文件，可以先做；T027 照旧在第 2a 轮全部合并之后。002 修订的界面包在 003 第 3 轮之前早已合并，第 3 轮的界面包同样以它为起点。
14. **以 002 修订后的代码为起点、开工前复查行号的文件（2026-12-21）**：002 修订改过的作者文件是 `roamkey-ipc/src/group.rs`、`roamkey-ipc/src/lib.rs`、`roamkey/src/group.rs`、`roamkey/src/client.rs`、`roamkey/src/service.rs`、`roamkey-gtk/src/device_tile.rs`、`roamkey-gtk/src/main_window.rs`、`roamkey-gtk/src/main_window/imp.rs`、`roamkey-gtk/resources/main_window.ui`、`roamkey-gtk/resources/style.css`、`roamkey-gtk/resources/i18n/en.ftl`、`roamkey-gtk/resources/i18n/zh-CN.ftl`、`roamkey-gtk/examples/ui_snapshot.rs`、`roamkey-gtk/examples/ui_selftest.rs`（002 plan 的"增补：主控端的允许与忽略"）。增补 8、11 与 `tasks.md` 里这些文件的行号都是 002 修订之前的位置。涉及它们的任务（T023、T024、T026、T027、T031、T040、T043–T048、T050–T054、T056）都已标注"以 002 修订后的代码为起点，开工前复查行号"。002 修订不碰的文件（`roles.rs`、`capture.rs`、`emulation.rs`、`connect.rs`、`listen.rs`、`discovery.rs`、`config.rs`、`identity.rs`、`roamkey-gtk/src/lib.rs`）行号不受影响。

**每轮的规则**：

- 同一轮内的工作包文件互不重叠；两条收口任务各由一名执行者在本轮其他包都合并之后串行做。
- 第 1 轮开始前 002 必须已经提交，并由 T002 复查基线与本文件清单。
- 第 2a 轮的组状态包开工前，002 的"允许与忽略"修订必须已经合并（增补 13）；派发时提醒执行者按增补 14 复查行号。
- 每轮合并后（含收口之后）由主 Agent 自己运行质量门（与 T001 相同的七条命令），不采信执行者自报的结果。第 2a、2b 轮新增的未使用代码按增补 10 处理，质量门照样要求相对基线不新增告警。

## 验证安排

做不到的场景在验收记录里如实写"未测"和原因，不以单元测试通过代替。"本机"指这台开发用的 Mac；"三台 Mac"在夜里 3:00 之后、停掉 Mousehop 才能用。

Windows 指用户提供的那台 Windows 11 电脑，它是用户的打包机：

- 只跑本机交叉编译出来的不带界面的测试程序（`cargo build -p roamkey --no-default-features --target x86_64-pc-windows-gnu`），用 dummy 后端，放在单独的测试目录里，测完删除程序、目录与防火墙规则。不在上面安装界面工具链，不动它原有的文件、环境变量和构建。
- 002 的联测已经证实，这个后台程序可以通过前后台请求当主控端（发 `BecomeHost` 等），只是看不到画布等界面。所以凡是只需要后台的场景都可以在 Windows 上做，包括让它当主控端、发 Q09–Q13 改排列、接管、移除；结果看前后台事件、日志与配置文件。需要看界面的（画布、方块菜单、识别窗口、主控端标记）记为未测。
- 需要真实键鼠或桌面的验证（真实鼠标穿越、真实碰边检测即研究记录 U1、换壁纸、系统剪贴板）放在夜里。

| 验收场景 | 白天在本机（隔离实例或截图工具） | 夜里 3:00 之后在三台 Mac 上 | 需要 Windows 电脑的 |
| --- | --- | --- | --- |
| US1 场景 1（拖到左边） | 两份实例：发 Q09 把 B 放到左格，核对 V04 与配置；dummy 脚本改从左边缘 `begin`，B 的日志收到输入；画布截图 | 在主控端画布上真实拖动，用真实鼠标从左边缘进入 B | 后台（dummy）：Windows 作主控端，发 Q09 把 B 放到左格，核对 V04、配置与 B 收到输入；或 Windows 作 B。夜里：真实鼠标从主控端左边缘进入 Windows |
| US1 场景 2（上方、下方） | 同上，换上、下两格 | 同上 | 同上，换上、下两格 |
| US1 场景 3（对调） | 排列单元测试；三份实例发 Q09 落到另一台的格子上，核对两台对调 | 真实拖动后用鼠标核对两个方向 | 后台（dummy）：Windows 作主控端发 Q09，核对 V04 两台对调 |
| US1 场景 4（虚线框） | 排列单元测试（预览与最终结果一致）；截图工具注入拖动状态出图；命中判断与坐标换算的单元测试 | 真实拖动，看虚线框与松手后的位置 | 未测：虚线框是界面，Windows 上没有界面 |
| US1 场景 5（远处空白吸附） | 排列单元测试；截图 | 真实拖到远处松手 | 后台（dummy）：Windows 作主控端发 Q09 指定远处的格子，核对后台改到最近的候选；画布上的吸附未测 |
| US1 场景 6（抽走中间、自动补位） | 排列单元测试；三份实例发 Q09，核对 V04 里 C 贴到主控端旁 | 真实拖动后用鼠标核对仍能到达每一台 | 后台（dummy）：Windows 作主控端发 Q09 抽走中间那台，核对 V04 |
| US2 场景 1（壁纸虚化图与名字） | 实例用 L05 各指定一张图，浏览广播核对 `wp`；截图工具用这些色块出图；本机真实壁纸的读取（只读） | 另外两台 Mac 的真实壁纸（HEIC、动态壁纸） | 后台：Windows 读它的真实壁纸（只读）并广播，Mac 主控端画布上看它的方块 |
| US2 场景 2（主控端标记） | 截图 | — | 未测：主控端标记要看界面 |
| US2 场景 3（换壁纸 1 分钟内更新） | 改 L05 指向的文件，记录到主控端 V04 更新的用时 | 真实 Wi-Fi 上换壁纸计时 | 白天：Windows 实例用 L05 指向测试目录里的图，换图计时。夜里：真实换壁纸计时，测完换回 |
| US2 场景 4（取不到时的渐变色） | L06 实例；壁纸路径在"桌面""文稿""下载"里时不读的单元测试；截图 | 把一台 Mac 的壁纸临时换成纯色（测完换回） | 纯色桌面路径为空时的单元测试；L06 实例；真机上不改那台电脑的桌面设置，实况记为未测 |
| US2 场景 5（文字可读） | 蒙层的单元测试（纯白为 0.82）；纯白、很花的两张图出截图 | — | — |
| US3 场景 1（A→B→C） | 三份实例加虚拟桌面：脚本从 A 右边缘进入 B、移动到 B 右边缘，核对 C 收到 `warp` 且比例一致、按键成对 | 三台 Mac 排成一排，真实鼠标走到第三台 | 后台（dummy 加虚拟桌面）：Windows 作链中的一台或作主控端 A，核对日志。夜里：Windows 作第四台接在最右，真实鼠标走到它 |
| US3 场景 2（原路返回） | 同一组实例继续向左，核对 B 的 `warp`、A 的 `capture_release` 落点比例一致 | 真实鼠标原路回到 A | 同上；夜里从 Windows 回到 A |
| US3 场景 3（几行几列、按比例） | 六份实例排成 2 行 3 列，虚拟桌面设成不同分辨率，逐条边核对比例 | 真机只有三台 Mac 加一台 Windows，排成 2×2 验证；2 行 3 列只用隔离实例，并在记录里注明 | 夜里：Windows 作 2×2 中的一台 |
| US3 场景 4（没有邻居的一侧停住） | 虚拟桌面：推到没有邻居的一侧，核对没有任何实例被进入、光标停在边内 | 真实鼠标撞没有邻居的边 | 后台（dummy 加虚拟桌面）同本机。夜里：在 Windows 上撞没有邻居的边（研究记录 U1） |
| US3 场景 5（8 台全部可见） | 八份实例（以及截图工具里 16 台、30 台的假数据）出图，核对没有"等待排列" | — | 后台：Windows 作主控端时 V04 里各台都有格子、没有"等待排列"；画布未测 |
| US3 场景 6（C 上复制、A 上粘贴） | 剪贴板分发对象的单元测试（不相邻且通过门槛的成员在其中）。实例默认隔离系统剪贴板，白天不关隔离，实况记为夜里做 | 三台 Mac 实测 | 夜里：在 Windows 上复制文字、回到 A 粘贴 |
| US4 场景 1（重启后排列一致） | 实例重启前后对比 V04 与配置文件 | 重启主控端应用；重启电脑不做（会打断用户），记为未测并说明等同于"重启后读配置" | 后台：Windows 作主控端，重启后台前后对比 V04 与配置文件 |
| US4 场景 2（离线保留位置、不进入） | 停掉一份实例：V04 显示离线、格子不变；虚拟桌面推向它时不进入；"一排三台中间离线"时直线越过到 C | 退出一台 Mac 上的应用 | 后台：停掉 Windows 上的后台，核对 Mac 主控端的 V04 |
| US4 场景 3（回来后回原位） | 重启那份实例，核对回到原格子、无需请求 | 重新打开应用 | 后台：重新启动 Windows 上的后台 |
| US4 场景 4（移除、下次"发现"前不再出现） | 三份实例：发 Q11，核对补位、被移除者回到待命且不再出现；发 Q03 后它出现为"等待你允许"、没有格子，再发 Q14 后才加回并自动落位；另测 Q15 忽略后重启 A 仍不出现 | — | 后台：Windows 作主控端发 Q11、Q03、Q14，或作被移除的一台 |
| US5 场景 1（接管后排列不变） | 三份实例：向 B 发 Q13，核对各方角色事件、排列相对位置不变、C 自动跟随、B 上 A 与 C 不出现"等待你允许"且连接 `entered` 为真；另测"当时离线的成员回来后跟随"（同样不需要允许）与"接管后新起的一台仍要允许" | 在 B 的窗口上点按钮 | 后台：Windows 作 B（向它发 Q13 接管）、作 A（被接管）或作 C（自动跟随），核对角色事件与配置 |
| US5 场景 2（新主控端的鼠标进入其他电脑） | 虚拟桌面：从 B 的边缘进入 A、C | 用 B 的真实鼠标进入 A 和 C | 后台（dummy 加虚拟桌面）：Windows 作新主控端 B，脚本从它的边缘进入 A、C。夜里：从 B 用真实鼠标进入 Windows |
| US5 场景 3（A 显示已连接到 B） | A 的 V02；被控端画面截图 | 看 A 的窗口 | 后台：Windows 作 A，核对 V02；窗口未测 |
| US6 场景 1（识别） | 向主控端实例发 Q12，核对目标实例收到 V08；本机用开发示例显示一次原生识别窗口，确认不抢焦点（研究记录 U9） | 在另外两台 Mac 上看识别窗口、核对不抢焦点 | 后台：Windows 作主控端发 Q12，Mac 上显示；Windows 作被识别的一台时没有界面，退回系统通知，而后台在 Windows 上目前只记日志，记录实际表现。Windows 上的原生识别窗口未测 |
| US7 场景 1（方向键与菜单） | `apply_step` 单元测试（含"两台时从右侧移到上方"）；发 Q10 核对 V04；菜单截图 | 在画布上用键盘真实操作 | 后台：Windows 作主控端发 Q10，核对 V04 与 V10；键盘与菜单操作未测 |

另外，夜里要把研究记录的未确认事项 U1、U2、U4–U7、U9、U10 逐条在真机上看结果并记入验收记录；U3（Linux）记为未测；U8 白天先在本机试；U11 已由读代码关闭（data-model 第 4 节）。SC-003 白天用截图工具的测量入口记下 16 台时每帧重绘的耗时，真机手感夜里补看。

## 增量：真实壁纸与毛玻璃（2026-12-22）

依据 `spec.md` 2026-12-22 的修订与 `research.md` 的 R16。宪章检查：只做被要求的事（"进入桌面"不加，T17）；取壁纸仍按系统分别写；协议只追加一个能力位和一种请求；解码与传输都不在键鼠主循环上跑；README、DOC 同步。没有新的持久数据。

### 文件清单

| 文件 | 改动 | 任务 |
| --- | --- | --- |
| `roamkey-ipc/src/picture.rs` | 新：`Picture`（G17、G18） | T091 |
| `roamkey-ipc/src/lib.rs` | 声明模块，V13 | T092 |
| `roamkey-proto/src/lib.rs` | `CAP_WALLPAPER_V1` | T093 |
| `roamkey/src/wallpaper.rs` | 一次解码产出色块与清晰图 | T094 |
| `roamkey/src/wallpaper/macos.rs` | 系统缩略图接口、旋转、sRGB、航拍判断 | T095 |
| `roamkey/src/file_transfer/wallpaper.rs` | 新：请求与回答 | T096 |
| `roamkey/src/file_transfer/mod.rs` | 接上新请求种类 | T097 |
| `roamkey/src/pictures.rs` | 新：向谁取、手里有哪些 | T098 |
| `roamkey/src/service.rs` | 接线 | T099 |
| `roamkey-ipc/src/listen.rs` | 大消息写完整，界面不读时不拖住后台（实施中查出，见 R16.5） | T118 |
| `roamkey-gtk/src/wallpaper_art.rs` | 新：裁切、缩小、模糊、蒙层 | T100 |
| `roamkey-gtk/src/device_tile.rs` | 画清晰图，悬停过渡 | T101 |
| `roamkey-gtk/src/main_window.rs` | 收 V13，给方块配图 | T102 |
| `roamkey-gtk/src/lib.rs` | V13 的分派，声明模块 | T103 |
| `roamkey-gtk/examples/ui_snapshot.rs` | 新截图 | T104 |
| `roamkey-gtk/examples/ui_selftest.rs` | 悬停与 V13 的自测 | T105 |
| `README.md` | 壁纸一节 | T106 |
| `DOC.md` | 协议与壁纸 | T107 |
| `roamkey/CHANGELOG.md` | 未发布一节 | T108 |

随改动而变、不单列：`Cargo.lock`、`roamkey/Cargo.toml`（macOS 的图像接口）、`roamkey/src/lib.rs`（模块声明）、`roamkey-gtk/src/main_window/imp.rs`（存图的字段）。

### 编排

- 界面包（T091、T092，之后 T100–T105）与后台包（T093–T099）由两个 Opus 子代理并行。界面包先交 T091、T092，后台包在 T099 才用到。
- 文档 T106–T108 由 Sonnet 在两包合并后做。
- 验证 T109–T115 由主 Agent 做，另请一个没有参与实施的子代理复核。
- 同一目录里另有会话在改 `roamkey/src/service.rs`、`roamkey/CHANGELOG.md`：改动只加不挪，提交时只带自己的部分。

### 补充：跟随浅色与深色外观（2026-12-22）

| 文件 | 改动 | 任务 |
| --- | --- | --- |
| `roamkey/src/wallpaper/macos.rs` | 读系统外观、壁纸文件里的浅深标记、用户的固定选择 | T119 |
| `roamkey/src/wallpaper.rs` | 签名带外观；KDE；测试开关 L12 | T120 |
| `scripts/dev-instance.sh` | 传 L12 | T121 |
| `DOC.md`、`README.md`、`roamkey/CHANGELOG.md` | 说明 | T125、T126 |

网络与前后台格式都不变，主控端不用改：被控端换了图，走的是已有的更新路径。

## Complexity Tracking

| 项目 | 为什么需要 | 更简单的做法为什么不行 |
| --- | --- | --- |
| 新增网络事件但不升协议标识 `ROAMKEY1` | AGENTS.md 要求"序列化变化时升版本"；本 feature 新增 5 个事件、2 个能力位，已有事件的编码一个都不变 | 升协议标识会让新旧版本完全连不上（标识不同即拒绝），违反 spec 里托管推导 T6 的共存约定（旧版本的电脑紧挨主控端时仍能进入）。项目以往新增 `DisplayLayout`、`FilePreview` 等也是追加编号加能力位，旧版本跳过不认识的编号。宪章原则三的"能力位协商"由此满足 |
| 主控端采集任务改成"抓取边界"与"当前目标"分开 | 多台串联时，抓取发生在本机与 B 之间的边上，控制的却是 C | 被控端自己转发给下一台：延迟逐跳增加，C 还得信任 B（research R08 已否决） |
| 两层版本号 `(epoch, seq)` | 换主控端后新主控端从 0 计数，旧主控端的推送不能被误认为更新 | 只用一个递增数：新主控端不知道旧主控端数到了几，会被拒绝 |
| 两条串行的收口任务 | 第 2a 轮"只做加法"仍会破坏逐个列举的 match 和字面量构造；中间轮次的未使用代码要临时放过告警 | 把这些文件分给各包：五个包会同时改 `service.rs`，文件重叠；推迟到第 3 轮：第 2a、2b 轮合并后工作区编译不过 |
