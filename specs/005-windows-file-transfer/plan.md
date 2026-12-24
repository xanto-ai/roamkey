# Implementation Plan: Windows 电脑支持文件拖拽与文件粘贴

**Branch**: `005-windows-file-transfer`（仅作 feature 标识；实际在当前分支 `fix/macos-stale-modifiers-double-click` 上开发） | **Date**: 2026-12-21 | **Spec**: `specs/005-windows-file-transfer/spec.md`

**Input**: Feature specification from `specs/005-windows-file-transfer/spec.md`（已由用户确认，2026-12-21「1 现在开发」）

**状态**：设计稿，已经过一次独立复核（2026-12-21，见末尾"复核记录"）。行号一律写成"约 N 行"，以 2026-12-21 复核时的工作区为准（提交 `5ec4077`，即 003 第 1 轮，加上当时未提交的改动）；003 后面几轮还会大改其中几个文件。本 feature 在 003 **全部轮次提交、验收记录写完之后**才开始，开工前由 T002 对照那时的代码复查本文、contracts 与 tasks。起草者列出的 13 条待确认事项（C1–C13）已由主 Agent 于 2026-12-21 全部按起草者的建议确认，见末尾"主 Agent 已确认的设计取舍"。

## Summary

让 Windows 电脑像 Mac 一样收发文件：从 Mac 拖到 Windows 的桌面或文件夹窗口、从 Windows 拖出去（作主控端或被控端、经主控端到第三台）、两个方向的复制粘贴；文件夹、大文件、两边规则不同的文件名都能原样或改名后到达；失败时有分类清楚的通知，落点不留半截文件。

做法：

- **传输不动**：TLS 文件通道、一次性标识、中转、归档流、15 秒与 50 MB 的规则全部复用 Mac 现有的实现，只把 `#[cfg(target_os = "macos")]` 放开到 macOS 与 Windows（research R01）。协议不新增事件，只让 Windows 也宣称 `CAP_FILE_DRAG_V1 | CAP_DRAG_PREVIEW_V1`（R02），界面上的"暂不支持"随之消失（FR-027）。
- **来源端（Windows）**：按着左键碰到边界时先放出一个几乎透明的"试探窗口"，让资源管理器的拖放循环把拖的内容交给它；是文件才越过边缘，越过后注入一个带标记的 Esc 撤销本机那次拖动（R03）。回放端给注入的事件打上标记，采集端据此认出"被控端带文件返回"。
- **接收端（Windows）**：落点判定、拖影、拖进程序窗口、在资源管理器中显示都放进一个声明了 DPI 感知的辅助进程（R16），与后台用管道上的行协议通信。桌面与文件夹窗口直接写文件系统：隐藏的暂存目录 + 不覆盖的 `MoveFileExW`，不出现资源管理器的对话框（R04）。
- **复制粘贴（Windows）**：剪贴板变化计数 + `arboard` 读写 `CF_HDROP`；本机 Ctrl+V 由键盘钩子拦截，来自主控端的由 `PasteFilter` 按 Ctrl 拦截（R07）。
- **名字与失败**：两个新的纯函数模块——按本机规则改写文件名并记下改名清单（R08，通知逐个列出"原名 → 新名"，放不下时"另有 N 个"）、把错误分成 FR-020 的八类并给出通知文字（R09）；符号链接按 spec 边界情形原文：拖拽含链接整次不传输并说明原因，Mac 之间的粘贴不变，粘贴且有一端是 Windows 时由 Windows 那一端跳过并通知数量（D15）；文件流加 30 秒空闲超时。Windows 的通知经界面进程的通知区域图标弹出（R11）。
- **可验证性**：三个只在显式设置时起作用的测试接缝（L09 固定落点目录、L10 假剪贴板、L11 里程碑日志）和三条 dummy 指令，让无桌面的 Windows 电脑也能把传输、改名、发布、失败与粘贴逻辑端到端跑一遍（R17、R18）。

决定与理由见 `research.md`，字段与状态见 `data-model.md`，接口见 `contracts/interfaces.md`，验证步骤见 `quickstart.md`。

## Technical Context

**Language/Version**: Rust 1.95.0（`rust-toolchain.toml` 固定）

**Primary Dependencies**: tokio、rustls / tokio-rustls、webrtc-dtls、`arboard` 3.6.1（经 `clipboard-win` 5.4.1）、`windows` 0.61.3。不引入新包（research R15）：

- `roamkey`：新增直接依赖 `icu_normalizer = "2"`（锁文件已有 2.2.0，许可证 `Unicode-3.0`，在 `deny.toml` 允许名单里）；`tempfile` 由 macOS 专属改为 macOS 与 Windows 共用；Windows 上的 `windows` 加特性（见 R15 的表）。
- `input-capture`：Windows 上的 `windows` 加 `Win32_System_Ole`、`Win32_System_Com`、`Win32_System_SystemServices`、`Win32_UI_Shell`、`Win32_System_DataExchange`、`Win32_System_Memory`。
- `input-emulation`、`roamkey-gtk`：依赖不变。
- 本机没有装 `cargo-deny`：改依赖的任务（T006、T015、T023）由执行者对照 `Cargo.lock` 的差异，逐个到 cargo 缓存里查新增或新引用的包的 `license`，与 `deny.toml` 人工核对，写进交接说明。`clipboard-win` 的 `BSL-1.0` 不在允许名单里，是既有问题：只记进验收记录，本 feature 不改 `deny.toml`（主 Agent 已确认 C12）。

**Storage**: 不新增配置键。磁盘上新增 Windows 的 `%LOCALAPPDATA%\RoamKey\Cache\{drops,received}` 与 `pending-cleanup.txt`（data-model E08）。

**Testing**: `cargo test --workspace`（测试写在源文件内）；同一批测试交叉编译到 `x86_64-pc-windows-gnu` 后在 Windows 电脑上经 SSH 运行（A、B 两层）；本机与 Windows 上的隔离实例（`scripts/dev-instance.sh`，dummy 后端 + L09–L11）端到端（C 层）；需要桌面会话的（D 层）按 `quickstart.md` 第 5 节等用户安排。

**Target Platform**: Windows 10 1809 及以上、Windows 11（必须）；macOS 保持现有行为（FR-026）；Linux 不在范围（spec 假设）。

**Project Type**: 桌面应用（后台进程加 GTK 界面进程）加命令行；Windows 上新增同一可执行文件的辅助进程模式。

**Performance Goals**: 1 GB 用时不超过两台 Mac 之间的 1.5 倍（SC-004）——文件夹落点直接写在目标卷上、只改名不复制，与 Mac 相同；小于 10 MB 的粘贴 3 秒内出现（SC-002）。

**Constraints**:

- 不要求管理员身份、不产生新的系统提示（FR-006）。已知例外：Windows 安全中心的"受控文件夹访问"开启时，系统会拦截写入并提示（research R04，已知限制）。
- 只对能在 macOS 上编译检查到的代码负责：本机编译 macOS，交叉检查 Windows（三种 Windows 编译检查，命令见 `quickstart.md` 第 1 节）；Linux 不改。
- **依赖 003 的代码形态**：下列文件 003 已经改过或还要大改，本 feature 也要改：`input-capture/src/windows/event_thread.rs`、`input-capture/src/windows.rs`、`input-capture/src/windows/display_util.rs`（003 T028–T030：只报告的边界、`Begin` 带比例、`set_report_only`）；`input-capture/src/lib.rs`、`roamkey-proto/src/lib.rs`（003 第 1 轮已改，行号已变）；`input-capture/src/dummy.rs`（003 的虚拟桌面，正在改）；`roamkey/src/capture.rs`、`emulation.rs`、`service.rs`（003 T013 等：换目标的状态表、`ExitEdges`、`EdgeReport`）。本文、contracts、tasks 里的行号与结构按 2026-12-21 的工作区写，**003 全部提交之后、第 1 轮开工之前，由 T002 逐处复查行号与接口，改好开工说明再动手**。
- **005 依赖 003 的能力**：一是"带着主控端发起的文件拖拽换目标"（003 data-model 3.2 前提 4、003 T013、003 研究记录 U5）——003 只在 macOS 上实现这一条（003 T013 原文"macOS 上带着主控端发起的文件拖拽换目标"），Windows 当主控端时要由本 feature 的 T036 把它放开到 Windows，并让 003 的 `ExitContext.buttons` 在 Windows 上也能认出"主控端发起的文件拖拽"（经 `file_drag::carrying()`）；若 003 没做成，FR-007 的拖拽部分同样不成立，如实记录。二是 003 已让不相邻的成员进入剪贴板分发对象（003 研究记录 R09），FR-007 的粘贴部分依赖它。三是 003 的只报告边界：Windows 采集线程的越界判断由 003 改过，本 feature 的试探窗口要接在 003 之后的越界判断上。
- **Windows 验证用的是一台 Jenkins 打包机**（研究记录 Q16）：只经 SSH 跑本机交叉编译好的、不带界面的程序；不在上面构建，不干扰上面的构建；不往共用目录写东西，不改它的环境变量（用户级、系统级都不改）与注册表；改动只限一个单独的测试目录和一条只针对测试程序的临时防火墙规则，测完删除并核对；不在上面跑会碰真实剪贴板的测试（C6），也不在上面启动辅助进程或任何会建窗口的程序。凡是需要能看到桌面的 Windows 才能验证的场景（真实拖拽、资源管理器、剪贴板、通知、拖影），在打包机上一律记为"未测"并写明原因"打包机只能经 SSH 跑不带界面的程序"，除非用户另外提供一台可以操作桌面的 Windows。不以单元测试代替验收。
- 白天不得停掉或干扰用户正在使用的 Mousehop；需要停掉它的实测放在夜里 3:00 之后（或用户另行同意的时段）。

**Scale/Scope**: 42 个作者文件（新增 12、修改 30）；31 条验收场景；85 条任务（复核后加了 T084、T085）

## Constitution Check

*依据 `.specify/memory/constitution.md` v1.0.0（由 `AGENTS.md` 整理）。*

| 原则 | 设计前 | 设计后 | 说明 |
| --- | --- | --- | --- |
| 一、只做被要求的事 | 通过 | 通过 | 不做进度条（Q20）、Linux（C33）、两台 Windows 之间的实测、Mac 上含 `\` 的名字问题（列为后续）、被控端之间的拖拽（003 已知限制）。新增的测试接缝只为验证，只在显式设置时起作用。Mac 接收端的通知文字与 50 MB 拖拽通知是满足 FR-017、FR-020（Windows → Mac 方向）所必需（主 Agent 已确认 C3，托管推导 D5、D10） |
| 二、不同系统分别对待 | 通过 | 通过 | 来源端识别、撤销、落点判定、写入、投递、剪贴板、粘贴键、通知、文件名规则都按系统分别写清（R03–R08、R11）。Windows 上需要桌面的场景记为未测并写明原因；Linux 全部不在范围 |
| 三、数据通路不绕行 | 通过 | 通过 | 键鼠仍是采集 → 连接 → 回放；文件仍走现有 TLS 通道。共用常量（`WINDOWS_EMULATION_TAG`）放在 `input-event`。**不改序列化格式**，只让 Windows 宣称已有的能力位，无需升版本（contracts 1.1）。采集端与回放端的按键记录不变；被吞掉的左键抬起与粘贴键按 macOS 现有规则成对处理 |
| 四、条件编译收紧 | 通过 | 通过 | 平台代码都在模块级 `cfg`：`file_drag/macos.rs`、`windows/drop_probe.rs`、`windows/paste.rs`、`drag/macos.rs`、`drag/windows.rs`、`win_helper/`。接线处的 `cfg` 只是把现有的 `target_os = "macos"` 放宽为 `any(target_os = "macos", windows)`，不新增空实现（唯一的例外是第 1 轮 `file_drag` 在 Windows 上的临时实现，带 `005-R3`，第 2 轮 T019 换掉，T043 核对已无残留）。不新增后端，所以不加功能开关；辅助进程的选用写进日志 |
| 五、异步不阻塞 | 通过 | 通过 | 发布、清理重试、改名都在 `spawn_blocking`；辅助进程用 `tokio::process` 与异步管道；低级钩子过程里只读写状态、投递线程消息 |
| 六、Rust 惯用写法 | 通过 | 通过 | 失败用 `io::Error` 加自定义负载与 `FailureKind` 分类；新模块的纯函数都有单元测试 |
| 七、文档与代码同步 | 通过 | 通过 | `README.md`、`DOC.md` 各一条任务（T079、T080）：Windows 支持范围、已知限制、协议与测试接缝 |
| 质量门：意外断开时释放按键 | 通过 | 通过 | 不改 `terminate()`；吞掉的抬起、拦下的粘贴键都有成对处理的单元测试；被控端带文件返回时，回放端在离开时照旧释放按着的键 |

没有需要说明理由的违反项（协议的处理见 Complexity Tracking）。

## Project Structure

### Documentation (this feature)

```text
specs/005-windows-file-transfer/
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
└── acceptance/            # 样本与日志（实施后生成）
```

### Source Code (repository root)

本范围的全部作者文件，逐个列出。"新"为新增，"改"为修改。

```text
roamkey-proto/src/
└── lib.rs                               改  Windows 也写入 CAP_FILE_DRAG_V1 | CAP_DRAG_PREVIEW_V1；测试

input-event/src/
└── lib.rs                               改  WINDOWS_EMULATION_TAG 常量（T003）

