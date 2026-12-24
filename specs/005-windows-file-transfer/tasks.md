---

description: "Windows 文件拖拽与文件粘贴 的任务清单"
---

# Tasks: Windows 电脑支持文件拖拽与文件粘贴

**Input**: `specs/005-windows-file-transfer/` 下的 `plan.md`、`spec.md`、`research.md`、`data-model.md`、`contracts/interfaces.md`、`quickstart.md`

**Tests**: 单元测试随各实现任务一起写（项目惯例是写在源文件内），要覆盖的规则见 `quickstart.md` 第 2 节；纯函数的任务在描述里写明要覆盖的测试。每条验收场景另有一条验证任务。

**Organization**: 实现任务按 `plan.md` 的"实施编排"分轮（Phase 2–5），每条任务标出它主要服务的用户故事；验证任务按用户故事分阶段（Phase 6–11）。一条任务原则上只动一个文件，新模块的声明另列一条；例外是 T003（骨架）、T011（`event_thread.rs` 的一处字段）、T016 与 T017（各在 `windows.rs` 加一行模块声明）、T019（`input-capture/src/lib.rs` 的一处公开出口）、T028（`mod.rs` 的五处 `cfg`）、T034（`drag.rs` 的过渡函数）、T042（两个 `.ui` 文件的同一句说明）和收口任务 T043，它们在描述里逐个列出文件。

## 状态记录

- 生成日期：2026-12-21（共 85 条；复核后加了 T084、T085）。`plan.md` 的 13 条设计取舍（C1–C13）已由主 Agent 于 2026-12-21 全部按起草者的建议确认；同日经过一次独立复核，改动见 `plan.md` 末尾"复核记录"。
- 本 feature 在 003 **全部轮次提交、验收记录写完之后**开始。003 改过或还要大改 `input-capture/src/windows/event_thread.rs`、`windows.rs`、`windows/display_util.rs`、`input-capture/src/lib.rs`、`dummy.rs`、`roamkey-proto/src/lib.rs`、`roamkey/src/capture.rs`、`emulation.rs`、`service.rs`；本文件的行号写成"约 N 行"，以 2026-12-21 的工作区（提交 `5ec4077` 加未提交改动）为准，开工前由 T002 对照 003 交付后的代码复查，复查没做完不开第 1 轮。
- 2026-12-21 开工前复查（T002）已做，结果与主 Agent 的决定在 `specs/005-windows-file-transfer/kickoff.md`：现在的行号、`cfg` 逐行清单、7 处要先改的安排（K1–K7）、各任务容易踩的坑。**任务原文与它不同时以它为准**；第 1 轮改为三组：A（T006→T004→T005）、B（T007→T008→T014→T013）、C（T009→T010→T011 与 T012 一起）。
- 未单列的生成文件：`Cargo.lock`（随 T006、T015、T023 的依赖特性变化，不新增包）；`specs/005-windows-file-transfer/acceptance/` 下的样本摘要与日志（由验证任务产出）。
- 执行者：实现任务由子代理完成（见 `plan.md` 的"实施编排"），本文件只由主 Agent 修改。
- 只对会在 macOS 上被编译检查到的代码负责：Windows 代码用三种 Windows 编译检查与交叉编译的测试程序把关；Linux 不改。
- 中间轮次暂时没人调用的新代码加 `#[allow(dead_code)] // 005-R3`，T043 统一删除。
- Windows 电脑是用户的 Jenkins 打包机，只能经 SSH 跑本机交叉编译好的、不带界面的程序：不在上面构建、不干扰上面的构建；不往共用目录写东西，不改它的用户级与系统级环境变量、注册表；改动只限一个单独的测试目录和一条只针对测试程序的临时防火墙规则，测完删除并核对；不跑会碰真实剪贴板的测试（C6）；不启动辅助进程、拖影或任何会建窗口的程序。需要能看到桌面的 Windows 才能验证的（D 层），一律记"未测"，原因写"打包机只能经 SSH 跑不带界面的程序"，不能写成已完成；除非用户另外提供可以操作桌面的 Windows。

## Format: `[ID] [P?] [Story] Description`

- **[P]**: 文件不同、没有先后依赖，可以并行
- **[Story]**: 主要服务的用户故事

---

## Phase 1: 准备（主 Agent）

**Purpose**: 基线、复查、骨架

- [x] T001 在 003 提交之后，把开始本 feature 时的基线写入 `specs/005-windows-file-transfer/acceptance.md`：所在提交；`cargo fmt --all -- --check`；`cargo clippy --workspace --all-targets --all-features --message-format=short` 的代码告警数；`cargo build --workspace`；`cargo test --workspace` 的通过、失败、忽略数；三种 Windows 编译检查的结果与告警（命令见 `quickstart.md` 第 1 节）；两条测试程序交叉编译能否通过
  - 结果（2026-12-21）：已写入 `acceptance.md` 第 1 节。`roamkey` 的 Windows 测试程序当时编译不过（003 留下的一行导入），随 T003 修掉
- [x] T002 在 003 全部提交之后、第 1 轮开始之前，对照代码复查 `plan.md` 的文件清单、`contracts/interfaces.md` 2.2 与 4.10 的行号（`grep -n 'target_os *= *"macos"'`，注意有几处写成没有空格的 `cfg(target_os="macos")`）与第 2 节引用的类型（`Press`、`Release`、`Crossing`、`CANCEL_TAG`、`CaptureEvent::FileDrop`、`Begin` 的各个构造处、`EmulationRequest`、`FileReturn`、`receive_drop`、`PasteFilter`、`consume_input`），并把 003 交付后 `event_thread.rs`、`windows.rs`、`capture.rs`、`emulation.rs`、`service.rs` 的实际结构（只报告的边界在 Windows 事件线程里的位置、换目标状态表里"按着鼠标键"的判断与 `HeldButtons`、003 在 macOS 上做的"带着文件换目标"在 `capture.rs` 里的位置与 `cfg`、它有没有做成）写进 `plan.md` 编排说明第 6 条；核对 C10 的位置仍是 `roamkey-gtk/resources/client_row.ui`、`key_row.ui` 里 `file_receive_row` 的说明文字；有出入就更新 `plan.md`、`contracts/interfaces.md` 与本文件
  - 结果（2026-12-21）：已完成，结果在 `kickoff.md`（没有写进 `plan.md`）
