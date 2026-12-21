# 003 多台串联穿越：技术设计（设计子代理原文）

> 来源：2026-12-21 由一位只读的设计子代理（Opus）产出，主 Agent 未改动正文。
> 行号是当时读到的代码位置（提交 `929b2d5` 之上，002 第 1 轮正在进行），会随代码变化。
> 文末"未确认事项"里的假设都没有在真机上验证过；采纳情况以 `specs/003-screen-arrangement/research.md` 为准。

## 结论摘要

1. **怎么报告**：被控端按主控端下发的 `ExitEdges`，在两类边上建边界。朝主控端的那一侧用"回程边界"：抓取，沿用现有回程路径，所以文件拖回主控端仍然可用。朝其他被控端的各侧用"只报告"边界：不抓取，碰边时发 `EdgeExit{serial, side, fraction}`。
2. **谁来决定**：主控端查路由表。邻居是主控端自己，就释放采集，把本机光标放到对应边的比例位置。邻居是 C，就保持本机抓取：对 B 补发抬键并离开，对 C 走现有的 `HandoverEnter` 和 Ack 门控，600 ms 没有应答就退回 B。没有邻居就忽略。
3. **协议**：新增能力位 `CAP_GRID_V1 = 1<<4`，新增 3 个定长事件，编号 32、33、34，协议标识不变。旧对端只能从主控端直接进入，也只能直接回主控端，即 002 的行为。
4. **capture.rs 的核心改造**：把"抓取边界的句柄"和"当前目标"拆开。现在两者默认相同，一共有 7 处依赖这一点。
5. **三个最大风险**：
   - Windows、libei、layer-shell 能否检测到回放光标碰边，没有在真机上验证过。
   - 被控端只报告不抓取，需要 macOS 和 Windows 后端各加一条不抓取的路径。退化方案（先抓取再立即释放）有吞掉按键的风险。
   - 002 的 service 改动和本设计都要改 `service.rs`，必须排队进行。
6. **最没把握的地方**：
   - 换目标的 600 ms 超时是否够用。C 在应用进入请求时，先释放本机采集，这一步最长可等 2 秒（`emulation.rs:535`）。
   - 从 C 回主控端时如果正在拖文件，这条路径能否照常工作。
7. **核实后推翻了调研的一处推断**：剪贴板和文件粘贴在不相邻的电脑之间**并不天然可用**。主控端分发剪贴板时只发给有边界的连接（`client.rs:750` 的 `s.active`），需要改。

---

## 1. 现状核对

**结论**：一次完整穿越的时序如下表。被控端检测"回放光标碰到回程边"，靠的是它自己的采集后端在进入的那条边上建 `EnterOnly` 边界。这套机制按位置注册，本身可以推广到任意一条边。但现在碰边就会"抓取"，不适合"只报告"。

| 步 | 端 | 函数（当前行号） |
|---|---|---|
| 1 | A 后端碰边，产生 `Begin` 并带上比例坐标 | macOS `input-capture/src/macos.rs:1208-1260`；比例由 `normalize_cursor_in_layout` 算出（`input-capture/src/lib.rs:321`） |
| 2 | 按位置分发事件给句柄，同时更新撞墙判断模型 | `input-capture/src/lib.rs:1153-1255` |
| 3 | 修饰键门控，然后处理 `Begin`：检查会话已协商、重置状态、构造 `HandoverEnter{serial, pos=对边, cross_fraction}` | `roamkey/src/capture.rs:1604`（门控）、`1700`、`1805-1831`、`1838-1888`、`1890-1936`；发送在 `1986` |
| 4 | Ack 之前的输入进入 `pending_input` 排队，`HandoverEnter` 每 100 ms 重发一次 | `capture.rs:1942-1957`、`1136-1147` |
| 5 | B 收到进入请求：判断新旧、释放本机采集、清掉旧按键、把光标放到边上、回报元数据、记下输入归属、回 Ack、通知上层 | `roamkey/src/emulation.rs:697-876`（释放采集 `784`，放光标 `797-827`，元数据 `839`，记归属 `850`，回 Ack `860`，通知 `869`） |
| 6 | B 的 service 在进入的那条边上建 `EnterOnly` 边界 | `roamkey/src/service.rs:1081-1098` → `add_incoming` `1911-1932` |
| 7 | A 收到 Ack：切换到发送状态，补发排队的输入 | `capture.rs:1250-1268` → `complete_handover_ack` `926-967` |
| 8 | 正常发送输入，B 回放 | `capture.rs:1958-1967`；`emulation.rs:1011-1033` |
| 9 | B 的采集后端发现回放光标越过回程边，产生 `Begin`；因为同一位置没有出站连接，立即释放 | `macos.rs:1131`（本进程注入的事件不算外部输入）、`1208`；`capture.rs:1755-1777` |
| 10 | B 的 service 让回放任务发 `HandoverLeave{serial, RELEASE_ONLY}`；B 立刻撤销输入归属，并重发直到对方确认 | `service.rs:1643-1698` → `emulation.rs:1251-1303`；重发在 `1426` 起 |
| 11 | A 收到后释放：给 B 补发抬键、清零修饰键、发 `HandoverLeave`，再按撞墙模型算出的位置释放本机光标，最后回确认 | `capture.rs:1372-1411` → `release_capture` `2109` → `notify_peer_of_leave` `2185-2272` → `lib.rs:460-487` |

