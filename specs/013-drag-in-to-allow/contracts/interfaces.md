# 接口约定：新电脑拖进排列面板即接入

对应 [spec.md](../spec.md) 与 [plan.md](../plan.md)。既有接口见 `specs/003-screen-arrangement/contracts/interfaces.md`（排列的纯函数 1.3、界面请求 Q09–Q13）与 `specs/002-host-home-discovery/contracts/interfaces.md`（Q14、Q15）；这里只写新增与改动。

## 1. 新电脑的落位（`roamkey-ipc/src/arrangement.rs`）

坐标约定与 003 的 1.3.2 相同：格子 `(x, y)` 占据 [x, x+1) × [y, y+1)，中心 `(x+0.5, y+0.5)`；主控端在 `(0, 0)`。

| 编号 | 函数 | 作用 |
| --- | --- | --- |
| E13-01 | `pick_entry(&self, center: (f64, f64)) -> DropTarget` | 一台不在排列里的电脑，松手时中心在 `center`，该怎么落 |
| E13-02 | `apply_entry(&self, host: &str, key: &str, target: DropTarget) -> Arrangement` | 把 `key` 按 `target` 放进排列 |

### 1.1 `pick_entry`

1. 候选点三类：
   - **挡住**：每台已有电脑的格子中心。
   - **插入**：每对左右相邻或上下相邻的电脑共用边的中点，落法与 `pick_drop` 的插入点相同（`insertion_points`：两侧连着的台数少的一侧让位，一样多时右侧、下侧让位）。
   - **空位**：每个空着、且上下左右紧挨至少一台电脑的格子的中心。
2. 取离 `center` 最近的候选（欧氏距离）。距离相等时：挡住、插入、空位；同类之间按落点格子的 `(y, x)` 从小到大，插入之间再按“左右相邻先于上下相邻”。
3. 赢的是“挡住”时：不对调、不挤走，改取离 `center` 最近的空位（距离相等按 `(y, x)`），返回 `DropTarget::cell(那个空位)`。
4. `center` 含 NaN 时返回 `DropTarget::cell(self.auto_place())`。
5. 返回值总是合法的：`push` 为空时 `cell` 是空位；`push` 不为空时 `cell` 与 `cell` 逆着 `push` 的那一格都有电脑。

例（供单元测试；A 是主控端）：

- A 在 `(0,0)`、B 在 `(1,0)`。`center = (-0.5, 0.5)` → 落 `(-1,0)`。`center = (1.0, 0.5)`（两台共用边的中点）→ 插入：`cell = (1,0)`、`push = 右`。`center = (1.5, 0.5)`（B 的正中）→ 挡住，改取最近的空位：`(1,-1)` 与 `(1,1)`、`(2,0)` 中距离最小且 `(y, x)` 最小的 `(1,-1)`。`center = (1.2, 0.5)` → 离插入点 0.2、离 B 中心 0.3 → 插入。`center = (1.3, 0.5)` → 离 B 中心 0.2、离插入点 0.3 → 挡住 → 空位。
- `center = (9.0, 0.5)`（很远）→ 最近的空位 `(2,0)`。
- 一列 A `(0,0)`、C `(0,1)`，`center = (0.5, 1.0)` → 插入：`cell = (0,1)`、`push = 下`。

### 1.2 `apply_entry`

1. `key` 已在排列里：原样返回。
2. `target.push = Some(d)`，且 `target.cell` 上有电脑、`target.cell` 逆着 `d` 的那一格也有电脑：从 `target.cell` 起沿 `d` 连着的那一串各向 `d` 挪一格，`key` 落在 `target.cell`。其他行、列不动。
3. `target.push = None`，且 `target.cell` 空着并紧挨至少一台电脑：`key` 落在 `target.cell`。
4. 其余情况（参数不合法，或界面看到的排列与后台不同步）：用 `pick_entry(target.cell 的中心)` 的结果按第 2、3 条落。
5. 最后归一（主控端回到原点）。结果满足 003 data-model E01 的 I1–I3（格子不重复、连成一片、含主控端），比输入恰好多一台 `key`，其余电脑的相对位置除第 2 条的那一串外不变。

## 2. 界面请求（`roamkey-ipc/src/lib.rs`）

| 编号 | 请求 | JSON | 作用 |
| --- | --- | --- | --- |
| Q17 | `FrontendRequest::AllowDeviceAt { fingerprint: String, cell: Cell, push: Option<Position> }` | `{"AllowDeviceAt":{"fingerprint":"sample-fingerprint","cell":{"x":-1,"y":0}}}`；有 `push` 时多一个 `"push":"right"`（小写，与 Q09 相同；`push` 为空时不出现。2026-12-24 更正：原先误写成 `"Right"`） | 允许这台电脑并按给定落法放进排列 |