- [x] T003 建骨架（不写逻辑）：新建空文件 `roamkey/src/file_transfer/names.rs`、`failure.rs`、`helper_proto.rs`、`win_helper/mod.rs`，在 `roamkey/src/file_transfer/mod.rs` 加 `mod names; mod failure; mod helper_proto;` 与 `#[cfg(windows)] mod win_helper;`（各带 `#[allow(dead_code)] // 005-R3`）；在 `input-event/src/lib.rs` 加 `pub const WINDOWS_EMULATION_TAG: usize = 0x524B_454D_554C_0000;`（contracts 3）。`cargo build --workspace` 与 msvc 五包检查通过
  - 结果（2026-12-21）：已完成（Sonnet）。按 K4 先放好了共用类型，不是空文件

---

## Phase 2: 第 1 轮——纯函数、状态机拆分、粘贴键、通知出口

**Purpose**: 与系统无关、可在本机充分测试的部分

- [x] T004 [P] [US4] Opus：实现 `roamkey/src/file_transfer/names.rs`（contracts 4.1：`NameRules::{Windows, MacOs}`、`NameRules::local()`、`fix_component`、`NameMapper`、`numbered`、`path_too_long`、改名清单 `Rename` 与 `renames()`），测试覆盖 `quickstart.md` 第 2 节 `names.rs` 一行的全部规则
  - 结果（2026-12-21）：已完成（Opus），主 Agent 审过全部非测试代码。15 条测试，含盘符、UNC、数据流、`..` 变体、保留设备名等恶意输入。与约定的出入回写在 contracts 4.1
- [x] T005 [US4] Opus（接 T004）：改 `roamkey/src/file_transfer/archive.rs`——`sanitize` 先按 `/` 拆组件；收端用 `NameMapper` 按本机规则改名并计数；`read_drag_archive` 加 `final_dir`、`progress` 参数，与 `read_archive` 都返回 `Unpacked { roots, renames, skipped_links }`（contracts 4.2）；符号链接按 contracts 4.2 与 research R09 第 8 条：`read_drag_archive` 读到链接条目返回 `Reason::ContainsLink`（判定时机不变，只换错误），`read_archive` 在 macOS 上照旧建链接、在 Windows 上跳过并计数；`write_archive` 加 `LinkMode` 参数与 `Packed` 返回值，`paste_link_mode()` 在 Windows 上为 `Skip`（托管推导 D15，只管粘贴且有一端是 Windows）；Mac 之间的现有测试 `round_trips_files_dirs_and_symlinks`、`drag_rejects_top_level_and_nested_symlinks_before_creation` 的结果不变（后者只把断言改为认出 `ContainsLink`），并补两条测试：链接排在普通文件之后时 `read_drag_archive` 同样返回 `ContainsLink`；Windows 规则下 `read_archive` 跳过链接、计数、链接下面的条目仍整次拒收（暂存目录删除由调用方负责，在 T084 核对）；改名清单逐行写 `info` 日志；超过 259 个 UTF-16 单位报"路径过长"自定义错误；50 MB 进度回调（拖拽在收满 50 MB 时通知：时机与 FR-017 有出入，**待用户决定，答复前按现方案实现**）；出错时清掉暂存。macOS 规则下现有测试结果不变；新增测试见 `quickstart.md` 第 2 节 `archive.rs` 一行
  - 结果（2026-12-21）：已完成（Opus），主 Agent 审过。8 条新测试；出错时只删这次传输建的条目。`final_dir`、50 MB 回调（`OnceAt`）、改名清单留给 T028、T034 接上
- [x] T006 [US4] Opus（接 T004）：改 `roamkey/Cargo.toml`——新增 `icu_normalizer = "2"`；`tempfile` 由 macOS 专属改为 `cfg(any(target_os = "macos", windows))`。核对 `Cargo.lock` 不新增包，许可证写进交接说明（plan Technical Context）
  - 结果（2026-12-21）：已完成（Opus）。`icu_normalizer` 只开 `compiled_data`（默认特性要用锁文件里没有的包）；`Cargo.lock` 不新增包，许可证 Unicode-3.0
- [x] T007 [P] [US5] Sonnet：实现 `roamkey/src/file_transfer/failure.rs`（contracts 4.3：`FailureKind` 八类、`Reason` 自定义负载、`classify(&io::Error)`、各通知文字函数，文字取 contracts 第 8 节；`renamed_text` 按第 8 节的截断规则逐个列出"原名 → 新名"、放不下时"另有 N 个"，`notice_limit()` 为 Windows 255、macOS 200；新增 `Reason::ContainsLink`（归 `Other`，文字为第 8 节"拖拽里有链接"）、`links_skipped_text`、`links_not_sent_text`），测试覆盖 `quickstart.md` 第 2 节 `failure.rs` 一行（Windows 原始错误码用常量构造，所有系统都能跑）
  - 结果（2026-12-21）：已完成（Sonnet）。原始错误码按系统分开判断（5 在 Windows 是拒绝访问，在 Unix 是输入输出错误）
- [x] T008 [P] [US1] Sonnet：实现 `roamkey/src/file_transfer/helper_proto.rs`（contracts 4.6：后台与辅助进程之间的行消息类型、编码与解码、`decide_delivery`、`MOVE_TOLERANCE_PX = 8.0`），测试覆盖编码往返、坏行、`decide_delivery` 全部分支
  - 结果（2026-12-21）：已完成（Sonnet）。坏行、超长行、随机输入都返回错误；路径改为转义，见 contracts 4.6
- [x] T009 [P] [US2] Opus：改 `input-capture/src/file_drag.rs`——只留与系统无关的按压状态机（`Press`、`Release`、`Crossing`、120 秒、`carrying()`），系统相关的读拖拽内容与发取消 Esc 改为经一个内部 trait 调用，测试用替身；Windows 上先给一个"永远不是文件、撤销什么也不做"的临时实现（带 `#[allow(dead_code)] // 005-R3`，T019 换掉），保证第 1 轮结束时 Windows 编译检查通过；状态机测试覆盖 `quickstart.md` 第 2 节 `file_drag.rs` 一行。公开函数名不变；若签名变了，在交接说明里列出 `input-capture/src/macos.rs` 需改的调用处（由本任务一并改）
  - 结果（2026-12-21）：已完成（Opus），主 Agent 审过。dummy 的选择走单独的 `Crossing::Test`，不会向系统发撤销键
- [x] T010 [US2] Opus（接 T009）：新建 `input-capture/src/file_drag/macos.rs`，把原 `file_drag.rs` 里读拖拽粘贴板 `changeCount`、发带 `CANCEL_TAG` 的 Esc 的代码与 `CANCEL_TAG` 常量原样搬来并实现 T009 的 trait；`file_drag.rs` 再导出 `CANCEL_TAG`，使 `input-capture/src/macos.rs`（约 1119 行用 `file_drag::CANCEL_TAG`）不用改；macOS 采集现有测试结果不变
  - 结果（2026-12-21）：已完成（Opus）。`input-capture/src/macos.rs` 没有改动
