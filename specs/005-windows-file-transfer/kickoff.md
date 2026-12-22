# 005 开工说明（T002 复查结果）

> 主 Agent 的决定（2026-12-21，**用户没有看过**）：
>
> - 第 1 节 K1–K7 全部采纳。本文与 `plan.md`、`tasks.md`、`contracts/interfaces.md` 里的实现安排不同时，以本文为准；需求含义没有变化。
> - 第 5 节第 1 条（文件从相邻的 Windows 或 Mac 带回主控端、但光标当初不是从本机边缘直接进入那台）：本 feature 只补一条失败通知（归"其他"类），不做到"能带回"；随 T034–T036 实现，两种系统一样。
> - 第 6 节的分组采纳，但**不使用 worktree**：任务规定直接在当前目录、当前分支开发。三组按文件归属分工；因别人的半成品编译不过时等一两分钟重试。

- 对照对象：提交 `fc67166` 加工作区未提交改动（003 第 3 轮）。003 的联测与验收还在进行，`roamkey/src/{service,capture,emulation}.rs` 的行号在 003 提交前仍可能小幅移动，动手前用文中的函数名再定位一次。
- 只读了代码与文档，没有编译、没有运行。标"推断"的是读代码推出来的，没有编译验证。
- 只列有变化或容易踩坑的；没有提到的条目与原文一致。
- **"开工前必须改方案"的 7 条在第 1 节**，先看这一节。

## 1. 开工前要先定下来的（影响多个任务）

| # | 问题 | 依据 | 建议 |
| --- | --- | --- | --- |
| K1 | **文件清单漏了 `roamkey/src/connect.rs`**。`may_send_drag`（454–457）、`may_receive_drag`（459–462）和测试 `drag_permissions_follow_the_file_gates`（1687）都在 macOS 的 `cfg` 下，而 `capture.rs:1994`、`2244` 要用它们 | T036 放宽 `capture.rs` 后，Windows 会因找不到这两个方法编译不过 | 把 `connect.rs` 这三处并入 T036；plan 的文件数由 42 改为 43 |
| K2 | **第 1 轮的 T011 会让 `roamkey` 在 Windows 上编译不过**。`capture.rs:2962–2963` 的 `match &event` 是穷尽匹配，`CaptureEvent::FileDrop { .. } => unreachable!()` 这一支只在 macOS 下存在；T011 让 `FileDrop` 在 Windows 上也存在后就缺一支 | 与"第 1 轮结束三种 Windows 检查都通过"冲突 | T011 顺带放宽 `capture.rs:2962` 这一处 `cfg`（只改这一处；第 1 轮没有别的包碰 `capture.rs`） |
| K3 | **第 1 轮的 T005 改了三个函数的签名，但调用处不在它的文件清单里**。`drag.rs:113`（`write_archive`）、`drag.rs:272`（`read_drag_archive`）、`mod.rs:762`（`read_archive`）、`mod.rs:848`（`write_archive`）、测试 `mod.rs:1077` | macOS 上也编译不过 | T005 的清单加上 `drag.rs`、`mod.rs`，只做最小的调用处适配（传 `LinkMode`、取 `.roots`）；改名与链接通知仍留给 T028、T034。第 1 轮没有别的包碰这两个文件 |
| K4 | **第 1 轮的新模块互相依赖，不是"互不等待"**：`failure::renamed_text` 用 `names::Rename`；`helper_proto::reason_of` 用 `failure::Reason`；`archive.rs` 用 `failure::{error, Reason}` 与 `names` | contracts 4.1–4.6 的签名 | T003 不建空文件，改为先放好类型：`names::{NameRules, Rename}`、`failure::{FailureKind, Reason, error()}`（`error` 与它的负载类型一并写好）。之后各包真正可并行 |
| K5 | **dummy 的 `dragfiles` 做不出"被控端带文件返回"**。contracts 2.1 规定替身恒为 `New { selection, replay: false }`，这样 `crossed()` 进入 `Carry`、返回 `None`，`Begin.returning_files` 就是 `None`，主控端收不到 `FileReturn` | 与 quickstart 3.4、4.4，plan 验证表 US2-2、US2-3 矛盾：这两条照现文档必然失败 | 加一种写法表示回放的按压，例如 `dragfiles-back <路径>`；`set_test_selection` 改收 `(Selection, replay: bool)`。被控端脚本用它 |
| K6 | **dummy 走 `file_drag::crossed()` 会在开发机上发出真实的 Esc**，还会弹出真实拖影。现有 `crossed()`（`file_drag.rs:176` 起）直接 `event.post(HID)`；拖影由 `capture.rs:1989` 的定时器和 `emulation.rs` 起 `--roamkey-native-drop --preview` 子进程 | 违反"实例不碰真实键鼠、不弹窗口"；在打包机上还会启动辅助进程 | (a) 选择来自 `set_test_selection` 时，`crossed()` 不调用平台的撤销；(b) 设了 L09，**或采集后端是 dummy**，`Preview::show` 只记 L11、不起子进程，所有系统都这样。只看 L09 不够：quickstart 4.3 里作主控端的 Windows 实例只设了 L04 |
| K7 | **`#[implement]` 需要直接依赖 `windows-core`**。`windows-implement` 0.60.2 展开成 `::windows_core::…`（`src/gen.rs:72` 起），现在没有任何包直接依赖它 | T015、T023 只写了给 `windows` 加特性 | 在 `input-capture`（T015）与 `roamkey`（T023）的 Windows 依赖里加 `windows-core = "0.61"`。锁文件已有 0.61.2（MIT OR Apache-2.0），不新增包；不能写成 0.62，否则与 `windows` 0.61.3 的类型对不上 |

