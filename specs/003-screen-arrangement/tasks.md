---

description: "屏幕排列画布 的任务清单"
---

# Tasks: 屏幕排列画布

**Input**: `specs/003-screen-arrangement/` 下的 `plan.md`、`spec.md`、`research.md`、`data-model.md`、`contracts/interfaces.md`、`quickstart.md`

**Tests**: 单元测试随各实现任务一起写（项目惯例是写在源文件内），内容见 `quickstart.md` 第 2 节；纯函数的任务在描述里写明要覆盖的测试。每条验收场景另有一条验证任务。

**Organization**: 实现任务按 `plan.md` 的"实施编排"分轮（Phase 2–5），每条任务标出它主要服务的用户故事；验证任务按用户故事分阶段（Phase 6–12）。一条任务原则上只动一个文件，新模块的声明另列一条；例外是为保持编译而做的机械补齐（两条收口任务 T027、T057，T031 顺带补的字面量，T054 顺带删的引用），它们在描述里逐个列出文件。

## 状态记录

- 生成日期：2026-12-21；同日按交叉核对修订并重新编号（共 90 条）。修订要点见 `plan.md` 开头与 research R14。
- 002 正在收尾，工作区是中间状态。第 1 轮在 002 提交之后开始；开始前由 T002 对照 002 提交后的代码再核一遍文件清单、类型名与行号。
- 未单列的生成文件：`Cargo.lock`（随 T034、T041 的依赖变化）；`specs/003-screen-arrangement/acceptance/` 下的截图与样本（由验证任务产出）。
- 执行者：实现任务由子代理完成（见 `plan.md` 的"实施编排"），本文件只由主 Agent 修改。
- 只对会在 macOS 上被编译检查到的代码负责：Linux 的采集后端不改；Linux 上才调用的新逻辑写成所有系统都编译的普通函数、运行时用 `cfg!(target_os = "linux")` 选择，在 macOS 上做单元测试（`plan.md` 的 Constraints）。
- 中间轮次暂时没人调用的新代码按 `plan.md` 增补 10 加 `#[allow(dead_code)] // 003-R3`，T057 统一删除。
- 2026-12-21 随 002 的"允许与忽略"修订改写了未完成的任务（research R15、`plan.md` 增补 13、14）：组状态（T023–T026）排在 002 修订合并之后；凡是标着"以 002 修订后的代码为起点，开工前复查行号"的任务，文中的行号是 002 修订之前的位置，开工前要按 `grep` 重新核对。已勾选完成的任务不改。任务总数不变，仍是 90 条。
- 2026-12-21 第 2a 轮余下各包的编排调整（主 Agent 的决定，任务内容不变）：002 修订已提交（`643c4de`），组状态包可以开工。余下的 T013、T015、T021–T026 都在 `roamkey` 这一个程序包里（T023、T024 在 `roamkey-ipc`，但会让 `roamkey` 里的字面量编译不过），几个执行者同时改，会互相让对方编译不过、单元测试跑不起来。所以不再"五个包并行、最后由 T027 统一补编译"，改为：T015 与 T021–T022 并行（文件不重叠、互不改对方用到的接口）→ T013 → T023–T026，每个包交回时全工作区都要能编译、测试通过；为此各包自己补上 `plan.md` 增补 8 清单里与它相关的那几处（原属 T027）。T027 放在最后，只核对清单、补剩下的。
- 002 验收记录里留给 003 评估的两件事（鼠标碰到边缘时连接恰好没有就绪就放弃这次进入；采集在普通释放时不通知后台）**不并入 T013**：它们不在本 feature 的需求里，T013 的改动已经很大。第 3 轮后台接线（T044）时再定要不要做；要做的话先补进需求文档的托管推导。
- 2026-12-21 回归中查出一处原有缺陷（不是 003 引入的，开发前的基线 `3ee6f5b` 里已经是这种写法）：后台的主循环每转一圈才重新登记一次"停止信号"的监听，信号如果在它正忙着处理别的事情时到达，就被吞掉、进程不退出。证据：失败那次里被停掉的实例日志没有退出记录（其余各份都有），测试脚本等 10 秒后只能强制结束它，于是它没有发出下线广播，主控端按广播的有效期（120 秒）才会把它去掉；诊断脚本在实例忙于处理请求时发停止信号，20 次里 8 次第一发没有反应、补发第二次后 0.03 秒内正常退出，不加压时 60 次全部一次退出。失败那一次是不是正好撞上这个窗口没有直接证据，只能说与之相符。002 验收记录 12.5 里"已停掉的电脑偶尔还留在列表里"当时推断是"退出时没等告别广播发完"，现在看更可能是同一个原因。修复单独提交（见 002 的 `tasks.md`），不并入本轮。
- 2026-12-21 第 2b 轮的编排（主 Agent 的决定）：六个包并行。`roamkey` 包里的三个（配置、广播、取壁纸）只用不带界面特性的命令自测，免得被界面包的半成品挡住；两行 `mod` 声明改为各包自己加（T037）。壁纸样本图 `specs/003-screen-arrangement/acceptance/wallpaper-*.{jpg,png,bmp}` 五张由主 Agent 用代码画出（渐变与色块，不含任何用户图片），供第 3 轮的多实例验证与截图使用。
- 2026-12-21 第 2b 轮代码（`fc67166`）的三套回归结果（两份以上隔离实例，dummy 后端，剪贴板隔离开着）：边界 30 项全过；补充 12 项全过；002 主脚本 140 项中 135 项通过、5 项失败。主脚本中途因会话中断停在"位置"一步，之后从这一步起补跑，两段合计。5 项失败里 4 项是第 2a 轮已写明的过渡期或设计变化（第 5 台有连接编号；重启后第 5 台不再问；腾出一侧后不自动连上；旧配置第一次启动时写一次盘），第 3 轮之后按 003 的行为改写。余下 1 项"发现结束时报告新增 1 台，其中 1 台等待允许"实际报告了新增 1、等待允许 0：新电脑启动后先观察 3 秒才广播自己归属哪台主控端，而发现在看到新电脑 4 秒后就收尾，那一次新电脑启动稍慢，主控端先收了尾，约 1 秒后才出现等待允许的提示。单独重跑 3 次都通过，看代码也与第 2b 轮的改动无关，是 002 就有的时序缺陷。修复并入 T044 的执行者（`roamkey/src/group.rs` 的 `update_round`，先补能复现的单元测试）。
- 2026-12-21 晚用户补充：后续开发任务可以给 Opus 5.6 与 Sonnet 5.6；全部做完后要打安装包（原话「对 最后肯定要打包」）。每个 feature 的提交仍只到本地分支。

## Format: `[ID] [P?] [Story] Description`

- **[P]**: 文件不同、没有先后依赖，可以并行
- **[Story]**: 主要服务的用户故事

---

## Phase 1: 准备

**Purpose**: 基线与核对

- [x] T001 在 002 提交之后，把开始本 feature 时的基线写入 `specs/003-screen-arrangement/acceptance.md`：所在提交；`cargo fmt --all -- --check`；`cargo clippy --workspace --all-targets --all-features --message-format=short` 的代码告警数；`cargo build --workspace`；`cargo test --workspace` 的通过、失败、忽略数；三种 Windows 编译检查（msvc 五包、gnu 无界面、gnu 带界面，命令见 `quickstart.md` 第 1 节）的结果与告警
- [x] T002 在 002 提交之后、第 1 轮开始之前，对照代码核对 `plan.md` 的文件清单与增补 8、9、11 列出的行号，以及 `contracts/interfaces.md` 引用的类型名与函数名（`GroupState`、`Action`、`KnownClient`、`DeviceTile`、`decode_proto_datagram`、`decode_listen_datagram`、`activate_client`、`send_targets_for`、`awaits_first_entry`、`hosts_seen` 等），并确认 `git status` 里本范围的文件都已没有 002 的未提交改动；有出入就更新 `specs/003-screen-arrangement/plan.md`、`contracts/interfaces.md` 与本文件（2026-12-21 对照提交 `840d646` 复查：`plan.md` 改 12 处、`tasks.md` 改 2 处、`contracts/interfaces.md` 无需改；没有判断不了的引用，设计与代码没有实质矛盾；工作区里本范围的源码只有 003 第 1 轮自己的改动，没有 002 的未提交改动）

---

## Phase 2: 第 1 轮——协议、排列、壁纸色块、采集抽象层

**Purpose**: 纯函数与接口，后面所有轮次都依赖它们。开始前 002 必须已经提交（T002）。

- [x] T003 [P] [US3] 修改 `roamkey-proto/src/lib.rs`：能力位 `CAP_GRID_V1 = 1 << 4`（无条件写入 `PROTOCOL_CAPABILITIES`）；`EventType` 追加 `ExitEdges`（32）、`ExitEdgesAck`（33）、`EdgeExit`（34）；`ProtoEvent` 三个新变体按 contracts 5.7 的形状，及 `Display`、`event_type`、定长编解码与 `decode_fixed_event` 的长度表（12、10、12）；按 contracts 5.3 校验（三个事件第 2 字节都是版本号）；新错误 `InvalidGrid(u8)`、`InvalidGroupFrame(&'static str)`，serial 为 0 与比例非法沿用 `InvalidHandoverSerial`、`InvalidCrossFraction`。单元测试：往返、长度、版本不对、serial 为 0、掩码高位、`host_side` 同时在掩码里、`side` 越界、比例越界、`present = 0` 时忽略比例字节；`HandoverEnter` 仍为 20 号；能力位不与已有的重叠
- [x] T004 [US4] 修改 `roamkey-proto/src/lib.rs`（接 T003，同一执行者）：能力位 `CAP_GROUP_V1 = 1 << 5`；`EventType` 追加 `GroupLayout`（35）、`GroupControl`（36）；contracts 5.7 的 `GroupLayoutPart`、`GroupLayoutEntry`、`GroupOs`、`GroupControl`、`GroupOp`、`TakeoverDenyReason`；变长编解码 `encode_group_layout`、`decode_group_layout`、`encode_group_control`、`decode_group_control` 与 `split_group_layout`；`LayoutAck` 的 `id` 固定为 0；解码时按 contracts 5.4 拒绝的各种情况。定长编解码对这两种事件的处理与 `DisplayLayout` 相同：定长编码器直接 panic（调用方必须先走变长编码），定长解码返回 `BufferTooSmall`，`decode_fixed_event` 的长度表记为专用的变长帧。完成后把实际的形状回写到 contracts 5.7。单元测试：往返、分片与拼装、每片上限 1057 字节、截断、多余字节、`parts` 为 0、`part >= parts`、`count` 为 0 或超过 10、`os` 越界、名称超过 63 字节或非法 UTF-8、未知 op、`secs` 越界、未知 `reason`、10 个 op 各一条
- [x] T005 [P] [US1] 新建 `roamkey-ipc/src/arrangement.rs`：`Cell`、`Arrangement`、`DropKind`、`ArrangeError` 与 contracts 1.3 的全部函数，规则按 contracts 1.3.1（按圈的排序键）、1.3.2（坐标约定、`heal` 的平移顺序与并入锚片、`apply_step` 的四步）；每个公开函数返回前 `debug_assert!` 不变量。单元测试覆盖 `quickstart.md` 第 2 节前六行：前 8 台与第 9–24 台的落位顺序（contracts 1.3.1 的例子）；"主控端、(1,0)、(2,0)"时下一台是 (-1,0)；主控端被拖走后的落位；30 台、100 台连续加入始终合法；对调不补位；吸附（`center` 用格子中心坐标）；距离相等时的先后；"一排三台抽走中间"；"拖到被切出去的那台旁边"时落点与虚线框一致；一次切出三片时结果唯一；后贴的片借助先贴的片在平移 0 时就相邻；移除后补位、移除主控端报错；方向键四种情形，其中"只有 A、B，B 在 (1,0)：上 → (0,-1)，再右 → (1,0)，在 (0,-1) 再上 → `None`"（只用键盘从右侧移到上方）；原地放下不变；固定种子 1 万次随机操作后 I1–I5 成立；序列化往返；旧配置迁移（同一侧两条）
- [x] T006 [US1] 修改 `roamkey-ipc/src/lib.rs`：声明 `pub mod arrangement;`、`pub mod thumb;`（由 T005 的执行者在开工时先加，T007 依赖它才能编译）（由主 Agent 在派发第 1 轮之前做完，并建好两个只有一行文档注释的空文件，避免并行的工作包互相卡编译）
- [x] T007 [P] [US2] 新建 `roamkey-ipc/src/thumb.rs`：`Thumb` 与 contracts 1.4 的全部函数，算法按 1.4 定死的写法（`from_rgb` 的区域切法与取整、Catmull-Rom 放大与边缘取最近像素、盒式模糊的边缘、蒙层看第 4、5 行）；`Thumb` 手写 `Serialize`、`Deserialize`（序列化为 `to_wp` 文本），实现 `Clone`、`PartialEq`、`Eq`、`Debug`（contracts G14）；base64url 编解码自己实现、不新增依赖；把 `roamkey-gtk/src/device_tile.rs` 里的 `color_seed`、`tile_colors`、`contrast_with_white` 及辅助函数原样搬过来（只复制，不删原处，原处由 T045 改为调用这里）。单元测试：整除与不整除时的区域取平均（例如 9×6、17×11）；四舍五入；尺寸不足与长度不符；`wp` 往返与非法输入；`Thumb` 的 serde 往返（经 TOML 或 JSON）；放大模糊的输出尺寸、纯色输入输出仍是同一纯色；纯白蒙层为 0.82、纯黑取 0.25；渐变色与 `device_tile.rs` 现有实现逐值相同（期望值事先用现有实现算出、写死在测试里，算法见 contracts 1.4）、同一种子永远相同、白字对比度不低于 4.5:1
- [x] T008 [P] [US3] 修改 `input-capture/src/lib.rs`：`CaptureEvent::EdgeReport`（及 `Display`、撞墙推算里不做处理）；`Capture` 接口新增 `set_report_only`，缺省返回 `Ok(false)`；`InputCapture::set_report_only`、`release_to_edge`、`pressed_keys_snapshot`，语义按 contracts 9.1（必须先 `create`；同一条边界换模式；`EdgeReport` 不经过穿越修饰键的判断；`release_to_edge` 按整个虚拟桌面的外接矩形算落点并清空按键）；只报告的位置不进入抓取状态。不改 `Begin`、`Input`、`AutoRelease` 的形状（Linux 后端会构造它们）。单元测试：只报告的位置产生 `EdgeReport`；没有 `create` 过时返回假；普通抓取与只报告来回切换不触发重复编号的断言；`destroy` 后模式清除；不支持时返回假；落点计算（多屏外接矩形）；释放后按键清空；快照不清空
- [x] T009 [US3] 修改 `input-capture/src/macos.rs`（接 T008）：实现 `set_report_only`；碰到只报告的位置时不调用开始抓取，直接发 `EdgeReport{按桌面布局归一的比例}`、队列满就丢弃、让系统把光标留在边内；同一边 150 毫秒内只报一次；日志写明选用了只报告路径
- [x] T010 [US3] 修改 `roamkey/src/capture.rs`（接 T008，同一执行者）：只在约 1890 行 `let (proto_event, …) = match &event` 里加一条 `CaptureEvent::EdgeReport { .. }` 分支，记一条 debug 日志后 `return Ok(())`。不做其他改动；第 1 轮没有调用方会打开只报告，这条分支实际走不到，T013 会把它改成正式处理