- [x] T011 [US2] Opus（接 T009）：改 `input-capture/src/lib.rs`——`file_drag` 在 `any(target_os = "macos", windows)` 下编译；`Begin.returning_files` 与 `CaptureEvent::FileDrop`（含 `Display` 里的那一支）的 `cfg` 放宽到同样条件（contracts 2.2）；同时在 `input-capture/src/windows/event_thread.rs` 构造 `Begin` 的那一处（约 454 行）补 `returning_files: None`，只改这一处，否则 Windows 编译不过
  - 结果（2026-12-21）：已完成（Opus），含 K2 的一处
- [x] T012 [US2] Opus（接 T011）：改 `input-capture/src/dummy.rs`——新增 `dragfiles`、`dragtext`、`drop` 指令（contracts 7.2），`Begin` 字段跟随 T011 放宽；`dragtext` 被拦下时按 contracts 7.3 直接向 L11 追加 `drag_blocked`；dummy 解析的单元测试
  - 结果（2026-12-21）：已完成（Opus）。另有 `dragfiles-back`；**T028 完成前不要用 `dragfiles` 起实例，会弹出真实拖影**
- [x] T013 [P] [US3] Sonnet：改 `roamkey/src/file_transfer/paste_filter.rs`——新增 `PasteModifier { Meta, Ctrl }`，`PasteFilter::new` 按本机系统选择（macOS 用 Meta，Windows 用 Ctrl），测试覆盖两种修饰键的拦截与成对放行（15 秒规则在 `file_transfer/mod.rs` 的 `start_download`，不在这个文件）
  - 结果（2026-12-21）：已完成（Sonnet）
- [x] T014 [P] [US5] Sonnet：改 `roamkey/src/notify.rs`——`set_frontend_sink`（Windows 经界面进程弹出的出口，contracts 4.8）；L11 `test_log` 与 `TestRecord`（contracts 7.3，只写类别与数量；`delivered` 带 `skipped_links`，`failed` 带可选的 `reason`（如 `contains_link`），`notice` 有 `links_skipped`、`links_not_sent`（带 `count`）与改名的 `listed`/`more`）；`peer_unsupported_message` 的 `cfg` 放宽；测试覆盖每种 `kind` 的 JSON 形状
  - 结果（2026-12-21）：已完成（Sonnet）。Windows 分支只有编译保证

**Checkpoint**: 主 Agent 合并后运行质量门（与 T001 相同的命令），记入 `acceptance.md`

---

## Phase 3: 第 2 轮——Windows 采集、回放标记、剪贴板、辅助进程、拖拽拆分、通知气泡

- [x] T015 [US2] Opus：改 `input-capture/Cargo.toml`——Windows 的 `windows` 加 `Win32_System_Ole`、`Win32_System_Com`、`Win32_System_SystemServices`、`Win32_UI_Shell`、`Win32_System_DataExchange`、`Win32_System_Memory`；msvc 五包检查通过
  - 结果（2026-12-21）：已完成（Opus）。多加 `Win32_System_Com_StructuredStorage`、`Win32_UI_HiDpi` 两个特性与 `windows-core`；不新增包
- [x] T016 [US2] Opus（接 T015）：新建 `input-capture/src/windows/drop_probe.rs`——试探窗口（分层、几乎透明、置顶、不抢焦点）与 `IDropTarget`（`windows-implement`），`DragEnter` 时读 `CF_HDROP` 得到路径列表，非文件返回"不是文件"，300 ms 超时（research R03、contracts 2.3）；开工时先在 `input-capture/src/windows.rs` 加 `mod drop_probe;`（否则新文件不参与编译）；**试探窗口放在单独的 STA 线程**（主 Agent 2026-12-21 决定，contracts 2.3）：本模块自带线程、`OleInitialize`、试探窗口与消息循环，钩子线程只经 `request_show`/`request_hide`（线程消息）与共享的 `ProbeCell`（原子量与只在读写时持有的锁）交换状态，`DragEnter` 不借用钩子线程的任何线程局部状态（data-model I9a）；`DROPFILES` 解析写成纯函数并测试
  - 结果（2026-12-21）：已完成（Opus），主 Agent 审过。窗口创建时隐藏，显示前必须先设好 300 毫秒定时器；只有编译与纯函数测试
- [x] T017 [US3] Opus（接 T015）：新建 `input-capture/src/windows/paste.rs`——`CANCEL_TAG`、`PASTE_TAG` 常量；注入带标记的 Esc；重放带标记的 Ctrl+V；写 `CF_HDROP`（contracts 2.3、2.4）；开工时先在 `input-capture/src/windows.rs` 加 `pub(crate) mod paste;`；`DROPFILES` 构造写成纯函数，与 T016 的解析做往返测试
  - 结果（2026-12-21）：已完成（Opus）。自己写 `CF_HDROP`，构造与解析做了往返测试；注入 Esc 前先松开还按着的修饰键
- [x] T018 [US2] Opus（接 T016、T017）：改 `input-capture/src/windows/event_thread.rs`——不调用 OLE；线程开头 `DropProbe::start()`、结束时 `stop()`；左键按下与抬起进入 `file_drag` 按压状态机（`dwExtraInfo` 是 `WINDOWS_EMULATION_TAG` 时记为 `replay`）；按着左键碰边时放出试探窗口（钩子过程里只调用 `request_show` 投递给试探线程，读结果只用 `ProbeCell::snapshot`），是文件才越界，越界后向本线程投递"撤销"消息、由消息循环注入撤销 Esc（不在钩子过程里 `SendInput`，contracts 2.1）；`replay` 的按压越界时 `Begin` 带 `returning_files`；带文件时吞掉左键抬起并发 `FileDrop`；Esc 在带文件时取消；本机 Ctrl+V 按 contracts 2.4 的拦截规则交给粘贴流程（带 `CANCEL_TAG`、`PASTE_TAG`、`WINDOWS_EMULATION_TAG` 的按键不拦）。按 T002 写下的 003 交付后结构接入（003 的只报告边界不走试探与文件逻辑）。三种 Windows 编译检查通过
  - 结果（2026-12-21）：已完成（Opus），主 Agent 审过。没按左键时的穿越走原来的路径。**Windows 上一次也没有运行过**
- [x] T019 [US2] Opus（接 T018）：改 `input-capture/src/windows.rs`——实现 T009 的 trait（读拖拽内容走试探结果、取消走采集线程的"撤销"消息），替换 T009 的 Windows 临时实现；并在 `input-capture/src/lib.rs` 加一处 Windows 专用的公开出口，让 `roamkey` 能调用 `write_file_list`、`post_paste_shortcut`（`mod windows` 是私有的，contracts 2.3）
  - 结果（2026-12-21）：已完成（Opus）。公开出口为 `input_capture::windows_clipboard::{write_file_list, post_paste_shortcut}`