## 2. 003 交付后的实际结构（供 T009–T012、T018、T035–T037）

### 2.1 Windows 事件线程 `input-capture/src/windows/event_thread.rs`（905 行）

`check_client_activation`（399–512）里的顺序，新逻辑要插在标 ★ 处：

1. 非 `WM_MOUSEMOVE` 直接返回"是否在抓取"（400–402）
2. 更新 `PREV_POS`（406）；已在抓取就返回；`HOST_LOCKED` 返回
3. `display_util::entered_barrier`（427）；该边没有登记就返回
4. **只报告的边**：`REPORT_ONLY` 判断（443–468），先 `clamp_to_display_bounds` 并写回 `PREV_POS`（449），限流后发 `EdgeReport`，返回。不抓取
5. 进入修饰键 `CROSSING_MODIFIERS`（470–476）
6. ★ 按着左键时的试探与 `file_drag::crossing()` 放在这里
7. `ACTIVE_CLIENT.replace`（479）→ `ENTRY_POINT` → 比例 → `Begin`（**498**，原文写约 454）→ `host_modifier_snapshot`

- `ClientUpdate` 现有四种：`Create`、`Destroy`、`SetCrossingModifier`、`SetReportOnly(Position, bool)`；处理在 `update_clients`（749）。
- 线程消息不看消息编号，只看 `wParam`（312 起），与 `RequestType`（105–109，取值 0–2）对应。撤销消息加一个 `RequestType` 取值即可；在钩子过程里用 `GetCurrentThreadId()` 投给自己。
- 坐标比例在 `display_util::normalized_cursor`（37 行起），接口不变。

### 2.2 `CaptureEvent`（`input-capture/src/lib.rs`）

- `Begin`（77–82）字段：`cursor`、`normalized_cursor`、`returning_files`。`FileDrop` 在 90–94，`Display` 在 120，另有 `EdgeReport { normalized_cursor }`（106）。
- 构造 `Begin` 的全部位置：
  - `event_thread.rs:498`
  - `macos.rs:1334`
  - `dummy.rs` **四处**，`cfg` 在 351（虚拟桌面碰边 `edge_event`，003 新增）、403、415、551
  - `lib.rs` 测试六处，`cfg` 在 1627、1766、1790、1814、1859、1913
- `roamkey` 里没有构造 `CaptureEvent::Begin` 的地方，只有匹配；带字段匹配 `returning_files` 的是 `capture.rs:2581`。

### 2.3 主控端换目标与"带着文件换目标"