**各后端怎么检测碰边**

- **macOS**：事件监听里只放过其他程序注入的事件；本进程注入的回放事件照常参与触边检测（`macos.rs:1037-1048`、`1131`）。检测时遍历所有已注册的位置，按显示器的实际轮廓判断，并要求移动方向朝外（`macos.rs:331-348`、`122-144`）。可以推广到任意边，已在用。但一旦碰边就会隐藏光标、把光标固定在边上并吞掉事件（`start_capture` `395-410`，`1268-1309`）。
- **Windows**：用低级鼠标钩子判断，`entered_barrier` 检查四个方向，再看该方向是否已注册（`input-capture/src/windows/event_thread.rs:388-468`，`windows/display_util.rs:48-71`）。可以推广到任意边。代码没有过滤注入事件，但没有验证过 `SendInput` 注入的移动越界时坐标是否落在屏幕外。另外 `Begin` 里的光标位置和比例都是空的（`event_thread.rs:454-457`）。
- **libei（门户）**：边界由合成器负责，触发即抓取（`libei.rs:615-650`），有比例。回放光标能否触发，未知。
- **layer-shell**：在屏幕边缘放一条贴边的面，光标进入即产生 `Begin`（`layer_shell.rs:1069`、`1250`），有比例。
- **X11**：没有实现（`x11.rs:11-14` 直接返回"未实现"），任何边都检测不到。
- **dummy**：采集端按脚本 `begin <side>` 触发，与回放端毫无联系，比例为空（`input-capture/src/dummy.rs:225-236`）。回放端只记日志，不报告屏幕尺寸，也不支持把光标放到边上（`input-emulation/src/dummy.rs`）。

---

## 2. 协议设计

**结论**：新增 3 个定长事件，都走现有的 DTLS/UDP 会话。

- **能力位**：已经用掉的是第 0–3 位（`roamkey-proto/src/lib.rs:67-77`）。新增 `CAP_GRID_V1: u32 = 1 << 4`，各平台无条件写进 `PROTOCOL_CAPABILITIES`（`lib.rs:78`）。
- **事件编号**：`EventType` 当前最后一个是 `FilePreview = 31`（编号从 0 起，`HandoverEnter = 20` 有测试断言，`lib.rs:1620`）。新事件追加在 `lib.rs:508` 之后。

| 事件 | 编号 | 方向 | 编码（大端，仿 `HandoverEnter`、`HandoverLeave` 的写法） | 长度 |
|---|---|---|---|---|
| `ExitEdges { serial, rev, report_mask, host_side: Option<Position> }` | 32 | 主控端 → 被控端 | `[tag][ver=1 u8][serial u32≠0][rev u32][report_mask u8][host_side u8: 0..3 或 0xFF]` | 12 |
| `ExitEdgesAck { serial, rev }` | 33 | 被控端 → 主控端 | `[tag][serial u32≠0][rev u32]` | 9 |
| `EdgeExit { serial, side, seq, fraction: Option<f32> }` | 34 | 被控端 → 主控端 | `[tag][ver=1][serial u32≠0][side u8][seq u32][present u8][f32]` | 16 |

各边对应的位：Left 为 1<<0，Right 为 1<<1，Top 为 1<<2，Bottom 为 1<<3。顺序与三份 `Position` 枚举的取值一致。

**实现者照做**

- `roamkey-proto/src/lib.rs` 需要补齐：
  - `ProtoEvent` 的三个新变体，以及对应的 `Display`（`348-454`）和 `event_type`（`600-645`）；
  - 定长解码 `TryFrom`（`651-780`）、`decode_fixed_event` 的长度表（`795-833`，分别为 12、9、16）、编码 `From`（`856-1005`）。
- 校验规则：
  - `serial` 用 `decode_nonzero_handover_serial`；
  - 掩码只允许低 4 位；`host_side` 取 `0xFF` 或合法位置，且不能同时出现在 `report_mask` 里；
  - `fraction` 的校验与 `HandoverEnter` 相同（`lib.rs:724-729`）；
  - `ver` 不等于 1 时报一个新的错误类型 `InvalidGrid`。
- 三个事件都能放进 `MAX_EVENT_SIZE`（26 字节）。

**丢包与重发**

- **`ExitEdges`**：
  - 主控端在每次给支持本能力的目标发 `HandoverEnter` 时同时发出；当前目标的出口变化时，`rev` 加一再发。
  - 放进新字段 `pending_exit_edges`，在现有的 100 ms 重发计时里重发（`capture.rs:1118-1148`），直到收到序号和 `rev` 都相同的 `ExitEdgesAck`。
  - 被控端只接受"`serial` 更新，或 `serial` 相同且 `rev` 更新"的那一份（用现有的 `serial_is_newer` 判断，`emulation.rs:197`），重复的照样回确认。