- 只对主控端当前列为 `DeviceStatus::WaitingApproval` 的电脑有效；其他情况记日志后忽略（与 Q14 相同）。
- Q14 `AllowDevice(String)`（允许并自动落位）与 Q15 `IgnoreDevice(String)` 不变。
- `Cell`、`Position` 的 JSON 写法沿用 Q09 `ArrangeDrop`。
- 事件没有新增：后台照常回 V04（设备列表）。

## 3. 组状态（`roamkey/src/group.rs`）

| 编号 | 约定 |
| --- | --- |
| G13-01 | `Request::AllowDeviceAt { fingerprint, cell, push }` 由 `Request::from_frontend` 从 Q17 得到 |
| G13-02 | 前置检查与 `AllowDevice` 相同：`waiting_for_approval(&fingerprint)` 命中，且 `approved.len() < MAX_APPROVED`；不满足时不改任何状态 |
| G13-03 | 满足时：`arrangement = arrangement.apply_entry(&me, &fp, DropTarget { cell, push })`，记入 `approved`；之后的建连接、落盘、共享与 `AllowDevice` 走同一段代码 |
| G13-04 | 这台电脑在回给界面的设备列表里随即带有格子（`cell`），状态离开 `WaitingApproval` |

## 4. 界面内部接口（`roamkey-gtk`）

| 编号 | 接口 | 位置 | 作用 |
| --- | --- | --- | --- |
| U13-01 | `preview_entry(model: &Arrangement, host: &str, key: &str, target: DropTarget) -> Arrangement` | `src/arrangement_canvas.rs` | 外来拖动的预览排列（即 `apply_entry`） |
| U13-02 | `ArrangementCanvas::guest_motion(&self, key: &str, point: Option<(f64, f64)>) -> Option<DropTarget>` | 同上 | 卡片被拖到 `point`（面板自身坐标；`None` 为面板外）。面板内：显示预览并返回落法；面板外：撤掉预览，返回 `None` |
| U13-03 | `ArrangementCanvas::guest_drop(&self) -> Option<DropTarget>` | 同上 | 松手。返回最后一次的落法并保留预览，直到下一次 `set_devices` 或兜底计时到；没有落法时等同取消 |
| U13-04 | `ArrangementCanvas::guest_cancel(&self)` | 同上 | 撤掉预览，不改任何东西 |
| U13-05 | `PendingCard`（里面是一块 `DeviceTile`，`TileVariant::Grid`，带壁纸；左上角关闭按钮移上去才显示）：信号 `drag-begin`、`drag-update(f64, f64)`、`drag-end(bool cancelled)`、`admit`、`dismiss` | `src/pending_card.rs` | 待接入卡片；`drag-update` 的坐标是相对卡片按下处的位移加按下点，换算由主窗口做 |
| U13-06 | 主窗口发出的请求：拖入 → Q17；菜单“接入” → Q14；关闭或菜单“不接入” → Q15 | `src/main_window.rs` | |

| U13-07 | `ArrangementCanvas::guest_hint(&self, on: bool) -> Option<(f64, f64, f64)>` | `src/arrangement_canvas.rs` | 引导动画用：`on` 为真时在自动落位的那一格（`Arrangement::auto_place`）显示虚线框，返回那一格中心在面板自身坐标里的位置与面板当前的缩放比例；为假时撤掉。不产生预览排列，不挪动任何方块；外来拖动或面板自己的拖动一开始就自动撤掉 |
| U13-08 | 引导动画（`src/main_window.rs`） | 同左 | 影像是拖动影像层里的一块 `DeviceTile` 加一个指针图形，由 `adw::TimedAnimation` 驱动；规则见 spec FR-002 与 T40；`gtk-enable-animations` 为假时不播放移动的影像 |

表格里 U13-07、U13-08 是 2026-12-24 按用户意见新增的。

实现后的补充（2026-12-24，以代码为准）：