- `route.rs:270`：`HeldButtons { None, Plain, HostFileDrag }`；`ExitContext`（280）有 `routable`、`cooling`、`buttons`、`supports_file_drag`、`modifier_ok`；判定在 `decide_exit`（336，第 4 前提在 361–366）。
- `capture.rs:741` `held_buttons(host_file_drag, &peer_pressed_buttons)`：文件拖拽优先于对端按键。
- **003 的"带着文件换目标"代码已经做成，没有实测**（003 验收草稿 U5）。整段逻辑不分系统，唯一的 `cfg` 在 `capture.rs:3516–3519`：macOS 取 `file_drag::preview().is_some()`，其余系统恒为 `false`。
- 换目标时不清 `Carry`（`leave_active_peer`，3215 行附近，注释写明不动正在带的文件）；松手后 `FileDrop` 按"当前目标"投递（2691–2697），不是按抓取的那条边。

### 2.4 被控端 `incoming`（`service.rs`）

- 类型是按地址一张表，每台一个 `Incoming { fingerprint, addr, session, pos, barriers: Vec<IncomingBarrier> }`（989–1006）；`IncomingBarrier { handle, side, kind }`，`kind` 为 `BarrierKind::{Return, ReportOnly}`。
- 按边界编号找：`incoming_barrier(handle) -> Option<(&Incoming, IncomingBarrier)>`（3451）；按地址找：`self.incoming.get(&addr)`。
- `Return` 对应 `CaptureType::EnterOnly`，`ReportOnly` 对应 `CaptureType::ExitReport`。**只有 `EnterOnly` 接受 `returning_files`**（`capture.rs:2580–2600`）；`ExitReport` 在这之前就处理完了。所以 Windows 的试探只该发生在非只报告的边。

### 2.5 回放端

- `EmulationRequest::Release`（482）现有字段：`addr, session, handover, drag, side, fraction`。`Emulation::send_leave_event` 已带这些参数（调用处 `service.rs:2604`）。
- 离开事件由 `release_leave_event`（315）决定：带文件优先发 `FilePreview{return_offer}` 或 `FileReturn`，否则才是 `EdgeExit`、`HandoverLeave`。这段不分系统，不用改。
- `consume_input` 在 708；粘贴过滤是每个地址一个 `PasteFilter`，用 `or_default()` 建（713）。

### 2.6 主循环（`service.rs:1302` 起的 `tokio::select!`）

拖放相关分支：`capture.event()` 里 1334 的 `ICaptureEvent::FileDrop`（无空格写法）→ `drop_files`；`emulation.event()` → 2078 的 `EmulationEvent::FileDrop`；`file_transfer.event()` → `handle_transfer_event`（2332 附近）。V11 的通知接收端要在这里加一个分支。

## 3. `cfg` 清单（现在的行号）

"放宽"指改为 `any(target_os = "macos", windows)`；`not(...)` 的同步改为 `not(any(...))`。

**`roamkey/src/capture.rs`（T036）**
- 放宽：38、56、75、82、222、926、1753、1972、1989、2043、2228（无空格）、2494、2580、2682、2702、2713、2735、2822、2962（见 K2，第 1 轮先改）、3065、3135、3142、3197、3516、3518（`not`）、3734、3762、3790
- **不要放宽**：231、948、3580、3585、3590、3743（`user_activity`，macOS 的防休眠，类型在 `macos_power`）；1511、2849、4799（Command 当作 Ctrl）。contracts 4.10 说"全部放宽"，照做会编译不过或改变行为

**`roamkey/src/emulation.rs`（T037）**：458、842、844、1144（无空格）、1258、1566（无空格）、1747，全部放宽。

**`roamkey/src/service.rs`（T035）**：898、922、937、1334（无空格）、1829、2078、2315、2371、2386（`not`）、2477、2544、2546、2557、2564、2569、2602（`not`）、2613，测试 4128、4155、4183、4423。2371 与 2386 不是单纯放宽，要分成 macOS、Windows、其他三支。

**`roamkey/src/connect.rs`（并入 T036）**：454、459、1687。