- **只报告边的 `EdgeExit`**：不重发。用户继续往外推，150 ms 后就会再报一次，这本身就是重发。
- **朝主控端那一侧的 `EdgeExit`**：这一侧沿用现有的回程语义（B 先撤销输入归属），所以放进现有的 `pending_leaves` 每 100 ms 重发（`emulation.rs:1295`、`1426` 起）。收到主控端对同一 `serial` 的 `HandoverLeave` 或 `HandoverLeaveAck` 就清掉。即使全部丢失，主控端下一次发输入时会收到 B 的 `OwnershipLost`，然后自己释放（`capture.rs:1280-1289`），只是落点不再按比例。
- **不需要新的离开模式（调研里提到的 RETARGET）**：B 处理 `HandoverLeave` 时根本不看 `mode`（`emulation.rs:894`），撤销归属并清除按键（`926-929`）已经够用。

**与旧对端共存**

- 未知编号会被跳过，不会断开连接：主控端一侧见 `connect.rs:1090-1099`，被控端一侧见 `listen.rs:942` 和 `emulation.rs:1175`。
- **新主控端，旧被控端**：不发 `ExitEdges`。旧被控端照旧在进入的那条边建回程边界。路由表把它当作"不可路由"：别的被控端不会把它列为出口，它自己也只能回主控端。结果是它只有在与主控端直接相邻时才能进入，也就是 002 的行为。
- **旧主控端，新被控端**：被控端从 Hello 里看不到这个能力位，就走原来的路径（`service.rs:1088-1097`）。
- **规则**：一个会话只要双方都支持本能力，被控端就**只按 `ExitEdges` 建边界**，不再按进入的那条边建。主控端对这类目标**每次都发** `ExitEdges`。手动添加的旧式连接，`host_side` 填进入的那条边，`report_mask` 填 0。

---

## 3. 主控端采集任务（`roamkey/src/capture.rs`）

### 3.1 "活动目标就是抓取边界句柄"这一假设出现在哪里

改法：新增字段 `grab_handle: Option<CaptureHandle>`（产生 `Begin` 的那个边界），`active_client` 只表示当前目标。

| # | 位置 | 问题 | 改法 |
|---|---|---|---|
| 1 | `capture.rs:1986-1988`：`send_on_session(proto_event, handle, session)` | 这里的 `handle` 是后端事件带来的**边界**句柄。目标是 C、抓取仍在 B 的边上时，输入会发错对象 | 改用 `self.active_client` |
| 2 | `2001`、`2026`：`clear_failed_session(handle, …)` | 同上 | 改用 `active_client` |
| 3 | `1733`：`deliver_drop(handle, …)` | 同上 | 改用 `active_client` |
| 4 | `1363`：`arm_return(self.get_pos(handle), …)` | `handle` 是目标。目标没有注册边界时，`get_pos` 会触发 `expect` 崩溃（`763-765`） | 改用 `try_get_pos`。只有目标等于 `grab_handle` 时才装上"带文件返回"，否则当作不带文件的返回，并提示一次 |
| 5 | `775-814`：`command_as_ctrl`、`crossing_modifier` 只在已注册边界的句柄里查找 | 不相邻的 C 没有边界，设置查不到 | 新增 `peer_settings: HashMap<CaptureHandle, PeerSettings{command_as_ctrl, crossing_modifier}>`，由 `SetCommandAsCtrl` 和 `SetCrossingModifier` 无条件写入。注册信息里的副本只供后端在碰边前预检（`crossing_modifier_at`，`799`） |
| 6 | `1415-1452`：对端尺寸、显示器布局、灵敏度按位置保存；还有 `InputCapture` 的撞墙模型（`lib.rs:922` 起） | 抓取在 B 的边上，模型却会用 B 的几何数据去判断 C | 目标支持本能力时，整个抓取期间关闭建模：沿用 `modeling_disabled_for`，并对抓取位置调用 `clear_peer_bounds` 和 `clear_peer_sensitivity`。此时回主控端靠 `EdgeExit` 给出的精确比例，用不上模型 |
| 7 | 释放时的落点：`release()` 用模型推算（`lib.rs:460-467`、`878-915`） | 多跳时模型没有意义 | 在 `input-capture/src/lib.rs` 新增 `release_to_edge(pos, fraction: Option<f32>)`：用 `display_layout()?.project_fraction(display_edge(pos), f)` 算出落点，再交给 `capture.release(Some(target))`；比例为空时等同 `release_no_host_warp`。按释放快捷键、外部输入接管、锁屏等情况仍用 `release()`，建模关闭时落点为空，光标回到当初抓取的位置 |
| 8 | `Destroy(h)`（`1514-1547`） | 现在只要 `h == active_client` 就释放。按需求，排列变化时鼠标应留在当前电脑；而且 `InputCapture::create` 对重复 id 会断言失败（`lib.rs:414`） | 见 3.4：拆成"拆边界"和"对端移除"两种请求；捕获任务改用内部边界编号 |

**新增的请求和接口**

- `CaptureRequest::SetRoutes(RouteTable)`：路由表，见第 7 节。
- `CaptureRequest::SetPeerSettings(handle, PeerSettings)`。
- `CaptureRequest::PeerRemoved(handle)`：当前目标是它就释放。
- `InputCapture::pressed_keys_snapshot() -> Vec<scancode::Linux>`：只读当前按着的键，不清空（现在只有会清空的 `take_pressed_keys`，`lib.rs:1095`）。