- U13-01 `preview_entry` 的结果在 `apply_entry` 之后平移回去，使被拖的电脑正好画在 `target.cell` 上（主控端自己让位时 `apply_entry` 会整体归一，预览不能跟着跳）。
- U13-05 多两个信号：`hover(bool)`（指针进出卡片，供引导动画的停留计时用）、`engaged`（卡片被按下或菜单打开，引导动画据此立即停）。`drag-update` 的坐标是卡片自身坐标，由主窗口换算。
- 面板另有 `view_scale() -> f64`（拖动影像在面板上方时的大小）、信号 `hint-withdrawn`（引导用的虚线框被任何拖动撤掉时发出）、仅供示例程序用的 `hint_cell()`。
- U13-08 的判定是 `roamkey-gtk/src/main_window.rs` 里的纯函数 `guide_plan(trigger, state)`，一轮的画面是 `guide_frame(t)`。
- 只读复核之后补的（2026-12-24）：面板另有 `is_pressed() -> bool` 与信号 `press-ended`（面板自己的按下或拖动结束时发出），引导动画据此在面板拖动期间不播、结束后补播；松手后还没等到后台答复时，面板的兜底计时只清已经松手的那次外来拖动，不碰正在拖的另一张卡片。

外来拖动进行时面板不受理自己的拖动手势，也不改变视图（缩放、平移）；面板自己的拖动进行时 `guest_motion` 返回 `None`。

## 5. 文字（`roamkey-i18n/locales/*/main.ftl`）

中文是 spec 托管推导 T36 的原文；英文是翻译其他语言的依据。每个键在 `en/main.ftl` 里带注释，写法与文件里已有的注释一致。

### 5.1 新增（6 个）

| 键 | 中文（zh-Hans） | 英文（en） | 用在哪 |
| --- | --- | --- | --- |
| `host-pending-title` | 待接入的电脑 | Computers waiting to be added | 待接入区的标题 |
| `host-pending-admit` | 接入 | Add | 卡片菜单 |
| `host-pending-dismiss` | 不接入 | Don’t Add | 卡片的关闭按钮提示与卡片菜单 |
| `host-pending-card-label` | { $name }，待接入。拖到排列里接入，或按回车打开菜单 | { $name }, waiting to be added. Drag it into the arrangement to add it, or press Enter for the menu | 卡片的无障碍说明 |
| `host-pending-drag-hint` | 拖到上面的排列里松手即可接入；在别处松手就取消 | Drop it on the arrangement above to add it; drop it anywhere else to cancel | 拖动卡片时、指针在面板外，面板下方那行提示 |
| `host-pending-drop-hint` | 松手，就接入并放在虚线框的位置 | Release to add it where the dashed outline is | 拖动卡片时、指针在面板上，同一行提示 |

2026-12-24 第二次修订：用户要求去掉“待接入的电脑”下面的说明文字、改用动画引导（spec FR-002），`host-pending-explain` 删去，新增键由 7 个变为 6 个。

2026-12-24 修订：原先还有第 8 个键 `host-waiting-title`（“等待对方确认”那组小方块的标题）；用户看过原型后要求不要这一组（spec FR-021），该键删去，那组小方块也不再显示。

### 5.2 改写（5 个，键名不变）

| 键 | 新的中文 | 新的英文 |
| --- | --- | --- |
| `home-found-awaiting` | 找到 { $n } 台新电脑，拖到排列里即可接入 | `[one]` Found { $n } new computer; drag it into the arrangement to add it / `[other]` Found { $n } new computers; drag them into the arrangement to add them |
| `home-found-some-awaiting` | 找到 { $n } 台新电脑，其中 { $m } 台待接入 | `[one]` Found { $n } new computers, { $m } waiting to be added / `[other]` 同句（按语言需要分支） |
| `device-status-waiting-approval` | 待接入 | Waiting to be added |
| `controlled-approve-hint` | 请在“{ $name }”上把这台电脑拖进排列里 | On “{ $name }”, drag this computer into the arrangement |
| `arrange-remove-explain` | 它会回到首屏。下次点“发现”后它会再次出现，把它拖进排列里就能加回来。 | It goes back to its home screen. After you click Discover, it shows up again and you can drag it back into the arrangement. |

`arrange-remove-explain` 的中文以 `zh-Hans/main.ftl` 里现有的句子为底，只把“点‘允许’加回”那半句换掉。

### 5.3 删除（4 个）

`host-approval-title`、`host-approval-explain`、`host-approval-allow`、`host-approval-ignore`。代码、测试、注释里对它们的引用一并改掉（`en/main.ftl` 里 `controlled-approve-hint` 与 `arrange-remove-explain` 的注释提到了 `host-approval-allow`）。

## 6. 不变的接口

- 电脑之间的协议（`roamkey-proto`）、局域网广播、配置文件的键：都不变。
- `DeviceStatus::WaitingApproval` 的含义与后台的全部限制：不变。
- `DeviceStatus::WaitingConfirm`：后台照旧给出，主控窗口不再画这类电脑（spec FR-021）；状态文字 `device-status-waiting-confirm` 保留。
- 命令行（`roamkey-cli`）：不加命令。