**`roamkey/src/file_transfer/mod.rs`**：25、61、319、341、926（T028 的五处，行号与原文一致）；693、695（目录）、1252（能力位测试）、1326、1383、1454（三条拖拽测试）归 T034。`archive.rs`：219、393。

**其他**：`notify.rs` 9、20、28、44；`lib.rs:38`；`main.rs:50`；`roamkey-proto/src/lib.rs:86`；`input-capture/src/lib.rs` 28、80、90、120 与 2.2 节的测试六处；`clipboard.rs` 95、97、121、145、334、347、386。`input-capture/src/lib.rs:32` 的 `pasteboard_files` 保持 macOS 专属。

## 4. 按任务

### 第 0 轮

**T001**：前提"003 已提交"目前不成立（第 3 轮改动还没提交，003 的验收记录还在写）。基线要等 003 提交后再取。

**T003**
- 原文：只建空文件 → 按 K4 改为放好共用类型。
- `input-event/src/lib.rs` 已有同类常量 `MACOS_KEEP_AWAKE_EVENT_TAG`（42 行），新常量放它旁边。`WINDOWS_EMULATION_TAG` 是 64 位值，三种 Windows 检查都是 x86_64，不用截短。

### 第 1 轮

**T004 / T006**
- 顺序写反了：`names.rs` 的 NFC 要用 `icu_normalizer`，**先做 T006 再做 T004**。
- `Cargo.lock` 里 `icu_normalizer` 只有 2.2.0 一个版本，许可证 Unicode-3.0；默认特性带 `compiled_data`，直接用默认特性即可。
- `roamkey/Cargo.toml` 的 macOS 依赖段 003 新加了 `objc2` 系列，`tempfile` 仍在这一段的第一行；只搬 `tempfile`。

**T005**
- 调用处见 K3；`ContainsLink`、`PathTooLong` 的错误构造见 K4。
- `sanitize` 在 174，`unpack` 在 227，链接判定在 `KIND_SYMLINK if !allow_links`。`error(ContainsLink)` 的 `ErrorKind` 建议保持 `InvalidData`：测试 408 行断言的就是它，`receive_drop` 现有的按种类选文字也不变。
- 测试需要显式传入规则（在 macOS 上测 Windows 规则），给 `unpack` 加规则参数，公开函数用 `NameRules::local()`。
- 第 1 轮没人读 `renames`、`skipped_links`，按约定加 `005-R3` 标记。

**T007**
- **"对方拒绝"会被误判成"没有写入权限"**：`check_status` 对 `STATUS_DENIED` 返回 `ErrorKind::PermissionDenied`（`mod.rs`，"peer does not send files to this device"），research R09 又规定 `PermissionDenied` → `NotWritable`；而 data-model E07 要求"对方没开文件发送、标识过期"归 `Other`。不能靠 `raw_os_error()` 区分，因为 `tempfile` 的错误会包一层、丢掉原始错误码。
  - 建议：`Reason` 加 `PeerRefused`（归 `Other`），T034 在 `check_status` 里改用它构造，`ErrorKind` 仍为 `PermissionDenied`（`mod.rs` 三处测试断言这个种类）。
- `renamed_text` 只返回文字，但 L11 的 `renamed` 记录要写 `listed`、`more`（contracts 7.3）。建议返回 `(String, listed, more)`。

**T008**：只依赖 `failure::Reason`，见 K4。

**T009 / T010**
- `file_drag.rs` 的类型和函数与 contracts 2.1 一致，都还在：`Press`、`Release`、`Crossing`、`CANCEL_TAG`、`arm_return`、`preview`、`cancel`、`down`、`up`、`crossing`、`crossed`。`read_drag` 搬过去改名 `probe`，测试 `drag_board_requires_a_fresh_file_list` 跟着搬。
- `macos.rs` 的使用处：496 附近（Destroy）、1119、1147、1186、1198、1203–1226、1306、1332、2837、2896。签名不变就不用动。
- 注意 `crossing()` 返回 `None` 有两种意思："没按着键"和"按着但不是文件"。macOS 靠 `LeftMouseDragged` 区分；**Windows 的 `WM_MOUSEMOVE` 不带按键信息**，平台一侧必须自己知道左键是否按着（见 T018）。建议顺带加 `pub(crate) fn held() -> bool`，或在 T018 里用线程局部变量记。
- `carrying()` 与现有的 `preview().is_some()` 含义相同（都含 120 秒判断）。加了之后由 T036 替换 `capture.rs:3517`，不要并存两种写法。
- `PRESS` 是进程全局的。`dummy.rs` 的测试一旦也用它，会和 `file_drag` 的测试并发干扰，用一把测试专用的锁串行。

