# Implementation Plan: 新电脑拖进排列面板即接入

**Feature**: `specs/013-drag-in-to-allow` | **Date**: 2026-12-24 | **Spec**: [spec.md](./spec.md)

**分支**: `fix/macos-stale-modifiers-double-click`，基线 `6fe5dec`，直接在仓库的工作目录里开发，不另建分支。

**原型**: [design/prototype.html](./design/prototype.html)（2026-12-24 交付给用户；核对脚本 `design/prototype-check.mjs`，29 项通过）。原型里的落位规则是简化版，产品以本文与 `contracts/interfaces.md` 为准。

## Summary

主控窗口里“发现了新电脑”一栏（每台一行，带“忽略”“允许”按钮）换成“待接入的电脑”卡片区。用户把卡片拖到排列面板上松手，界面把松手处换算成落法（落到某个空格，或插到两台之间）发给后台；后台在同一步里允许这台电脑并按这个落法放进排列。没拖进去之前，后台对这台电脑的全部限制不变。另外保留两条不经拖动的路：卡片的关闭按钮（原“忽略”）和卡片菜单里的“接入”（原“允许”，自动落位）。

## Technical Context

- **语言与运行时**: Rust workspace；界面 GTK4 0.9（`v4_6`）+ libadwaita 0.7（`v1_1`）；后台 Tokio
- **改动的 crate**: `roamkey-ipc`（落位纯函数、界面请求）、`roamkey`（组状态）、`roamkey-gtk`（主控窗口、排列面板、示例程序）、`roamkey-i18n`（18 种语言的文字）
- **不改的部分**: `input-capture`、`input-emulation`、`roamkey-proto`（电脑之间的网络协议不变，不需要升协议版本）、`roamkey-cli`
- **测试**: 纯函数与组状态用单元测试；界面用 `roamkey-gtk/examples/ui_selftest.rs`（无真实键鼠）与 `ui_snapshot.rs` 截图
- **平台**: 界面三个系统共用；不涉及各系统的键鼠捕获与注入（AGENTS.md 的“OS 行为要先问清”不适用）
- **约束**:
  - 同一工作区有其他会话的未提交改动（`roamkey-ipc/src/lib.rs`、`roamkey-gtk/src/lib.rs`、`README.md`、`docs/GUIDE.md`、`roamkey/CHANGELOG.md` 等）。只改本 feature 需要的行，不整理、不回退别人的改动；提交时只暂存自己的部分；质量门在“`git archive HEAD` 加本次补丁”的临时目录里跑
  - 示例数据一律用 `sample-*`、`192.0.2.x`，不写真实电脑名、地址、指纹

## 现状（2026-12-24 只读核对）

- `roamkey-gtk/resources/main_window.ui`：主控页面是一个竖排的盒子：`canvas_area`（`GtkOverlay`，里面是雷达与 `RoamKeyArrangementCanvas`）、`below_canvas`（`arrange_hint`、`discovery_label`、`troubleshoot_box`、`pending_scroller`）、底栏。`pending_scroller` 里是 `approval_box`（`approval_title`、`approval_explain`、`approval_list`）与 `waiting_list`（`GtkFlowBox`）。
- `roamkey-gtk/src/main_window.rs`：`refresh_approvals` 为每台 `DeviceStatus::WaitingApproval` 的电脑建一行（`approval_row`），两个按钮经 `answer_approval` 发 `FrontendRequest::AllowDevice` 或 `IgnoreDevice`；按钮点后变灰 `APPROVAL_GREY_TIME`（5 秒）。`refresh_waiting` 把“等待对方确认”的电脑画成小方块。`discovery_message` 与 `visible_discovery_message` 决定发现结果的文字。
- `roamkey-gtk/src/arrangement_canvas/imp.rs`：面板自己的拖动走 `press`、`motion`、`release`、`cancel`（`gtk::GestureDrag`），预览用 `preview` 与 `preview_offset`，松手后保留预览直到后台回 V04 或兜底计时到。`simulate_press` 等供自测调用。
- `roamkey-ipc/src/arrangement.rs`：`pick_drop(mover, center)` 与 `apply_target(host, mover, target)` 只处理**已在排列里**的方块（要有自己的格子）；新电脑只有 `auto_place`、`insert`、`insert_at`。
- `roamkey/src/group.rs`：`Request::AllowDevice` 检查它确实在等待允许、已允许未连上的不超过 `MAX_APPROVED`，然后 `arrangement.insert`（自动落位）并记入 `approved`；`Request::IgnoreDevice` 记入 `dismissed`。