### 3.2 从 B 换到 C 的状态机

在现有的 `State`（`WaitingForAck` / `Sending`，`capture.rs:2295-2299`）之外，加两个字段：

- `hop: Option<HopCtx{prev, prev_session, side, fraction, deadline, is_fallback}>`；
- `cooldown: HashMap<CaptureHandle, Instant>`。

还要新增 `peer_pressed_buttons: HashSet<u32>`（真正发到对端、尚未抬起的鼠标键）和 `last_modifiers: Option<Event>`（最近一次修饰键状态事件）。

| 状态 | 事件 | 动作 | 新状态 |
|---|---|---|---|
| 空闲 | 边界 h 产生 `Begin` | 现有流程（`1755-2040`）。另外：`grab_handle = h`；目标支持本能力时，一并发 `ExitEdges` 并放进重发队列，同时关闭建模 | 等待 Ack（无 hop） |
| 等待 Ack（任意） | 收到输入 | 进 `pending_input` 排队，满 256 条就释放（现有逻辑） | 不变 |
| 等待 Ack（无 hop） | 100 ms 计时 | 现有的无限重发，不变 | 不变 |
| 等待 Ack（任意） | 目标回 Ack | `complete_handover_ack`：补发排队输入，清掉 `hop` | 发送中 |
| 等待 Ack（hop，非退回） | 超过截止时间（600 ms），或 C 断开，或发送失败 | 给 C 冷却 5 秒；对 C 执行离开清理（C 可能已经生效，只是 Ack 丢了）；以 `HandoverEnter{新 serial, pos=side, fraction}` 重新进入 B；保留排队的输入；`hop.is_fallback = true` | 等待 Ack（hop 退回） |
| 等待 Ack（hop 退回） | 截止时间、断开或发送失败 | `release_capture()`，光标回到当初抓取的位置 | 空闲 |
| 发送中（目标 B） | 收到 `EdgeExit`：会话、`serial` 与当前一致，决定是"回主控端" | 给 B 补发抬键和抬起鼠标键、清零修饰键、发 `HandoverLeave`；然后 `release_to_edge(side 的对边, f)`；执行延后的拆边界 | 空闲 |
| 发送中（目标 B） | `EdgeExit` 决定是"转到 C" | 第一步，执行 `leave_active_peer()`：从 `notify_peer_of_leave`（`2185-2272`）中抽出向对端发清理的部分。第二步，`active_client = C`，`active_session = C 当前会话`，分配新 `serial`，`command_ctrl_mapper.reset(C 的设置)`，清空 `pending_input`。第三步，把 `pressed_keys_snapshot()` 逐个作为按下事件，再加 `last_modifiers`，放进 `pending_input`。第四步，发 `HandoverEnter{serial, pos=side 的对边, Some(f 或 0.5)}` 和 `ExitEdges`。第五步，发 `ClientEntered(C)`，设好 `hop` | 等待 Ack（hop） |
| 发送中 | `EdgeExit` 决定"忽略" | 只记日志（限速） | 不变 |
| 等待 Ack（任意） | 收到 `EdgeExit` | 忽略 | 不变 |
| 非空闲 | 按下释放快捷键、外部输入接管、锁屏、当前 `serial` 的 `OwnershipLost` | 现有的 `release_capture`（`1737-1753`、`2055-2068`、`1280-1289`）；之后执行延后的拆边界 | 空闲 |
| 等待 Ack（无 hop）或发送中 | 当前目标断开 | 现有流程：`clear_failed_session`（`1185-1208`）加 `capture.release()` | 空闲 |
| 发送中（目标 T） | `SetRoutes` | 重新计算 `exit_spec(T)`；有变化就 `rev` 加一，发 `ExitEdges` 并重发直到确认 | 不变 |
| 发送中（旧式目标） | 收到 `HandoverLeave` 或 `Leave(RELEASE_ONLY)` | 现有处理（`1323-1411`） | 空闲 |

**"转到 C"的前提条件**（任一不满足就忽略，B 的光标停在边内）：

1. 路由表里，B 在 `side` 方向的邻居是 C。
2. C 有当前会话，Hello 中同时带有 ATOMIC、TRANSACTIONAL 和 GRID 三个能力位。
3. C 不在冷却期。
4. `peer_pressed_buttons` 为空，也就是没有按着鼠标键在拖动。
5. C 要求按住的修饰键确实按着：用 `capture.keys_pressed(crossing_modifier_keys(m))` 判断（`capture.rs:816-826`）。

**防卡键**

- 离开 B 时，按真正发到 B 的按键集合补发抬起（现有的 `release_peer_keys`，`2162`），并新增对 `peer_pressed_buttons` 的抬起。B 收到 `HandoverLeave` 后会撤销归属，后端也会再清一次（`emulation.rs:926`）。
- C 收到的事件序列是"当前按住的键的按下，加修饰键状态，再加之后的输入"。从一个所有键都已抬起的状态看，这个序列是自洽的；退回 B 时同样自洽，所以排队的输入不用清空。
- 每发出一个按键，都更新 `peer_pressed_keys`（`851`、`2006`），保证清理时以"对端实际收到的"为准。