- [x] T020 [P] [US2] Sonnet：改 `input-emulation/src/windows.rs`——`SendInput` 的 `dwExtraInfo` 写 `WINDOWS_EMULATION_TAG`（`rel_mouse`、`mouse_button`、`scroll`、`key_event` 四处，约 268、304、321、345 行；`warp_cursor` 用的是 `SetCursorPos`，不涉及）；msvc 五包检查通过
  - 结果（2026-12-21）：已完成（Sonnet）
- [x] T021 [P] [US3] Sonnet：改 `input-capture/src/clipboard.rs`——Windows 读文件列表（`arboard` 的 `file_list`）与 `GetClipboardSequenceNumber` 变化计数；L10 假剪贴板（读 `text` 与 `files`）；L10 的单元测试（临时目录，所有系统）
  - 结果（2026-12-21）：已完成（Sonnet），主 Agent 审过
- [x] T022 [P] [US3] Sonnet：改 `input-emulation/src/clipboard.rs`——L10 时文字写进假剪贴板目录的 `text`，不碰系统剪贴板；单元测试
  - 结果（2026-12-21）：已完成（Sonnet）
- [x] T023 [US6] Opus：改 `roamkey/Cargo.toml`——Windows 的 `windows` 加辅助进程与发布需要的特性（research R15 的表）；核对 `Cargo.lock` 不新增包
  - 结果（2026-12-21）：已完成（Opus）。另加 `ToolHelp`、`RemoteDesktop` 两个特性；不新增包
- [x] T024 [US1] Opus（接 T023）：实现 `roamkey/src/file_transfer/win_helper/mod.rs`——`main()` 入口（先写出空函数供 T030 引用）、Per-Monitor V2 DPI 感知、STA、读 stdin 的行协议（`helper_proto`）、会话循环与消息泵；声明 `overlay`、`target`、`deliver`
  - 结果（2026-12-21）：已完成（Opus）。会话状态机写成纯函数，在本机测（4000 轮随机顺序）；只有编译保证
- [x] T025 [P] [US1] Opus（接 T024）：新建 `roamkey/src/file_transfer/win_helper/overlay.rs`——拖影窗口：图标（`SHGetFileInfoW`）、名称、多个时的数量，跟随光标、不抢焦点、不接收命中测试
  - 结果（2026-12-21）：已完成（Opus）。只有编译保证
- [x] T026 [P] [US5] Opus（接 T024）：新建 `roamkey/src/file_transfer/win_helper/target.rs`——落点判定：`WindowFromPoint` 取顶层窗口；`classify_class`（桌面、资源管理器、任务栏、其他程序）写成纯函数并测试；资源管理器经 `ShellWindows` / `IFolderView` / `GetCurFolder` / `SHGetPathFromIDList` 取文件夹，取不到（虚拟位置、标签页判不准）回到"这里放不了"；锁屏回到"这里放不了"；桌面取用户桌面文件夹
  - 结果（2026-12-21）：已完成（Opus）。分类与路径核对在本机测；系统调用只有编译保证
- [x] T027 [P] [US6] Opus（接 T024）：新建 `roamkey/src/file_transfer/win_helper/deliver.rs`——低级键盘与鼠标钩子只累计次数、一律放行、不记录内容，只在落点判为"程序窗口"后装上，投递结束、取消、会话结束或超时时卸下（C11、托管推导 D14）；目标进程令牌提升判断；自定义 `IDropSource` 的 `DoDragDrop` 投递；`SHOpenFolderAndSelectItems` 在资源管理器中显示
  - 结果（2026-12-21）：已完成（Opus）。钩子的全部卸下路径见 contracts 4.7 回写；只有编译保证
- [x] T028 [US1] Opus：改 `roamkey/src/file_transfer/drag.rs`——只留与系统无关的核心（一次性标识、拉取、收尾时按 `Delivered` 发改名清单提示；拿到 `Reason::ContainsLink` 时删暂存目录并发"拖拽里有链接"的失败通知（contracts 4.4、4.5）；`drag::serve` 调 `write_archive` 用 `LinkMode::Emit`、`receive_drop` 原签名保留并新增 `receive_drop_named(…, peer_name)`，plan 编排说明第 4 条）；声明 `#[cfg(target_os = "macos")] mod macos;`、`#[cfg(windows)] mod windows;`；顺带把 `roamkey/src/file_transfer/mod.rs` 里 `mod drag` 与 `REQ_DRAG_FETCH_V1` 相关的五处 `cfg` 放宽（`mod drag`、常量、`Ctx::drags` 字段与它的初始化、`serve_connection` 的分支，约 25、61、319、341、926 行；只改这五处）；`drag.rs` 顶部的 `std::os::unix::ffi::OsStrExt` 与 `core_graphics` 引用随 macOS 代码搬走
  - 结果（2026-12-21）：已完成（Opus），主 Agent 审过。dummy 实例的拖影只写日志、不起子进程
- [x] T029 [US1] Opus（接 T028）：新建 `roamkey/src/file_transfer/drag/macos.rs`——把原 `drag.rs` 里 macOS 的落点判定、`renamex_np` 发布、拖影子进程、拖入应用子进程原样搬来；macOS 现有测试结果不变
  - 结果（2026-12-21）：已完成（Opus），主 Agent 逐行对照过旧文件：只有约定的文字与返回值不同
- [x] T030 [US1] Opus（接 T028）：新建 `roamkey/src/file_transfer/drag/windows.rs`——辅助进程客户端（`tokio::process`、行协议）；隐藏暂存目录与 `MoveFileExW` 不覆盖发布、重名用 `names::numbered` 加序号；接收文件夹 `%LOCALAPPDATA%\RoamKey\Cache\drops` 一天清理与 `pending-cleanup.txt`；L09 时不起辅助进程；`native_drop()` 调 `win_helper::main()`。发布与清理的 B 层测试（`#[cfg(windows)]`，临时目录）
  - 结果（2026-12-21）：已完成（Opus），主 Agent 审过清理清单与发布。待清理清单按不可信输入处理；只有编译保证
- [x] T031 [P] [US5] Sonnet：改 `roamkey-ipc/src/lib.rs`——新增 `FrontendEvent::DesktopNotice(String)`（V11，contracts 5），序列化往返测试
  - 结果（2026-12-21）：已完成（Sonnet）