input-capture/
├── Cargo.toml                           改  Windows 的 windows 特性
└── src/
    ├── lib.rs                           改  file_drag 在文件传输平台编译；Begin.returning_files、FileDrop 放宽 cfg（T011）；Windows 剪贴板文件函数的公开出口（T019）
    ├── file_drag.rs                     改  与系统无关的按压状态机；carrying()；测试替身；第 1 轮给 Windows 一个临时的"不是文件"实现
    ├── file_drag/macos.rs               新  读拖拽粘贴板、发取消 Esc、CANCEL_TAG（从 file_drag.rs 原样搬来，file_drag.rs 再导出 CANCEL_TAG）
    ├── dummy.rs                         改  dragfiles、dragtext、drop 指令；Begin 字段放宽 cfg；drag_blocked 写 L11
    ├── clipboard.rs                     改  Windows 读文件列表与变化计数；L10 假剪贴板
    ├── windows.rs                       改  声明 drop_probe、paste；实现 file_drag 的平台接口
    ├── windows/event_thread.rs          改  第 1 轮只给 Begin 补 returning_files: None（T011）；第 2 轮：OleInitialize；左键与按压状态；试探与越界；撤销；吞抬起发 FileDrop；Esc；本机 Ctrl+V（T018）
    ├── windows/drop_probe.rs            新  试探窗口与 IDropTarget；CF_HDROP → Selection
    └── windows/paste.rs                 新  注入 Esc、重放 Ctrl+V、写 CF_HDROP；两个标记常量

input-emulation/src/
├── windows.rs                           改  dwExtraInfo 写 WINDOWS_EMULATION_TAG
└── clipboard.rs                         改  L10 假剪贴板（文字）

roamkey/
├── Cargo.toml                           改  icu_normalizer；tempfile 改为 macOS 与 Windows；Windows 的 windows 特性
└── src/
    ├── main.rs                          改  --roamkey-native-drop 分派放宽到 Windows
    ├── lib.rs                           改  native_drop 导出放宽到 Windows
    ├── notify.rs                        改  Windows 经界面弹出；L11 记录；peer_unsupported_message 放宽
    ├── service.rs                       改  cfg 放宽；Windows 的写剪贴板与重放；通知通道；对端名字
    ├── capture.rs                       改  cfg 放宽（拖影、FileReturn、deliver_drop、FileDrop、cancel）
    ├── emulation.rs                     改  cfg 放宽（FileHover/FileDrop/FilePreview、拖影）
    └── file_transfer/
        ├── mod.rs                       改  cfg 放宽；Windows 的缓存目录；空闲超时；Notices；来源端失败通知；50 MB 文案
        ├── archive.rs                   改  收端按本机规则改名并记清单；路径长度；拖拽进度；拖拽含链接报 `ContainsLink`；Windows 上粘贴打包与解包跳过链接并计数（D15）
        ├── paste_filter.rs              改  粘贴修饰键按系统（Meta / Ctrl）
        ├── names.rs                     新  文件名改写（纯函数）
        ├── failure.rs                   新  失败分类与通知文字（纯函数）
        ├── helper_proto.rs              新  后台与辅助进程的行协议、投递决策（纯函数）
        ├── drag.rs                      改  只留与系统无关的核心（T028）；第 3 轮删掉过渡用的旧 receive_drop（T034）
        ├── drag/macos.rs                新  落点判定、发布、拖影、拖入应用（从 drag.rs 原样搬来）
        ├── drag/windows.rs              新  辅助进程客户端、MoveFileExW 发布、隐藏与清理
        ├── win_helper/mod.rs            新  辅助进程入口、DPI 感知、会话循环
        ├── win_helper/overlay.rs        新  拖影窗口
        ├── win_helper/target.rs         新  落点判定（桌面、资源管理器、任务栏、程序窗口、锁屏）
        └── win_helper/deliver.rs        新  新操作计数、DoDragDrop 投递、在资源管理器中显示

roamkey-ipc/src/
└── lib.rs                               改  V11 FrontendEvent::DesktopNotice

roamkey-gtk/src/
├── lib.rs                               改  分发 V11
└── windows_tray.rs                      改  通知区域气泡

roamkey-gtk/resources/
├── client_row.ui                        改  "接收文件"开关的说明里加"拖进程序窗口为实验性功能"（FR-022；主 Agent 已确认 C10，托管推导 D13）
└── key_row.ui                           改  同上

scripts/
└── dev-instance.sh                      改  传 L09–L11；L10 时改查另一条隔离日志