### 3.3 从远处回到主控端；释放快捷键

- 主控端在 C 的哪一侧，就把哪一侧作为 `host_side` 告诉 C（第 5 节说明 C 侧怎么建边界）。C 越过这一侧时报 `EdgeExit`，主控端按上表"回主控端"处理。落点在本机朝向 C 的那条边，这条边可以和当初抓取的边不同；后端的 `release(warp_target)` 接受任意点。
- 释放快捷键无论目标是谁都直接回本机：清理发给当前目标，光标回到抓取位置（`capture.rs:1737-1742`）。

### 3.4 主控端自己的四条边

- 只给"与主控端所在格子相邻、并且在线"的电脑建 `Default` 边界。在线指会话已建立且收到 Hello。沿用 `service.rs` 的 `activate_client` 和 `deactivate_client`（`2039-2080`）以及 `update_pos`（`2125-2132`）。
- 不相邻的托管电脑只保持连接，不建边界。
- 排列或在线状态变化时，service 先算出差异，再按差异：
  - 只发 `capture.destroy` 和 `capture.create`，**不触发释放**；
  - 只有用户停用或删除一台电脑时，才另外发 `PeerRemoved`（`service.rs:2041-2043`、`2102`）。
- 捕获任务一侧：
  1. 给后端用**内部边界编号**：新增 `next_barrier_id`，以及"边界编号 → 对端句柄"的映射，在 `handle_capture_event` 的入口处翻译。这样同一台对端的新旧两个边界可以同时存在，避免 `lib.rs:414` 的断言失败。
  2. 如果要拆的是 `grab_handle`，先记进 `deferred_destroy`。在 `release_capture`、`release_capture_handover`、`release_to_edge` 以及 `clear_failed_session` 之后的释放路径里，统一调用 `flush_deferred_destroys()`。

---

## 4. 被控端回放任务与采集后端

**结论**：

- 朝主控端的一侧继续用 `EnterOnly` 抓取。
- 朝其他被控端的各侧用新的 `CaptureType::ExitReport`。后端支持时走"不抓取，只报告"；不支持时退化为"先抓取再立即释放"。
- 比例按整个桌面外接矩形归一，与主控端计算进入比例的方法一致（`capture.rs:1905-1908`）。

**`input-capture/src/lib.rs`**

- 新增事件 `CaptureEvent::EdgeReport { normalized_cursor: Option<(f32, f32)> }`，同步更新 `Display`（`101-116`）和 `track_wall_press`（遇到它不做任何事）。
- `Capture` 接口新增方法 `async fn set_report_only(&mut self, pos, bool) -> Result<bool, CaptureError>`，默认返回 `Ok(false)`，表示不支持。
- `InputCapture` 新增 `set_report_only(pos, on)`，返回后端是否支持，并记录每个位置的模式。

**macOS（`macos.rs`）**

- `InputCaptureState` 加 `report_only: HashSet<Position>` 和 `last_report: HashMap<Position, Instant>`；生产者事件加 `SetReportOnly`；`create` 时把位置也放进 `active_clients`。
- 在 `1208` 的分支里，如果碰到的是只报告的位置：
  - 不调用 `start_capture`，直接 `try_send` 一个 `EdgeReport{normalize_cursor_in_layout(...)}`，队列满就丢弃；
  - 返回保留事件，让系统把光标卡在边上；
  - 同一边 150 ms 内只报一次。

**Windows（`windows/event_thread.rs`）**

- 补上比例：在 `441` 之后用 `entry_point` 和 `DISPLAYS` 的外接矩形计算，可以复用 `normalize_cursor_in_layout`。这同时修好了"从 Windows 出发没有比例"的问题。
- 新增线程局部集合 `REPORT_ONLY`：碰到其中的位置时发 `EdgeReport`、不设置 `ACTIVE_CLIENT`、限速 150 ms，然后返回。

**其他后端**

- **layer-shell**：光标进入只报告的贴边面时发 `EdgeReport`，不锁定指针。同一次贴边只报一次，用户要离开边再回来才会再报。
- **libei**：门户的边界一旦触发就会抓取，做不到只报告。退化为"抓取后立即 `release_no_host_warp`"。
- **X11**：做不到，表现是哪一侧都出不去，只能用释放快捷键回主控端，与现在相同。

**被控端捕获任务（`capture.rs`）**

- 后端发来 `EdgeReport` 时，在修饰键门控之前提前处理（参照 `1614-1620`），上报 `ICaptureEvent::EdgeReport{handle, side, normalized_cursor}`。
- 退化模式下，`ExitReport` 边界上来的 `Begin` 同样上报，然后调用 `release_no_host_warp()`。
- `ICaptureEvent::CaptureBegin` 增加 `normalized_cursor` 字段，供朝主控端那一侧带上比例。

**被控端回放任务（`emulation.rs`）**