**Checkpoint**: 全工作区可以编译，原有测试全部通过；主 Agent 运行质量门并记入 `acceptance.md`

---

## Phase 3: 第 2a 轮——换目标、被控端出口、虚拟桌面、帧分派、组状态

**Purpose**: 后台的核心行为。依赖第 1 轮全部完成。

- [x] T011 [P] [US3] 新建 `roamkey/src/route.rs`：`Node`、`RouteTable::from_cells`、`neighbor`（直线越过离线与不可路由的电脑，托管推导 T2）、`reachable_from_host`、`ExitSpec`、`exit_spec`、`ExitDecision`、`decide_exit`（含 data-model 3.2 的五个前提，其中第 4 条区分普通按键拖动与主控端发起的文件拖拽，第 5 条按 C 的连接设置判断穿越修饰键）、`HopCtx`、`hop_timeout`（600 毫秒、退回、冷却 5 秒）、`mask_bit`；全部是同步纯函数。单元测试：直接相邻；越过一台、两台离线；越过后是空格；拐弯判为到不了；旧版本不当出口；出口规格；五个前提各缺一条；H5、H6 的超时
- [x] T012 [US3] 修改 `roamkey/src/lib.rs`：声明 `mod route;`、`mod exit_edges;`，两行都加 `#[allow(dead_code)] // 003-R3`（由 T011 的执行者在开工时先加，T014 依赖它才能编译）
- [x] T013 [US3] 修改 `roamkey/src/capture.rs`：新增 `grab_handle`，把设计原文 3.1 节列出的"抓取边界即当前目标"的各处改为用 `active_client`；内部边界编号与延后拆除；`CaptureRequest::SetRoutes`、`SetPeerSettings`、`PeerRemoved` 及发请求的方法 `set_routes`、`set_peer_settings`、`peer_removed`，`Destroy` 改为只拆边界不释放；`rev` 计数（每收到 `SetRoutes` 加一，data-model E08）；data-model 3.2 的 H1–H16（`hop`、`cooldown`、`peer_pressed_buttons`、`last_modifiers`；H8 换目标后照样发 `ICaptureEvent::ClientEntered`）；还没收到过 `SetRoutes` 时一律按 002 的旧行为；给可路由目标发 `ExitEdges` 并在 100 毫秒计时里重发到确认；目标可路由时关闭撞墙推算；非当前目标的放行名单加上 `GroupLayout`、`GroupControl`（`EdgeExit`、`ExitEdgesAck` 照旧丢弃）；`CaptureType::ExitReport`，被控端一侧在修饰键门控之前处理 `EdgeReport` 并上报，后端不支持只报告时上报后立即 `release_no_host_warp`；把 T010 的临时分支改为正式处理；`ICaptureEvent::CaptureBegin` 加 `normalized_cursor`；新增 `ICaptureEvent::EdgeReport`、`ICaptureEvent::Group`（拨号会话收到的 `GroupLayout`、`GroupControl` 原样转交）；macOS 上带着主控端发起的文件拖拽换目标（R09，做不到就按忽略处理并在交接结果里写明）。到第 3 轮才有人调用的条目加 `#[allow(dead_code)] // 003-R3`。单元测试：H1–H16 每行一条（参照 `emulation.rs` 里同步函数的测试写法），其中"主控端控制 C 时 B 发来的 `GroupControl` 被转交、`EdgeExit` 被丢弃"单独一条；没收到路由表时与 002 行为相同
  - 结果（2026-12-21）：已实现。新状态集中在 `GridState`；H1–H16 各有单元测试（`capture::multihop_tests`，共 23 条，含单列的"控制 C 时 B 的 `GroupControl` 放行、`EdgeExit` 丢弃"与"没有路由表时与 002 相同"）。主 Agent 自跑质量门：测试 764 项通过、0 失败，代码告警 0 条，三种 Windows 检查只有既有的一条告警；并用 002 的本机 140 项与边界 30 项做回归，全部通过（没有路由表时行为不变）。与本行或设计原文不同、已接受的做法：关闭撞墙推算改为抓取期间把释放阈值设为 0 并忽略对端的几何数据（清掉对端尺寸挡不住压力累积）；`ExitEdges` 先于 `HandoverEnter` 发出；有 `hop` 时也重发 `HandoverEnter`；退回上一台时也发 `ClientEntered`；不在路由表里的目标（旧手动连接）碰边一律按"回主控端"处理（`route::decide_exit` 对它返回"忽略"，`capture.rs` 里绕过，`route.rs` 的注释待统一）；`lock_recovery_client` 的清理从 `Destroy` 移到 `PeerRemoved`；来自已拆除边界的后端事件由崩溃改为丢弃并记日志；`SetCrossingModifier` 更新这台电脑的所有登记。`service.rs` 补了让它继续编译并保持行为的几处（原属 T027）：`CaptureBegin` 的解构补 `..`、`EdgeReport` 与 `Group` 两支只记日志、`deactivate_client` 与 `remove_client` 在 `destroy` 之后补 `peer_removed`、测试里的字面量补 `normalized_cursor: None`。**只有编译保证、没有测试覆盖的**：全部异步编排与真实的发送顺序（换目标、退回、`release_to_edge`、补发抬起鼠标键、撞墙推算的关闭与恢复、延后拆除对后端的调用、`EdgeReport` 与 `Group` 事件的实际发出）；这些要到第 3 轮接线之后用虚拟桌面的多实例验证。macOS 带着文件拖拽换目标只做了代码，没有真机验证（夜里）；从被控端发起的拖拽越到另一台不支持（research R09）。contracts 9.4 的"给 T013 的提醒"（主控端本机各条边建不建边界用 `neighbor(Node::Host, …)` 算）不属于 `capture.rs`，留给 T044
- [x] T014 [P] [US3] 新建 `roamkey/src/exit_edges.rs`：`plan_barriers`、`diff_barriers`、`accept_exit_edges`（`serial`、`rev` 都用 `serial_is_newer` 比较）、`fraction_for`、`EdgeReportLimiter`。单元测试：规划与差异；只接受更新的 `(serial, rev)`；比例换算；150 毫秒限速
- [x] T015 [US3] 修改 `roamkey/src/emulation.rs`：按会话保存出口规格；收到 `ExitEdges` 时按 contracts 5.5 判断新旧、回 `ExitEdgesAck`（带版本字节）、当前归属匹配时发 `EmulationEvent::ExitEdgesChanged`；`Entered` 加 `exits`、`grid`；`EmulationRequest::ReportEdge` 与方法 `report_edge`；`Release` 加 `side`、`fraction`，`send_leave_event` 加同样两个参数（contracts 9.3），`side` 不为空、支持 `CAP_GRID_V1` 且不带文件时改发 `EdgeExit` 并放进离开重发队列，`side` 为空时照旧；新增 `EmulationEvent::Group`（监听会话收到的 `GroupLayout`、`GroupControl` 原样转交，带会话的指纹）。到第 3 轮才有人调用的条目加 `#[allow(dead_code)] // 003-R3`。单元测试：重复的 `ExitEdges` 照样确认；旧会话不接受；`EdgeExit` 只在有归属时发；`side` 为空时仍发 `HandoverLeave`
  - 结果（2026-12-21）：已实现并由主 Agent 对照 contracts 5.5、9.3 审阅；新增 5 条单元测试（`exit_edges_tests`）。与本行文字不同、已接受的做法：改发 `EdgeExit` 还要求不是"交接式离开"（contracts 9.3 只替换 `RELEASE_ONLY`）；归属的 `serial` 为 0（旧式进入）时不发 `EdgeExit`；比例不合法时不带比例；收到同一 `serial` 的 `HandoverLeave` 时也清掉重发条目（contracts 5.5）；两份 `serial_is_newer` 合并为 `exit_edges.rs` 里的一份。`service.rs` 只补了三处让它继续编译（原属 T027）：`Entered` 的解构补 `..`、`ExitEdgesChanged` 与 `Group` 两支只记日志、`send_leave_event` 的调用补 `None, None`。运行循环里的分支（清重发条目、`ReportEdge` 限速）只有编译保证，没有单元测试。主 Agent 自跑 `cargo test -p roamkey --lib`：394 项通过
- [x] T016 [P] [US3] 新建 `input-event/src/dummy_desktop.rs`：解析 `ROAMKEY_DUMMY_SCREEN`（L07）；`apply_motion(layout, cursor, dx, dy) -> (新坐标, 碰到的边与比例)`；进程内的碰边队列加唤醒器。单元测试：单屏、多屏、角落、越界很远；L07 的合法与非法写法
- [x] T017 [US3] 修改 `input-event/src/lib.rs`：声明 `pub mod dummy_desktop;`
- [x] T018 [US3] 修改 `input-emulation/src/dummy.rs`：`display_layout` 返回虚拟桌面；`supports_edge_warp` 为真；`warp_cursor_in_layout` 设置虚拟光标；收到移动时累加并夹在桌面内，碰边时推进碰边队列；日志新增 `warp`、`edge`、`cursor`（L08）三种记录；更新文件头部的日志格式说明
- [x] T019 [US3] 修改 `input-capture/src/dummy.rs`：实现 `set_report_only` 与 `display_layout`；设置了 L07 时订阅碰边队列，只报告的位置发 `EdgeReport`、回程边界发带比例的 `Begin`；释放时写 `capture_release`；脚本新增 `begin <side> <fraction>`、`waitfile <path>`；更新文件头部的脚本说明。单元测试：新指令的解析；没有 L07 时行为与现在相同。第 1 轮在 `input-capture/src/lib.rs` 的测试 `unsupported_backend_returns_false` 有一半拿真实 dummy 后端断言“不支持”，本任务实现后那一半要改成断言“支持”（本任务可以改这一个测试）
- [x] T020 [P] [US2] 修改 `scripts/dev-instance.sh`：把 `ROAMKEY_WALLPAPER_FILE`、`ROAMKEY_NO_WALLPAPER`、`ROAMKEY_DUMMY_SCREEN`、`ROAMKEY_DUMMY_LOG_CURSOR` 传给实例；更新用法说明
- [x] T021 [P] [US4] 修改 `roamkey/src/connect.rs`：`decode_proto_datagram` 遇到 35、36 时走 `decode_group_layout`、`decode_group_control`；发送时这两种事件走对应的变长编码；`sendable_without_emulation` 加上这两种事件（contracts 5.4）。单元测试：两种帧都能解出；未知 op 被跳过且不断开；对端关了回放时编组帧仍可发送
  - 结果（2026-12-21）：已实现并由主 Agent 对照 contracts 5.4 审阅；3 条单元测试。解不出的帧由原有的接收循环跳过、不断开（核对过调用处）
- [x] T022 [P] [US4] 修改 `roamkey/src/listen.rs`：`decode_listen_datagram` 与发送分派同 T021；单元测试同上（不含 `sendable_without_emulation`）
  - 结果（2026-12-21）：已实现并审阅；2 条单元测试