**T011**
- `event_thread.rs` 的位置是 **498**，不是 454。加上 K2 的 `capture.rs:2962`。
- 放宽后 `dummy.rs` 四处立刻缺字段，Windows 编译不过，T011 与 T012 必须同一次交付。

**T012**
- 四处构造（多了 351 的虚拟桌面碰边）。`dragfiles`、`dragtext` 应同时对脚本的 `begin` 和虚拟桌面碰边生效，否则设了 `ROAMKEY_DUMMY_SCREEN` 的实例用不了。
- `parse_line` 先按 `#` 截断、再按空白拆词，路径里有空格或 `#` 会坏。`dragfiles` 要在拆词之前单独取整行剩余部分。
- 只发事件不够，还要驱动 `file_drag` 的状态：
  - 抓取中 `button 272 down` 要调用 `file_drag::down(Some(pos))`，否则主控端的 `arm_return` 不成立（它要求状态是 `Forwarded(抓取的那条边)`）。
  - `key 1 down` 要调用 `file_drag::cancel()`；`button 272 up` 与 `drop` 都走 `file_drag::up()`。
  - 文件返回后上层已经 `release`，脚本的 `capturing` 变成 `None`，其余指令会被跳过；`drop` 必须在这种状态下仍然有效，发 `FileDrop { local_point: Some(..) }`。`capture.rs:2684–2692` 靠 `local_point` 区分本机落点。
- quickstart 3.4 主控端脚本要补 `button 272 down`，否则收不到返回的文件。
- K5、K6 的改动在这里落地。

**T013**
- 原文"`PasteFilter::new` 按本机系统选择"：**没有 `new`**，它是 `#[derive(Default)]`，`emulation.rs:713` 用 `or_default()`，`mod.rs:1237` 用 `default()`。按 contracts 4.9 做（`classify` 内部取 `local()`，另加 `classify_with`），不要引入 `new`。
- 文件内三条现有测试用 Meta 调 `classify`，交叉编译到 Windows 上会失败，要改用 `classify_with(.., Meta)`。`mod.rs:1237–1240` 那条不受影响（未布防，全部放行）。

**T014**
- `TestRecord::Notice { kind, count }` 缺 contracts 7.3 要求的 `listed`、`more`，要补字段。
- `peer_unsupported_message` 现在的 `cfg` 是 `any(target_os = "macos", test)`，放宽后写 `any(target_os = "macos", windows, test)`；它在 Windows 上第 3 轮前没人用，加 `005-R3`。文件头和函数注释里"只有 macOS"的说法一并改。

### 第 2 轮

**T015**：加 `windows-core = "0.61"`（K7）。003 没有改 `input-capture/Cargo.toml` 的 Windows 特性，原文列的六个特性都还缺，都存在于 0.61.3。

**T016 / T017**
- `windows.rs` 现在只声明 `display_util`、`event_thread`。
- `crossing()` 是没有参数的自由函数，而 `ProbeCell` 由钩子线程持有的 `DropProbe` 拥有。两者之间要有一个取得途径，建议在钩子线程放一个线程局部的 `Arc<ProbeCell>`（`crossing()` 只在钩子线程调用）。其他线程（Windows 上的 dummy）取不到时返回 `None`。