- [x] T032 [US5] Sonnet（接 T031）：改 `roamkey-gtk/src/windows_tray.rs`——收到 V11 时用通知区域图标的气泡（`NIF_INFO`）显示
  - 结果（2026-12-21）：已完成（Sonnet）。只有编译保证
- [x] T033 [US5] Sonnet（接 T031）：改 `roamkey-gtk/src/lib.rs`——把 V11 分发给 `windows_tray`；其他系统忽略
  - 结果（2026-12-21）：已完成（Sonnet）

**Checkpoint**: 主 Agent 合并后运行质量门，并在 Windows 编译检查之外交叉编译测试程序

---

## Phase 4: 第 3 轮——接线、能力位、实例脚本、实验性标注

- [x] T034 [US1] Opus：改 `roamkey/src/file_transfer/mod.rs`——contracts 4.5 的全部改动：`cfg` 放宽；Windows 的缓存目录与粘贴暂存 `%LOCALAPPDATA%\RoamKey\Cache\received`（C13）；30 秒空闲超时（C7，Mac 之间同样生效）；`Notices`；来源端失败通知（D8）；粘贴传完后的改名清单提示（D16）；Windows 接收的粘贴传完后的"有 N 个链接没有传输"、Windows 作来源时 `serve_offer` 整次写完后的"有 N 个链接没有发出"（D15，`serve_offer` 本机分支用 `paste_link_mode()`，中转分支不变）；50 MB 文案（D5、D10；D5 的时机待用户决定，答复前按现方案实现）；测试 `file_transfer_support_follows_the_drag_capability` 改为文件传输平台（与 T038 同轮合并后才一致）；另在 `roamkey/src/file_transfer/drag.rs` 删掉 T028 保留的旧 `receive_drop`，并把 `receive_drop_named` 改回 `receive_drop`（plan 编排说明第 4 条）
  - 结果（2026-12-21）：已完成（Opus），主 Agent 审过。空闲超时只计等对方的时间：读 30 秒、第一个字节 120 秒、写 300 秒。Windows 部分只有编译保证
- [x] T035 [US1] Opus（与 T034 同一执行者）：改 `roamkey/src/service.rs`——contracts 4.10 列出的 `cfg` 行放宽；Windows 的写剪贴板与重放粘贴键；`set_frontend_sink` 接到界面连接；两处 `receive_drop` 调用（约 1641、2036 行）传对端名字（取名用的 `client_display_name` 约 1380 行，也在 macOS 的 `cfg` 下，一并放宽）；按 T002 的复查结果对准 003 交付后的行号
  - 结果（2026-12-21）：已完成（Opus），主 Agent 审过。写剪贴板放到后台线程，写失败不重放粘贴键；等待期间又复制了别的内容就放弃写入（两种系统，Mac 上是行为变化）
- [x] T036 [P] [US2] Opus：改 `roamkey/src/capture.rs`——contracts 4.10 列出的 `cfg` 行放宽（拖影、`FileReturn`、`deliver_drop`、`FileDrop`、取消），测试的 `cfg` 一并放宽；003 只在 macOS 上做的"带着主控端发起的文件拖拽换目标"（003 T013）同样放宽到 Windows，让 Windows 当主控端时 003 的 `HeldButtons` 能经 `file_drag::carrying()` 认出文件拖拽（FR-007；003 没做成时如实记录）
  - 结果（2026-12-21）：已完成（Opus），含 `connect.rs` 三处。文件带不回主控端时每次丢失只通知一次。Windows 只有编译保证与走读
- [x] T037 [US1] Opus（与 T036 同一执行者）：改 `roamkey/src/emulation.rs`——contracts 4.10 列出的 `cfg` 行放宽（`FileHover`、`FileDrop`、`FilePreview`、拖影）
  - 结果（2026-12-21）：已完成（Opus）。另修一处：被控的 Windows 在文件带回后会一直认为左键按着，离开时补发抬起。Windows 只有编译保证
- [x] T038 [P] [US1] Sonnet：改 `roamkey-proto/src/lib.rs`——`PROTOCOL_CAPABILITIES` 在 `cfg!(any(target_os = "macos", windows))` 时写入 `CAP_FILE_DRAG_V1 | CAP_DRAG_PREVIEW_V1`（contracts 1.1），测试覆盖三种系统的取值与旧版对端解码不变
  - 结果（2026-12-21）：已完成（Sonnet）。三种系统的取值与旧对端解码都有测试
- [x] T039 [P] [US1] Sonnet：改 `roamkey/src/main.rs`——`--roamkey-native-drop` 分派放宽到 Windows
  - 结果（2026-12-21）：已完成（Sonnet）。分派在 `main()` 最开头
- [x] T040 [P] [US1] Sonnet：改 `roamkey/src/lib.rs`——`native_drop` 导出放宽到 Windows
  - 结果（2026-12-21）：已完成（Sonnet）
- [x] T041 [P] [US1] Sonnet：改 `scripts/dev-instance.sh`——原样传 L09–L11；设了 L10 时不加 `ROAMKEY_NO_CLIPBOARD=1`，改查假剪贴板的日志行，找不到就停掉实例（contracts 7.1）
  - 结果（2026-12-21）：已完成（Sonnet）。实际起过隔离实例，核对了假剪贴板日志行与拒绝启动两种情况
- [x] T042 [P] [US6] Sonnet：改 `roamkey-gtk/resources/client_row.ui` 与 `roamkey-gtk/resources/key_row.ui` 里 `file_receive_row` 的 `subtitle`，在现有英文说明后加一句"拖进程序窗口为实验性功能"的英文（FR-022；主 Agent 已确认 C10，托管推导 D13）。这两处说明现在没有翻译条目（`resources/i18n/*.ftl` 只有 002 的首屏文字），不加翻译，中文归 004
  - 结果（2026-12-21）：已完成（Sonnet）。措辞为拖进其他程序的窗口是实验性功能
- [x] T043 Sonnet（第 3 轮各包合并之后，串行）：删除全部 `#[allow(dead_code)] // 005-R3`，处理由此暴露的告警；逐个列出改到的文件
  - 结果（2026-12-21）：已完成（Sonnet）。标记已全部删除（`grep` 无结果），质量门通过，没有新增告警

**Checkpoint**: 主 Agent 运行质量门；`grep -rn "005-R3"` 无结果

---

## Phase 5: 第 4 轮前的总验证准备

本阶段没有单独任务：第 4 轮的文档（T079、T080）与复核（T082）在 Phase 12 列出；验收任务（Phase 6–11）在第 3 轮完成后开始。

---

## Phase 6: US1 验收——把文件从 Mac 拖到 Windows