- [x] T023 [P] [US1] 修改 `roamkey-ipc/src/group.rs`（以 002 修订后的代码为起点，开工前复查行号）：`DeviceTile` 加 `cell`、`wallpaper`、`reachable`、`group`；`LocalIdentity` 加 `wallpaper`；新增 `TakeOverStatus`、`TakeOverBlock`、`TakeOverFailure`；指纹的 32 个原始字节与规范化文本之间的转换 `fingerprint_bytes`、`fingerprint_text`（contracts 5.7）。只做加法：`side`、`WaitingArrangement`、`next_free_side`、`move_to_side` 暂留（T054 删除）；002 修订新增的 `WaitingApproval` 一直保留（contracts G08）。`cell` 的文档注释写明"`WaitingConfirm`、`WaitingApproval` 的项为空"。序列化测试（含带 `wallpaper` 的往返）；指纹转换往返与非法输入
  - 结果（2026-12-21）：已实现，只做了加法。`DeviceTile` 的四个新字段都带 `#[serde(default)]`（旧界面连新后台、新界面连旧后台都能解）；新增 6 条测试（带 `wallpaper` 的往返、缺字段时取默认值、指纹转换往返与非法输入）。`side`、`WaitingArrangement`、`next_free_side`、`move_to_side` 按本行保留
- [x] T024 [US1] 修改 `roamkey-ipc/src/lib.rs`（接 T006、T023；以 002 修订后的代码为起点，开工前复查行号）：请求 Q09–Q13、事件 V08–V10；Q08 暂留（T055 删除）。Q14 `AllowDevice`、Q15 `IgnoreDevice` 与 V06 的 `awaiting_approval` 已由 002 修订加上，不改、不重复编号（contracts 第 2、3 节）。序列化测试
  - 结果（2026-12-21）：已实现：请求 Q09–Q13（`ArrangeDrop`、`ArrangeStep`、`RemoveDevice`、`IdentifyDevice`、`TakeOverHost`）、事件 V08–V10（`Identify`、`TakeOver`、`ArrangeRejected`）；Q08、Q14、Q15、V06 没有动；新增 1 条序列化测试（覆盖全部新增的请求与事件）
- [x] T025 [P] [US5] 修改 `roamkey/src/roles.rs`：跟随新主控端的判断（contracts S08、S09），与"自动加入"分开判断、不读 `hosts_seen`（contracts 第 6 节与 002 的衔接）；被移除后的轮次规则（S10）；`JoinContext` 增加所需的输入（原主控端广播里的角色与 `owner`、本机保存的排列成员、各主控端的轮次、`declined_rounds`）。单元测试：每个条件各缺一条时不跟随；开了确认时改为询问；见过两台及以上主控端时 S08、S09 照样跟随；同一轮次不当候选、轮次变了才当
  - 结果（2026-12-21）：已实现：`Follow`、`OwnerAdvert`、`follow_transfer`（S08）、`follow_offline`（S09）、`removed_this_round`（S10）；`JoinContext` 加 `owner_advert`、`arrangement_members`、`host_rounds`、`declined_rounds`；新增 9 条单元测试。与 002 的"自动加入"分开判断，不读 `hosts_seen`
- [x] T026 [US1] 修改 `roamkey/src/group.rs`（接 T005、T023–T025；排在 002 修订合并之后，以 002 修订后的代码为起点，开工前复查行号——002 修订改了同一批函数 `reconcile_host`、`tiles`、`set_clients`、`update_round` 与改名后的 `dismissed`）：排列取代四侧（被允许的新电脑才 `insert`，回来的已允许电脑 `insert_at` 原格子；"等待你允许"的判断沿用 002 修订抽出的那个函数，这类电脑不进排列、`DeviceTile.cell` 为空，contracts 1.3.1）；"已允许"的判断并入三个来源——配置里已有自动连接、002 修订的内存集合"已允许"、`handover_approved`（contracts 9.5、S12）；002 修订的"四侧已满时等待排列"分支删掉（003 允许后总能落位，contracts G08）；Q09–Q13 与 `UpdatePosition` 的处理（contracts 第 2 节；不合法的 `cell` 以格子中心复用 `pick_target`；`key` 是等待允许的电脑时忽略并记日志）；Q14 生效后 `insert` 落位、`seq` 加一、保存，Q15 生效后记入 `dismissed` 并发 `StoreArrangement`；`dismissed`（002 修订已由 `user_removed` 改名、含"忽略"）持久化，三种来源合用一份（data-model E04，托管推导 T16），`discover_round` 每次"设为主控端"与"发现"加一；移除（data-model 3.3，`DeleteClient` 同时撤销允许，点"发现"后它重新为 `WaitingApproval`）；换主控端 A、B、C 三方的状态、动作先后与计时（data-model 3.1 的 1–7 步、contracts 5.5；B 写盘时把排列成员写进 `handover_approved`，第 7 步给它们 `CreateClient` 时不经"等待你允许"，连接出现后移出，托管推导 T14）：B 接管时不调用 `revoke`、`disconnect`、`join`，看到 A 广播"成员、归属 B"后只发 `Unauthorize`；A 看到 B 以主控端身份广播也当作已确认；C 先回确认再改归属；A 重启时按 `handover_to` 继续或撤销；识别请求；排列推送与确认的状态（data-model E10，按 `LayoutAck` 的 `(epoch, seq)`）；`Advert` 加 `wallpaper`、`round`，`AdvertContent` 加 `round`，`KnownClient` 加 `cell`；新增输入与动作（contracts 9.5），`CreateClient` 改用 `cell`、删除 `SetClientSide`；过渡期给 `DeviceTile.side` 填"与主控端相邻时的那一侧"，Q08 解释为落到主控端那一侧的格子。单元测试：`quickstart.md` 第 2 节"组状态"一行的每一条，其中"B 接管时在看到 A 改为成员之前不发 `CloseIncoming`、`Unauthorize`"与"C 的 `OwnerTransferAck` 排在 `CloseIncoming` 之前"各一条；002 修订改写过的测试（夹具里的 `allow(n)` 等）改为断言格子而不是一侧，"四侧满时等待排列"的那几条改为断言第 5 台以后照样落位
  - 结果（2026-12-21）：已实现（Opus），主 Agent 读过 `reconcile_host`、允许与落位的那一段和 `service.rs` 的接法。`group.rs` 的测试新增 41 条、删去 11 条（被删的是"四侧已满时等待排列"一类，按本行改成断言第 5 台以后照样落位），现有 96 条。**过渡期行为（到第 3 轮 T043、T044 接线为止）**：一条连接只在它的格子紧挨主控端时启用；第 5 台及以后被允许的电脑会进排列、建连接并写进配置，但不启用，界面上仍显示"等待排列"。**留给后面任务的事**：`StoreArrangement` 还没有落盘（T031 加配置项、T044 执行），所以排列目前只在本次运行里；推给成员的排列不含旧式手动连接（`legacy:` 开头的项）；旧版主控端不广播轮次时，被移除的成员可能立刻重新自动加入（S10 拿不到轮次）；T044 做 S06 过滤时要放行 B 成为主控端之后来自 `handover_from` 的重复 `Grant`。换主控端、移除、识别、排列推送这些流程的状态与计时都有单元测试，但 `SendGroup`、`ShowIdentify` 在后台还只记日志，三方之间真正的收发要到第 3 轮接线后用多实例验证
- [x] T027 [US1] 2a 收口（串行，在 T011–T026 全部合并之后，一名执行者）：只补分支和字段，让全工作区重新编译通过，清单与行号见 `plan.md` 增补 8；不做功能接线。`service.rs`、`client.rs`、`main_window.rs` 以 002 修订后的代码为起点，增补 8 的行号开工前复查。逐个文件：
  - 结果（2026-12-21）：已完成（Sonnet 做界面一侧与核对清单，其余由 T013、T015、T026 的执行者各自补上，见各自的结果行）。清单以外多改的两处：`roamkey/src/discovery.rs` 的 `Observed::V1` 改为装箱的 `Box<Advert>`（`Advert` 变大后 clippy 报枚举各支大小悬殊）；`roamkey-gtk/src/lib.rs` 新增测试 `arrangement_events_stay_in_the_main_window`。`service.rs` 的临时接法与本行一致：`CreateClient` 用 `group::legacy_side(cell)` 取一侧，只有 `group::host_side(cell)` 有值才启用；`ArrangementChanged` 走新函数 `apply_arrangement_sides`；`DeleteClient` 走 `remove_client`；`StoreArrangement`、`SendGroup`、`ShowIdentify` 只记日志
  - `roamkey/src/service.rs`：`handle_capture_event` 的 `CaptureBegin` 解构补 `normalized_cursor`（或 `..`），新增 `EdgeReport`、`Group` 两支只记日志；`handle_emulation_event` 的 `Entered` 解构补 `..`，新增 `ExitEdgesChanged`、`Group` 两支只记日志；`send_leave_event` 的调用补 `None, None`；`handle_frontend_request` 把 Q09–Q13 并入交给组状态的那一支；`action_effects` 与 `run_group_action` 按 research R14.9 第 9 条的临时接法（`CreateClient` 由 `cell` 取一侧；`ArrangementChanged` 对紧挨主控端的连接执行 `update_pos`；`DeleteClient` 的 `report` 为真；`StoreArrangement`、`SendGroup`、`ShowIdentify` 只记日志）；`deactivate_client`、`remove_client` 在 `capture.destroy` 之后补 `capture.peer_removed`；`LocalIdentity` 字面量补 `wallpaper: None`；测试里的 `KnownClient` 补 `cell: None`、`AdvertContent` 补 `round: None`
  - `roamkey/src/discovery.rs`：`Advert` 字面量补 `wallpaper: None, round: None`，`AdvertContent` 字面量补 `round: None`
  - `roamkey/src/identity.rs`：`LocalIdentity` 字面量补 `wallpaper: None`
  - `roamkey/src/client.rs`：`KnownClient` 的构造补 `cell: None`
  - `roamkey-gtk/src/lib.rs`：`needs_settings_window` 把 V08–V10 排除在设置窗口之外；`dispatch_event` 的"主窗口事件"那一支加上 V08–V10；补一条 `needs_settings_window` 的测试
  - `roamkey-gtk/src/main_window.rs`：测试里的 `DeviceTile` 字面量补新字段
  - `roamkey-gtk/examples/ui_snapshot.rs`、`roamkey-gtk/examples/ui_selftest.rs`：`LocalIdentity`、`DeviceTile` 字面量补新字段
  - 完成后在交接结果里列出实际改动的每一处；发现清单以外还有编译不过的地方，补上并写明

**Checkpoint**（T027 之后）：全工作区可以编译、原有测试通过（002 的界面仍可用）；主 Agent 运行质量门；两份实例的回归：A↔B 直接相邻穿越与按比例回到本机（002 的行为不变）；在设置窗口改连接的位置仍生效；停用正在被控制的那台电脑会释放控制

**Checkpoint 结果（2026-12-21，主 Agent 实测）**：

- 质量门：格式、编译通过；clippy 代码告警 0 条；测试 811 项通过、0 失败、1 项忽略（`roamkey` 456、`roamkey-gtk` 64、`roamkey-input-capture` 81、`roamkey-input-emulation` 29、`roamkey-input-event` 23、`roamkey-ipc` 102、`roamkey-proto` 56）；三种 Windows 编译检查只有原有的一条告警（`main.rs:183:4`）。
- 界面自测（`cargo run -p roamkey-gtk --example ui_selftest`）：37 项通过、0 失败。
- 补充回归（两份隔离实例，dummy 后端，剪贴板隔离开着）：12 项通过、0 失败。其中"在设置窗口改位置"——发 `UpdatePosition` 把右侧的电脑改到左侧，0.5 秒内设备列表变为左侧（格子从 (1,0) 变为 (-1,0)），重启主控端后保持，从右边缘触边不再进入、从左边缘触边收到移动与按键；"停用正在被控制的电脑"——被控端先收到移动，停用后主控端的采集被上层释放（采集后端把之后的输入丢弃，日志 5 行），脚本继续推的移动、按键、鼠标键 0 条到达被控端，被控端记下 `destroy` 与修饰键复位。观察到但不属于本检查点的一处：停用 2 秒后主控端的设备列表里它仍显示"已连接"，留到 T043、T044 把"启用"与"屏幕边界"分开时一起看。
- 002 的本机验证脚本：边界 30 项全部通过；主脚本 140 项里 135 项通过、5 项与 002 时不同——
  1. "等待排列的那台没有连接编号"：现在第 5 台会建连接，有编号。按 T026 的设计变化。
  2. "四周已满时的允许只记在本次运行里，重启后第五台重新等待你允许"：现在它的连接已写进配置，重启后不再问。按设计变化（003 允许后总能落位，contracts G08）。
  3. "腾出一侧后已允许的第五台自动连上"：过渡期里格子不挨主控端的连接不启用，也不会因为别的电脑被删而自动挪过去。第 3 轮接线后第 5 台本来就能直接连上，这一条届时按 003 的行为重写。
  4. "上一版主控端的配置启动后没有被改写"：现在启动时会写一次（data-model 第 4 节：第一次读入没有排列的配置时生成排列并立即写盘）。实际对比了改写前后：只多出每条连接与授权条目上显式写出的 `file_send`、`file_receive`（原先读入时推算出的值，含义没变），角色、连接数、电脑列表三项照旧通过；`[arrangement]` 一段要等 T031、T044 才会写进去。
  5. "x 离开网络后提示消失"45 秒超时：与本轮改动无关，是原有的缺陷，见下一条状态记录。把这一步单独重跑 3 次都是 44 项全过（约 11 秒消失）。
- 以上 1–4 在第 3 轮写 003 自己的多实例验证脚本时按新行为改写；在那之前再跑 002 的主脚本，这 4 项失败是预期内的。