**T018**（风险最高）
- 插入位置见 2.1 的 ★。只报告的边在更前面已经返回，天然不走试探。
- **`PREV_POS` 必须夹回屏内**：不越界时（等待试探、不是文件）要像只报告分支那样 `clamp_to_display_bounds` 后写回 `PREV_POS`（参照 443–449）。否则下一次移动的"上一个位置"已在屏外，`entered_barrier` 不再触发，用户一直往外推也越不过去，试探结果永远用不上。修饰键分支（470）现在就没有夹回，不要照抄它。
- 左键是否按着：用线程局部变量在 `WM_LBUTTONDOWN/UP` 里记，并在判断时用 `GetAsyncKeyState` 复核；钩子被系统摘掉重装时会漏掉抬起，只靠变量会让光标从此越不过边缘。
- 左键抬起要在 `mouse_proc`（514）的"没有在抓取就放行"之前处理：文件返回主控端后已经不在抓取，但这次抬起仍要吞掉并发 `FileDrop { local_point: Some(pt) }`。
- 带标记的注入事件要在 `kybrd_proc`（542）的最前面放行，早于 `update_host_modifier_state`，否则重放的 Ctrl 会弄乱 `HOST_MODIFIERS`。
- `returning_files` 有值时不要再发修饰键快照（macOS 1339 附近同样处理）。
- 要调用 `file_drag::cancel()` 的地方，对照 macOS：销毁正在抓取的边、锁屏（`window_proc` 的 `WTS_SESSION_LOCK`）、钩子重装、线程退出。**普通的 `Release` 不要取消**，文件返回正是经过它。
- `FileDrop` 与 `Begin` 用 `try_send_event`，不能阻塞钩子。

**T019**：无变化。`lib.rs` 的 `mod windows` 在 44–45 行，仍是私有的。

**T020**：四处 `dwExtraInfo` 行号仍是 268、304、321、345。

**T021**：Windows 轮询间隔是 500 毫秒；`GetClipboardSequenceNumber` 预检加上后可以与 macOS 一样用 100 毫秒，但原文没要求，不要顺手改。L10 的判断要放在 `Clipboard::new()` 之前，L04 优先。

**T023 / T024**：加 `windows-core`（K7）。`Cargo.toml` 的 `Win32_UI_WindowsAndMessaging` 003 已经加了（取壁纸用），不要重复；research R15 的表把它列为新增。

**T028 / T029 / T030**
- `receive_into` 现在是 7 个参数（末尾 `x, y`），`Target::App` 是结构体变体。改签名会让 `mod.rs` 的三条测试编译不过（调用处 1358、1429、1473），所以 **T028 对 `mod.rs` 的改动不止五处 `cfg`**，还要改这三处调用。
- contracts 4.4 的 `receive_into` 要 `&Notices`，而 `Notices` 按计划第 3 轮才由 T034 加。由 T028 先定义。
- **L09 要在与系统无关的核心里判断，且早于取光标位置**。contracts 4.4 的表只在 Windows 一列写了 L09，7.1 却写"所有系统"；`receive_drop` 现在一开头就读 `CGEvent` 光标。T029"原样搬走"不含 L09，本机的 C 层验证会全部落到真实桌面上。
- 能力位放在第 3 轮，第 2 轮 `drag` 在 Windows 上大量未使用，加 `005-R3`。

**T031–T033**
- V11 没有被占用（003 用到 V10）。
- `roamkey-gtk/src/lib.rs`：`needs_settings_window` 在 674，`dispatch_event` 在 692，末尾仍是逐个列举，没有通配。V11 仿照 V08：在 `main_window.handle_event` 之前提前返回，并在末尾的列举和 `needs_settings_window` 里各加一项。`main_window.rs` 有通配，不用改；命令行程序不用改。
- 托盘状态在线程局部的 `TRAY` 里，`install` 失败时为空，此时只写日志。

### 第 3 轮

**T034**
- `open_stream` 返回的流已经包着 002 加的 `Tracked<S>`（取消授权时中止）。`Idle` 包在它外面，不要替换它。
- `start_download` 无参数，来源电脑名要从服务层来。建议在 `offer_remote` 时传入并存进 `armed`：两处调用（`service.rs:2200`、`2288`）手上都有最初来源的指纹 `from_fingerprint`，经主控端中转时这样才显示真正的来源；用上游地址取名会显示成主控端。
- `check_status` 的 `PeerRefused` 见 T007。