- 新增状态 `exit_specs: HashMap<(addr, session), (serial, rev, spec)>`。
- 收到 `ExitEdges`：要求对端是支持 GRID 的事务式会话；通过新旧判断后保存，回 `ExitEdgesAck`；如果当前归属（`input_owner_sessions`）正是这个 `serial`，发出 `EmulationEvent::ExitEdgesChanged`。
- 应用 `HandoverEnter` 时（`868-875`），`Entered` 增加 `exits: Option<ExitSpec>` 和 `grid: bool`，带上已经收到的那份。
- 新请求 `EmulationRequest::ReportEdge{addr, session, side, fraction}`：只有当前归属的 `serial` 存在才发 `EdgeExit`；不撤销归属；按 (`serial`, 边) 限速 150 ms，`seq` 递增。
- `EmulationRequest::Release` 增加 `side` 和 `fraction`。会话支持 GRID 且不是带文件返回时，把原来的 `HandoverLeave{RELEASE_ONLY}` 换成 `EdgeExit`，仍然立即撤销归属，并放进 `pending_leaves` 重发（`1262-1301`）。带文件时照旧走 `FileReturn`、`FilePreview`。

**service（被控端一侧）**

- 每个入站连接对应多个边界句柄：`host_side` 一侧用 `EnterOnly`，`report_mask` 里的各侧用 `ExitReport`。改的是 `add_incoming`、`update_incoming`、`remove_incoming`（`1911-1984`）。
- `ExitEdgesChanged` 到来时按差异增删边界。
- `EdgeReport` 转给 `emulation.report_edge`。

**碰边之后、主控端决定之前**：光标被系统卡在边内；输入归属不变，回放照常。主控端决定"忽略"时什么都不用做。

---

## 5. 排列与在线状态的变化

- **鼠标在某台被控端上时排列改变**：主控端不释放，鼠标留在原地。
  - service 推送新的 `SetRoutes`，捕获任务重新计算当前目标的出口，有变化就 `rev` 加一并重发 `ExitEdges`。这是必须的：如果不重发，新出现的邻居那一侧根本没有边界，无法报告。
  - 主控端本机的边界按 3.4 处理，抓取边界延后拆除。
  - 被控端发来的 `EdgeExit` 一律按主控端最新的路由表判断，所以被控端手里的出口信息暂时过期也不会走错，最多是一次被忽略。
- **光标所在的电脑掉线**：沿用现有逻辑，释放回本机，光标回到抓取位置（`capture.rs:1185-1208`）。
- **换目标过程中 C 掉线**：按 3.2 的表退回 B；B 也失败就释放。C 冷却 5 秒，防止来回弹跳。
- **离线的电脑**：路由判断会实时检查会话和 Hello，离线的不会成为出口。主控端也不给离线的相邻电脑建本机边界，避免出现"进去又弹回来"的闪烁（现在的行为见 `capture.rs:1809-1819`）。
- **前提：保持连接**：连接是"第一次发送时才拨号"（`connect.rs:519-549`）。如果 002 没有为托管电脑定期主动拨号，service 需要每 2 秒对"托管但还没有会话"的电脑发一次 `conn.send(ProtoEvent::Ping, h)` 来触发拨号。否则不相邻的电脑永远显示"离线"，剪贴板也传不过来。

---

## 6. 与现有功能的相互影响

- **按比例进入**：
  - 换目标时，`EdgeExit` 里的比例原样放进 `HandoverEnter.cross_fraction`；比例为空时用 0.5。不能留空，留空的含义是"不移动光标"（`emulation.rs:822-827`），C 的光标会停在原来的位置。
  - 回主控端时，比例为空就按抓取位置释放。
  - Windows 的比例由第 4 节补上；dummy 由第 7 节补上。
- **撞墙自动释放模型**：目标支持本能力时，整个抓取期间关闭（见 3.1 第 6 条）。默认阈值本来就是 0（`config.rs:866-869`）。
- **按住修饰键才能穿越**：主控端本机的边界照旧；换到 C 时按 C 的设置判断；回主控端不需要按修饰键。
- **把 Command 当 Control**：每次换目标都按新目标的设置重置映射（`capture.rs:376-418`、`1875-1876`），设置值从 `peer_settings` 读取。
- **文件拖拽**：
  - 从 B 拖到 C 不支持。按着鼠标键时 `EdgeExit` 被忽略，光标停在 B 的边上，拖拽留在 B。建议第一次遇到时给出提示（可选）。
  - 从 B 拖回主控端仍然支持，因为朝主控端那一侧还是 `EnterOnly`，走 `FileReturn` 路径。条件是目标等于抓取边界，否则见 3.1 第 4 条。
- **剪贴板与文件粘贴在不相邻电脑之间**：**现在不可用，需要修改。**
  - 被控端 → 主控端：反向接收不检查边界，可用（`capture.rs:1164-1181`，`service.rs:1361-1410`）。前提是有连接，见第 5 节。
  - 主控端 → 其他电脑：分发对象只有建了边界的连接（`client.rs:742-752` 过滤 `s.active`，被 `service.rs:1550-1555` 调用）。改法：条件放宽为 `s.active || c.managed`（002 新增的 `managed` 字段）。
  - 有了这两点，"在 C 上复制、回到 A 粘贴"（User Story 3 场景 6）可以实现。防回环机制（原始发送者指纹加 1 秒去重）不受影响。
- **防回环**：只报告的边界不抓取，不会出现"同一台电脑同时采集和回放"。朝主控端那一侧的抓取沿用"进入时先释放本机采集"（`emulation.rs:784`）。主控端始终不回放。