---

## Phase 4: 第 2b 轮——Windows 边界、配置、广播、取壁纸、画布、识别窗口

**Purpose**: 依赖第 2a 轮全部完成（含 T027）。

- [x] T028 [P] [US3] 修改 `input-capture/src/windows/event_thread.rs`：`Begin` 补上比例（用碰边点与全部显示器的外接矩形，可复用 `normalize_cursor_in_layout`）；线程局部的只报告位置集合，碰到时发 `EdgeReport`、不设置当前抓取对象、150 毫秒限速；新的请求类型用于开关只报告（语义同 contracts 9.1）
  - 结果（2026-12-21）：已实现（Sonnet），主 Agent 读过全部改动。新请求 `ClientUpdate::SetReportOnly`，与修饰键设置走同一条通道；只报告的边碰到时不设置当前抓取对象、不吞输入，按 150 毫秒限速用 `try_send` 发 `EdgeReport`，队列满就丢；`Destroy` 会清掉该位置的只报告模式；`Begin` 带上了比例。任务原文没写、执行者加的一处：只报告分支里把记下的"上一个位置"改成夹回屏内的点，否则持续顶着边时不会再次报告（已接受）。`Begin` 的 `cursor` 仍为空。**全部 Windows 行为只有编译保证，没有在 Windows 上运行过**；真机上先看三点：低级鼠标钩子在顶着边时给出的坐标是不是越界值（现有的碰边判断也依赖这一点）、只报告的边碰到时光标留在边内且本机输入不被吞、多显示器含负坐标时比例正确
- [x] T029 [US3] 修改 `input-capture/src/windows/display_util.rs`：提供 T028 需要的外接矩形与比例计算
  - 结果（2026-12-21）：已实现：`normalized_cursor`（复用抽象层的 `normalize_cursor_in_layout`，以全部显示器的外接矩形为基准）、`edge_report_due` 与常量 `EDGE_REPORT_MIN_INTERVAL`；3 条单元测试只在 Windows 目标上编译，本机做了类型检查、没有运行，主 Agent 按抽象层的换算规则逐条验算过期望值
- [x] T030 [US3] 修改 `input-capture/src/windows.rs`：`Capture::set_report_only` 交给事件线程，返回真
  - 结果（2026-12-21）：已实现：交给事件线程并返回真。"没有 `create` 过返回假"由抽象层 `InputCapture::set_report_only` 先行拦住（核对过），事件线程里另有一条兜底的警告
- [x] T031 [P] [US4] 修改 `roamkey/src/config.rs`：读写 contracts 第 7 节的全部新键（`[arrangement]`、`dismissed`、`discover_round`、`declined_rounds`、`handover_to`、`handover_approved`、`[[clients]].cell`，`ConfigClient` 加 `cell`）；`dismissed` 同时装被移除、被忽略（002 修订的 Q15）、在设置里删掉的三种电脑，不区分来源（data-model E04）；没有 `[arrangement]` 时按 data-model 第 4 节从 `position` 生成并只做一次（调用 `Arrangement::from_legacy_sides(host, sides)`，第一个参数是主控端的键，见 contracts 1.3 的回写）；`position` 写回"与主控端相邻时的那一侧"。新入口到第 3 轮才有人调用的加 `#[allow(dead_code)] // 003-R3`。同一任务顺带把 `roamkey/src/client.rs`（测试里约 977、1103 行）与 `roamkey/src/service.rs`（约 1393 行）的 `ConfigClient` 字面量补 `cell: None`（`plan.md` 增补 11；这两个文件以 002 修订后的代码为起点，开工前复查行号）。单元测试：缺省值不写出、读回不变（含 `handover_approved`）；被忽略的指纹写进 `dismissed` 后重启读回仍在；迁移（四侧各一台、同一侧两条、没有指纹的写进 `cell`）；只迁移一次；用不认识新键的结构体读新配置不报错（模拟回滚）
  - 结果（2026-12-21）：已实现（Sonnet），主 Agent 读过迁移函数与读写入口。三个新入口 `group_store`、`set_group_store`、`migrate_legacy_arrangement`（都带 `// 003-R3`），数据形状与 `group.rs` 的 `GroupStore`、`StoredArrangement`、`MemberInfo` 一一对应；15 条单元测试。**经两次返修后的迁移规则**：存进 `[arrangement]` 的是 `from_legacy_sides` 结果里有指纹的那部分，原样写出、不做补位——单看可以是断开的（与 `group.rs` 存盘、读入的约定一致：读入时把无指纹连接按各自的 `cell` 放回去，合起来才检查）；每条无指纹连接都保留自己的 `cell`；`position` 按连接在完整排列里的格子判断。初版在迁移里对有指纹的那部分做了补位，会把电脑挪到旧手动连接占着的格子上并清掉后者的 `cell`，已改掉，并有一条测试断言"两部分合起来恰好等于 `from_legacy_sides` 的结果"。读入时不合法的指纹被丢弃并记日志（文档没写，执行者加的防御）。迁移只改内存、由调用方写盘；本轮没有人调用，旧配置不会因为这条任务被改写。**留给 T044**：`stage_config` 现在给每条连接填 `cell: None`，接线时必须填真实值，否则会把迁移写进去的 `cell` 抹掉；`group.rs` 在"第一次当主控端"时自己也会用 `from_legacy_sides` 生成排列，启动时两条路的先后由 T044 定（建议先调配置的迁移并写盘）
- [x] T032 [P] [US2] 修改 `roamkey/src/network.rs`：新增按网卡分组返回地址的函数（保留现有函数给其他调用方）。单元测试：分组与过滤规则不变
  - 结果（2026-12-21）：已实现：`local_interfaces`（按网卡分组）、`advertisable_addresses`（每块网卡全部 IPv4 加第一个 IPv6）；`local_addresses_with_kind` 签名与输出不变；4 条单元测试。`NetworkSnapshot::capture` 改用新规则，所以**广播里带的地址有一处变化**：一块网卡上有两个及以上可路由 IPv6 时只保留第一个（IPv4 一个不少）
- [x] T033 [US2] 修改 `roamkey/src/discovery.rs`（接 T032）：发布 `wp`、`r`（contracts 4.1）；名称截到 63 字节；每块网卡带全部 IPv4 和第一个 IPv6；超过 900 字节不写 `wp` 并记日志；壁纸变化后 20 秒、40 秒强制再注册；解析对方的 `wp`、`r` 填进 `Advert`（替换 T027 的 `None`）。不改 `service.rs` 已在用的函数签名；新增的入口（设置本机壁纸与轮次）留给第 3 轮接线，加 `#[allow(dead_code)] // 003-R3`。单元测试：`quickstart.md` 第 2 节"广播"一行
  - 结果（2026-12-21）：已实现（Sonnet），主 Agent 读过非测试部分的全部改动；13 条单元测试。`r` 只由主控端在有轮次时发布；`wp` 在其余各项排好之后加，超过 900 字节就只去掉它并记一条警告（同一次超限只记一次）；对方的 `wp`、`r` 不合法时当作没有、只记调试日志。**与现在不同的一处**：电脑名在广播里由约 250 字节截到 63 字节（按字符边界）。留给 T044 的入口只有 `Discovery::set_wallpaper`（相同的壁纸直接返回；内容变了立即注册并在 20 秒、40 秒各强制再注册一次，用本地定时任务，壁纸再变或关闭发现时取消）；轮次不另设入口，填好 `AdvertContent.round` 走现有的 `set_advert`。与 contracts 4.1 文字不同、效果相同的一处：`r` 解不出时填"没有"而不是 0（`group.rs` 读的时候按 0 处理）。定时再注册的实际链路没有在测试里启动，要到第 3 轮用多实例验证
- [x] T034 [P] [US2] 修改 `roamkey/Cargo.toml`：所有系统加 `image` 0.25（`default-features = false`，只开 `jpeg`、`png`、`bmp`，不开 `webp`）；macOS 加 `objc2` 0.6、`objc2-foundation` 0.3、`objc2-app-kit` 0.3（特性含 `NSScreen`、`NSWorkspace`、`NSImageRep`、`NSBitmapImageRep`）；Windows 的 `windows` 加特性 `Win32_UI_WindowsAndMessaging`。核对 `Cargo.lock` 的差异：预期不新增包（`zune-jpeg`、`zune-core` 已在锁文件里）；新增或新引用的包逐个到本机 cargo 缓存里查 `license`，与 `deny.toml` 的允许名单人工核对（本机没有 `cargo-deny`），结果写进交接说明
  - 结果（2026-12-21）：已完成。`image` 0.25（只开 `jpeg`、`png`、`bmp`）；macOS 的 `objc2` 0.6、`objc2-foundation` 0.3、`objc2-app-kit` 0.3；Windows 的 `windows` 加 `Win32_UI_WindowsAndMessaging`。与本行不同：`objc2-foundation` 另开了代码实际用到的 `NSArray`、`NSData`、`NSDictionary`、`NSString`、`NSURL`。`Cargo.lock` 没有新增包，只是依赖列表多了引用。许可证逐个在本机 cargo 缓存里核对：`image`、`windows` 为 MIT OR Apache-2.0，`zune-core`、`zune-jpeg` 为 MIT OR Apache-2.0 OR Zlib，`objc2`、`objc2-foundation` 为 MIT，`objc2-app-kit` 为 Zlib OR Apache-2.0 OR MIT，都在 `deny.toml` 的允许范围内
- [x] T035 [US2] 新建 `roamkey/src/wallpaper.rs`（接 T034）：L05、L06；macOS 在后台主线程取主屏的壁纸地址、在阻塞线程池里用系统解码（含 HEIC）；Windows（模块级 `cfg(windows)`）读系统记录的壁纸路径、优先读转码后的那份，用 `image` 解码；Linux 的 `gsettings` 输出解析、深浅色选择、KDE 配置解析写成所有系统都编译的普通函数，运行时 `cfg!(target_os = "linux")` 才调用；"桌面""文稿""下载"、iCloud 里的文件不读（托管推导 T8）；视频、幻灯片、SVG、WebP、空路径判为取不到；来源签名（路径加修改时间）没变就不解码；用 `Thumb::from_rgb` 生成色块。单元测试：`quickstart.md` 第 2 节"取壁纸"一行
  - 结果（2026-12-21）：已实现（Opus），主 Agent 读过定位、"不读"判断与解码入口。文件拆成 `wallpaper.rs`、`wallpaper/macos.rs`、`wallpaper/windows.rs`；31 条单元测试（测试图都由代码生成、写在临时目录）。对外是 `WallpaperWatcher::new()` 与 `poll()`：第一次一定给结果，之后只在色块变了才给；**在 macOS 上 `poll` 必须在后台的主线程上调用**（取壁纸地址要主线程，读文件与解码在阻塞线程池）。"不读"的判断在打开文件之前逐段做（含符号链接、`..`、大小写），名单比本行写的宽：另加了外接卷与网络卷（`/Volumes/<卷>`、`/Network`）、`Library/CloudStorage`、`Library/Containers`、`Library/Group Containers`、照片图库；只在 macOS 上执行。**由此带来的两点**：壁纸放在外接卷上的用户取不到壁纸、显示渐变色；测试用的 `ROAMKEY_WALLPAPER_FILE` 同样受这条规则约束（主 Agent 的决定：不为测试开后门），仓库在外接卷上时要先把样本图拷到 `/tmp` 下的实例目录再用（已写进 `quickstart.md`）。大小上限：文件 64 MiB、单边 16384 像素、总像素 4800 万。本行之外多做的：macOS 的 `.madesktop`、KDE 的壁纸包目录。执行者在本机用临时小程序真实取过一次：取到（来源是一张 HEIC，3840×2160，色块 120 字节，约 0.84 秒），第二次签名没变没有解码；有没有弹系统对话框它看不到屏幕、无法确认。**只有编译保证的**：Windows 全部；Linux 的实际调用（解析函数在本机测过）。给 T057 的提醒：删掉 `mod` 上的 `allow` 后，Windows 目标上 Linux 那组函数会报未使用
- [x] T036 [US2] 修改 `roamkey/src/lib.rs`：声明 `mod wallpaper;`，加 `#[allow(dead_code)] // 003-R3`
- [x] T037 [P] [US1] 修改 `roamkey-gtk/src/lib.rs`：声明 `mod arrangement_canvas;`、`mod identify_overlay;`，两行都加 `#[allow(dead_code)] // 003-R3`（由画布包的执行者在开工时先加，识别窗口包依赖它才能编译）
  - 结果（2026-12-21）：已完成，做法与本行不同（主 Agent 的调整）：两行 `mod` 声明由画布包、识别窗口包各加各的，避免一方先声明而另一方的文件还不存在时编译不过