README.md                                改  Windows 的文件拖拽与粘贴、已知限制
DOC.md                                   改  Windows 的实现说明、协议共存、测试接缝 L09–L11、dummy 指令
```

**Structure Decision**: 沿用现有工作区结构，不新增包。与系统无关的新逻辑（改名、失败分类、行协议、按压状态机）都写成所有系统都编译的纯函数，在本机充分测试，再交叉编译到 Windows 上复跑。Windows 的界面操作集中在辅助进程（`win_helper/`），后台只做传输与文件系统操作。`input-capture/src/macos.rs` 预计不用改：`file_drag` 的公开函数名不变，`file_drag::CANCEL_TAG`（`macos.rs` 约 1119 行在用）由 `file_drag.rs` 从 `file_drag/macos.rs` 再导出；若 T009、T010 调整了签名，由执行者顺带改调用处并写明。文件开关的说明文字在 `resources/*.ui` 里，是英文、没有翻译条目（`resources/i18n/*.ftl` 目前只有 002 的首屏文字），所以 T042 不加翻译，中文翻译归 004。`Cargo.lock` 随 T006、T023 变化（只是依赖列表多几项，不新增包）。

## 实施编排

写代码按难度交给子代理（用户 2026-12-21 要求：难的给 Opus，简单的给 Sonnet）。主 Agent 负责文档、审查、集成、验收和提交，不修改业务代码（T003 的空文件与模块声明除外，与 003 的 T006 同样做法）。

| 轮次 | 工作包 | 文件 | 执行者 | 任务 |
| --- | --- | --- | --- | --- |
| 0 | 003 提交后的基线、复查、骨架 | 本目录文档；`roamkey/src/file_transfer/mod.rs`（只加模块声明）、四个空文件；`input-event/src/lib.rs`（一个常量） | 主 Agent | T001–T003 |
| 1 | 文件名改写与归档接入 | `roamkey/src/file_transfer/names.rs`、`archive.rs`、`roamkey/Cargo.toml` | Opus | T004–T006 |
| 1 | 失败分类与通知文字 | `roamkey/src/file_transfer/failure.rs` | Sonnet | T007 |
| 1 | 辅助进程行协议 | `roamkey/src/file_transfer/helper_proto.rs` | Sonnet | T008 |
| 1 | 按压状态机拆分与 dummy 指令 | `input-capture/src/file_drag.rs`、`file_drag/macos.rs`（新）、`lib.rs`、`dummy.rs`；`windows/event_thread.rs` 只改构造 `Begin` 的一处 | Opus | T009–T012 |
| 1 | 粘贴修饰键 | `roamkey/src/file_transfer/paste_filter.rs` | Sonnet | T013 |
| 1 | 通知出口与 L11 | `roamkey/src/notify.rs` | Sonnet | T014 |
| 2 | Windows 采集：试探、撤销、松手、Esc、Ctrl+V | `input-capture/Cargo.toml`、`windows/drop_probe.rs`（新）、`windows/paste.rs`（新）、`windows/event_thread.rs`、`windows.rs`；`input-capture/src/lib.rs` 只加一处公开出口 | Opus | T015–T019 |
| 2 | 回放标记 | `input-emulation/src/windows.rs` | Sonnet | T020 |
| 2 | 剪贴板（Windows 文件列表、L10） | `input-capture/src/clipboard.rs`、`input-emulation/src/clipboard.rs` | Sonnet | T021、T022 |
| 2 | Windows 辅助进程 | `roamkey/Cargo.toml`、`win_helper/mod.rs`、`overlay.rs`、`target.rs`、`deliver.rs` | Opus | T023–T027 |
| 2 | 拖拽核心拆分与 Windows 客户端 | `roamkey/src/file_transfer/drag.rs`、`drag/macos.rs`（新）、`drag/windows.rs`（新）；`file_transfer/mod.rs` 只改 `mod drag` 与 `REQ_DRAG_FETCH_V1` 相关的 `cfg` 五处（约 25、61、319、341、926 行） | Opus | T028–T030 |
| 2 | 通知气泡 | `roamkey-ipc/src/lib.rs`、`roamkey-gtk/src/windows_tray.rs`、`roamkey-gtk/src/lib.rs` | Sonnet | T031–T033 |
| 3 | 传输层与服务层接线 | `roamkey/src/file_transfer/mod.rs`、`roamkey/src/service.rs`；`roamkey/src/file_transfer/drag.rs` 只删旧 `receive_drop`、把过渡函数改回原名 | Opus | T034、T035 |
| 3 | 采集任务与回放任务接线 | `roamkey/src/capture.rs`、`roamkey/src/emulation.rs` | Opus | T036、T037 |
| 3 | 能力位与辅助进程入口 | `roamkey-proto/src/lib.rs`、`roamkey/src/main.rs`、`roamkey/src/lib.rs` | Sonnet | T038–T040 |
| 3 | 实例脚本与"实验性"标注 | `scripts/dev-instance.sh`、`roamkey-gtk/resources/client_row.ui`、`roamkey-gtk/resources/key_row.ui` | Sonnet | T041、T042 |
| 3 收口（串行，第 3 轮各包合并之后） | 删除 `005-R3` 的 `allow` | 带 `005-R3` 标记的文件 | Sonnet | T043 |
| 4 | 文档 | `README.md`、`DOC.md` | Sonnet | T079、T080 |
| 4 | 只读复核 | 全部改动与验收记录 | Opus（未参与实施） | T082 |

**编排说明**：

1. **同一轮内文件互不重叠**（2026-12-21 复核时逐轮核对过）。跨轮重叠的文件：`roamkey/Cargo.toml`（第 1 轮 T006、第 2 轮 T023）；`roamkey/src/file_transfer/mod.rs`（第 0 轮 T003 只加声明、第 2 轮 T028 只改五处 `cfg`、第 3 轮 T034 正式改）；`roamkey/src/file_transfer/drag.rs`（第 2 轮 T028、第 3 轮 T034 只删过渡函数）；`input-capture/src/windows/event_thread.rs`（第 1 轮 T011 只补一个字段、第 2 轮 T018）；`input-capture/src/lib.rs`（第 1 轮 T011、第 2 轮 T019 只加公开出口）；`roamkey-gtk/src/lib.rs`（第 2 轮 T033）与 `roamkey-gtk/resources` 的两个 `.ui`（第 3 轮 T042）不是同一文件。
2. **第 1 轮为什么能并行**：新模块由 T003 先建空文件并声明（`#[allow(dead_code)] // 005-R3`），各包互不等待。T005 依赖 T004 的接口，二者同一执行者依次做。**第 1 轮结束时三种 Windows 编译检查也必须通过**：T011 把 `Begin.returning_files` 放宽到 Windows 后，`event_thread.rs` 约 454 行构造 `Begin` 的地方缺这个字段会编译不过，所以 T011 同时在那里补 `returning_files: None`；`file_drag` 在 Windows 上先用一个"永远不是文件"的临时实现（带 `005-R3`），第 2 轮 T019 换成真实现。
3. **第 2 轮的接口依赖**：`drag/windows.rs`（T030）只通过 `helper_proto`（第 1 轮已完成）与辅助进程打交道，不直接调用 `win_helper` 的函数，所以 T028–T030 与 T023–T027 可以并行；唯一的直接引用是 `drag/windows.rs` 的 `native_drop()` 调 `win_helper::main()`，签名在 contracts 4.7 定死，T024 开工时先写出这个空函数。
4. **`receive_drop` 的签名**：现有的 `receive_drop` 在 `drag.rs`（约 56 行），`service.rs` 有两处调用（约 1641、2036 行）。第 2 轮 T028 不改它的签名（以免 `service.rs` 编译不过），另加过渡用的 `receive_drop_named(…, peer_name)`；第 3 轮由同一执行者做 T034、T035：T034 在 `drag.rs` 删掉旧函数并把 `receive_drop_named` 改回 `receive_drop`（contracts 4.4 的最终签名），T035 同时改两处调用。
5. **能力位放在最后**：T038 在第 3 轮，Windows 在接收与发送都接好之前不对外宣称支持。`file_transfer/mod.rs` 里的测试 `file_transfer_support_follows_the_drag_capability`（约 1244 行）随 T034 改为 `cfg!(any(target_os = "macos", windows))`，与 T038 同一轮合并后才一致；第 3 轮中途单独跑这条测试会失败，属预期。
6. **003 的影响**：第 1 轮的 `input-capture/src/lib.rs`、`dummy.rs`，第 2 轮的 `windows/event_thread.rs`、`windows.rs`（T011、T012、T018、T019），第 3 轮的 `capture.rs`、`emulation.rs`、`service.rs`、`roamkey-proto/src/lib.rs` 都是 003 改过的文件。T002 要把 003 交付后这几处的实际结构（只报告的边界与它在 Windows 事件线程里的位置、换目标状态表里"按着鼠标键"的判断与 `HeldButtons`、003 在 macOS 上做的"带着文件换目标"在 `capture.rs` 里的位置与 `cfg`、`CaptureEvent::EdgeReport`、`EmulationRequest::Release` 的新字段）写进本文与 tasks，作为这几个包的开工说明。复查没做完不开第 1 轮。
7. **每轮的规则**：每轮合并后（含收口）由主 Agent 自己运行质量门（与 T001 相同的命令，含三种 Windows 编译检查与 Windows 上的 A、B 层测试），不采信执行者自报的结果；中间轮次新增的未使用代码按 `005-R3` 约定临时放过告警。

## 验证安排

做不到的场景在验收记录里如实写"未测"和原因，不以单元测试通过代替。"本机"指开发用的 Mac；"三台 Mac"需停掉 Mousehop，按用户安排的时段；"Windows"指用户提供的那台 Windows 11 打包机，只经 SSH 跑交叉编译出来的不带界面的后台与测试程序（注意事项见 Technical Context 的约束、`quickstart.md` 第 4 节；沿用 003 quickstart 第 6 节里"白天可以做的"那部分做法与研究记录 Q16 的约定：预置 `launch_at_login = false`、单独的测试目录、一条临时防火墙规则、收尾核对四项）。003 quickstart 第 6 节"夜里做的（真实键鼠或桌面）"不适用于本 feature：本 feature 不在打包机上做任何需要桌面的验证。

层次定义见 research R18：A 纯函数；B Windows 系统调用、无界面；C 隔离实例端到端；D 需要能看到桌面的 Windows。**D 层在打包机上做不了**：下表"需要桌面会话"一列里涉及 Windows 的内容，在用户另外提供可以操作桌面的 Windows 之前，一律记"未测"，原因写"打包机只能经 SSH 跑不带界面的程序"；只涉及 Mac 的部分（例如 Mac 上看通知、SC-007）按三台 Mac 的时段做。

| 验收场景 | 本机（A、C） | Windows 无桌面（A、B、C） | 需要桌面会话（D；Windows 部分在打包机上未测） |
| --- | --- | --- | --- |
| US1-1 桌面松手 | 两份实例：A `dragfiles` → B（L09 指向桌面以外的测试目录），内容一致、来源仍在 | Mac 实例 → Windows 实例（L09），内容一致；L11 无 `failed` | 真实拖到 Windows 桌面；看有没有系统提示 |
| US1-2 文件夹窗口 | 同上 | 同上，L09 指向另一目录 | 真实资源管理器窗口 |
| US1-3 拖影与数量 | 发送端 L11 里 `FilePreview` 已发；接收端 L11 `preview_shown{count}` | 同上（打包机上不启动拖影子进程；L09 下只核对后台记下的 `preview_shown`） | 看光标旁的图标、名称、数量 |
| US1-4 Esc 取消 | 脚本在 `drop` 前发 `key 1`：接收端无 `drop_target`、目录为空 | 同上 | 真实按 Esc |
| US1-5 同名带序号 | L09 目录预置同名文件 | 同上（NTFS，`MoveFileExW`） | — |
| US2-1 Windows 主控端拖到 Mac | — | Windows 实例 `dragfiles` 拖到 Mac 实例（L09） | 真实从资源管理器拖出 |
| US2-2 Mac 主控端、从 W 拖回 | 两份实例：被控端 `dragfiles`+`begin` 带文件返回 | Windows 作被控端、Mac 实例作主控端 | 用 Mac 鼠标在 W 上拖起 |
| US2-3 W 经 A 到 B | 三份实例（中转） | Windows 作 W，本机两份实例作 A、B | 真机三台 |
| US2-4 W 上不被移动或复制 | 核对来源目录不变 | 同上（NTFS） | 真实资源管理器里核对 |
| US2-5 拖的不是文件 | `dragtext`：L11 `drag_blocked`，对端没有 `Enter` | 同上 | 真实拖文字、拖窗口 |
| US3-1 Mac 复制 → W Ctrl+V | 两份实例 + L10 | Mac 实例复制（L10 `files`）→ Windows 实例，脚本发 Ctrl+V | 真实剪贴板与资源管理器 |
| US3-2 W 复制 → Mac ⌘V | 两份实例 + L10 | 反向 | 真机 |
| US3-3 多文件与文件夹 | L10 多行 | 同上 | 真机 |
| US3-4 超过 15 秒 | 限速或大文件：L11 有 `notice:paste_ready`、无 `paste_replayed`；第二次 Ctrl+V 不再下载 | 同上 | 真机看通知 |
| US3-5 复制文字后粘贴 | L10 先 `files` 后 `text`：不下载 | 同上 | 真机 |
| US3-6 ⌘V 与"Command 当作 Ctrl" | `PasteFilter` 单元测试；实例脚本发 Ctrl+V（已映射） | 同上 | 真机 |
| US4-1 三层、中文、空格 | 实例，逐文件比对 | 同上（NTFS） | — |
| US4-2 20 个文件 | 实例 | 同上 | — |
| US4-3 1 GB | 实例（本机回环） | Mac 实例 → Windows 实例，真实网络，记用时 | — |
| US4-4 名字含 `:` `?` | `names` 单元测试；实例 → L11 `renamed` | Mac 实例 → Windows 实例，NTFS 上核对新名字与通知类别 | 看通知 |
| US4-5 空文件夹 | 实例 | 同上 | — |
| US5-1 超过 50 MB 通知 | L11 `receiving` | 同上 | 看通知 |
| US5-2 断网 | 传输中停掉来源实例；空闲超时单元测试 | 停掉本机的来源实例；不动打包机的网络 | 真机拔网线（Windows 一侧未测） |
| US5-3 空间不足 | 错误码映射单元测试 | B 层：原始错误码 112、39 的映射；不在打包机上造小配额卷或写满磁盘（会改系统设置或影响构建） | 真实写满磁盘（Windows 一侧未测） |
| US5-4 任务栏松手 | `classify_class` 单元测试 | A 层同上；打包机上不启动辅助进程，"无桌面时回到放不了"这条退化路径记未测 | 真实在任务栏松手 |
| US5-5 没有写入权限 | 只读目录作 L09 | NTFS 拒绝写入的目录作 L09 | — |
| US6-1 网页上传区 | `decide_delivery` 单元测试 | 同上 | 全部 |
| US6-2 系统自带程序 | 同上 | 同上 | 全部 |
| US6-3 程序没有接收 | 同上 | 同上 | 全部 |
| US6-4 有新操作 | 同上 | 同上 | 全部 |
| US6-5 程序权限更高 | 同上 | B 层：查询普通进程的令牌 | 全部 |

另外：SC-007（`DOC.md` 的 Mac 三机复测）在三台 Mac 上做，守住 FR-026；研究记录的未核实事项 U1–U14 中能在打包机 B 层确认的（U5、U9 的一半、U12）白天做；U11 涉及剪贴板接口，按 C6 不在打包机上做；其余需要能看到桌面的 Windows，记未测。

成功标准里 SC-001（40 次真实拖拽）、SC-002（20 次真实粘贴与 3 秒）、SC-005 的"磁盘写满"、SC-006（用户要打开的开关与管理员操作）凡涉及 Windows 桌面的部分，在打包机上做不了，记未测；SC-004 只能拿"Mac 实例 → Windows 实例"的用时作参考，不能当作达标结论。

## 风险

| 风险 | 影响 | 应对 |
| --- | --- | --- |
| **Windows 来源端的识别与撤销**（U1–U4）：试探窗口能否在光标被夹住时收到 `DragEnter`、注入的 Esc 能否撤销、吞掉抬起的副作用 | US2 全部不成立 | 设计里留了退路（提前放出试探窗口、调整不透明度、补发抬起）；这部分只能在能看到桌面的 Windows 上验证，打包机做不了；拿不到时 US2 的系统部分记为未测 |
| **试探窗口的线程**（复核补充，主 Agent 2026-12-21 已决定）：若试探窗口与低级钩子在同一线程，`DragEnter` 里跨进程取 `CF_HDROP` 时 COM 的模态循环会继续派发消息，钩子过程可能重入、线程局部 `RefCell` 借用冲突而 panic，`DragEnter` 慢了还会让钩子超时被系统摘掉（`event_thread.rs` 约 278–293 行的看门狗） | Windows 采集整个失灵，键鼠卡顿 | **开工前就按"试探窗口放在单独的线程"设计**：`drop_probe.rs` 自带一个 STA 线程（`OleInitialize`、试探窗口、`IDropTarget`、自己的消息循环）；钩子线程不调用 OLE；两边只经线程消息（`PostThreadMessageW`）与原子量 / 带锁的小单元交换状态；`DragEnter` 不借用钩子线程的任何线程局部状态（contracts 2.3、data-model I9、I9a） |
| **注入 Esc 的位置**（复核补充）：`file_drag::crossed()` 在 macOS 上是在事件监听回调里直接发 Esc；Windows 上 `crossed()` 在鼠标钩子过程里被调用，若在钩子过程里直接 `SendInput`，违反 data-model I9（钩子过程里只读写状态、投递线程消息） | 钩子变慢、被系统摘掉 | Windows 的撤销改为向采集线程投递一条消息，由消息循环调用 `inject_cancel_escape()`（contracts 2.1、2.3） |
| **接收端与界面打交道的部分无法实测**：资源管理器标签页、DPI、`DoDragDrop` 投递、通知气泡（U6、U8、U10、U14） | US1-1/2/3、US5-4、US6 全部，以及所有"看通知"的部分 | 决策逻辑写成纯函数充分测试；L09/L11 让传输与发布在无桌面时跑通；其余如实记未测 |
| **003 的改动与本 feature 交叠**：`event_thread.rs`、`capture.rs`、`emulation.rs`、`service.rs` 由 003 大改；"带着文件换目标"可能没做成 | 行号与结构失效；FR-007 的拖拽部分不成立 | T002 在 003 提交后逐处复查并改写开工说明；FR-007 的结论在验收记录里如实写 |
| 大面积放开 `cfg` 让 Mac 行为意外变化 | 违反 FR-026 | 只放宽、不改逻辑；macOS 的平台代码原样搬家；Mac 的现有测试全部保留；SC-007 三机复测 |
| 受控文件夹访问、杀毒软件占用 | 写桌面被拦并提示；暂存目录删不掉 | 已知限制写进 README；删除重试与待清理清单 |
| 通知依赖界面进程 | 只开后台时看不到通知 | 托管推导 D6，写进 README |
| 30 秒空闲超时误判（D11） | 来源是"只在云端"的占位文件、系统先下载 30 秒以上才交出第一块数据时，被判为连接中断；Mac 之间同样受影响 | 写进 README 的已知限制；验收时如实记录；若实测常见，再考虑只在接收端尚未收到第一个字节时放宽 |
| 资源管理器默认打开"主文件夹"（D9） | Windows 11 新开的资源管理器窗口默认是"主文件夹"，松在这里会按"这里放不了"处理，用户可能常常碰到 | 通知文字说明文件在接收文件夹；README 写明；是否值得为此特殊处理留给用户确认 |

## Complexity Tracking

| 项目 | 为什么需要 | 更简单的做法为什么不行 |
| --- | --- | --- |
| 不升协议版本 | AGENTS.md 要求"序列化变化时升版本"；本 feature 不改任何编码，只让 Windows 宣称已有的能力位 | 升协议标识会让新旧版本完全连不上；没有序列化变化，不需要 |
| 辅助进程 | Windows 的界面操作要 DPI 感知、STA 与消息循环，且可能被目标程序卡住 | 放在后台进程里要么整个后台改 DPI 感知（影响 003 以前的坐标代码），要么卡住时拖住后台（research R16） |
| 试探窗口 | Windows 没有"当前拖拽内容"的查询接口 | 其他做法拿不到正在拖的内容，或会误判（research R03） |
| 测试接缝 L09–L11 | Windows 电脑没有桌面会话，本机白天不能碰剪贴板 | 不加的话，Windows 上几乎所有场景都只能停留在编译检查 |

## 主 Agent 已确认的设计取舍

起草者列出的 13 条，主 Agent 于 2026-12-21 逐条看过，**全部按起草者的建议确认**。这是主 Agent 的确认，不是用户答复；其中会改变用户感知的，已作为托管推导写进 `spec.md` 的 D 段（标明"用户没有看过，可以修改"）。

| 编号 | 问题 | 确认结果与理由 | 状态 | 对应托管推导 |
| --- | --- | --- | --- | --- |
| C1 | 拖进程序窗口时，文件到齐前光标离开松手点怎么办 | 不投递，文件留在接收文件夹并显示（与 Mac 不同）。挪回真实光标会和用户的移动打架；误投到网页非上传区会让浏览器打开文件、离开当前页面 | 主 Agent 已确认（2026-12-21） | D1 |
| C2 | Windows 上不允许的字符换成什么 | 换成 `_`：可预期、不引入看起来相同的混淆字符 | 主 Agent 已确认（2026-12-21） | D3 |
| C3 | Mac 接收端的通知 | Mac 接收端也用统一的失败通知文字，并加"拖拽收满 50 MB"的通知；否则 Windows → Mac 方向不满足 FR-017、FR-020；行为不变，只是多一条或换一种说法 | 主 Agent 已确认（2026-12-21） | D5、D10 |
| C4 | Windows 的通知走哪里 | 走界面进程的通知区域图标气泡，不用 Toast（只开后台时看不到）：不写注册表、不需要快捷方式、不新增系统提示 | 主 Agent 已确认（2026-12-21） | D6 |
| C5 | 测试接缝 L09–L11 与三条 dummy 指令进不进产品代码 | 进：与 L01–L08 同样只在显式设置时起作用；没有它们 Windows 上几乎无法验证 | 主 Agent 已确认（2026-12-21） | —（用户感知不到） |
| C6 | 能否在 Windows 打包机上经 SSH 跑会碰剪贴板的测试 | 不跑：打包机上不做任何可能影响别人的操作；剪贴板相关的用 L10 覆盖逻辑，真实剪贴板记未测 | 主 Agent 已确认（2026-12-21） | —（验证安排） |
| C7 | 文件流空闲超时 | 30 秒没数据判为连接中断，Mac 之间同样生效：否则断网要等 1 小时才失败。**会改变 Mac 与 Mac 之间已有的行为** | 主 Agent 已确认（2026-12-21） | D11 |
| C8 | `roamkey` 直接依赖锁文件里已有的 `icu_normalizer` | 采纳：不新增包，可在本机测试 | 主 Agent 已确认（2026-12-21） | —（用户感知不到） |
| C9 | Mac 接收端名字含 `\` 怎么办 | 维持"名字含 `\` 就拒收"的现状，列为后续事项：修它会改变 Mac 与 Mac 之间的行为，不在本 feature 范围 | 主 Agent 已确认（2026-12-21） | —（行为不变） |
| C10 | FR-022"界面里标明实验性"放在哪里 | 放在每条连接的"接收文件"开关的说明文字里，一句"拖进程序窗口为实验性功能"。复核时核对了位置：说明文字在 `roamkey-gtk/resources/client_row.ui`、`key_row.ui` 的 `file_receive_row` 的 `subtitle`，不在 `client_row.rs`、`key_row.rs` | 主 Agent 已确认（2026-12-21） | D13 |
| C11 | 拖进程序窗口时怎样判断"有新操作" | 辅助进程在等待投递期间装自己的低级键盘与鼠标钩子，只计数、一律放行；用 `GetLastInputInfo` 会把鼠标移动算作新操作。只在落点判为"程序窗口"后装上，投递结束、会话结束或超时时卸下；不记录内容 | 主 Agent 已确认（2026-12-21） | D14 |
| C12 | `deny.toml` 不允许 `BSL-1.0`，而既有依赖 `clipboard-win` 是 `BSL-1.0` | 只作为既有问题记入验收记录，不在本 feature 改 `deny.toml` | 主 Agent 已确认（2026-12-21） | —（用户感知不到） |
| C13 | Windows 的粘贴暂存目录 | 从 `%TEMP%\roamkey\received` 挪到 `%LOCALAPPDATA%\RoamKey\Cache\received`：与接收文件夹、配置、日志放在一处，便于说明和清理 | 主 Agent 已确认（2026-12-21） | D12 |

## 后续事项（不在本 feature 内）

- Mac 上名字含 `\` 的文件在 Mac 之间拖拽或粘贴会整次失败（`archive.rs` 的 `sanitize`）。
- 收到的文件不带"来自网络"标记（Windows 的 `Zone.Identifier`、macOS 的隔离属性），与 Mac 现状一致；是否加由后续安全评审决定。
- 来源端的"读不出"无法传给接收端（需要扩展归档流与能力位）。
- 资源管理器里松手在子文件夹图标上时放进该子文件夹（需要 UI 自动化的命中测试）。
- 两台 Windows 之间的实测（只有一台 Windows）。
- 传输进度条（Q20）。

## 复核记录（2026-12-21）

由一位没有参与起草的代理做了一次只读交叉核对（文档之间、文档与当时工作区的代码、文档与用户答复），已改正的问题直接改进了各份文档。复核留下的 9 个问题，主 Agent 同日作了决定，已落进各文档：

| # | 问题 | 主 Agent 的决定 | 落在哪里 |
| --- | --- | --- | --- |
| 1 | 符号链接的边界情形没有设计 | 起初定为"所有方向一律跳过并通知"；同日收窄（见表下说明）：拖拽任何方向按 spec 135 行原文整次不传输并通知原因；Mac 与 Mac 之间的粘贴不改；只有"粘贴且有一端是 Windows"是托管推导 D15——由 Windows 那一端跳过链接、其余照常、通知"有 N 个链接没有传输 / 没有发出" | spec D15；research R09 第 8 条；data-model E01、I3a、E07、E09、3.4；contracts 4.2–4.5、4.8、7.3、第 8 节；tasks T005、T007、T014、T028、T034、T084、T085；quickstart 第 2 节、第 3 节第 9 步、第 4 节第 2、3、5 步 |
| 2 | 试探窗口与低级钩子同线程的重入风险 | 开工前就把试探窗口放在单独的线程；`DragEnter` 不借用钩子线程的线程局部状态，两边只经消息或原子量交换 | research R03 第 6 条；data-model I9、I9a；contracts 2.3；tasks T016、T018；本文风险表 |
| 3 | 本机拦截 Ctrl+V 时排除回放出来的按键 | 同意 | research R07 第 2 条；contracts 2.4；quickstart 第 2 节 |
| 4 | C10 落在"接收文件"开关 | 同意，以代码里实际的控件为准（`file_receive_row`） | 上表 C10；tasks T042 |
| 5 | 改名通知只报数量 | FR-010 是用户确认过的原文，照办：逐个列"原名 → 新名"，放不下时列前几个加"另有 N 个"，完整清单写日志。"放不下时只列前几个"是托管推导 D16 | research R08；data-model E06、E09；contracts 4.1、4.3、第 8 节；tasks T004、T005、T007、T063 |
| 6 | 50 MB 通知的时机 | 待用户决定，答复前按现方案实现（见下） | spec D5；research R10；tasks T005、T034、T065 |
| 7 | 来源文件途中被删或改动时接收端只能说"连接中断" | 托管推导 D8 | spec D8 |
| 8 | 桌面图标位置由系统排列 | 托管推导 D17（与 Mac 现状一致） | spec D17；research R04 第 5 条 |
| 9 | 不相邻的 Windows 拖回主控端 | 待用户决定（见下）；复核核对：003 对所有系统都有这条限制，005 没有新增 | spec D7；research R14 |

D15 于 2026-12-21 收窄为与 spec 135 行一致：托管推导不改写用户确认过的原文，也不改变 Mac 与 Mac 之间的现有行为（005 的范围是 Windows）。复核时读了现有代码（research R09 第 8 条列了文件与行号），发现现状与 135 行有一处对不上：Mac 拖拽遇到链接时确实整次不传输、不留下文件，但用户看到的是兜底的"文件拖放未完成，详情请查看 RoamKey 日志"，原因只写在日志里；005 给这种情形加了说明原因的通知文字（contracts 第 8 节"拖拽里有链接"）。

### 待用户决定

答复前按现方案实现；主 Agent 可以直接转问：

1. **50 MB 通知的时机（D5）**：拖拽大文件时，"正在接收"的通知在收满 50 MB 时才出现、不显示总大小，而不是传输一开始就出现，可以吗？（FR-017、US5 场景 1 写的是"传输开始时"。）两种做法的代价：
   - 现方案：不改协议；1 GB 的文件在局域网上约 1 秒后出现通知；通知里没有总大小。
   - 照原文：开始时就要知道总大小。要么改协议——新增能力位，让拖拽消息或文件流开头带上总大小，新旧版本之间要协商、旧版本对端仍按现方案；要么让来源电脑在拖拽越过屏幕边缘时先把整个文件夹走一遍统计大小（复制粘贴现在就是这样，在复制时统计），文件夹很大时越过边缘会明显变慢。
2. **不相邻的电脑拖回主控端（D7）**：Windows（或任何一台电脑）和主控端之间隔着另一台电脑时，从它往主控端方向拖文件做不到（鼠标停在它的边内），只能用复制粘贴，可以吗？（005 FR-007 写的是"不直接相邻时文件传输同样可用"；这是 003 对所有系统的范围限制，见 research R14。）

### 主 Agent 已确认的实现取舍

- （2026-12-21 主 Agent 确认，按文档现写法实现，不改协议）D15 收窄时发现一处实现上的缺口：Windows → Mac 粘贴时，Mac 接收端分不清链接条目来自 Windows 还是 Mac（文件公告与文件流都不带来源，中转时直接上游是主控端），所以"跳过并通知"放在 Windows 来源端做——打包时不放进链接，"有 N 个链接没有发出"出现在 Windows 屏幕上，Mac 接收端不另外提示。若要求通知出现在 Mac 接收端，需要在文件公告或文件流里加来源系统或链接数，属于协议序列化变更（要升版本、照顾旧版本），本 feature 不做；用户在意通知出现在哪台电脑上时，作为后续事项另行安排。详见 research R09 第 8 条。

## 修订提案 A 的设计：Mac 接收文件改为后台进行（2026-12-23）

需求见 `spec.md` 的“修订提案 A”，试验依据见 `.specify/discovery/async-file-transfer/discovery.md`，接口见 `contracts/interfaces.md` 第 9 节。

### 做法

1. **拖拽**：松手后先按原方法认文件夹；认不出、但那里属于访达时，向访达投递一个只用来问路的文件承诺，拿到目的地后答复“取消”，访达不会留下任何东西。之后按“文件夹”处理。访达不收时，文件收完后保留在接收文件夹。
2. **粘贴**：拦下 ⌘V 后，由辅助进程依次判断：最前面的是不是访达、是不是正在输入文字、有没有控制访达的许可、现在粘贴会放到哪里。得到文件夹就按“文件夹”处理；其余情形走原来的流程。询问许可时先开始下载，用户点了允许仍放进该文件夹。
3. **放入文件夹**（两种来源共用）：先收进漫键的缓存；同一块盘直接改名放入；不同的盘先复制到系统提供的同盘临时目录（`NSItemReplacementDirectory`），再改名放入。exFAT 不支持“排他改名”，改为进程内加锁、确认没有同名后再改名。放入之前用户可以取消，开始改名后不能。
4. **没放成**：目的地不在了、中途没了权限或空间，已收完的文件留在接收文件夹，小窗提供“在访达中显示”。
5. **拖进其他程序**：流程不变，没放成时由删除改为保留。
6. **小窗**：由辅助进程显示，后台通过管道告诉它每一行的内容，它把点击传回来。文字全部由后台翻译好再传。它起不来时退回原来的系统通知。
7. **退出**：后台收到退出信号后先取消全部传输，最多等 2 秒收尾；异常退出留下的临时目录在下次启动时清理（沿用 Windows 已有的待清理清单）。

### 兼容 Windows 与 Linux

- 新代码只在 macOS 上编译，用模块级条件编译；通信格式、能力位、版本号都不变。
- 通用代码里会变的只有三处，Windows 与 Linux 的分支保持原行为：同时只允许一个粘贴下载、15 秒规则、50 MB 开始提示。
- 每轮用本机的 Windows 交叉检查和一台临时 Linux 虚拟机（Debian 13）编译、检查并跑测试；最后在 Windows 打包机上跑文件传输测试并与 Mac 互传。

### 作者文件

```text
roamkey/build.rs                                     改  编译新增的两个 .m 文件
roamkey/src/file_transfer/drop.m                     改  桌面与访达的落点判断；拖进程序的部分不变
roamkey/src/file_transfer/finder.m                   新  问访达目的地（拖拽、粘贴）
roamkey/src/file_transfer/window.m                   新  传输小窗
roamkey/src/file_transfer/transfers.rs               新  传输登记、取消、小窗的管理
roamkey/src/file_transfer/place.rs                   新  放入文件夹（跨盘复制、exFAT）
roamkey/src/file_transfer/paste.rs                   新  macOS 的粘贴流程
roamkey/src/file_transfer/mod.rs                     改  粘贴流程、同时进行、退出
roamkey/src/file_transfer/drag.rs                    改  拖拽流程
roamkey/src/file_transfer/drag/macos.rs              改  访达落点、辅助进程入口、保留文件
roamkey/src/file_transfer/drag/pending.rs            改  待清理清单扩大到 macOS
roamkey/src/file_transfer/drag/windows.rs            改  只接收从 drag.rs 搬来的放入代码与测试，行为不变
roamkey/src/service.rs                               改  macOS 退出时先取消传输
roamkey/src/file_transfer/failure.rs                 改  三个新原因；去掉“已删除”一类
roamkey/src/notify.rs                                改  L11 新增记录
scripts/dev-instance.sh                              改  传入 L13、L14
roamkey-i18n/glossary.toml                           改  “访达”一词的译法
roamkey-i18n/locales/<18 种语言>/notify.ftl          改  小窗文字
roamkey-i18n/locales/<18 种语言>/shell.ftl           改  控制访达的授权说明
build-aux/macos/<18 种语言>.lproj/InfoPlist.strings  改  同上
build-aux/macos-lsui-element.plist                   改  同上
scripts/test-macos-transfer-window.m                 新  小窗的离屏检查
docs/GUIDE.md、DOC.md、roamkey/CHANGELOG.md          改  使用说明、实现说明、变更记录
```

### 编排

| 工作包 | 文件 | 执行者 | 任务 |
| --- | --- | --- | --- |
| A1 系统界面部分 | 三个 `.m`、`build.rs`、`scripts/test-macos-transfer-window.m` | Opus | T086–T090 |
| A2 传输流程 | `roamkey/src/` 下的 Rust 文件 | Opus | T091–T098 |
| A3 文字与授权说明 | `roamkey-i18n/locales/`、`build-aux/` | Sonnet | T099–T101 |
| 文档、集成、真机验收、提交 | 本目录、`docs/GUIDE.md`、`DOC.md`、`roamkey/CHANGELOG.md` | 主 Agent | T102 起 |
| 只读复核 | 全部改动与验收记录 | Opus（未参与实施） | T119 |

三个工作包文件不重叠，按第 9 节的接口同时进行。工作区里还有长文字剪贴板（006）未提交的改动，与 A2、A3 在同一批文件里：只加自己的改动，不动、不提交对方的。

### 风险

| 风险 | 应对 |
| --- | --- |
| 答复“取消”后没有写入目的地的许可 | 真机用正式签名的程序测；不行就保持承诺，放好后再答复（已试通） |
| 小窗抢走键盘输入或挡住落点 | 不激活的面板；拖影显示期间不挡鼠标 |
| 用户第一次粘贴时不允许控制访达 | 走原来的流程，不反复询问 |