---

## 7. 可测试性

**纯函数和可单独测试的状态机**

- **新文件 `roamkey/src/route.rs`**（主控端）：
  - `enum Node { Host, Peer(CaptureHandle) }`
  - `struct RouteTable { rev: u32, … }`，构造函数 `RouteTable::from_cells(host: (i32, i32), cells: &[(CaptureHandle, (i32, i32))], rev) -> Self`，查询 `neighbor(&self, from: Node, side: Position) -> Option<Node>`
  - `struct ExitSpec { report_mask: u8, host_side: Option<Position> }`
  - `fn exit_spec(t: &RouteTable, target: CaptureHandle, routable: &dyn Fn(CaptureHandle) -> bool) -> ExitSpec`
  - `enum ExitDecision { ReturnHost { host_edge, fraction }, Retarget { to, entry, fraction }, Ignore(IgnoreReason) }`
  - `fn decide_exit(t, from, side, fraction, ctx: &ExitContext) -> ExitDecision`，其中 `ExitContext` 包含 `routable`、`buttons_held`、`modifier_ok`、`cooling`
  - `fn hop_timeout(h: &HopCtx, now) -> HopTimeout { Wait, FallbackTo { .. }, Release }`
  - `fn mask_bit(Position) -> u8`
- **新文件 `roamkey/src/exit_edges.rs`**（被控端）：
  - `plan_barriers(spec) -> Vec<(Position, BarrierKind)>`
  - `diff_barriers(current, wanted) -> (要新建的, 要拆的)`
  - `accept_exit_edges(stored: Option<(u32, u32)>, serial, rev) -> bool`
  - `fraction_for(side, (nx, ny)) -> f32`
  - `struct EdgeReportLimiter`
- 协议部分：每个新事件做往返、长度和非法值测试，参照 `lib.rs:1619` 起的写法。
- 状态机里的各个函数都写成同步函数，参照 `emulation.rs:120-231` 的写法，测试第 3.2 节表格的每一行。

**用三份 dummy 实例在一台电脑上验证"A→B→C 再原路返回"，还缺什么**

1. **dummy 回放端模拟"碰到某条边"**。新增 `input-event/src/dummy_desktop.rs`：
   - 进程内的虚拟桌面，尺寸由新环境变量 `ROAMKEY_DUMMY_SCREEN` 指定，例如 `1920x1080`，允许写多块显示器；
   - 纯函数 `apply_motion(layout, cursor, dx, dy) -> (新坐标, 碰到的 (边, 比例) 列表)`；
   - 一个进程内的碰边事件队列，加唤醒器。
   
   `input-emulation/src/dummy.rs` 实现：`display_layout` 返回虚拟布局；`supports_edge_warp` 返回真；`warp_cursor_in_layout` 设置虚拟光标；收到移动时累加并夹到桌面内。日志新增三种记录：`warp`（x, y）、`edge`（side, fraction）、`cursor`（每次移动后的位置，可选）。
2. **dummy 采集端**：
   - 实现 `set_report_only`；订阅碰边事件，对只报告的位置发 `EdgeReport`，对 `EnterOnly` 位置发带比例的 `Begin`；
   - 实现 `display_layout`（同一个虚拟桌面），让主控端 A 能算出回本机的落点；
   - 设置 `ROAMKEY_DUMMY_LOG` 时，`release` 也写一行 `capture_release`，带上落点；
   - 脚本新增 `waitfile <path>`（等待某个文件出现，用来和测试脚本同步），以及 `begin <side> <fraction>`。
3. **排列的注入**：由测试脚本在启动前写好 A 的 `config.toml`（排列和成员名单，键名以 003 的数据模型为准），或通过各实例的 IPC 发 `SetArrangement`（每个实例有独立的 `HOME`，见 002 quickstart）。
4. **验收方法**：
   - 测试脚本看到三份实例的日志都已完成 Hello 后，创建 `waitfile` 等的那个文件。
   - A 的脚本依次执行：`begin right`、`move 3000 0`、`key 30 down/up`、`move -6000 0`。
   - 检查 B 的日志依次出现 `warp`、`motion`、`edge right`；C 的日志出现 `warp`，左侧 y 比例与 B 的 `edge` 比例一致，按键成对出现；然后 C 出现 `edge left`，B 出现 `warp` 和 `edge left`；最后 A 出现 `capture_release`，落点 y 比例一致。
   - 任何一份日志里都不能出现"有按下没有抬起"的按键。

---

## 8. 实施拆分

文件互不重叠，可以并行。