每条验收任务都按 `quickstart.md` 第 6 节的对应行分三层做，结果写进 `acceptance.md`：本机（C 层）、Windows 打包机无桌面（A、B、C 层）、需要桌面（D 层）。D 层里凡是要在 Windows 桌面上看或操作的，打包机做不了，一律写"未测：打包机只能经 SSH 跑不带界面的程序"，这些验收任务不能因为 C 层通过就勾成完成；只有用户另外提供可以操作桌面的 Windows 时才补做。只涉及 Mac 的 D 层部分按三台 Mac 的时段做。

- [ ] T044 [US1] 场景 1（桌面松手、内容一致、来源仍在、没有系统提示）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T045 [US1] 场景 2（资源管理器文件夹窗口）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T046 [US1] 场景 3（光标旁的图标、名称、数量）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T047 [US1] 场景 4（Esc 取消，不出现新文件）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T048 [US1] 场景 5（同名带序号，原有的不变）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows

## Phase 7: US2 验收——把文件从 Windows 拖出去

- [ ] T049 [US2] 场景 1（Windows 主控端拖到 Mac 桌面）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T050 [US2] 场景 2（Mac 主控端在 Windows 上拖起、拖回 Finder 文件夹）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T051 [US2] 场景 3（Windows 经主控端拖到另一台 Mac；结论与 003 的"带着文件换目标"一致）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T052 [US2] 场景 4（Windows 上的文件没有被移动或复制）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T053 [US2] 场景 5（拖的不是文件：不传输、鼠标留在 Windows、本机拖动照常）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows

## Phase 8: US3 验收——复制粘贴

- [ ] T054 [US3] 场景 1（Mac 复制 → Windows Ctrl+V）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T055 [US3] 场景 2（Windows 复制 → Mac ⌘V）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T056 [US3] 场景 3（多文件与文件夹，结构一致）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T057 [US3] 场景 4（超过 15 秒：不自动粘贴、通知、再按一次不重新传输）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T058 [US3] 场景 5（复制文字之后粘贴的是文字）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T059 [US3] 场景 6（⌘V 与"Command 当作 Ctrl"）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows

## Phase 9: US4 验收——文件夹、很多文件、大文件、文件名

- [x] T060 [US4] 场景 1（三层、中文、空格）
  - 结果（2026-12-22）：见 acceptance 第 5、7 节
- [x] T061 [US4] 场景 2（20 个文件）
  - 结果（2026-12-22）：见 acceptance 第 4、5 节
- [x] T062 [US4] 场景 3（1 GB，拖拽与粘贴各一次，记用时）
  - 结果（2026-12-22）：见 acceptance 第 5 节；与两台 Mac 之间的用时比较归 T076
- [ ] T063 [US4] 场景 4（名字含 `:` `?`：改名到达并告知；通知逐个列出"原名 → 新名"，改名超过放得下的数量时末行为"另有 N 个"，日志里有完整清单；Windows 气泡上的显示在打包机上记未测）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [x] T064 [US4] 场景 5（空文件夹）
  - 结果（2026-12-22）：见 acceptance 第 5 节

## Phase 10: US5 验收——失败与清理

- [ ] T065 [US5] 场景 1（超过 50 MB 的通知，说明内容与来源电脑；拖拽按现方案在收满 50 MB 时出现，验收记录里注明"时机待用户决定"）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T066 [US5] 场景 2（断网或来源断开：无残留、通知"连接中断"）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T067 [US5] 场景 3（空间不足：无残留、通知"空间不足"）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T068 [US5] 场景 4（任务栏松手：提示放不了、文件在接收文件夹并显示）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T069 [US5] 场景 5（没有写入权限：通知"不能写入"、别处无多余文件）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows

## Phase 11: US6 验收——拖进程序窗口（实验性）

- [ ] T070 [US6] 场景 1（网页上传区）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T071 [US6] 场景 2（系统自带程序，如记事本）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T072 [US6] 场景 3（程序没有接收：显示已收到的文件、不重发）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T073 [US6] 场景 4（投递前有新操作：不投递）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows
- [ ] T074 [US6] 场景 5（目标程序权限更高：提示原因）
  - 状态（2026-12-22）：部分或未测，见 acceptance 第 7 节：需要能操作桌面的 Windows

---

## Phase 12: 收尾

- [x] T075 边界情况（`spec.md` Edge Cases 各条）与 FR 逐条核对，写进 `acceptance.md`：做到的、未测的、不成立的分别列出；其中符号链接一条的结果取自 T084、T085
  - 结果（2026-12-22）：见 acceptance 第 7、8 节
- [x] T084 边界情形：符号链接（spec 边界情形第 4 条；粘贴且有一端是 Windows 的部分为托管推导 D15）。按 `quickstart.md` 第 3 节第 9 步与第 4 节第 2 步，样本含一个符号链接（Windows 一侧另含一个目录联接，在 `<测试目录>` 里用不需要管理员的方式建；不建需要提权的符号链接，打包机上建不了就记未测）：
  - 结果（2026-12-22）：三个方向的拖拽、两个方向的粘贴都已测，见 acceptance 第 4、5 节；Windows 上的通知显示未测
  - 拖拽，Mac → Mac、Mac → Windows、Windows → Mac 三个方向：这次不传输；落点与接收文件夹里没有这次的任何条目、暂存目录已删；接收端 L11 有 `failed{other, reason:contains_link}` 与 `notice{failed}`；来源端没有 `notice{send_failed}`。
  - 粘贴，只在有 Windows 一端时：Mac → Windows，Windows 接收端没有链接、其余文件都在，L11 `delivered{skipped_links:N}` 与 `notice{links_skipped, count:N}`；Windows → Mac，Mac 接收端没有链接、其余文件都在、L11 `delivered{skipped_links:0}`、没有链接相关的通知，Windows 来源端 L11 有 `notice{links_not_sent, count:N}`。两个方向都没有 `failed`。
  - Windows 一侧的通知显示记未测（需要能看到桌面）。
- [x] T085 回归核对：Mac 与 Mac 之间复制粘贴遇到符号链接的行为与改动前相同（spec 边界情形第 4 条、FR-026）。按 `quickstart.md` 第 3 节第 9 步的粘贴部分，在两份本机实例之间粘贴 `sample-links/`：接收端建出了同样指向的链接、其余文件都在、L11 `delivered{skipped_links:0}`、没有 `links_skipped`/`links_not_sent`/`failed`；再经第三份实例中转一次（模拟主控端中转），结果相同；起不了第三份实例时，以现有单元测试 `pull_is_relayed_through_the_dialing_hub`（`mod.rs`）照常通过代替，并在验收记录里写明。第 2 节 `archive.rs` 的 `round_trips_files_dirs_and_symlinks` 不改断言、照常通过
  - 状态（2026-12-22）：通过：两份实例直接粘贴见 acceptance.md 第 4 节，三台 Mac 经主控端中转见第 11 节