**T035**
- 两处 `receive_drop` 调用现在在 2096（被控端收）与 2506 附近（主控端本机收），原文写 1641、2036。取名：前者用 `peer_display_name(&fingerprint, Some(addr))`（1808，不受 `cfg` 限制），后者用 `client_display_name(handle)`（1830）。
- **L10 必须在分系统之前判断**：`Staged` 的 macOS 分支（2371）会写真实粘贴板并重放 ⌘V。只在 Windows 分支里处理 L10，本机的粘贴验证就会碰用户的剪贴板。`no_clipboard` 的提前返回在 2365，L10 紧接其后。

**T036**
- 加 `connect.rs` 三处（K1）；3516–3519 合成一行 `carrying()`；不放宽的见第 3 节。
- 换目标的逻辑不用改。

**T038**：现有测试 2823 行只核对编组的两个能力位，不冲突。

**T041**：脚本 189 行起的变量列表加 L09–L11；`check_isolation`（127）里的日志标记是写死的，L10 时换成另一句。`ROAMKEY_DEV_REAL_CLIPBOARD=1` 与 L10 同时设置时应拒绝启动。

**T042**：位置确认仍是 `client_row.ui:178–180`、`key_row.ui:124–126` 的 `file_receive_row`，两处说明文字相同、仍是英文。C10 成立。

**T039、T040、T043**：无变化。T043 要核对 `file_drag` 的 Windows 临时实现已删。

## 5. 对需求含义的影响（要主 Agent 决定）

1. **相邻的 Windows 也可能带不回文件，而且用户得不到提示。** 主控端只接受"当初从本机边缘直接进入的那台"带回的文件（`capture.rs:2244–2258`，`grab_handle == Some(handle)`）。如果光标是先进 B、再经 B 换到 W，然后从 W 直接回主控端，即使 W 与主控端相邻，文件也会被丢下，只写一条日志；此时 W 上的本机拖动已经被 Esc 撤销。Mac 也一样，是 003 的现状。
   - 与 D7 不同：D7 只写了"不相邻的 Windows"，并说光标停在边内。这里是相邻的、光标也回来了、文件没了。
   - 与 FR-003、FR-020（失败要有通知）有出入。建议至少加一条通知，并把 D7 的说法补全；要不要做到"能带回"由主 Agent 定。
2. FR-007 的"带着文件换目标"依赖 003 的 U5，代码在、没有实测，验收记录里照实写。
3. 50 MB 通知时机（D5）与 D7 两条待用户决定的问题仍未答复，不阻塞第 1 轮。

K1–K7 都是实现安排的改动，不改变需求含义。

## 6. 第 1 轮并行分组

文件层面不重叠，但 T004–T008、T013、T014 都在 `roamkey` 这一个包里，谁写到一半都会让别人编译不过；`input-capture` 改到一半也会影响 `roamkey`。003 第 2a 轮已经遇到过。

| 组 | 执行者 | 任务与顺序 | 文件 |
| --- | --- | --- | --- |
| A | Opus | T006 → T004 → T005 | `roamkey/Cargo.toml`、`names.rs`、`archive.rs`，`drag.rs` 与 `mod.rs` 的调用处（K3） |
| B | Sonnet | T007 → T008 → T014 → T013 | `failure.rs`、`helper_proto.rs`、`notify.rs`、`paste_filter.rs` |
| C | Opus | T009 → T010 → T011 与 T012 一起交付 | `file_drag.rs`、`file_drag/macos.rs`、`input-capture/src/lib.rs`、`dummy.rs`、`event_thread.rs:498`、`capture.rs:2962`（K2） |

- 三组可以同时开工，前提是 T003 按 K4 放好共用类型。B 组四个任务都小，拆给四个执行者只会增加互相打断。
- 003 提交之后，建议每组用独立的 git worktree 和各自的 `CARGO_TARGET_DIR`，合并时再统一跑质量门。如果共用一个工作区，就约定只在自己的文件处于可编译状态时才让别人跑测试。
- 第 2 轮同理：T028–T030 与 T023–T027 都在 `roamkey` 里，T024 先交出空的 `win_helper::main()`。