- [x] T038 [US1] 新建 `roamkey-gtk/src/arrangement_canvas.rs`：画布的对外接口——设置方块列表与本机身份（只画 `cell` 不为空的项；`WaitingApproval`、`WaitingConfirm` 的项不进画布，由主窗口列在画布下方，托管推导 T15）、拖动结束信号（Q09）、方向键与菜单信号（Q10–Q12）、"适合窗口"、主控端方块的位置（供发现动画定位）；命中判断、像素与格子换算（格子坐标约定见 contracts 1.3.2，不看文字方向）、自动缩放比例写成纯函数。单元测试：`quickstart.md` 第 2 节"画布"一行，另加一条"方块列表里有 `WaitingApproval` 的项时画布不为它建方块"
  - 结果（2026-12-21）：已实现（Opus）。画布管理任意 `gtk::Widget` 子方块，由调用方用回调创建与更新（`set_tile_factory`、`set_tile_updater`），这样 T045 改方块外观时不用动画布；`set_devices` 直接收 V01 加 V04 的内容，自己滤掉没有格子的项与等待允许、等待确认的项；信号 `arrange-drop`、`arrange-step`、`remove-device`、`identify-device`、`show-details`，另有 `canvas.*` 动作组供方块菜单直接指向；`host_tile()` 供发现动画定位；`fit_to_window`、`set_fit_label`；`simulate_*` 供截图与测量。18 条纯函数单元测试，不建控件。排列规则全部调用 `roamkey_ipc::arrangement`。"从右到左时结果不变"一项测得偏弱（换算函数的参数里本来就没有文字方向），要靠 T052 的从右到左截图补上。主控端的键在界面包里照抄了后台 `untrusted_key` 的两行（`roamkey-ipc` 没有公开这个函数），两边规则要保持一致，第 3 轮可考虑挪进 `roamkey-ipc`
- [x] T039 [US1] 新建 `roamkey-gtk/src/arrangement_canvas/imp.rs`：自绘容器；子方块由画布定位缩放；依次画背景、蓝色接缝（`seams()`）、虚线框、子方块（被拖的最后画并加 `.lifted`）；按下后移动超过 8 像素才算拖，每跨进一个新候选格调用一次 `apply_drop` 预览，其余方块用动画滑到预览位置，松手以后台结果为准；方块小于约 96 像素时开放放大与平移（拖动空白处平移、"适合窗口"复位）；方块可获得焦点，方向键移一格（不加修饰键的组合）；画布固定从左到右，界面为从右到左书写的语言时不镜像（画布 `set_direction(Ltr)`，坐标换算与方向键不看文字方向；方块内部文字照常）；不用 libadwaita 1.1、gtk 4.6 以上的接口
  - 结果（2026-12-21）：已实现（Opus）。**全部绘制、布局、手势只有编译保证，本轮没有实际显示过**，要到第 3 轮接进主窗口并出截图才能确认。执行者自己定的数：方块原尺寸 184×104、格间距 16；最大比例 1.0；滑动动画 200 毫秒；放大用捏合或 Ctrl 加滚轮；松手后保持预览、等下一次 V04，2 秒内没收到就退回。接缝与虚线框是画布里的小控件、由样式上色（4.6 的绘图接口不支持虚线）。用到的 gtk 接口都是 4.0 就有的，没有调用 libadwaita 的接口。执行者认为第一次显示时最可能出问题的三处：短点击与拖动的分工（拖完仍弹菜单或短点击被吞）、缩得很小时文字与阴影发糊且菜单定位可能偏、松手到 V04 之间整体跳一下
- [x] T040 [P] [US1] 修改 `roamkey-gtk/resources/style.css`（以 002 修订后的代码为起点）：画布背景、接缝、虚线框、`.lifted`、离线方块、"到不了"提示、"适合窗口"按钮的样式；002 修订给"发现了新电脑"一栏加的样式保留
  - 结果（2026-12-21）：已完成：在文件末尾追加画布一节，原有样式没动。主 Agent 跑界面自测 37 项通过，输出里没有样式解析警告；新样式的实际效果同样要等第 3 轮出图
- [x] T041 [P] [US6] 修改 `roamkey-gtk/Cargo.toml`：macOS 加 `objc2` 0.6、`objc2-foundation` 0.3、`objc2-app-kit` 0.3（特性含 `NSPanel`、`NSScreen`、`NSTextField`、`NSColor`、`NSFont`）；Windows 的现有特性已够用，核对后不改；许可证核对同 T034
  - 结果（2026-12-21）：已完成：只加了 macOS 的依赖，Windows 核对后未改。与本行不同：另开了代码实际用到的 `NSWindow`、`NSResponder`、`NSView`、`NSControl`、`NSBox`、`NSGraphics`、`NSText`、`NSParagraphStyle`、`NSApplication`、`NSRunningApplication` 与 foundation 的几项。`Cargo.lock` 没有新增包；许可证核对同 T034（另核对了已有的间接依赖 `block2`、`objc2-encode` 为 MIT，`objc2-core-foundation` 为 Zlib OR Apache-2.0 OR MIT）
- [x] T042 [US6] 新建 `roamkey-gtk/src/identify_overlay.rs`（接 T037、T041）：`show(name, secs)`。macOS（模块级 `cfg`）：每块屏一个不激活、不接收鼠标、出现在所有桌面空间和全屏应用之上的原生面板，`secs` 秒后关闭；Windows（模块级 `cfg`）：置顶、点击穿透、不激活的分层窗口，GDI 画字，计时器到点销毁；其他系统：写成所有系统都编译的普通函数，经 `adw::Application` 发系统通知，运行时 `cfg!(target_os = "linux")` 选择；原生窗口建不出来时退回通知，通知也发不了只记日志。提供一个开发用入口，白天在本机显示一次（quickstart 第 4 节）
  - 结果（2026-12-21）：已实现（Opus），主 Agent 读过 macOS 部分。文件拆成 `identify_overlay.rs`、`identify_overlay/macos.rs`、`identify_overlay/win32.rs`；11 条单元测试（名字清理与截断、字号、面板尺寸、时长）。`show(name, secs)` 可从任何线程调用，内部转到界面线程；`secs` 为 0 当作 4 秒、上限 30 秒；名字超过 48 个字符截断；另有 `show_with_title` 让调用方传通知标题。macOS：每块屏一个无边框、不激活、不拦鼠标的面板，层级取屏保级（会盖住菜单栏），到点用运行循环的延迟调用关闭，另加一个晚 1 秒的兜底。原生窗口建不出来时退回系统通知，通知也发不了只记日志。开发用入口 `dev_show_blocking` 在包内，包外还调不到；执行者建议第 3 轮在 `dev_snapshot` 里加转发并建示例 `roamkey-gtk/examples/identify_overlay.rs`（并入 T049、T052）。执行者用 `/tmp` 里的临时工程在本机实际显示过 2 次（各 3 秒，示例名 `sample-mac`）：进程正常退出，读到的窗口层级 1000、尺寸 935×252、居中，显示期间前台应用没有变；**没有截屏，画面内容没有人看过**。**只有编译保证的**：Windows 全部、Linux 的通知、在界面进程里调用 `show` 的真实路径

**Checkpoint**: 全工作区可以编译、原有测试通过；主 Agent 运行质量门（含三种 Windows 编译检查）；两份实例重复第 2a 轮的回归

**Checkpoint 结果（2026-12-21，主 Agent 实测）**：

- 质量门：格式、编译通过；clippy 代码告警 0 条；测试 907 项通过、0 失败、1 项忽略（`roamkey` 523、`roamkey-gtk` 93、`roamkey-input-capture` 81、`roamkey-input-emulation` 29、`roamkey-input-event` 23、`roamkey-ipc` 102、`roamkey-proto` 56）；三种 Windows 编译检查只有原有的一条告警（`main.rs:183:4`）。
- 界面自测 37 项通过、0 失败；输出里没有样式解析警告或 GTK 警告。
- 两份实例的回归（边界 30 项、补充 12 项、002 主脚本 140 项）在提交时仍在运行，结果记在下面"状态记录"的下一条里。
- 本轮新增的界面控件（画布、识别窗口）与 Windows、Linux 分支都还没有被实际使用或运行，各条的"只有编译保证"见上面各自的结果行。

---

## Phase 5: 第 3 轮——后台接线与界面接线

**Purpose**: 依赖第 2b 轮全部完成。后台包（T043、T044）与界面包（T045–T056）并行；界面包的 T054–T056 在 T044 合并之后做。

- [x] T043 [P] [US3] 修改 `roamkey/src/client.rs`（以 002 修订后的代码为起点，开工前复查行号；`add_managed_connection` 已多了参数 `entered`）：把"启用（保持连接）"与"本机屏幕边缘上的边界"分开（`plan.md` 增补 7）——新增每条连接的本机边界位置（可空），`client_at` 按边界位置查；启用的连接无论是否与主控端相邻都保持连接（002 的 T12 只对启用的连接拨号）；`send_targets_for` 的对象是"已启用、且通过 002 数据门槛（`awaits_first_entry` 为假）"的连接，单元测试确认不相邻但启用且进入过的成员在其中、不相邻且从未进入的自动连接不在其中、停用的不在其中、不相邻且以 `entered = true` 新建（点了"允许"或换主控端继承）的成员在其中（R09、托管推导 T13、T14）；旧手动连接的 `cell` 读写，`KnownClient.cell` 填真实值（替换 T027 的 `None`）
  - 结果（2026-12-21）：已实现（Opus），主 Agent 读过全部改动。边界另存一张表，`client_at` 按它查；启用的连接不相邻也保持连接；`send_targets_for` 仍受 `awaits_first_entry` 约束；没有指纹的旧连接把格子存在自己条目里。2 条新单元测试。
- [x] T044 [US1] 修改 `roamkey/src/service.rs`（以 002 修订后的代码为起点，开工前复查行号）：按 contracts 9.5 执行组状态的新动作，替换 T027 的临时接法——`CreateClient` 沿用 002 修订的 `entered = true`（含换主控端继承的成员，S12）；`DeleteClient` 照常删除连接（即撤销允许）；`ArrangementChanged` 时重建路由表发 `SetRoutes`、只给与主控端相邻且在线的电脑建本机边界（按差异增删、不释放当前控制，`PeerRemoved` 只在用户停用或移除时发）、排上推送；`GroupLayout` 分片拼装与 500 毫秒重发；按 S06、S07 过滤后把 `ICaptureEvent::Group`、`EmulationEvent::Group` 交给组状态；被控端一侧按 `Entered.exits` 与 `ExitEdgesChanged` 增删边界（`exit_edges::diff_barriers`），`EdgeReport` 转给 `emulation.report_edge`；`send_leave_event` 传 `CaptureBegin.normalized_cursor` 换算出的 `side`、`fraction`；`ClientEntered`（含换目标进入）照 002 打 `entered` 标记；`Hello` 的能力位交给组状态（`PeerCaps`）；识别（V08 或系统通知）；后台每 20 秒检查壁纸来源并把色块交给广播与 V01；`r` 交给广播；`UpdatePosition` 改走排列；`ConfigClient.cell` 填真实值；写配置仍在阻塞线程池。最后把 `handle_frontend_request` 里交给组状态的那一支改为不逐个列举（`request => match Request::from_frontend(&request) { … }`），不再提到 `MoveDevice`（`plan.md` 增补 5）；改完后 002 修订加进这一支的 `AllowDevice`、`IgnoreDevice` 仍交给组状态。每一步都记日志。用两份实例回归 002 的直接相邻穿越
  - 结果（2026-12-21）：已实现（Opus），主 Agent 读过 `service.rs` 的非测试改动、S06 与 S07 的过滤和 `group.rs` 的主要改动。与本行不同或额外做的：壁纸在独立的本地任务里轮询，不占主循环；`group.rs` 用对方的广播补判"移交或移除已完成"（确认帧可能随会话关闭丢失），刚跟随新主控端的 10 秒内不受它的旧广播影响，跟随后不再因新主控端排列版本较低而拒收；`emulation.rs` 加 `flush`（上限 200 毫秒），关会话前先把确认发出去；`capture.rs` 在采集后端没有运行时仍转交编组帧；停用连接时真正断开会话（以前仍显示"已连接"）。自测中查出并修好 3 处：移除后没有再存盘；被移除的电脑以"等待确认"留在列表；"加入前需要我确认"的成员过早点同意时同意被丢掉。附带修复：发现提前结束漏报"等待允许"（新电脑出现满 7 秒前不因安静而结束，总上限仍 15 秒；代价是遇到永远不决定去向的电脑时，发现由 4 秒变 7 秒）。已知限制：识别只看"本次运行见过界面"，界面之后退出时不会改走系统通知；运行中手改配置的 `[arrangement]` 不生效；主控端的配置被重置、排列版本变低时，成员会忽略它推来的排列。
- [x] T045 [P] [US2] 修改 `roamkey-gtk/src/device_tile.rs`（以 002 修订后的代码为起点，开工前复查行号；`WaitingApproval` 的状态文字、状态点与"发现了新电脑"一栏用的 `TileVariant::Swatch` 小方块保留）：颜色改为调用 `roamkey_ipc::thumb` 并删掉本地那份算法；有壁纸时把 `upscale_blurred` 的结果做成贴图缓存（只在色块变化时重建），每帧只裁圆角贴图；按 `overlay_alpha` 画压暗蒙层与底部渐变，标签加阴影；主控端标记；离线变灰并标"离线"；"到不了"提示；菜单改为左移、右移、上移、下移一格、识别（只在 `group` 为真时）、详情、移除；无障碍标签（名称、相对位置、状态），移动后更新
  - 结果（2026-12-21）：已实现（Opus，T045–T053 同一执行者）。主 Agent 看过截图。