## 设计

### 1. 新电脑的落位规则（`roamkey-ipc/src/arrangement.rs`，纯函数）

契约见 `contracts/interfaces.md` 第 1 节。

- `pick_entry(&self, center) -> DropTarget`：一台**不在排列里**的电脑，松手时中心在 `center`（格坐标）该怎么落。候选与 `pick_drop` 用同一套几何：已有方块的中心（“挡住”）、相邻两台共用边的中点（插入）、紧挨已有方块的空格中心（空位）；取最近的，距离相等时按“挡住、插入、空位”的顺序。赢的是“挡住”时不对调、不挤走，改取离 `center` 最近的空位（spec FR-009、T32）。所以“方块中间一半落到旁边空位、靠边四分之一插入”与 003 的 T24 一致。
- `apply_entry(&self, host, key, target) -> Arrangement`：把 `key` 按 `target` 放进排列。`push` 合法（`cell` 上有方块，且 `cell` 逆着 `push` 的那一格也有方块）时，`cell` 起沿 `push` 连着的那一串各让一格，`key` 落在 `cell`；`push` 为空且 `cell` 是紧挨已有方块的空格时直接落；其余情况（界面与后台的排列不同步、非法参数）改用 `pick_entry(cell 的中心)` 的结果。`key` 已在排列里时原样返回。结果总是归一、连成一片。
- 不新增持久字段：允许之后这台电脑的格子和其他电脑一样存在现有的排列配置里。

### 2. 界面请求（`roamkey-ipc/src/lib.rs`）

- 新增 `FrontendRequest::AllowDeviceAt { fingerprint: String, cell: Cell, push: Option<Position> }`（接口编号 Q17；`push` 为空时不写进 JSON）。
- `AllowDevice(String)` 保留，含义不变（允许并自动落位），供卡片菜单的“接入”用。`IgnoreDevice(String)` 保留，供卡片的关闭按钮用。
- 这是界面与本机后台之间的接口，两者同版本发布；不是电脑之间的协议，`roamkey-proto` 不动。

### 3. 组状态（`roamkey/src/group.rs`）

- `Request::AllowDeviceAt` 与 `AllowDevice` 共用同一组前置检查（确实在等待允许、未超过 `MAX_APPROVED`），区别只在落位：`self.arrangement.apply_entry(&self.me, &fp, DropTarget { cell, push })`。之后与 `AllowDevice` 完全相同（`set_arrangement`、记入 `approved`、建连接、立即共享剪贴板与文件）。
- 不满足前置检查时不做任何事并记一条日志（与 `AllowDevice` 一致）。所以对方已离开、本机不是主控端、它已被允许，都不会因为这条请求而被连接。
- 等待允许期间的限制（不连接、不占格、不发键鼠与剪贴板）在组状态里本来就由“是否在 `approved` 或配置里”决定，本 feature 不碰这段逻辑。

### 4. 排列面板接受“外来的”拖动（`roamkey-gtk/src/arrangement_canvas.rs`、`arrangement_canvas/imp.rs`）

- 纯函数 `preview_entry(model, host, key, target) -> Arrangement`（就是 `apply_entry`，供预览与自测）。
- 面板新增三个方法，供主窗口在卡片被拖动时调用：
  - `guest_motion(&self, key: &str, point: Option<(f64, f64)>) -> Option<DropTarget>`：`point` 是面板自身坐标系里的指针位置，`None` 表示指针在面板外。在面板内时算出 `pick_entry`，显示预览（要让位的方块滑开，目标格画虚线框，与面板自己拖动时相同的画法）并返回落法；在面板外时撤掉预览并返回 `None`。
  - `guest_drop(&self) -> Option<DropTarget>`：松手。有落法时返回它，并像 `release` 一样保留预览到后台的下一份设备列表或兜底计时到；没有落法时等同取消。
  - `guest_cancel(&self)`：撤掉预览，什么都不改。