| 包 | 文件 | 难度 | 依赖 |
|---|---|---|---|
| P1 协议 | `roamkey-proto/src/lib.rs` | 一般 | 无 |
| P2 采集抽象层与 macOS | `input-capture/src/lib.rs`、`input-capture/src/macos.rs` | 高 | 无 |
| P3 Windows | `input-capture/src/windows/event_thread.rs`、`input-capture/src/windows/display_util.rs` | 一般 | P2（接口） |
| P4 Linux | `input-capture/src/layer_shell.rs`（libei 不改，走退化） | 一般 | P2 |
| P5 dummy | `input-event/src/dummy_desktop.rs`（新）、`input-event/src/lib.rs`、`input-emulation/src/dummy.rs`、`input-capture/src/dummy.rs` | 一般 | P2；**等 002 第 1 轮改完这两个 dummy 文件之后** |
| P6 主控端换目标 | `roamkey/src/route.rs`（新）、`roamkey/src/capture.rs` | 高（最难） | P1、P2 |
| P7 被控端出口 | `roamkey/src/exit_edges.rs`（新）、`roamkey/src/emulation.rs` | 高 | P1 |
| P8 service 接线 | `roamkey/src/service.rs`、`roamkey/src/client.rs`（剪贴板分发目标） | 高 | P6、P7，002 的 service 工作，003 的排列模块 |
| P9 多实例测试脚本 | `scripts/` 下新增测试脚本 | 一般 | P5、P8 |

**顺序与每一步的验证**

1. **P1 ‖ P2**：
   - P1 用单元测试验证往返、长度和非法值。
   - P2 用 `InputCapture` 加 dummy 后端做单元测试，覆盖落点计算和 `EdgeReport` 的分发；再在 macOS 上用一台被控端手工确认：只报告的边不隐藏光标，日志限速有效。
2. **P3 ‖ P4 ‖ P5 ‖ P6 ‖ P7**：
   - P6、P7 先写纯函数，覆盖第 3.2 节表格每一行的单元测试，再接入各自的任务。
   - P5 测虚拟桌面的 `apply_motion`。
3. **P8**：先跑两份实例，验证"A↔B 直接相邻，并按比例回到本机"（回归 002 的行为）；再跑三份实例，验证 A→B→C→B→A。
4. **P9 加真机**（凌晨 3 点停掉 Mousehop 后）：三台 Mac 排成一排，验证 SC-005 的跟手程度、多显示器、分辨率不同；有 Windows 时验证第 4 台以及 Windows 被控端能否检测到碰边。

---

## 未确认事项

1. **Windows 低级钩子能否看到 `SendInput` 注入的、越过屏幕的移动坐标**（`display_util.rs:48-56`）。
   - 不成立时：Windows 被控端检测不到任何出口，包括现在已有的回程。
   - 需要改用定时读取光标位置判断。
2. **macOS 对只报告的边返回"保留事件"后，系统会不会把光标卡在边上**；回放事件里是否带有朝外的移动量（`crosses_display_contour` 依赖它）。
   - 不成立时：只报告的边要么触发不了，要么光标会越过边缘，需要退化为抓取模式。
3. **GNOME 等合成器的门户边界，以及 layer-shell 的贴边面，会不会被回放的虚拟指针触发**。
   - 不成立时：Linux 被控端没有出口。
4. **600 ms 换目标超时**：C 在应用进入请求时先释放本机采集，这一步最长可等 2 秒（`emulation.rs:530-540`）。
   - 太短会误判成"没有应答"并退回 B，需要实测调整。
5. **退化模式（先抓取再释放）下，抓取期间被吞掉的注入按键会不会造成被控端卡键**。只影响 libei。
6. **从 C 回到主控端时正在拖文件**：主控端的抓取在 B 的边上，C 又与主控端相邻。这种情况下"带文件返回"能否照常工作（`capture.rs:1344-1371`）。
   - 不成立时：按 3.1 第 4 条退化为不带文件。
7. **002 是否会对不相邻的托管电脑定期主动拨号**。
   - 不会时：P8 需要自己加保持连接的逻辑，否则这些电脑一直显示离线，第 6 节的剪贴板修改也无从生效。
8. **按住的修饰键快照能否正确恢复 CapsLock 这类锁定状态**：依赖采集流里最近一次修饰键状态事件。
   - 不成立时：在 C 上大小写锁定可能与实际不一致。

## 没有读的部分

- `roamkey/src/service.rs`：除 `1076-1165`、`1361-1410`、`1520-1600`、`1631-1750`、`1905-2155` 以外都没读，包括主循环、剪贴板来源判断和"给入站连接发剪贴板"的部分。
- `roamkey/src/listen.rs`：只看了解码入口。
- `roamkey/src/client.rs`：只看了 `735-760` 和 grep 结果。
- `input-capture/src/layer_shell.rs`、`input-capture/src/libei.rs`：只看了 `Begin` 附近。
- 各系统的回放后端（macOS、Windows、wlroots、libei）；`file_transfer` 全部；`roamkey-ipc` 全部（正在被修改）；界面代码。
- 003 的交互设计文档和原型、`checklists/`；002 的 `plan.md`、`tasks.md` 只用 grep 看了一部分。
- 配置里的排列键名，以及 003 排列模块的类型：还不存在，第 7 节对它们的引用是假定。

### Critical Files for Implementation
- /Volumes/Data/workspace/tool/mousehop/roamkey/src/capture.rs
- /Volumes/Data/workspace/tool/mousehop/roamkey/src/emulation.rs
- /Volumes/Data/workspace/tool/mousehop/roamkey-proto/src/lib.rs
- /Volumes/Data/workspace/tool/mousehop/input-capture/src/lib.rs
- /Volumes/Data/workspace/tool/mousehop/input-capture/src/macos.rs