- [ ] T076 成功标准 SC-001–SC-007 逐条记录（次数、用时、比例）；SC-001、SC-002、SC-005 的磁盘写满、SC-006 涉及 Windows 桌面的部分在打包机上记"未测"并写明原因，SC-004 只记"Mac 实例 → Windows 实例"的用时作参考；SC-007 在三台 Mac 上按 `DOC.md` 的复测步骤全部重做（需停掉 Mousehop，按用户安排的时段），其中包含 D11 改变的 Mac 之间断网行为
  - 状态（2026-12-22）：部分：SC-003 通过，SC-004 的 Mac 到 Windows 方向通过；SC-007 与其余各项要有人在桌面前操作，见 acceptance.md 第 8 节
- [x] T077 `research.md` 未核实事项 U1–U14 逐条写结论：已确认、已否定（采用了哪条退路）、未测
  - 结果（2026-12-22）：见 acceptance 第 9 节
- [x] T078 Windows 打包机 A、B 层：按 `quickstart.md` 第 4 节的前提与第 1 步，在本机交叉编译测试程序后拷到打包机的单独测试目录运行（进程级的 `TEMP`、`TMP`、`LOCALAPPDATA` 指向测试目录；用 `--skip` 排除一切会碰剪贴板或建窗口的测试），结果与收尾四项核对写进 `acceptance.md`
  - 结果（2026-12-22）：见 acceptance 第 3 节
- [x] T079 [P] Sonnet：改 `README.md`——Windows 支持文件拖拽与粘贴的范围；已知限制（受控文件夹访问、只开后台时看不到通知、拖进程序窗口为实验性、标签页、D1、D2、D7、D9、D11 的云端占位文件误判、D12 的接收文件夹位置）
  - 结果（2026-12-22）：已完成（Sonnet），主 Agent 审过
- [x] T080 [P] Sonnet：改 `DOC.md`——Windows 的实现说明（试探窗口、辅助进程、发布方式）、与旧版本共存、测试接缝 L09–L11、dummy 指令
  - 结果（2026-12-22）：已完成（Sonnet），主 Agent 审过
- [x] T081 主 Agent 最终质量门（第 1 节全部命令，含测试程序交叉编译），与 T001 的基线对比，写进 `acceptance.md`
  - 结果（2026-12-22）：见 acceptance 第 10 节
- [x] T082 Opus（未参与实施）：只读复核全部改动与 `acceptance.md`，重点是 FR-026（Mac 行为不变）、FR-019（无残留）、FR-025（不泄露来源路径）、`cfg` 收紧、按键成对；发现的问题列表交主 Agent
  - 结果（2026-12-22）：见 acceptance 第 6 节
- [x] T083 主 Agent 提交：提交前扫描本次改动与 `specs/005-windows-file-transfer/` 有无真实主机名、电脑名、地址、指纹、账号、用户文件名；只提交，不推送、不打安装包（Q14）
  - 结果（2026-12-22）：随第 3 轮提交；扫描通过

---

## Dependencies & Execution Order

- **Phase 1** 在 003 提交之后：T001 → T002 → T003。
- **Phase 2（第 1 轮）** 依赖 T003。包内顺序：T004 → T005、T006；T009 → T010、T011 → T012。T007、T008、T013、T014 各自独立。
- **Phase 3（第 2 轮）** 依赖 Phase 2 合并。包内顺序：T015 → T016、T017（各自先在 `windows.rs` 声明模块）→ T018 → T019；T023 → T024 → T025、T026、T027；T028 → T029、T030（T030 引用 T024 先写出的 `win_helper::main()` 空函数，这是两个包之间唯一的跨包依赖：T024 开工后先提交这个空函数，T030 才能编译）；T031 → T032、T033（T031 加了新变体后，`roamkey-gtk/src/lib.rs` 的 `dispatch_event` 要等 T033 才编译得过，同一执行者连做）。T020、T021、T022 各自独立。
- **Phase 4（第 3 轮）** 依赖 Phase 3 合并：T034 → T035（同一执行者，`receive_drop` 改名与调用处一起改）；T036 → T037（同一执行者）；T038–T042 各自独立；T043 在本轮其余任务合并之后串行。
- 复核时（2026-12-21）检查过：任务之间的依赖没有环；每条实现任务提到的文件都在 `plan.md` 的文件清单里；同一轮内不同工作包的文件不重叠。
- **Phase 6–11（验收）** 依赖 T043。本机与 Windows 无桌面的部分白天可做；需要停掉 Mousehop 的三台 Mac 实测与需要桌面会话的部分按用户安排。
- **Phase 12**：T075–T078、T084、T085 依赖验收（T075 用 T084、T085 的结果）；T079、T080 可与验收并行（依赖 T043）；T081 在 T079、T080 之后；T082 在 T081 之后；T083 在 T082 的问题处理完之后。

### 同一轮内的文件不重叠

见 `plan.md` 的"实施编排"表。跨轮会再次改到的文件：`roamkey/Cargo.toml`（T006、T023）、`roamkey/src/file_transfer/mod.rs`（T003、T028、T034）、`roamkey/src/file_transfer/drag.rs`（T028、T034）、`input-capture/src/windows/event_thread.rs`（T011、T018）、`input-capture/src/lib.rs`（T011、T019）、`input-capture/src/windows.rs`（T016、T017、T019，同一执行者）；`roamkey-gtk`（T033 改 `src/lib.rs`，T042 改 `resources/*.ui`，不是同一文件）。

### 并行示例

```text
第 1 轮同时开始：T004（Opus）、T007（Sonnet）、T008（Sonnet）、T009（Opus）、T013（Sonnet）、T014（Sonnet）
第 2 轮同时开始：T015（Opus）、T020（Sonnet）、T021+T022（Sonnet）、T023（Opus）、T028（Opus）、T031（Sonnet）
第 3 轮同时开始：T034（Opus）、T036（Opus）、T038–T040（Sonnet）、T041+T042（Sonnet）
```

## 修订提案 A：Mac 接收文件改为后台进行（2026-12-23）

设计见 `plan.md` 的同名一节，接口见 `contracts/interfaces.md` 第 9 节。

### 实现