- 外来拖动期间面板自己的拖动手势不受理，反过来也一样；期间不自动重排视图（不缩放、不平移），保证虚线框的位置就是最后落下的位置（SC-002）。
- 选择自己处理指针，而不是用系统级的拖放：系统级拖放在 macOS 上会开一个真正的拖拽会话，而本项目的文件传输正是靠监视这类会话工作的（`input-capture` 的拖拽探测），两者会互相干扰；自己处理还能在 `ui_selftest` 里直接驱动。

### 5. 待接入卡片（新文件 `roamkey-gtk/src/pending_card.rs`）

- 一个可聚焦的小部件，样子与面板上的方块一致（2026-12-24 按用户意见修订，spec FR-001、T39）：里面就是一块 `DeviceTile`（`TileVariant::Grid`，与面板方块同样的大小、圆角、壁纸底、名字、系统与地址、右上角状态“待接入”）。壁纸用设备列表里带来的虚化版（`TileData::wallpaper`，来自局域网广播），没有时是专属渐变色；不调 `set_picture`，因为接入前主控端没有清晰壁纸。
- 左上角叠一个圆形关闭按钮（提示文字“不接入”），指针移到卡片上或键盘聚焦时才显示。
- 发出的信号：`drag-begin`、`drag-update(x, y)`、`drag-end(cancelled)`（指针位置用窗口坐标）、`admit`（菜单“接入”）、`dismiss`（关闭按钮或菜单“不接入”）。
- 右键、菜单键、聚焦后按回车或空格：弹出菜单“接入”“不接入”（`gtk::PopoverMenu`）。
- 拖动判定沿用面板的阈值 `exceeds_drag_threshold`；按在关闭按钮上不触发拖动。
- 置灰：发出请求后卡片变灰、不可操作；5 秒内列表没有变化就恢复（沿用 `APPROVAL_GREY_TIME` 与 `approval_clickable`）。

### 6. 主控窗口（`roamkey-gtk/resources/main_window.ui`、`src/main_window/imp.rs`、`src/main_window.rs`、`resources/style.css`）

- `approval_box` 改为“待接入”区：标题 `pending_title`、`pending_cards`（`GtkFlowBox`，不可选中）。标题下面没有说明文字（2026-12-24 按用户意见删去 `pending_explain`，spec FR-002）。
- 引导动画（2026-12-24 按用户意见新增，spec FR-002、T40，contracts U13-07、U13-08）：有待接入卡片且没人在拖时，拖动影像层里出现第一张卡片的半透明副本和一个指针图形，由 `adw::TimedAnimation` 驱动，从卡片移到面板上 `guest_hint(true)` 给出的那一格，随后淡出；连播 3 轮后停。新卡片出现、或指针在卡片上停留而没拖时重播；本次运行里成功拖入过一次后不再自动播；按下卡片或面板方块、菜单打开、窗口不可见时立即停并 `guest_hint(false)`。`gtk-enable-animations` 为假时不播放移动的影像，只在指针停在卡片上时显示虚线框。影像层不接收指针，不影响任何操作；动画不发任何请求。判定“该不该播”的逻辑写成不依赖界面的纯函数，配单元测试。原 `approval_list` 与逐行按钮删除。
- 不再显示“等待对方确认”的电脑（2026-12-24 按用户意见修订，spec FR-021、T35）：删除 `waiting_list`、`refresh_waiting`、`waiting_below` 及其测试；`TileVariant::Compact` 只有这一处使用，随之从 `roamkey-gtk/src/device_tile.rs` 和 `style.css` 里删掉。`below_canvas` 里 `pending_scroller` 的可见性只看有没有待接入卡片。后台照旧把这类电脑放在设备列表里（`DeviceStatus::WaitingConfirm`），界面不画；`DeviceStatus` 与它的状态文字不动（命令行和详情仍会用到）。
- 拖动影像是另一块 `DeviceTile`，内容与卡片相同；指针在面板上方时按面板当前的缩放比例变成与面板方块一样大。
- 主控页面外面包一层 `GtkOverlay`（`host_overlay`），上面放一个不接收指针的拖动影像层；拖动时影像跟着指针走，原卡片变淡。
- 卡片拖动时：把指针换算到面板坐标，在面板内调 `canvas.guest_motion(key, Some(p))`，否则 `guest_motion(key, None)`；`arrange_hint` 的文字在“平时、拖动中、已在面板上”三种之间切换。
- 松手：`canvas.guest_drop()` 有落法就发 `AllowDeviceAt` 并把卡片置灰；没有落法就取消，影像回到原处。拖动中按 Esc：`canvas.guest_cancel()`，影像回到原处。
- 关闭按钮与菜单“不接入”发 `IgnoreDevice`；菜单“接入”发 `AllowDevice`。
- 拖动途中这台电脑从设备列表里消失（对方离开超过 10 秒）或本机不再是主控端：取消这次拖动。
- 发现结果的判定逻辑（`discovery_message`）不变，只换文字。
- `pending_scroller` 的最大高度保持有限，面板始终可见（FR-005）。