- [x] T046 [US1] 修改 `roamkey-gtk/resources/main_window.ui`（以 002 修订后的代码为起点，开工前复查行号）：主控端页面的"中间一格加四侧加等待排列列表"换成画布容器与画布下方的待命列表、画布提示语；002 修订加的"发现了新电脑"一栏（标题、后果句、各行的盒子）**保留**，挪到画布外面、画布下方（托管推导 T15）；被控端页面加"改由这台电脑做主控端"一行与它的状态文字
  - 结果（2026-12-21）：已实现。等待允许与等待确认的两栏放进一个可滚动的盒子，挪到画布下方。
- [x] T047 [US1] 修改 `roamkey-gtk/src/main_window/imp.rs`（以 002 修订后的代码为起点）：与 T046 对应的模板子控件与信号；"发现了新电脑"一栏的子控件保留
  - 结果（2026-12-21）：已实现。
- [x] T048 [US1] 修改 `roamkey-gtk/src/main_window.rs`（以 002 修订后的代码为起点，开工前复查行号）：V04 交给画布（本机方块用 V01；`WaitingApproval` 与 `WaitingConfirm` 的项不交给画布）；画布信号发 Q09–Q12，移除前先确认；V10 显示提示；被控端按 V09 显示接管按钮的可用、进行中、失败与原因，点击发 Q13；删除 `arrange`、`movable_sides` 等四侧逻辑；**保留** 002 修订画"发现了新电脑"一栏的代码及其"允许""忽略"两个按钮（发 Q14、Q15）、V06 的 `awaiting_approval` 结果文字、被控端"等待主控端连接"的提示行；同名补尾号要把画布上的方块与这一栏一起判断；发现动画以画布上的主控端方块为中心
  - 结果（2026-12-21）：已实现，主 Agent 读过全部改动。移除前有确认框，默认焦点在"取消"。
- [x] T049 [US6] 修改 `roamkey-gtk/src/lib.rs`：分发 V08（调用 `identify_overlay::show`）、V09、V10，替换 T027 的空分支；确认 `needs_settings_window` 把 V08–V10 排除在设置窗口之外（只给主窗口）；同步时补发的 V09 送到主窗口
  - 结果（2026-12-21）：已实现；V08 不需要窗口，直接交给识别窗口。
- [x] T050 [P] [US1] 修改 `roamkey-gtk/resources/i18n/en.ftl`（以 002 修订后的代码为起点）：contracts 第 10 节的英文文字（含修订后的移除确认说明）；删除 002 的四侧与等待排列文字；002 修订新增的"允许""忽略"等文字保留（contracts 第 10 节末尾）
  - 结果（2026-12-21）：已实现；新增与删除的键两份一致（有测试把关）。
- [x] T051 [P] [US1] 修改 `roamkey-gtk/resources/i18n/zh-CN.ftl`（以 002 修订后的代码为起点）：同一批文字的简体中文；删除同一批键，保留同一批 002 修订的键
  - 结果（2026-12-21）：已实现。
- [x] T052 [US1] 修改 `roamkey-gtk/examples/ui_snapshot.rs`（以 002 修订后的代码为起点，开工前复查行号）：新增 `quickstart.md` 第 4 节的全部画面（含从右到左的文字方向，含画布下方"发现了新电脑"一栏有一台、两台等待允许）；删除 `host-four-devices`、`host-waiting-arrangement` 等四侧画面或改为画布画面；002 修订新增的等待允许画面改为"画布加画布下方这一栏"的样子，不删；新增测量入口：16 台的画布在拖动状态下连续重绘若干帧（例如 120 帧，每帧移动被拖方块），输出每帧耗时的平均值、95 分位与最大值（SC-003）
  - 结果（2026-12-21）：已实现，quickstart 第 4 节的画面都出过图并逐张看过。第一次真正显示画布时查出并修掉的问题：待命两栏完全不显示（误用 `is_visible`）；离线方块与新版 libadwaita 的样式类重名而被淡化；更新排列时整个画布跳一格；接缝与蒙层的瑕疵。
- [x] T053 [US7] 修改 `roamkey-gtk/examples/ui_selftest.rs`（以 002 修订后的代码为起点，开工前复查行号）：四侧菜单的自测（约 454、471 行发 `MoveDevice`）改为画布方块菜单发 `ArrangeStep`；新增"上移一格"发 `ArrangeStep{key, Top}` 的自测；002 修订的"点'允许''忽略'发 Q14、Q15"自测保留并在画布画面上照样通过。`DeviceTile` 字面量里的 `side` 此时还要保留（字段由 T054 删除）
  - 结果（2026-12-21）：已实现；`ui_selftest` 由 37 项变为 52 项，全过。真实的鼠标拖动、触控板缩放、键盘焦点没有试过，留到夜里真机。
- [x] T054 [US1] 修改 `roamkey-ipc/src/group.rs`（在 T044 与 T045–T053 都合并之后）：删除 `DeviceTile.side`、`DeviceStatus::WaitingArrangement`、`next_free_side`、`move_to_side` 及其测试；`DeviceStatus::WaitingApproval`（002 修订）不删。同一任务删掉其他地方对它们的引用，否则编译不过（2026-12-21 的位置，002 修订之后会变，以 `grep` 为准；002 修订让 `WaitingApproval` 的项也用到了 `side: None`，一并删掉）：`roamkey-ipc/src/lib.rs` 测试里的 `side`（约 1442 行）；`roamkey-gtk/src/device_tile.rs` 的 `WaitingArrangement` 分支（约 56、68、767 行，T045 之后若仍在）；`roamkey-gtk/src/main_window.rs` 测试里的 `side` 与 `WaitingArrangement`（约 930、979 行）；`roamkey-gtk/examples/ui_snapshot.rs` 的 `side` 与 `WaitingArrangement`（约 516、617 行）；`roamkey-gtk/examples/ui_selftest.rs` 的 `side`（约 269、277 行）。`roamkey/src/group.rs` 里的引用由 T056 删，T054–T056 改完一起合并
  - 结果（2026-12-21）：已实现（Sonnet），主 Agent 审过。四侧的字段、状态与两个函数连同测试都已删除
- [x] T055 [US1] 修改 `roamkey-ipc/src/lib.rs`（接 T054）：删除 `FrontendRequest::MoveDevice` 及其测试
  - 结果（2026-12-21）：已实现（Sonnet）
- [x] T056 [US1] 修改 `roamkey/src/group.rs`（接 T055）：删除 `Request::MoveDevice` 的映射、`move_device` 与过渡期给 `side` 填值的代码（约 1168、1186–1187 行，002 修订与 T026 之后会变，以 `grep` 为准）及相关测试；`Request::AllowDevice`、`IgnoreDevice` 不动
  - 结果（2026-12-21）：已实现（Sonnet）
- [x] T057 3 收口（串行，在 T043–T056 全部合并之后，一名执行者）：`grep -rn "003-R3"` 找出中间轮次加的 `#[allow(dead_code)]` 并全部删除（预计在 `roamkey/src/lib.rs`、`roamkey-gtk/src/lib.rs`、`roamkey/src/capture.rs`、`emulation.rs`、`config.rs`、`discovery.rs`）；删后 clippy 报出的未使用代码要么接上、要么删掉，在交接结果里逐条写明
  - 结果（2026-12-21）：已实现（Sonnet）。`grep 003-R3` 无结果；只有 Linux 用到的函数改为只在非 Windows 上编译；没有用上的代码已删或接上

**Checkpoint**（T057 之后）：全工作区可以编译、全部测试通过，`grep 003-R3` 无结果；主 Agent 运行质量门；`quickstart.md` 第 3 节第 1 项（三份实例串联穿越）跑通

**Checkpoint 结果（2026-12-21，主 Agent 实测）**：质量门通过（测试 944 项、0 失败，clippy 代码告警 0 条，三种 Windows 编译检查只有原有的一条告警）；`grep 003-R3` 无结果；多份实例验证与 002 的回归见 `acceptance.md` 第 2、3 节。

---

## Phase 6: User Story 1 - 像摆显示器一样拖动电脑 (Priority: P1) 🎯 MVP

**Goal**: 拖动方块改变穿越方向，1 秒内生效

**Independent Test**: 主控端连着两到三台电脑，拖动方块后立刻用鼠标验证穿越方向

- [ ] T058 [US1] 验证 US1 场景 1：把默认在右侧的 B 拖到主控端左边，对齐左侧宫格，鼠标改从左边缘进入 B；记录到 `specs/003-screen-arrangement/acceptance.md` **部分：用多份实例与模拟键鼠测过，真实鼠标还没有测，见 `acceptance.md` 第 5 节**
- [ ] T059 [US1] 验证 US1 场景 2：拖到上方或下方后鼠标从上边缘或下边缘进入 B；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：部分：left 放到 center 上方后真机从上边缘进入通过（acceptance.md 第 8 节）；主控端自己的上下边缘要实体鼠标
- [ ] T060 [US1] 验证 US1 场景 3：三台电脑，拖到另一台上松手后两台交换位置；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：部分：对调后真机进入正确（acceptance.md 第 8 节）；用鼠标在画布上拖动未测
- [ ] T061 [US1] 验证 US1 场景 4：拖动中虚线框实时标出落点，松手后方块落在这个位置；记录到 `specs/003-screen-arrangement/acceptance.md` **部分：截图与单元测试有，真实鼠标拖动还没有测，见 `acceptance.md` 第 5 节**
- [ ] T062 [US1] 验证 US1 场景 5：拖到离所有电脑都很远的空白处松手，落在最近的紧挨其他电脑的位置；记录到 `specs/003-screen-arrangement/acceptance.md` **部分：只有单元测试，真实鼠标拖动还没有测，见 `acceptance.md` 第 5 节**
- [ ] T063 [US1] 验证 US1 场景 6："主控端–B–C"一排，把 B 拖走后 C 自动补位，所有电脑仍连成一片；记录到 `specs/003-screen-arrangement/acceptance.md` **部分：用多份实例与模拟键鼠测过，真实鼠标还没有测，见 `acceptance.md` 第 5 节**

---

## Phase 7: User Story 2 - 一眼认出每台电脑 (Priority: P1)

**Goal**: 方块背景是那台电脑的壁纸色调，名字清晰可读

**Independent Test**: 给两台电脑设不同的壁纸，检查主控端画布上的方块

- [ ] T064 [US2] 验证 US2 场景 1：B 的方块背景是它壁纸的虚化效果，显示 B 的计算机名；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：场景已随规格修订改为清晰壁纸，由 T109 验证通过；本条是旧的虚化效果，不再单独验证
- [x] T065 [US2] 验证 US2 场景 2：主控端自己的方块带有明确的"主控端"标记；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 结果（2026-12-21）：截图通过，见 `acceptance.md` 第 5 节
- [ ] T066 [US2] 验证 US2 场景 3：B 换壁纸后不超过 1 分钟，主控端画布上的方块更新；记录到 `specs/003-screen-arrangement/acceptance.md` **部分：用样本图换图测过（18.6 秒），真实更换桌面壁纸还没有测，见 `acceptance.md` 第 5 节**
  - 状态（2026-12-22）：清晰壁纸的更新由 T110 验证通过；在系统设置里真实更换桌面壁纸仍没有测，本条保持未勾选
- [x] T067 [US2] 验证 US2 场景 4：取不到壁纸时显示专属渐变色和计算机名，不出现空白或报错；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 结果（2026-12-21）：多实例与截图通过，见 `acceptance.md` 第 5 节
- [x] T068 [US2] 验证 US2 场景 5：很亮、很花的壁纸上计算机名仍然清晰可读；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 结果（2026-12-21）：截图通过，见 `acceptance.md` 第 5 节

---

## Phase 8: User Story 3 - 不限数量，可以一台接一台地穿过去 (Priority: P1)

**Goal**: 任意形状、不限台数，逐台穿越并原路返回

**Independent Test**: 三台电脑排成一排，鼠标从第一台一路移到第三台再返回

- [ ] T069 [US3] 验证 US3 场景 1：A、B、C 一排，鼠标从 A 进入 B 再越过 B 的右边缘进入 C，可以用主控端的键鼠操作 C；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：部分：被控端真机通过（acceptance.md 第 8 节）；只差用实体鼠标推过主控端边缘
- [ ] T070 [US3] 验证 US3 场景 2：在 C 上向左依次越过 C、B 的左边缘回到 B、A；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：部分：被控端真机通过（acceptance.md 第 8 节）；只差用实体鼠标推过主控端边缘
- [ ] T071 [US3] 验证 US3 场景 3：几行几列时越过共用的边进入相邻电脑，进入位置与离开位置按比例对应；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：部分：真机上下、左右换台位置对应（两台屏幕一样大）；分辨率不同的情形只有模拟
- [x] T072 [US3] 验证 US3 场景 4：没有相邻电脑的一侧，鼠标停在屏幕内；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：通过，见 acceptance.md 第 8 节
- [x] T073 [US3] 验证 US3 场景 5：连接 8 台时画布自动缩放到全部可见、仍可拖动、不出现"已发现，等待排列"；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 结果（2026-12-21）：多实例（8 台）与截图通过，见 `acceptance.md` 第 5 节
- [x] T074 [US3] 验证 US3 场景 6：A、B、C 一排，在 C 上复制文字、回到 A 粘贴出同一段文字；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：通过，见 acceptance.md 第 8 节

---

## Phase 9: User Story 4 - 排好的位置会被记住 (Priority: P2)

**Goal**: 重启、离线、移除都不丢排列

**Independent Test**: 排好后重启主控端应用，再把一台被控端关机后开机