- [x] T086 [US7] `roamkey/src/file_transfer/drop.m`：桌面与访达的落点判断（9.1）
- [x] T087 [US7] `roamkey/src/file_transfer/finder.m`：`mh_finder_drop`、`mh_finder_paste_folder`
- [x] T088 [US9] `roamkey/src/file_transfer/window.m`：传输小窗（9.3）
- [x] T089 `roamkey/build.rs`：编译两个新文件
- [x] T090 [US9] `scripts/test-macos-transfer-window.m`：小窗的离屏检查
- [x] T091 [US9] `roamkey/src/file_transfer/transfers.rs`：登记、取消、小窗管理（9.4）
- [x] T092 [US7] `roamkey/src/file_transfer/place.rs`：放入文件夹（9.5，BUG-A4）
- [x] T093 [US8] `roamkey/src/file_transfer/mod.rs`：粘贴流程、同时进行、退出收尾（9.6）
- [x] T094 [US7] `roamkey/src/file_transfer/drag.rs`：拖拽流程（BUG-A1、BUG-A2）
- [x] T095 [US7] `roamkey/src/file_transfer/drag/macos.rs`：访达落点、辅助进程入口（9.2）、保留文件
- [x] T096 `roamkey/src/file_transfer/drag/pending.rs`：待清理清单扩大到 macOS
- [x] T097 `roamkey/src/file_transfer/failure.rs`：三个新原因，去掉“已删除”一类
- [x] T098 `roamkey/src/notify.rs`、`scripts/dev-instance.sh`：L11 新记录与 L13、L14（9.7）
- [x] T099 [US9] `roamkey-i18n/locales/<语言>/notify.ftl`，18 份各改同样的键（9.8）：en、zh-Hans、zh-Hant、es、ar、id、pt-BR、fr、ja、ru、de、it、nl、pl、tr、vi、ko、hi
- [x] T100 [US8] `roamkey-i18n/locales/<语言>/shell.ftl` 与 `build-aux/macos/<语言>.lproj/InfoPlist.strings`，同样 18 份：`macos-usage-apple-events`
- [x] T101 [US8] `build-aux/macos-lsui-element.plist`：英文授权说明
- [x] T102 `docs/GUIDE.md`：使用说明与限制
- [x] T103 `DOC.md`：实现说明、L13、L14
- [x] T104 `roamkey/CHANGELOG.md`：变更记录

### 验证（写入 `acceptance.md` 第 12 节）

- [x] T105 US7-1、US7-2 传输中继续操作、关掉窗口（真实访达）
  - 状态（2026-12-24）：macOS 15.7.7 上的真实访达：每次传到一半时滚动、单击、切换程序、关掉目标窗口，33 次都到位；另有传输中按键 3 次。见 `acceptance.md` 12.4。
- [x] T106 US7-3 与 SC-A01：三种视图、空与非空、子文件夹、桌面、外接硬盘（含 exFAT）
  - 状态（2026-12-24）：三种视图的空与非空、子文件夹、桌面、APFS 与 exFAT 磁盘映像各 3 次，都到位。真正的移动硬盘没有测。见 12.4、12.8。
- [x] T107 US7-4、SC-A04：断网、取消、退出各 3 次，目的地没有残留
  - 状态（2026-12-24）：用防火墙真正切断网络 3 次（Windows 是来源）；结束来源、冻结来源与取消各 3 次，接收途中 SIGINT 2 次、SIGTERM 1 次、SIGKILL 1 次，目的地都没有残留；往另一块盘复制到一半时取消、SIGTERM、SIGINT、SIGKILL 各 1 次，看得见的位置都没有残留。见 `acceptance.md` 12.2、12.3。
- [x] T108 US8-1 按一次 ⌘V，传完自动放入（真实访达）
  - 状态（2026-12-24）：三种视图的空与非空、分栏里选中的子文件夹、exFAT 磁盘映像共 8 项，每次只按一次，都到位。见 12.4。
- [x] T109 US8-2 传输中又复制了别的内容
  - 状态（2026-12-24）：本机两份实例上通过：两份都到。见 12.2。没有在真实访达上单独测。
- [x] T110 US8-3 不允许控制访达时按原方式处理
  - 状态（2026-12-24）：第一次询问就被拒绝（系统对另一个测试程序的真实答复）、以前已经拒绝过（替身答复）各 2 次，询问出错（沙盒）1 次，都按原方式处理。没有操作系统的真实弹窗。见 12.4、12.8。
- [x] T111 US9-1、US9-2、US9-3 小窗显示进度、完成与失败，不抢键盘
  - 状态（2026-12-24）：真实小窗：看得见、可取消、完成写明去处，最前面的程序与键盘焦点没变；失败说明在“拖进别的程序”里核对。见 12.4。
- [x] T112 US9-4 系统通知全部关闭时照样显示
  - 状态（2026-12-24）：用沙盒让接收端完全不能发系统通知，在真实访达上重跑小窗与“没有放成”的场景，9 项都通过。没有改动系统设置里的通知开关。见 12.4、12.8。
- [x] T113 FR-A03 其他程序没放成时文件保留
  - 状态（2026-12-24）：其间滚动了一下：没有交给程序，文件保留，按“在访达中显示”后访达打开了那个文件夹。见 12.4。
- [x] T114 FR-A05、FR-A06 同时传输，键鼠不停顿
  - 状态（2026-12-24）：一次粘贴途中又复制别的并粘贴，两份都到；两份同时拖，只取消第一份，3 次都正确；传 1.5 GB 时鼠标事件最大间隔 20 毫秒（开工前 13 毫秒）。见 12.2。
- [x] T115 边界：目的地中途被删、正在改文件名时按 ⌘V
  - 状态（2026-12-24）：目的地中途被删、改名：本机两份实例上通过；正在改文件名时按 ⌘V：真实访达上通过。见 12.2、12.4。
- [x] T116 SC-A02 1 GB 拖拽与粘贴各 5 次
  - 状态（2026-12-24）：真实访达上拖拽、粘贴各 5 次，都到位且内容一致。见 12.4。
- [x] T117 FR-A08、SC-A05 Windows 与 Linux 的编译检查与测试；打包机测试与新旧版本互传
  - 状态（2026-12-24）：三种 Windows 编译检查与 Linux clippy 没有新增告警；Linux 与 Windows 的失败项都属于长文字剪贴板任务（006）；打包机互传 46、33、40 项全过；最终提交的代码重测 40、33、40 项全过，两种系统的单元测试没有失败。见 12.1、12.3。
- [x] T118 全部检查与基线对比
  - 状态（2026-12-24）：见 12.1。
- [x] T119 未参与实施者只读复核
  - 状态（2026-12-24）：四轮，都没有必须先改的；建议与说法超出证据之处已处理。见 `acceptance.md` 12.7。
- [x] T120 提交前扫描真实设备信息；只提交自己的改动
  - 状态（2026-12-24）：扫描没有命中；提交只含本任务的改动，不含长文字剪贴板。