### 7. 文字（`roamkey-i18n/locales/*/main.ftl`，18 种语言）

键名与中文、英文原文见 `contracts/interfaces.md` 第 5 节。新增 6 个键（2026-12-24 先后删去原先的 `host-waiting-title` 与 `host-pending-explain`），改写 5 个键，删除 4 个键（`host-approval-title`、`host-approval-explain`、`host-approval-allow`、`host-approval-ignore`）；`roamkey-i18n/src/lib.rs` 里引用这些键的测试同步。翻译按 `roamkey-i18n/glossary.toml` 的术语。

### 8. 示例程序与文档

- `roamkey-gtk/examples/ui_selftest.rs`：把点“允许”“忽略”的用例换成拖入、面板外松手、Esc、关闭、菜单接入、置灰恢复。
- `roamkey-gtk/examples/ui_snapshot.rs`：`host-approval-*` 三个画面换成 `host-pending-*`，另加“拖动中”“菜单”两个画面。
- `roamkey-gtk/examples/ui_tour.rs`：教程动图脚本里点“允许”的那一步改成拖入（脚本要能编译、能跑；重新生成并替换 README 与官网上的动图不在本 feature 内，见“后续工作”）。
- `docs/GUIDE.md`、`README.md`、`docs/readme/README.zh-CN.md`、`DOC.md`、`roamkey/CHANGELOG.md`：把“点 Allow”的说明改成“拖进排列”。
- `specs/002-host-home-discovery/spec.md`、`specs/003-screen-arrangement/spec.md`、两者的 `contracts/interfaces.md`：各加一处指向本 feature 的标注，不改历史条款。

## Project Structure（本 feature 的全部作者文件）

```text
roamkey-ipc/src/arrangement.rs                 改：pick_entry、apply_entry 与单元测试
roamkey-ipc/src/lib.rs                         改：FrontendRequest::AllowDeviceAt 与序列化测试
roamkey/src/group.rs                           改：Request::AllowDeviceAt 与组状态测试
roamkey-gtk/src/arrangement_canvas.rs          改：preview_entry、对外的 guest_* 方法与测试
roamkey-gtk/src/arrangement_canvas/imp.rs      改：外来拖动的预览、落下、取消
roamkey-gtk/src/pending_card.rs                新：待接入卡片
roamkey-gtk/src/lib.rs                         改：注册 pending_card 模块、供示例程序使用的入口
roamkey-gtk/src/device_tile.rs                 改：删除不再使用的 Compact 样式（2026-12-24 增加）
roamkey-gtk/resources/main_window.ui           改：待接入区、删除等待对方确认的小方块列表、拖动影像层
roamkey-gtk/src/main_window/imp.rs             改：模板子部件与拖动状态
roamkey-gtk/src/main_window.rs                 改：卡片列表、拖动协调、文字、请求
roamkey-gtk/resources/style.css                改：卡片、影像、置灰的样式
roamkey-gtk/examples/ui_selftest.rs            改：界面自测用例
roamkey-gtk/examples/ui_snapshot.rs            改：截图画面
roamkey-gtk/examples/ui_tour.rs                改：教程脚本里的接入一步
roamkey-i18n/locales/{ar,de,en,es,fr,hi,id,it,ja,ko,nl,pl,pt-BR,ru,tr,vi,zh-Hans,zh-Hant}/main.ftl   改：18 个文件
roamkey-i18n/src/lib.rs                        改：引用这些键的测试
docs/GUIDE.md                                  改
README.md                                      改
docs/readme/README.zh-CN.md                    改
DOC.md                                         改
roamkey/CHANGELOG.md                           改
specs/002-host-home-discovery/spec.md          改：加指向 013 的标注
specs/003-screen-arrangement/spec.md           改：加指向 013 的标注
specs/003-screen-arrangement/contracts/interfaces.md  改：加指向 013 的标注
specs/002-host-home-discovery/contracts/interfaces.md 改：加指向 013 的标注
roamkey-i18n/glossary.toml                     改（仅当翻译检查要求登记例外时）
specs/013-drag-in-to-allow/acceptance.md       新：验收记录
docs/handoff/roamkey当前新设备接入，点击允许，在排位置.md   新：交接说明
```