- [ ] T075 [US4] 验证 US4 场景 1：主控端应用或电脑重启后排列完全一致；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：部分：真机上重启程序后排列不变（acceptance.md 第 8 节）；整机重启未测
- [x] T076 [US4] 验证 US4 场景 2：被控端离线时方块变灰标"离线"、位置保留，鼠标不进入它；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 结果（2026-12-21）：多实例通过，见 `acceptance.md` 第 5 节
- [x] T077 [US4] 验证 US4 场景 3：离线电脑重新上线后回到原位置并恢复可用，无需操作；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 结果（2026-12-21）：多实例通过，见 `acceptance.md` 第 5 节
- [x] T078 [US4] 验证 US4 场景 4：移除一台后位置释放、其余仍连成一片，被移除的回到首屏，下次点"发现"之前不再出现；点"发现"后它出现为"等待你允许"、不在画布上，点"允许"后才加回并自动落位；另验证"忽略"的电脑在主控端重启后仍不提示（托管推导 T16）；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 结果（2026-12-21）：多实例通过（含忽略在重启后仍有效），见 `acceptance.md` 第 5 节

---

## Phase 10: User Story 5 - 换一台电脑当主控端，排列不变 (Priority: P2)

**Goal**: 在被控端上一次点击完成换主控

**Independent Test**: 三台排好位置的电脑，在一台被控端上接管主控，检查排列和穿越

- [x] T079 [US5] 验证 US5 场景 1：在 B 上点"改由这台电脑做主控端"后 B 成为主控端、A 变为被控端，三台相对位置不变；B 上 A、C 不出现"等待你允许"、直接连上且 `entered` 为真（托管推导 T14）；之后新起的一台在 B 上照常为"等待你允许"；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 结果（2026-12-21）：多实例通过，见 `acceptance.md` 第 5 节
- [ ] T080 [US5] 验证 US5 场景 2：用 B 的鼠标越过与 A、C 相邻的边缘，进入并操作 A 和 C；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：部分：模拟通过；要用被控电脑自己的实体鼠标，未测
- [x] T081 [US5] 验证 US5 场景 3：A 的窗口显示"已连接到主控端"和 B 的名称；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 结果（2026-12-21）：多实例与截图通过，见 `acceptance.md` 第 5 节

---

## Phase 11: User Story 6 - 分不清哪块是哪台时，让它亮一下 (Priority: P3)

**Goal**: 对号入座

**Independent Test**: 在主控端对一台被控端点"识别"，观察那台电脑的屏幕

- [x] T082 [US6] 验证 US6 场景 1：点"识别"后那台电脑的真实屏幕上显示它的计算机名，几秒后自动消失，不影响正在进行的操作；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：Mac 上通过，见 `acceptance.md` 第 9 节；Windows 上的画面没有测

---

## Phase 12: User Story 7 - 不用拖也能排 (Priority: P3)

**Goal**: 键盘与菜单的等效操作

**Independent Test**: 只用键盘把一台电脑从右侧移到上方

- [ ] T083 [US7] 验证 US7 场景 1：选中方块后按方向键或选菜单"左移 / 右移 / 上移 / 下移一格"，移动一格或与那一格的电脑交换，效果与拖动相同并立即生效；另验证独立测试"只有两台时只用键盘把 B 从右侧移到上方"；记录到 `specs/003-screen-arrangement/acceptance.md` **部分：移动一格的请求与菜单测过，真实按键没有测，见 `acceptance.md` 第 5 节**

---

## Phase 13: 第 4 轮与收尾

- [x] T084 [P] 修改 `README.md`（以 002 修订后的 README 为起点）：画布的用法（拖动、方向键、识别、移除）；新电脑要先在画布下方的"New computers found"一栏点"Allow"才上画布，按允许的先后自动落位，"Ignore"的电脑重启后也不再提示、到下次 Discover 为止；被移除的电脑下次 Discover 后要重新 Allow；多台串联、换主控端（含原主控端离线时怎么办；换主控端后其余电脑不用重新 Allow，之后新出现的照常要 Allow）、壁纸只以 40 个色块离开本机、从 002 升级与回滚到旧版后的表现、已知限制（被控端之间拖文件、按着鼠标键时不越到另一台被控端、Linux 未测）
  - 结果（2026-12-21）：已写，主 Agent 审过
- [x] T085 [P] 修改 `DOC.md`：能力位与事件 32–36 的说明（含版本字节与长度 12、10、12）、重发规则、与旧版本共存；广播新增的 `wp`、`r` 与体积预算；配置新键里 `dismissed` 同时装"移除"与"忽略"、`handover_approved` 的含义（换主控端继承的"已允许"）；测试用环境变量 L05–L08、dummy 脚本与日志的新增内容
  - 结果（2026-12-21）：已写，主 Agent 审过
- [ ] T086 验证 spec 的边界情形与成功标准中本机能做到的（多显示器算一格、分辨率不同按比例、拖动中掉线仍完成落位、排列改变时鼠标留在当前电脑、30 台放大与平移、同名补尾号、界面为从右到左书写的语言时画布不镜像（截图）、壁纸隐私；SC-001–SC-007 能在本机做的部分，其中 SC-003 用 T052 的测量入口记下 16 台时每帧重绘耗时，16 台用隔离实例与截图工具的假数据并注明，真机手感夜里补看）；记录到 `specs/003-screen-arrangement/acceptance.md` **部分：本机能做的已做，依赖真实指针与真人操作的没有测，见 `acceptance.md` 第 5 节**
- [x] T087 把研究记录未确认事项 U1–U11 的实际结论（夜里真机、Windows、本机各自看到的）逐条写入 `specs/003-screen-arrangement/acceptance.md`；与 FR-019 的出入（如果文件拖拽换目标做不到）在这里如实写明并告知用户
  - 状态（2026-12-22）：完成：U1–U11 已逐条写明（U2、U4 有真机结论；U1、U3、U5、U6 等写明未测与原因），与 FR-019 的出入写在 acceptance.md 第 7 节
- [x] T088 质量门：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features`（相对 T001 的基线不新增告警）、`cargo build --workspace`、`cargo test --workspace`、三种 Windows 编译检查；结果写入 `specs/003-screen-arrangement/acceptance.md`
  - 结果（2026-12-21）：全部通过，见 `acceptance.md` 第 2 节
- [x] T089 由未参与实施的子代理（Opus）做只读复核：对照 `spec.md` 的 25 条功能需求、26 条验收场景、7 条成功标准与 `acceptance.md` 逐条核对，重点看换目标时有没有卡键的路径、换主控端与跟随有没有绕过信任规则的路径（含 002 的粘性记忆与数据门槛）、有没有不经"允许"就进排列、建连接或共享数据的路径（含移除后再发现、换主控端继承的 `handover_approved`、在设置里删掉连接）、旧版本对端是否照旧可用；结论写入 `specs/003-screen-arrangement/acceptance.md`
  - 结果（2026-12-21）：做了两次。第一次查出 16 处并全部修复，第二次结论为可以提交、另有 3 处也已修复；见 `acceptance.md` 第 6 节
- [x] T090 提交到当前分支 `fix/macos-stale-modifiers-double-click`，不推送、不打安装包；提交前扫一遍改动与验收记录，确认没有真实的主机名、地址、账号、指纹
  - 结果（2026-12-21）：随本次提交完成

---

## Phase 14: 增量——真实壁纸与毛玻璃（2026-12-22，spec 同日修订）

**Goal**: 方块平时清晰显示那台电脑的真实壁纸，鼠标移上去变成毛玻璃；清晰图只给已连接的主控端

**Independent Test**: 两台电脑各用一张不同的图，看主控端画布；鼠标移到方块上再移开

自检（2026-12-22）：作者文件 18 个，各对应一条实现任务（T091–T108），实施中新增第 19 个（T118）；本次修订涉及的验收场景 US2 的 1、3、4、5、6、7 各一条验证任务，旧版本共存（FR-028）一条；编号 T091–T118 连续，没有重复。

- [x] T091 [US2] 新建 `Picture` 与上限常量（G17、G18）及单元测试，`roamkey-ipc/src/picture.rs`
- [x] T092 [US2] 声明模块并新增事件 V13，`roamkey-ipc/src/lib.rs`（依赖 T091）
- [x] T093 [P] [US2] 新增 `CAP_WALLPAPER_V1`，`roamkey-proto/src/lib.rs`
- [x] T094 [US2] 一次解码产出色块与清晰图，含旋转标记与单元测试，`roamkey/src/wallpaper.rs`（依赖 T091）
- [x] T095 [US2] macOS 缩略图、旋转、sRGB 与航拍壁纸判断，含单元测试，`roamkey/src/wallpaper/macos.rs`（依赖 T094）
- [x] T096 [US2] "取壁纸"的请求与回答，含单元测试，`roamkey/src/file_transfer/wallpaper.rs`（依赖 T091）
- [x] T097 [US2] 接上新请求种类与允许名单，`roamkey/src/file_transfer/mod.rs`（依赖 T096）
- [x] T098 [US2] 向谁取、何时取、何时丢的规则，含单元测试，`roamkey/src/pictures.rs`（依赖 T091）
- [x] T099 [US2] 后台接线，`roamkey/src/service.rs`（依赖 T092–T098）
- [x] T100 [P] [US2] 裁切、缩小、模糊与蒙层，含对比度单元测试，`roamkey-gtk/src/wallpaper_art.rs`
- [x] T101 [US2] 画清晰图与悬停过渡，`roamkey-gtk/src/device_tile.rs`（依赖 T100）
- [x] T102 [US2] 收 V13，给画布、首屏与被控端画面的方块配图，`roamkey-gtk/src/main_window.rs`（依赖 T092、T101）
- [x] T103 [US2] V13 的分派与模块声明，`roamkey-gtk/src/lib.rs`（依赖 T092）
- [x] T104 [US2] 新增截图，`roamkey-gtk/examples/ui_snapshot.rs`（依赖 T102）
- [x] T105 [US2] 悬停与 V13 的自测，`roamkey-gtk/examples/ui_selftest.rs`（依赖 T102）
- [x] T106 [P] [US2] 更新壁纸说明，`README.md`（依赖 T099、T102）
- [x] T107 [P] [US2] 更新协议与壁纸说明，`DOC.md`（依赖 T099、T102）
- [x] T108 [P] [US2] 更新未发布一节，`roamkey/CHANGELOG.md`（依赖 T099、T102）
- [x] T109 [US2] 验证 US2 场景 1（清晰壁纸与名字，画布、首屏、被控端画面）；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：通过，见 `acceptance.md` 11.1–11.4
- [x] T110 [US2] 验证 US2 场景 3（换壁纸 1 分钟内更新）；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：通过：7–17 秒更新；换的是壁纸文件，没有在系统设置里换
- [x] T111 [US2] 验证 US2 场景 4（取不到壁纸时的渐变色）；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：通过，见 `acceptance.md` 11.1、11.2
- [x] T112 [US2] 验证 US2 场景 5（清晰与毛玻璃状态下名称都清晰可读）；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：通过：单元测试逐像素核对，加截图
- [x] T113 [US2] 验证 US2 场景 6（移上去变毛玻璃、移开恢复）；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：通过：真实窗口与后台，没有用实体鼠标
- [x] T114 [US2] 验证 US2 场景 7（等待允许的与其他电脑取不到，广播里没有）；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：通过，见 `acceptance.md` 11.1
- [x] T115 [US2] 验证 FR-028（与 0.18.0 两个方向共存，图未到时显示色块）；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：通过，见 `acceptance.md` 11.1、11.2
- [x] T116 质量门：`cargo fmt`、`cargo clippy`、`cargo test`、Windows 交叉检查；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：通过，见 `acceptance.md` 11.5
- [x] T118 [US2] 前后台通道写完整的大消息：每个界面一条写任务与有上限的队列，含单元测试，`roamkey-ipc/src/listen.rs`（来源 T099；2026-12-22 实施中查出现有写法会截断 V13）
- [x] T117 没有参与实施的子代理只读复核；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：没有必须修的问题；建议修的两处已修，见 `acceptance.md` 11.6

### 缺陷：深色模式下显示浅色那张（2026-12-22，spec US2 场景 8、FR-029）

自检：作者文件 5 个（T119–T121、T125、T126），验收条件 1 条（T122），编号连续。

- [x] T119 [US2] 按系统外观与用户的固定选择取浅色或深色那张，含单元测试，`roamkey/src/wallpaper/macos.rs`
  - 状态（2026-12-22）：已实现（Opus），主 Agent 读过差异；按复核意见补了测试
- [x] T120 [US2] 来源签名带上外观，KDE 壁纸包的深色图，L12 测试开关，含单元测试，`roamkey/src/wallpaper.rs`（依赖 T119）
  - 状态（2026-12-22）：已实现（Opus），主 Agent 读过差异；按复核意见补了测试
- [x] T121 [US2] 把 L12 传给隔离实例，`scripts/dev-instance.sh`
  - 状态（2026-12-22）：已实现，隔离实例实测用到
- [x] T122 [US2] 验证 US2 场景 8（两种外观各取对的那张，切换后 1 分钟内更新）；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：通过：12.5 秒、14.0 秒更新，见 `acceptance.md` 12.1–12.3；用测试开关代替切换系统外观
- [x] T123 质量门：`cargo fmt`、`cargo clippy`、`cargo test`、Windows 交叉检查；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：通过，见 `acceptance.md` 12.4
- [x] T124 没有参与实施的子代理只读复核；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-22）：没有必须修的问题；建议修的两处测试缺口已补，见 `acceptance.md` 12.5
- [x] T125 [P] [US2] 更新壁纸说明，`DOC.md`、`README.md`（同一处规则的两份说明）
  - 状态（2026-12-22）：已更新
- [x] T126 [P] [US2] 更新未发布一节，`roamkey/CHANGELOG.md`
  - 状态（2026-12-22）：已更新

### 缺陷：拖不进两台之间（2026-12-24，spec US1 场景 7、FR-030）

自检（2026-12-24）：作者文件 11 个（T127–T135、T139、T140），验收条件 1 条（T136），编号连续（T127–T140），没有通配符与多文件行。复核后新增 T141–T147（7 条，各一个文件，其中 5 条改的文件前面已有任务，属于对同一文件的后续修改）。未单列的生成文件：`specs/003-screen-arrangement/acceptance/host-dragging-insert-zh-CN.png`（由 T135 的截图产出）。

- [x] T127 [US1] 插入落法的纯函数：`DropTarget`、`DropKind::Insert`、`pick_drop`、`apply_target`，含单元测试（契约 1.3.2 的三个例子、上下相邻、距离相等时的先后、不合法的 `push`、随机操作保持不变量），`roamkey-ipc/src/arrangement.rs`
  - 状态（2026-12-24）：已实现（Opus），主 Agent 读过差异；复核者另写对照实现逐点比对一致，见 `acceptance.md` 13.8
- [x] T128 [US1] `ArrangeDrop` 增加可省略的 `push`，含序列化测试（不带 `push` 时 JSON 与原来相同），`roamkey-ipc/src/lib.rs`（依赖 T127）
  - 状态（2026-12-24）：已实现；不带 `push` 时 JSON 与原来逐字相同，旧 JSON 能读入
- [x] T129 [US1] 后台按 `apply_target` 处理 Q09 并复核 `push`，含单元测试，`roamkey/src/group.rs`（依赖 T128）
  - 状态（2026-12-24）：已实现；单元测试与真实后台都通过，见 `acceptance.md` 13.3、13.5
- [x] T130 [US1] 画布的预览与落位信号带上让位方向，含单元测试，`roamkey-gtk/src/arrangement_canvas.rs`（依赖 T127）
  - 状态（2026-12-24）：已实现
- [x] T131 [US1] 拖动时用 `pick_drop` 选落法、虚线框画在落点格，`roamkey-gtk/src/arrangement_canvas/imp.rs`（依赖 T130）
  - 状态（2026-12-24）：已实现；系统手势到按下、移动、松手入口之间的代码没有改
- [x] T132 [US1] 主窗口把让位方向放进 `ArrangeDrop`，`roamkey-gtk/src/main_window.rs`（依赖 T128、T130）
  - 状态（2026-12-24）：已实现；界面自测读回了实际发出的请求
- [x] T133 [P] [US1] 演示脚本跟着新的请求字段，`roamkey-gtk/examples/ui_tour.rs`（依赖 T128）
  - 状态（2026-12-24）：已跟着改，能编译；演示本身没有重新录制
- [x] T134 [US1] 界面自测：上三下一时把下面一台拖到两台之间，发出的请求与预览都是插入；拖到方块正中仍是对调，`roamkey-gtk/examples/ui_selftest.rs`（依赖 T131、T132）
  - 状态（2026-12-24）：6 项通过，见 `acceptance.md` 13.4
- [x] T135 [P] [US1] 截图：拖到两台之间时的预览，`roamkey-gtk/examples/ui_snapshot.rs`（依赖 T131）
  - 状态（2026-12-24）：已产出；最终这一张是 T143 之后重拍的，四台完整可见
- [x] T136 [US1] 验证 US1 场景 7（上三下一，拖到任意相邻两台之间一次排进去，仍连成一片；原有的对调、移到空位、方向键不变）；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-24）：模拟通过，见 `acceptance.md` 13.3–13.6：规则层全覆盖；界面层一种布局、左右方向、模拟的后台答复；后台层真实程序、左右方向，被控端同步一致。当时没有在真实窗口里拖过，界面与后台没有在同一次运行里连起来；之后补做了，见 T149
- [x] T137 质量门：`cargo fmt`、`cargo clippy --workspace --all-targets --all-features`、`cargo test --workspace`；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-24）：通过，见 `acceptance.md` 13.7：测试 1318 过 0 败，界面自测 164 过 0 败，Windows 交叉检查通过
- [x] T138 没有参与实施的子代理只读复核；记录到 `specs/003-screen-arrangement/acceptance.md`
  - 状态（2026-12-24）：共三次核对（第一版代码；修改后的代码与文稿；提交 `1621b3b` 与修后全文），都没有必须修的代码问题；指出的建议与表述问题都已处理，最后两处文字改后经复核者看过，与事实一致、没有必须改的，见 `acceptance.md` 13.8、13.10。复核者的结论是：可以按“已提交到本地、模拟通过、没有用真实鼠标试过、没有打包”交付，不能称为完整实测通过
- [x] T139 [P] [US1] 更新“Moving a tile”一段，`docs/GUIDE.md`
  - 状态（2026-12-24）：已更新，并按复核意见把“相邻”写清
- [x] T140 [P] [US1] 更新未发布一节，`roamkey/CHANGELOG.md`
  - 状态（2026-12-24）：已加一行

独立复核（T138）之后新增的工作（2026-12-24，来源见 `acceptance.md` 13.8）：

- [x] T141 [US1] 补两处测试：插入后补位以被拖方块那一片为锚（与以主控端为锚结果不同的排列）；上下方向对调与插入的分界，`roamkey-ipc/src/arrangement.rs`（来源 T127）
  - 状态（2026-12-24）：已补两条；实施者与复核者各自改坏验证过
- [x] T142 [US1] 插入预览的平移量 `preview_offset`，含单元测试，`roamkey-gtk/src/arrangement_canvas.rs`（来源 T130）
  - 状态（2026-12-24）：已实现，含单元测试
- [x] T143 [US1] 插入预览整体向让位的反方向平移半格（方块、接缝、虚线框），让位的方块不再被画布边缘裁掉，`roamkey-gtk/src/arrangement_canvas/imp.rs`（依赖 T142；来源 T131）
  - 状态（2026-12-24）：已实现；复核者逐项走查没有发现问题；动画过程只读过代码
- [x] T144 [US1] 界面自测补一项：插入预览里四台都在画布之内、虚线框正对两台之间，`roamkey-gtk/examples/ui_selftest.rs`（依赖 T143；来源 T134）
  - 状态（2026-12-24）：2 项通过；实施者报告改坏后失败
- [x] T145 [P] [US1] 请求字段的说明补上 `push`，`DOC.md`
  - 状态（2026-12-24）：已补
- [x] T146 [P] [US1] 单元测试对照表补上插入一行，`specs/003-screen-arrangement/quickstart.md`
  - 状态（2026-12-24）：已补
- [x] T147 [US1] 界面自测补一项：松手并收到后台答复后，四台排成一排、没有残留的半格偏移，`roamkey-gtk/examples/ui_selftest.rs`（依赖 T143、T144；来源 T134）
  - 状态（2026-12-24）：2 项通过；实施者报告改坏后失败；后台答复是模拟的，不带动画

目标检查指出缺口之后新增的工作（2026-12-24；来源：会话目标里的“在界面上实测拖动”与“`cargo test --workspace` 通过”）：

- [x] T148 在分支最新提交上重跑质量门；记录到 `specs/003-screen-arrangement/acceptance.md`（来源 T137）
  - 状态（2026-12-24）：通过，见 `acceptance.md` 13.11：提交 `dcb2c7d` 的导出目录里测试 1399 过 0 败，界面自测 164 过 0 败，格式、静态检查、Windows 交叉检查通过；稍后分支上又多了别的任务的提交，在 `25a2aa8` 上再跑一遍，测试 1533 过 0 败，其余同样通过
- [x] T149 [US1] 在真实窗口里拖动：带界面的程序连着真实后台，鼠标事件由程序向系统投递；记录到 `specs/003-screen-arrangement/acceptance.md`（来源 T136）
  - 状态（2026-12-24）：五个场景都做成，见 `acceptance.md` 13.12：上三下一两种插入、正中对调、上下方向两种插入，后台结果与截图都符合预期。鼠标事件是程序投递的，不是人手。最早四次上下布局的拖动各伴随一条图形库的断言提示；在修复前、只含这次改动、含全部提交的三种程序上对照过：单看版本解释不了，与时间段一致，修复前的程序没有在出现提示的时间段跑过；没有证据表明由这次改动引起，也不能完全排除，原因没有查清
- [x] T150 没有参与实施的子代理只读核对 T148、T149 的记录（来源 T138）
  - 状态（2026-12-24）：第四、五次只读核对。13.11 两遍质量门的数字与日志一致；13.12 五个场景与五轮对照的结果、次数、时间与日志、四份配置、截图一致，检查逻辑没有会把失败判成通过的漏洞。第四次指出三处并已改、改后经复核者看过：退回步骤里 `CHANGELOG.md` 的冲突、被打断几次的原因与是否已按下、第一个场景的按下点偏上。第五次指出三处并已改（改后的文字没有再交它看）：对照结论的写法、断言提示的次数（四次）、`25a2aa8` 之前别的任务的提交数（五个）。图形库提示按复核者建议做了对照：单看版本解释不了，与时间段一致，修复前的程序没有在出现提示的时间段跑过，原因未查清。结论：“真实窗口里通过（鼠标事件由程序投递），人手握鼠标没有试”成立

---

## Dependencies & Execution Order

- Phase 1：002 提交之后做 T001、T002，然后才开第 1 轮。
- 第 1 轮（Phase 2）：T003 → T004 同一执行者依次做；T005 开工时先做 T006，T007 依赖 T006 才能编译；T008 → T009、T010 依次（同一执行者）。四个工作包之间互不依赖。
- 第 2a 轮（Phase 3）依赖第 1 轮全部完成：
  - T011 开工时先做 T012；T013 依赖 T003、T004、T008、T010、T011。
  - T014 依赖 T012；T015 依赖 T003、T004、T014。
  - T016 → T017 → T018、T019；T020 无依赖。
  - T021、T022 依赖 T004。
  - T023、T025 依赖 T005；T024 依赖 T006、T023；T026 依赖 T005、T023–T025。
  - 组状态包（T023–T026）整包排在 `specs/002-host-home-discovery` 修订（"允许与忽略"，002 的 T074–T084）合并之后开工：两者改同一批文件与函数（`plan.md` 增补 13）。第 2a 轮的其他包（T013、T015、T021、T022）不碰 002 修订改过的文件，可以先做。
  - T027 在 T011–T026 全部合并之后，串行。
- 第 2b 轮（Phase 4）依赖第 2a 轮全部完成（含 T027）：
  - T028 → T029、T030（T030 依赖 T008 的接口）。
  - T031 依赖 T005、T026、T027。
  - T032 → T033；T033 依赖 T007、T026、T027。
  - T034 → T035 → T036；T035 依赖 T007。
  - T037 先做；T038、T039 依赖 T005、T007、T037；T040 无依赖。
  - T041 → T042；T042 依赖 T037。
- 第 3 轮（Phase 5）依赖第 2b 轮全部完成：T043 → T044；T045–T053 依赖 T038、T039、T042；T054 → T055 → T056 在 T044 与 T045–T053 都合并之后；T057 在 T043–T056 全部合并之后，串行。
- 验证任务（Phase 6–12）依赖第 3 轮全部完成（含 T057）；夜里与 Windows 的部分按 `plan.md` 的"验证安排"补做，补做前该任务保持未勾选，验收记录里先写白天的结果与"待夜测"。
- 第 4 轮：T084、T085 在验证任务的白天部分完成后进行；T089 在 T088 之后；T090 最后。
- 各轮的分工见 `plan.md` 的"实施编排"：
  - 第 1 轮：T003、T004（Opus）；T005、T006（Opus）；T007（Sonnet）；T008–T010（Opus）。
  - 第 2a 轮：T011–T013（Opus）；T014、T015（Opus）；T016–T020（Sonnet）；T021、T022（Sonnet）；T023–T026（Opus）；T027（Sonnet，串行）。
  - 第 2b 轮：T028–T030（Sonnet）；T031（Sonnet）；T032、T033（Sonnet）；T034–T036（Opus）；T037–T040（Opus）；T041、T042（Opus）。
  - 第 3 轮：T043、T044（Opus）；T045–T056（Opus）；T057（Sonnet，串行）。
  - 第 4 轮：T084、T085（Sonnet）；T089（Opus，未参与实施）。
- T001、T002、验证任务、T086–T088 与 T090 由主 Agent 完成。

## Implementation Strategy

- 先把不接触系统的规则做完并用单元测试定死：排列、壁纸色块与配色、协议编解码（第 1 轮），路由与换目标、被控端出口、组状态（第 2a 轮）。它们白天在本机就能充分验证。
- 再接到采集、回放、连接与界面上；每轮合并后跑质量门与"两份实例直接相邻穿越"的回归，保证 002 的行为不被破坏。
- User Story 1–3 是最小可用范围：做完后主控端可以拖动排列、看到壁纸色块、一台接一台地穿过去。
- 白天在本机能验证的全部做完后提交；需要真机与 Windows 的场景在夜里 3:00 之后补测，更新验收记录后再提交一次。