`roamkey-gtk/src/device_tile.rs` 不改（它只引用键名 `device-status-waiting-approval`，键名保留、只换文字）。

## 实施编排

- 工作包 A（规则、接口、组状态）：`roamkey-ipc/src/arrangement.rs`、`roamkey-ipc/src/lib.rs`、`roamkey/src/group.rs`。难度高（规则与不变量），用与主会话相同的模型。
- 工作包 B（文字）：18 个 `main.ftl` 与 `roamkey-i18n/src/lib.rs`。机械性强，用 Sonnet。与 A 没有共用文件，同时进行。
- 工作包 C（界面）：`roamkey-gtk` 下的全部文件。依赖 A 的函数与 B 的键，A、B 完成后开始。难度高，用与主会话相同的模型。
- 工作包 D（文档）：`docs/GUIDE.md`、`README.md`、`docs/readme/README.zh-CN.md`、`DOC.md`、`roamkey/CHANGELOG.md`。用 Sonnet，与 C 同时进行。
- 主会话保留：需求与契约、任务清单、002 与 003 的标注、集成、质量门、验收记录、只读复核的安排、提交、交接说明。

## 验证办法

- 规则：单元测试覆盖 `pick_entry` 的各种落点、`apply_entry` 的让位与兜底、不变量（连成一片、主控端在原点、其他电脑的先后顺序）。
- 组状态：`AllowDeviceAt` 之后的格子、连接与共享；不在等待允许时无效；没拖入的电脑始终不被连接（沿用已有的冒充者测试）。
- 界面：`ui_selftest` 驱动卡片的拖动信号与面板的 `guest_*`，核对预览、请求内容、取消、置灰；`ui_snapshot` 出图人工看。
- 端到端：本机用 `scripts/dev-instance.sh` 起隔离实例（改过服务名的构建，与正在用的漫键互不可见），经界面请求通道发 `AllowDeviceAt`，核对设备列表、连接状态与没拖入的那台什么都拿不到。
- 真实窗口里用真实指针拖卡片：需要占用这台电脑的屏幕与指针；按备忘的做法（先等键鼠空闲、途中指针被移动就停）尝试，做不到就在验收记录里写未测。
- Windows 上带界面的程序：没有可以看桌面的 Windows 电脑时只做交叉编译检查，在验收记录里写未测。

## 后续工作（不在本 feature 内）

- 重新生成 README 与官网上的教程动图（现有动图里是点“Allow”）。
- 打安装包、升级正在使用的四台电脑、公开发布：另行决定。
- 其余 17 种语言的 README 译文若有“点 Allow”的说法，随下一次文档翻译更新。

## Constitution Check

`.specify/memory/constitution.md` 仍是模板，按 `AGENTS.md` 的既有原则核对：范围只限用户要求的接入方式（多出来的只有文字与文档同步）；不涉及系统相关的捕获与注入；公开行为变化同步 `docs/GUIDE.md`、`README.md`、`DOC.md`；新增规则有单元测试。无违例。
