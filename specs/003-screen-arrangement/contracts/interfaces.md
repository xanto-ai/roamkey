# 接口约定：屏幕排列画布

- 需求：`specs/003-screen-arrangement/spec.md`；研究：`specs/003-screen-arrangement/research.md`；数据：`specs/003-screen-arrangement/data-model.md`
- 日期：2026-12-21
- 范围：共用类型、界面与后台之间的请求和事件、局域网广播、网络协议、信任规则、配置文件、测试用环境变量与 dummy 后端、后台内部各模块之间的请求与事件、界面文字。
- 编号在 `specs/002-host-home-discovery/contracts/interfaces.md` 的基础上继续：G、Q、V、S、L 沿用，新增的从下一个号开始。名称在对应的实现任务完成后以代码为准，并回来更新本文。
- 起草时标为"待主 Agent 确认"的地方已全部确认，依据见 research R14。
- 2026-12-21 随 002 的"允许与忽略"修订（002 contracts 第 0 节，本文 research R15）：G07、G08、1.3.1、第 2、3、6、7、9.5、10 节相应补充；新增 S12。002 修订占用了 Q14（`AllowDevice`）、Q15（`IgnoreDevice`），003 不再用这两个号。

## 1. 共用类型

### 1.1 改动 002 的类型（`roamkey-ipc/src/group.rs`）

| 编号 | 名称 | 改动 |
| --- | --- | --- |
| G03 | `LocalIdentity` | 新增 `wallpaper: Option<Thumb>`：本机的壁纸色块，主控端画自己的方块用 |
| G07 | `DeviceTile` | 新增 `cell: Option<Cell>`、`wallpaper: Option<Thumb>`、`reachable: bool`、`group: bool`；删除 `side`（见下面的过渡规则）。含义见 data-model E06。状态为 `WaitingApproval` 的项 `cell` 为空，不在排列里（2026-12-21 补充） |
| G08 | `DeviceStatus` | 删除 `WaitingArrangement`（US3 场景 5）。**保留** 002 修订新增的 `WaitingApproval`（等待你允许）与原有的 `WaitingConfirm`。002 修订的托管推导 T19（允许了但四周已满，显示"等待排列"）在 003 取消四侧限制后不再出现：允许之后总能 `insert` 到一个格子 |
| G09 | `next_free_side` | 删除，由 G12 的 `auto_place` 取代 |
| G10 | `move_to_side` | 删除，由 G12 的 `apply_drop`、`apply_step` 取代 |

**过渡规则**：第 2a 轮对 `roamkey-ipc` 只做加法——新字段、新类型、新请求都加上，`side`、`WaitingArrangement`、`next_free_side`、`move_to_side`、Q08 暂时保留（`WaitingApproval`、Q14、Q15 是 002 修订的，一直保留，不在删除之列），后台继续给 `side` 填"与主控端相邻时的那一侧"，使 002 的界面在第 3 轮改完之前仍能使用。第 3 轮界面不再用它们之后再删除（`tasks.md` 的 T054–T056）。

"只做加法"仍会让逐个列举的 match 和用字面量构造结构体的地方编译不过（新变体、新字段同样破坏它们）。这些地方由第 2a 轮各包合并之后的"2a 收口"任务（`tasks.md` 的 T027）补齐，清单见 `plan.md` 的增补 8。

### 1.2 新增的类型

| 编号 | 名称 | 所在文件 | 内容 |
| --- | --- | --- | --- |
| G11 | `Cell { x: i32, y: i32 }` | `roamkey-ipc/src/arrangement.rs` | 一格；x 向右、y 向下。可序列化、可比较、可哈希 |
| G12 | `Arrangement` | `roamkey-ipc/src/arrangement.rs` | 键到格子的有序映射（`BTreeMap<String, Cell>`），含主控端自己。纯函数见 1.3 |
| G13 | `DropKind` | `roamkey-ipc/src/arrangement.rs` | `Stay`（原地）、`Move`（落到空格）、`Swap(键)`（与那台对调）、`Insert`（插到两台之间，2026-12-24 新增） |
| G13a | `DropTarget { cell: Cell, push: Option<Position> }` | `roamkey-ipc/src/arrangement.rs` | 松手的落法（2026-12-24 新增，1.3.2“插入到两台之间”）。`DropTarget::cell(c)` 与 `From<Cell>` 得到不带 `push` 的落法。可序列化、可比较、可哈希 |
| G14 | `Thumb` | `roamkey-ipc/src/thumb.rs` | 壁纸色块：`pub struct Thumb([u8; 120])`，8×5 个 sRGB 像素，行优先；`Thumb::new([u8; 120])`、`Thumb::rgb(&self) -> &[u8; 120]`。实现 `Clone`、`PartialEq`、`Eq`、`Debug`。`Serialize`、`Deserialize` **手写**：序列化成 `to_wp` 的文本，反序列化用 `from_wp`，失败时报错（serde 派生不支持超过 32 个元素的数组，而 `DeviceTile`、`LocalIdentity` 派生了序列化） |
| G15 | `TakeOverStatus` | `roamkey-ipc/src/group.rs` | `Available`；`Unavailable(TakeOverBlock)`；`InProgress`；`Failed(TakeOverFailure)` |
| G16 | 壁纸与配色的纯函数 | `roamkey-ipc/src/thumb.rs` | 见 1.4 |

- `TakeOverBlock`：`NotMember`（本机不是被控端）、`HostOffline`（原主控端不在线）、`HostTooOld`（原主控端是旧版本）、`Busy`（另一次移交在进行）。
- `TakeOverFailure`：`NoAnswer`（没有回应）、`Denied`（原主控端拒绝）。

### 1.3 排列的纯函数（`roamkey-ipc/src/arrangement.rs`）

> 2026-12-24 补充：新电脑（还不在排列里）被拖进排列时的落位由 `pick_entry`、`apply_entry` 负责，约定在 `specs/013-drag-in-to-allow/contracts/interfaces.md` 第 1 节；下面各函数的行为不变。

全部是纯函数，不碰时钟和 IO；界面做拖动预览、后台算最终结果用的是同一份代码。`host` 是主控端的键。

| 函数 | 作用 |
| --- | --- |
| `normalize(&mut self, host)` | 整体平移，使主控端位于 `(0, 0)` |
| `is_valid(&self, host) -> bool` | 检查 data-model E01 的 I1–I3 |
| `auto_place(&self) -> Cell` | 新电脑的落点（1.3.1） |
| `insert(&self, host, key) -> Arrangement` | 自动落位后加入；已在其中则原样返回 |
| `insert_at(&self, host, key, cell) -> Arrangement` | 回来的电脑优先回原格子；原格子被占或不再紧挨任何电脑时改为自动落位 |
| `remove(&self, host, key) -> Result<Arrangement, ArrangeError>` | 删掉一台并以主控端那一片为锚补位；删主控端返回错误 |
| `drop_candidates(&self, mover) -> Vec<Cell>` | 拖动时可以落下的格子（1.3.2） |
| `pick_target(&self, mover, center: (f64, f64)) -> Cell` | 松手时落哪一格；`center` 是被拖方块中心，以"格"为单位，坐标系见 1.3.2 |
| `apply_drop(&self, host, mover, target) -> (Arrangement, DropKind)` | 含对调、补位与归一 |
| `pick_drop(&self, mover, center: (f64, f64)) -> DropTarget` | 松手时的落法：落到某一格（同 `pick_target`），或插到两台之间（2026-12-24 新增，1.3.2“插入”） |
| `apply_target(&self, host, mover, target: DropTarget) -> (Arrangement, DropKind)` | 按 `DropTarget` 落位：`push` 为空时等同 `apply_drop(target.cell)`；否则插入（2026-12-24 新增） |
| `apply_step(&self, host, mover, dir) -> Option<Arrangement>` | 方向键与菜单；`None` 表示"这边没有可以放的位置" |
| `heal(&mut self, anchor)` | 把落单的各片贴向锚所在的那一片 |
| `seams(&self) -> Vec<(String, String, Side)>` | 相邻的两台与共用的边，画蓝色接缝用。`(a, b, side)` 表示 b 紧挨在 a 的 `side` 一侧；`side` 只取右和下，所以每条接缝只出现一次 |
| `neighbor(&self, key, side) -> Option<&str>` | 紧挨着的那一格是谁（不看在线与否） |
| `from_legacy_sides(host, sides: &[(String, Side)]) -> Arrangement` | 旧配置迁移（data-model 第 4 节）。多一个 `host`：结果必须含主控端（I3），而各侧的列表里没有它的键 |

`Side` 是 `roamkey_ipc::Position`（左、右、上、下）。

**实现后回写（T005）**：

- `Arrangement` 另有 `new(host)`（只有主控端）、`get`、`contains`、`key_at(cell)`、`iter`、`len`、`is_empty`，并实现 `FromIterator<(String, Cell)>`；序列化是透明的键到格子映射。`Cell` 有 `ORIGIN`、`new`、`step(side)`、`center()`。
- `from_legacy_sides` 分两遍：第一遍按输入顺序把每一侧的**第一条**连接放到主控端那一侧的格子；第二遍再把同一侧重复的连接按输入顺序自动落位。这样后面出现的另一侧连接不会被前面重复连接的自动落位抢走位置。重复的键与主控端自己的键被忽略。
- 键不存在时一律不改动：`remove` 返回 `Ok`（原样）；`drop_candidates` 返回空；`apply_drop` 返回原排列与 `Stay`；`apply_step` 返回 `None`；`heal` 不做事；`pick_target` 返回 `center` 所在的那一格。`apply_drop` 的 `target` 不在候选里时，按该格中心重新 `pick_target`。
- `heal` 找不到任何可用平移量的情形在全部测试里没有出现过（含 1 万次随机操作、另三个种子各 3000 次、61 台逐台移除 20 轮）。代码仍留了兜底：测试构建里直接 panic（出现就说明规则有漏洞），发布构建里把那一片逐格贴到锚片旁第一个空格，保住“不重叠、连成一片”，放弃原来的形状。

**1.3.1 自动落位**（托管推导 T9）：

- 什么时候调用（2026-12-21 随 002 修订补充）：组状态只在用户允许一台电脑（Q14）之后才对它调用 `insert`；"等待你允许"的电脑（`WaitingApproval`）不在排列里，`cell` 为空。回来的已允许电脑（配置里有自动连接、排列里有原格子）仍用 `insert_at` 回原格子，不再询问。换主控端时继承来的成员（`handover_approved`，S12）本来就在新主控端写盘的那份排列里，保持原格子，不调用 `insert`。几台先后被允许时按 Q14 到达的先后依次 `insert`（spec 的 FR-014）。
- 候选：空着、且上下左右紧挨至少一台已有电脑的格子。坐标相对主控端（主控端在 `(0, 0)`，每次改动后都归一）。
- 取排序键最小的候选：`(max(|x|,|y|), min(|x|,|y|), |y|, -x, -y)`，按字典序从小到大。即：先按圈（圈号 = max(|x|, |y|)）由内到外；同一圈内坐标轴上的最先、四个角最后；再纵向偏移小的先；再右侧（x 大）先；再下方（y 大，y 向下为正）先。圈号不设上限。
- 例（从只有主控端开始连续加入，供单元测试）：
  - 第 1–8 台：`(1,0)`、`(-1,0)`、`(0,1)`、`(0,-1)`、`(1,1)`、`(1,-1)`、`(-1,1)`、`(-1,-1)`。
  - 第 9–24 台（第 2 圈）：`(2,0)`、`(-2,0)`、`(0,2)`、`(0,-2)`、`(2,1)`、`(2,-1)`、`(-2,1)`、`(-2,-1)`、`(1,2)`、`(1,-2)`、`(-1,2)`、`(-1,-2)`、`(2,2)`、`(2,-2)`、`(-2,2)`、`(-2,-2)`。四个角 `(±2,±2)` 在第 1 圈填满时还不紧挨任何电脑，排在它们前面的 `(2,1)`、`(1,2)` 等先落下后才成为候选，所以连续加入时顺序与排序键一致。
  - 只有主控端和 `(1,0)`、`(2,0)` 两台时，下一台是 `(-1,0)`（第 1 圈优先于第 2 圈的 `(3,0)`）。

**1.3.2 拖动与落位**：

- 坐标约定：格子 `(x, y)` 占据 [x, x+1) × [y, y+1)，中心是 `(x+0.5, y+0.5)`。`pick_target` 的 `center` 与画布的像素换算都用这个坐标系。
- 候选：被拖方块原来的格子；其他方块占着的格子（落上去就对调）；紧挨其他方块的空格（相邻判断不把被拖方块自己算进去）。
- 松手：离被拖方块**中心**最近的候选（`center` 到候选格中心的欧氏距离）。距离相等时：原格子优先，其次对调，再按 `(y, x)` 从小到大。远处空白自然吸附到最近的候选。
- 对调：两台互换，不补位。
- 抽走后有电脑落单（`heal`）：**被拖的那块所在的一片是锚，不动，其余各片向它贴过来**（托管推导 T7）。没有被拖方块时（移除一台）以主控端那一片为锚。
  1. 把锚以外的格子按四连通分成若干片，排好处理顺序：台数多的先，一样多时按片内最小的键（字符串比较）。顺序在开始时定下，之后不变。
  2. 逐片处理。平移量 `(dx, dy)` 按曼哈顿长度 `r` 从 0 开始从小到大试；同一长度内 `dx` 从 `-r` 到 `r`，每个 `dx` 下 `dy = r − |dx|` 先试正值、再试负值（`dy = 0` 只试一次）。第一个满足"平移后不与任何其他格子重叠（锚片和尚未处理的片都算）、且至少有一格与锚片上下左右相邻"的平移量就是结果。不设轮数上限。
  3. 贴好的片并入锚片，再参与后面各片的判断（所以后面某片可能在 `r = 0` 时就已相邻）。
- 方向键与菜单（`apply_step`，托管推导 T10）：设当前格为 `c`、方向为 `d`、目标格 `t = c + d`。
  1. `t` 上有方块：对调。
  2. `t` 是可落的空格（在 `drop_candidates(mover)` 里）：移过去。
  3. 否则在"该方向上更远"的可落空格里找：上是 `y < c.y`，下是 `y > c.y`，左是 `x < c.x`，右是 `x > c.x`；只看空格（不含被拖方块原来的格子，不对调）。取离 `t` 最近的（格子坐标的欧氏距离；相等时按 `(y, x)` 从小到大），移过去。
  4. 一个都没有：返回 `None`。
  - 移动后与拖动一样补位、归一。
  - 例（供单元测试）：只有主控端 A 在 `(0,0)`、B 在 `(1,0)`。对 B 按"上"：`t = (1,-1)` 不紧挨 A，不可落；上方的可落空格只有 `(0,-1)`，B 到 `(0,-1)`。再按"右"：`t = (1,-1)` 仍不可落；右方的可落空格只有 `(1,0)`，B 回到 `(1,0)`。B 在 `(0,-1)` 时按"上"：`t = (0,-2)` 不可落，`y < -1` 的可落空格没有，返回 `None`。这就是 US7 的"只用键盘把一台从右侧移到上方"。
- 离线的电脑照样占位、照样可以被拖。
- **插入到两台之间**（2026-12-24 新增，spec FR-030、托管推导 T24–T26）：
  - 类型：`DropTarget { cell: Cell, push: Option<Position> }`。`push` 为空表示落到 `cell`（原有的三种落法）；`push = Some(d)` 表示被拖方块落到 `cell`，`cell` 上原有的方块连同它在 `d` 方向上连着的那一串各向 `d` 挪一格。`DropKind` 增加 `Insert`。
  - 插入点：其他方块里每一对上下左右紧挨的两台（不含被拖方块自己，它原来的格子当作空格）各有一个，位置是两格共用边的中点——左右相邻的 `a=(x,y)`、`b=(x+1,y)` 是 `(x+1, y+0.5)`，上下相邻的 `a=(x,y)`、`b=(x,y+1)` 是 `(x+0.5, y+1)`。
  - 让位方向：从 `b` 起向正方向（右或下）连续被其他方块占着的格数记为 `n⁺`，从 `a` 起向负方向（左或上）记为 `n⁻`。`n⁺ ≤ n⁻` 时正方向让位：`cell = b`、`push =` 右或下；否则负方向让位：`cell = a`、`push =` 左或上。
  - `pick_drop`：候选是 `drop_candidates` 的各格中心加上全部插入点，取离 `center` 最近的。距离相等时：原格子、对调、插入、空格；同为插入时按 `cell` 的 `(y, x)` 从小到大，再左右相邻先于上下相邻。`mover` 不存在时返回 `center` 所在的那一格、`push` 为空。
  - `apply_target`：`push` 有值且合法——`cell` 不是被拖方块原来的格子、`cell` 上是别的方块、`cell` 在 `push` 反方向上紧挨的那一格也是别的方块——才按插入处理；不合法时丢掉 `push`，按 `apply_drop(cell)` 处理。插入的步骤：先把被拖方块拿走；从 `cell` 起沿 `push` 方向连续被占的那一串各挪一格；被拖方块放到 `cell`；以被拖方块所在的一片为锚 `heal`；归一。
  - 不变量：键的集合不变（I4）；结果仍满足 I1–I3。挪动只让被占的格子多出那一串尽头的一格，所以除了被拖方块原来的格子空出之外，不会新造出落单的片。
  - 例（供单元测试）：主控端 A `(0,0)`、B `(1,0)`、C `(2,0)`、D `(1,1)`。D 的中心在 `(1.0, 0.5)`（A、B 之间）：`n⁺ = 2`、`n⁻ = 1`，负方向让位，`DropTarget { cell: (0,0), push: 左 }`，归一后 A `(0,0)`、D `(1,0)`、B `(2,0)`、C `(3,0)`。D 的中心在 `(2.0, 0.5)`（B、C 之间）：`n⁺ = 1`、`n⁻ = 2`，`DropTarget { cell: (2,0), push: 右 }`，结果 A `(0,0)`、B `(1,0)`、D `(2,0)`、C `(3,0)`。D 的中心在 `(1.5, 0.5)`（B 的正中）：与 B 对调，`push` 为空。
  - `pick_target`、`apply_drop`、`apply_step` 的规则不变（方向键与菜单不提供插入，T26）。
  - 画布上的预览（`roamkey-gtk/src/arrangement_canvas.rs` 的 `preview` 与 `preview_offset`）：`preview` 给出 `apply_target` 的结果并平移回使被拖方块位于 `cell`。目标是插入时，画布把整张预览（各方块、接缝、虚线框）再向 `push` 的反方向平移半格（`preview_offset` 返回这个量，以格为单位；不是插入时为 `(0, 0)`）。效果：让位的那一串向外挪半格，其余向另一侧挪半格，虚线框正对两台之间、也就是被拖方块中心所在的位置。拖动期间视图不重新缩放，四周只留半格余白；平移半格后，一排（列）多出的一格正好两侧各占半格，让位的方块不会被画布边缘裁掉。松手后保持这个画法，直到后台回 V04。

### 1.4 壁纸与配色的纯函数（`roamkey-ipc/src/thumb.rs`）

| 函数 | 作用 |
| --- | --- |
| `Thumb::from_rgb(width, height, rgb: &[u8]) -> Option<Thumb>` | 把任意尺寸的 RGB 像素（行优先，每像素 3 字节）按 8×5 个区域取平均。第 i 列（i = 0..7）取 x ∈ [⌊i·w/8⌋, ⌊(i+1)·w/8⌋)，第 j 行（j = 0..4）取 y ∈ [⌊j·h/5⌋, ⌊(j+1)·h/5⌋)，用整数运算。对 sRGB 的 8 位值直接求算术平均（不转线性），四舍五入：`(sum + n/2) / n`。`w < 8`、`h < 5` 或 `rgb.len() != w·h·3` 返回 `None` |
| `Thumb::to_wp(&self) -> String` | 广播用文字：格式版本字符 `1` 加 120 字节的 base64url（RFC 4648 第 5 节的字母表，无填充，160 个字符），共 161 个字符。编码自己实现，不新增依赖 |
| `Thumb::from_wp(&str) -> Option<Thumb>` | 反过来；版本不是 `1`、长度不是 161、字符不在字母表里都返回 `None` |
| `Thumb::upscale_blurred(&self) -> Vec<u8>` | 界面用，输出 64×40 的 RGB 像素（行优先）。全程用 `f32` 计算，最后夹到 0–255 并四舍五入成 `u8`：1. 双三次插值放大到 64×40，核用 Catmull-Rom（a = −0.5）；输出像素 (u, v) 对应源坐标 `sx = (u + 0.5)·8/64 − 0.5`、`sy = (v + 0.5)·5/40 − 0.5`；取样越出 8×5 时取最近的边缘像素。2. 盒式模糊 3 遍，每遍先横向、后纵向，各取前后 3 个像素（共 7 个）的平均；越界取最近的边缘像素 |
| `overlay_alpha(&self) -> f32` | 压暗蒙层的不透明度：取下面两行（5 行里的第 4、5 行，下标 3、4）共 16 个像素的最大相对亮度 `Lmax`（按 WCAG：sRGB 转线性后 `0.2126 R + 0.7152 G + 0.0722 B`）；`a = clamp(1 − 0.18 / Lmax, 0.25, 0.85)`，`Lmax = 0` 时取 0.25。纯白壁纸时为 0.82，保证白字对比度至少 4.5:1 |
| `color_seed(fingerprint, handle, name) -> String` | 专属渐变色的种子：有指纹用规范化指纹，否则 `handle:<n>`，再否则 `name:<名称>` |
| `tile_colors(seed) -> (Rgb, Rgb)` | 专属渐变色的两端；白字在两端的对比度都不低于 4.5:1 |
| `contrast_with_white(Rgb) -> f32` | 与白色的对比度（原样迁移） |

- 配色算法：**原样迁移** 002 已经写在 `roamkey-gtk/src/device_tile.rs` 里的 `color_seed`、`tile_colors`、`contrast_with_white` 及其辅助函数（`fnv1a`、`mix`、`hsl_to_rgb`、`relative_luminance`、`readable`；FNV-1a 加 SplitMix64、两端色相相差 ±38°、逐步压暗到对比度达标），迁移后 `device_tile.rs` 改为调用这里。不采用设计原文里的另一套色相公式，这样升级前后同一台电脑的颜色不变（research R14.8 第 3 条）。`Rgb` 随算法一起搬到 `thumb.rs`（`device_tile.rs` 里画图用的 `gdk::RGBA` 转换留在原处）。
- "与 `device_tile.rs` 逐值相同"的测试：`roamkey-ipc` 不能依赖 `roamkey-gtk`，所以执行者先用 `device_tile.rs` 现有的 `tile_colors` 对若干种子算出结果（例如 `sample-fp-1` 规范化后的指纹、`handle:3`、`name:sample-mini`、空字符串、一个很长的名称；用临时测试或一次性的命令算，不提交），把结果写死在 `thumb.rs` 的测试里。

### 1.5 清晰壁纸（`roamkey-ipc/src/picture.rs`，2026-12-22 新增）

| 编号 | 名称 | 说明 |
| --- | --- | --- |
| G17 | `Picture` | 缩小后的壁纸（data-model E11）。内部是 `Arc<[u8]>`，克隆不复制。`Picture::new(Vec<u8>) -> Option<Picture>`：空、超过 `PICTURE_MAX_BYTES`、开头不是 JPEG 标记（`FF D8 FF`）时返回 `None`；`jpeg(&self) -> &[u8]`；`id(&self) -> u64`（非 0）。实现 `Clone`、`PartialEq`、`Eq`。`Debug` **只写字节数**，不输出内容。serde 序列化成标准 base64 文本；反序列化失败时报错，长度先于解码检查 |
| G18 | `PICTURE_MAX_SIDE = 640`、`PICTURE_MAX_BYTES = 512 * 1024` | 最长边（像素）与体积上限，前后台共用 |

## 2. 界面发给后台的请求（`FrontendRequest`）

| 编号 | 名称 | 作用 | 结果 |
| --- | --- | --- | --- |
| Q08 | `MoveDevice(连接编号, 一侧)` | **删除**（第 3 轮）。第 2a 轮到第 3 轮之间解释为"落到主控端那一侧的格子" | — |
| Q09 | `ArrangeDrop { key, cell, push }` | 拖动后松手 | 按 `apply_target` 改排列，`seq` 加一，保存；回 V04。`push` 可省略（2026-12-24 新增，见下） |
| Q10 | `ArrangeStep { key, dir }` | 方向键或菜单移一格 | 按 `apply_step`；返回 `None` 时不改并回 V10 |
| Q11 | `RemoveDevice { key }` | 从画布移除 | data-model 3.3；回 V04 |
| Q12 | `IdentifyDevice { key }` | 识别 | 向那台电脑发 `Identify`；对方没有 `CAP_GROUP_V1` 或不在线时忽略并记日志 |
| Q13 | `TakeOverHost` | 改由这台电脑做主控端 | data-model 3.1；过程中回 V09，成功后回 V02、V04 |

- 编号：Q14 `AllowDevice(指纹)`、Q15 `IgnoreDevice(指纹)` 已被 002 修订占用（002 contracts 第 0、2 节），003 不再用这两个号，也不改它们的含义；003 自己的 Q09–Q13 不变。003 下一个新请求从 Q16 起。
- 编号（2026-12-24 补充）：Q17 `AllowDeviceAt { fingerprint, cell, push }` 由 `specs/013-drag-in-to-allow/contracts/interfaces.md` 第 2 节定义（允许一台“等待你允许”的电脑并按给定落法放进排列）。
- 003 对 Q14、Q15 结果的影响（2026-12-21 补充）：Q14 生效后组状态对这台电脑调用 `insert` 自动落位（不再有 002 的"四侧已满时等待排列"），`seq` 加一并保存；Q15 生效后记入 `dismissed` 并写盘（data-model E04，托管推导 T16）。
- Q09–Q12 的 `key` 指向一台"等待你允许"的电脑（它不在排列里）时：忽略并记一条日志，与 `key` 不存在时相同。
- 不属于当前角色的请求：忽略并记一条日志，不改变状态（同 002）。
- `ArrangeDrop` 的 `key` 可以是主控端自己（FR-009）。`cell` 是界面按 `pick_drop` 算出的落点格（2026-12-24 之前是 `pick_target`；不带 `push` 时两者结果相同）；后台复核：`cell` 在 `drop_candidates` 里就照用，不在时以该格的中心 `(x+0.5, y+0.5)` 为 `center` 调用 `pick_target`，用它的结果。
- `ArrangeDrop` 的 `push`（2026-12-24 新增）：界面按 `pick_drop` 算出的让位方向，取值同 `ArrangeStep` 的 `dir`；落到某一格时不带这个字段，JSON 与原来完全相同（`{"ArrangeDrop":{"key":…,"cell":{…}}}`），所以原有的脚本和测试不用改。后台复核：`push` 有值但不合法（1.3.2“插入”）时丢掉它，按只有 `cell` 处理。这个请求只在同一台电脑的界面与后台之间传，两者同一版本；电脑之间同步的仍是排列结果，网络协议不变、不用升版本号。
- 设置窗口和命令行已有的 `UpdatePosition(连接编号, 一侧)`：解释为"落到主控端那一侧紧挨着的格子（有电脑就对调）"，与 Q09 走同一条路（托管推导 T12）。

## 3. 后台发给界面的事件（`FrontendEvent`）

| 编号 | 名称 | 改动 | 何时发 |
| --- | --- | --- | --- |
| V01 | `LocalIdentity(LocalIdentity)` | 内容多了 `wallpaper` | 同步时；名称、地址或壁纸变化时 |
| V02 | `Role { role, owner }` | 不变 | 换主控端后各方都会收到 |
| V04 | `Devices(Vec<DeviceTile>)` | 内容变了（G07） | 同步时；排列、在线状态、壁纸、可达性任一变化时 |
| V08 | `Identify { name, secs }` | 新增 | 本机收到识别请求时；界面在本机屏幕上显示名称 `secs` 秒 |
| V09 | `TakeOver(TakeOverStatus)` | 新增 | 同步时（只有被控端）；状态变化时 |
| V10 | `ArrangeRejected { key }` | 新增 | Q10 找不到可以放的位置时；界面提示"这边没有可以放的位置" |
| V13 | `WallpaperPicture { fingerprint: String, picture: Option<Picture> }` | 2026-12-22 新增 | 同步时，本机与手里已有的每台各一条；某台的图变了时。`fingerprint` 等于本机指纹时是本机的图。`None` 表示没有清晰图，界面退回色块或渐变色；移除一台电脑、不再是主控端时也由后台发 `None`，界面不自行清图（后台重启后重新连上时除外） |

- 002 修订的 V06 `DiscoveryFinished { new_devices, awaiting_approval }` 不变；V04 里照样带 `WaitingApproval` 的项（`cell` 为空），界面把它们放进画布下方的"发现了新电脑"一栏，不画在画布上（托管推导 T15）。003 下一个新事件从 V11 起。
- 同步时必须补发 V09（被控端）。V08、V10 是一次性事件，不在同步时补发。
- V08–V10 只给主窗口：界面进程的 `needs_settings_window` 把它们排除在设置窗口之外。
- 界面以 V04 为准，不认自己的本地预览（R04）。
- 后台没有任何界面连着时收到识别请求：调用 `roamkey/src/notify.rs` 的系统通知；通知发不了（目前 Windows 与 Linux 的后台只记日志）就只记日志（R11）。

## 4. 局域网广播（TXT）

### 4.1 新增的键

| 键 | 内容 | 谁写 | 说明 |
| --- | --- | --- | --- |
| `wp` | G14 的文字，161 个字符 | 任何角色 | 取不到壁纸或体积超预算时不写 |
| `r` | 十进制 u32 | 只有主控端 | 发现轮次（data-model E04） |

- `v` 保持 `1`：新键可选，读取方忽略不认识的键（002 第 4 节的规则不变）。
- 读取方：`wp` 解析失败时当作没有；`r` 解析失败时当作 0。

### 4.2 体积预算

原因：广播超过约 1500 字节会在 IP 层被拆包，Wi-Fi 上拆包的组播常被整条丢弃，连累发现本身（R10、research U7）。

1. `name` 在广播里截到 63 字节（合法 UTF-8 边界）。
2. `if_<ip>` 与随服务发布的地址：每块网卡带全部 IPv4 地址和第一个 IPv6 地址（按 `netdev` 给出的顺序）。这需要 `roamkey/src/network.rs` 按网卡分组返回地址（现在的 `local_addresses_with_kind` 把网卡打平了）。
3. 发布前估算全部 TXT 项的总长（每项 `1 + len(key) + 1 + len(value)`）。超过 900 字节就不写 `wp`，记一条日志。
- 体积估算（research R10）：网卡以外的各项最长共 510 字节（其中 `fp` 99、`owner` 102、`name` 69、`wp` 165）；一个 IPv4 的 `if_` 项最长 25 字节、一个 IPv6 的最长 49 字节。900 字节的预算留给网卡 390 字节，每块网卡一个 IPv4 加一个 IPv6 时能放 5 块。IPv4 不限个数是为了保持 002"每个地址都发布"的行为；体积失控的来源是一块网卡上的多个全局 IPv6，只限它。

### 4.3 什么时候重新宣告

- 内容变了就重新注册（002 已改为"有变化才注册、不先注销"）。
- 壁纸变了之后，在 20 秒、40 秒时各**强制**再注册一次，即使内容没变（现在的 `needs_reregister` 会跳过内容相同的注册，要为这种情形开一条强制的路径）。
- 后台每 20 秒检查一次壁纸来源；从换壁纸到主控端更新，正常约 20 秒（FR-006 要求 1 分钟内）。

## 5. 网络协议

### 5.1 总则

- 协议标识 `ROAMKEY1` 不变。现有事件的编号和编码一个都不变；只**追加**新的事件编号和能力位。旧版本收到不认识的编号会跳过这一条，不断开连接（拨号一侧 `connect.rs` 的 `decode_proto_datagram`，监听一侧 `listen.rs` 的 `decode_listen_datagram`）。
- 变长事件与定长编解码的关系沿用现有做法：定长编码器（`ProtoEvent` 转 `[u8; MAX_EVENT_SIZE]`）遇到变长事件直接 panic（`DisplayLayout`、`FilePreview`、`Clipboard` 都是如此），调用方必须先按事件种类走变长编码；定长解码遇到变长事件的编号返回 `BufferTooSmall`；`decode_fixed_event` 的长度表把它们记为"专用的变长帧"。事件 35、36 照此处理。
- 五个新事件的第 2 个字节一律是版本号，当前为 1；版本不对时解码返回 `InvalidGrid(收到的版本号)`。
- 整数一律大端（与现有事件相同）。`Position` 的取值：左 0、右 1、上 2、下 3（与 `roamkey-proto` 的枚举顺序一致）。边的掩码位：`1 << Position 取值`。

### 5.2 能力位（Hello 末尾的 u32）

| 名称 | 值 | 含义 | 何时写入 |
| --- | --- | --- | --- |
| `CAP_GRID_V1` | `1 << 4` | 支持事件 32–34（多台串联穿越） | 所有系统无条件写入 `PROTOCOL_CAPABILITIES` |
| `CAP_GROUP_V1` | `1 << 5` | 支持事件 35、36（排列推送与编组通知） | 同上 |
| `CAP_WALLPAPER_V1` | `1 << 6` | 能回答 5.8 的"取壁纸"请求（2026-12-22 新增） | 同上 |

已用的是第 0–3 位（`CAP_ATOMIC_HANDOVER`、`CAP_TRANSACTIONAL_HANDOVER`、`CAP_FILE_DRAG_V1`、`CAP_DRAG_PREVIEW_V1`）。

### 5.3 定长事件（走 `MAX_EVENT_SIZE` = 26 字节的定长编解码）

现有最后一个编号是 `FilePreview = 31`。

**`ExitEdges`（32，主控端 → 被控端），12 字节**

| 偏移 | 长度 | 字段 | 规则 |
| --- | --- | --- | --- |
| 0 | 1 | tag = 32 | |
| 1 | 1 | ver = 1 | 不是 1 报 `InvalidGrid` |
| 2 | 4 | serial | u32，不得为 0（同 `HandoverEnter`） |
| 6 | 4 | rev | u32，主控端采集任务每次重建路由表加一（data-model E08），与排列的 `seq` 无关 |
| 10 | 1 | report_mask | 只允许低 4 位 |
| 11 | 1 | host_side | 0–3，或 `0xFF` 表示没有；不得同时出现在 report_mask 里 |

**`ExitEdgesAck`（33，被控端 → 主控端），10 字节**

| 偏移 | 长度 | 字段 | 规则 |
| --- | --- | --- | --- |
| 0 | 1 | tag = 33 | |
| 1 | 1 | ver = 1 | 不是 1 报 `InvalidGrid` |
| 2 | 4 | serial | 不得为 0 |
| 6 | 4 | rev | 原样带回所确认的那份 `ExitEdges` 的 `rev` |

**`EdgeExit`（34，被控端 → 主控端），12 字节**

| 偏移 | 长度 | 字段 | 规则 |
| --- | --- | --- | --- |
| 0 | 1 | tag = 34 | |
| 1 | 1 | ver = 1 | 不是 1 报 `InvalidGrid` |
| 2 | 4 | serial | 不得为 0 |
| 6 | 1 | side | 0–3 |
| 7 | 1 | present | 0 或 1 |
| 8 | 4 | fraction | f32；present = 1 时必须有限且在 0–1 之间（同 `HandoverEnter`）；present = 0 时这 4 字节写 0、读时忽略 |

- `fraction` 的含义：碰边那一点在本机整个桌面外接矩形那条边上的位置，0 是左端或上端，1 是右端或下端。
- 起草稿里 `EdgeExit` 有一个 `seq` 字段，没有任何接收规则用到它，已删除：重复的回程 `EdgeExit` 由 `serial` 去重（主控端处理完 H7 后这个 `serial` 不再是当前的），只报告的 `EdgeExit` 不重发。
- `decode_fixed_event` 的长度表：32 为 12，33 为 10，34 为 12。都不超过 `MAX_EVENT_SIZE`（26）。

### 5.4 变长帧（各自的编解码函数，一条 DTLS 数据报一帧）

**`GroupLayout`（35，主控端 → 被控端）**

帧头 47 字节：

| 偏移 | 长度 | 字段 | 规则 |
| --- | --- | --- | --- |
| 0 | 1 | tag = 35 | |
| 1 | 1 | ver = 1 | |
| 2 | 4 | epoch | u32 |
| 6 | 4 | seq | u32 |
| 10 | 2 | part | u16，从 0 起 |
| 12 | 2 | parts | u16，至少 1；part < parts |
| 14 | 32 | host_fp | 主控端证书指纹的 32 个原始字节 |
| 46 | 1 | count | 本片的条目数，1–10 |

之后是 `count` 条条目，每条 38 字节加名称：

| 长度 | 字段 | 规则 |
| --- | --- | --- |
| 32 | fp | 指纹原始字节 |
| 2 | x | i16 |
| 2 | y | i16 |
| 1 | os | 0 未知、1 macOS、2 Windows、3 Linux |
| 1 | name_len | 0–63 |
| name_len | name | UTF-8 |

- 每片最多 10 条，最长 47 + 10 × 101 = 1057 字节，低于现有变长帧采用的 1200 字节预算（`MAX_DISPLAY_LAYOUT_SIZE` 的注释）。片数是 u16，不构成实际的台数上限。
- 名称上限取 63 字节，与广播一致（设计原文是 48 字节；research R14.8 第 6 条）。
- 条目包含主控端自己（在 `(0, 0)`）。没有指纹的旧手动连接不放进来。坐标超出 i16 时不推送并记一条警告。
- 解码时拒绝：版本不对（`InvalidGrid`）；`parts` 为 0 或 `part >= parts`；`count` 为 0 或超过 10；`os` 不是 0–3；`name_len` 超过 63；长度与条目不符（截断）；名称不是合法 UTF-8；帧尾有多余字节（以上为 `InvalidGroupFrame`）。
- 收齐全部分片后再整体检查：指纹不重复、主控端在 `(0, 0)`、满足 I1–I3。不满足就丢弃，不回确认。拼装以 `(epoch, seq)` 为单位；收到更新的 `(epoch, seq)` 的分片时丢掉手里没拼完的旧版本。

**`GroupControl`（36，双向）**

帧头 11 字节：`[tag=36 u8][ver=1 u8][op u8][id u64]`，后接各 op 的内容。`id` 是请求方生成的编号（随机或递增）；各种确认原样带回请求的 `id`。`LayoutAck` 例外：它确认的是 `GroupLayout`，而 `GroupLayout` 没有 `id`，所以 `LayoutAck` 的 `id` 固定为 0，接收方不看它，只看内容里的 `(epoch, seq)`。

| op | 名称 | 方向 | 内容 | 帧长 |
| --- | --- | --- | --- | --- |
| 1 | `Identify` | 主控端 → 被控端 | `secs u8`（1–30，发送方用 4） | 12 |
| 2 | `LayoutAck` | 被控端 → 主控端 | `epoch u32`、`seq u32`：所确认的那份排列的版本 | 19 |
| 3 | `TakeoverRequest` | 被控端 → 主控端 | 无 | 11 |
| 4 | `TakeoverGrant` | 主控端 → 被控端 | `epoch u32` | 15 |
| 5 | `TakeoverGrantAck` | 被控端 → 主控端 | 无 | 11 |
| 6 | `TakeoverDeny` | 主控端 → 被控端 | `reason u8`：1 本机不是主控端，2 你不是在线的成员，3 另一次移交在进行，0 其他 | 12 |
| 7 | `OwnerTransfer` | 主控端 → 被控端 | `new_fp 32 字节`、`name_len u8`（0–63）、`name` | 44–107 |
| 8 | `OwnerTransferAck` | 被控端 → 主控端 | 无 | 11 |
| 9 | `Dismiss` | 主控端 → 被控端 | `round u32` | 15 |
| 10 | `DismissAck` | 被控端 → 主控端 | 无 | 11 |

- `GroupControl` 解码时拒绝（都跳过这一帧，不断开）：
  - 版本不是 1（`InvalidGrid`）。
  - 不认识的 `op`（0 或大于 10）。
  - 总长与该 op 的帧长不符：定长的 op 必须正好是表里的长度；`OwnerTransfer` 必须正好是 `44 + name_len`（截断与帧尾多余字节都算）。
  - `Identify` 的 `secs` 不在 1–30。
  - `TakeoverDeny` 的 `reason` 不在 0–3。
  - `OwnerTransfer` 的 `name_len` 超过 63，或名称不是合法 UTF-8。
  - 以上除版本外都报 `InvalidGroupFrame`。`id` 取任何值都合法。
- 新增的错误类型（`ProtocolError`）：`InvalidGrid(u8)`（事件 32–36 的版本不对，携带收到的版本号）、`InvalidGroupFrame(&'static str)`（事件 32–36 的其他结构错误，例如掩码高位、`host_side` 同时在掩码里、`side` 或 `present` 越界、截断）。事件 32–34 的 serial 为 0、比例非法沿用现有的 `InvalidHandoverSerial`、`InvalidCrossFraction`（与 `HandoverEnter` 相同）。
- 拨号与监听两侧的分派：第一个字节是 35、36 时分别走 `decode_group_layout`、`decode_group_control`；发送时 `ProtoEvent::GroupLayout`、`ProtoEvent::GroupControl` 走 `encode_group_layout`、`encode_group_control`。接收缓冲区现为 4 KiB（`MAX_CLIPBOARD_SIZE`），够用。
- 拨号一侧的 `sendable_without_emulation`（`connect.rs`）加上 `GroupLayout`、`GroupControl`：它们不驱动对端的键鼠回放，对端关了回放时也要送达。

### 5.5 重发与确认

| 消息 | 何时发 | 重发 | 结束条件 |
| --- | --- | --- | --- |
| `ExitEdges` | 已收到过路由表时，每次给可路由的目标发 `HandoverEnter` 时同时发；收到新路由表时 `rev` 加一，当前目标的出口规格因此变了就以新的 `rev` 再发 | 随现有的 100 毫秒计时重发 | 收到 `serial`、`rev` 都相同的 `ExitEdgesAck` |
| `ExitEdgesAck` | 收到 `ExitEdges` 时，包括重复的 | 不重发 | — |
| `EdgeExit`（只报告的一侧） | 光标碰边 | 不重发；同一 `(serial, 边)` 150 毫秒内只报一次，用户继续推就会再报 | — |
| `EdgeExit`（朝主控端的一侧） | 光标越过回程边 | 放进现有的离开重发队列，每 100 毫秒 | 收到同一 `serial` 的 `HandoverLeave` 或 `HandoverLeaveAck`；全部丢失时主控端下次发输入会收到 `OwnershipLost` 并自行释放（落点不再按比例） |
| `GroupLayout` | 排列变了；某个成员刚完成 Hello | 每 500 毫秒重发全部分片 | 收到同一 `(epoch, seq)` 的 `LayoutAck`；会话断开就停，重连再推 |
| `Identify` | Q12 | 不重发 | — |
| `TakeoverRequest` | Q13 | 每 500 毫秒 | 收到授权或拒绝；3 秒仍没有就算失败 |
| `TakeoverGrant` | 主控端答应时 | 每 500 毫秒 | 收到 `TakeoverGrantAck`，或看到新主控端以主控端身份广播（都当作已确认）；5 秒内两者都没有就撤销移交 |
| `OwnerTransfer` | 主控端收到 `TakeoverGrantAck` 后，发给其余每个在线成员 | 每 500 毫秒 | 收到确认，或满 5 秒 |
| `Dismiss` | Q11 | 每 500 毫秒 | 收到确认，或满 5 秒 |

- 接收方对重复的请求（同一个 `id`）照样回确认，但只执行一次。
- 被控端接受 `ExitEdges` 的条件：会话双方都有 `CAP_GRID_V1` 且是事务式会话；`serial` 比手里的新，或 `serial` 相同且 `rev` 更新（两者都用现有的 `serial_is_newer` 判断）。
- 主控端只认当前目标、当前 `serial` 的 `EdgeExit` 与 `ExitEdgesAck`；来自旧目标（包括换目标之前的那台）的照旧丢弃。`GroupLayout`、`GroupControl` 不受"当前目标"限制（9.2）。

### 5.6 与旧版本对端共存

| 组合 | 表现 |
| --- | --- |
| 新主控端，旧被控端 | 不发事件 32、35、36。旧被控端照旧在进入的那条边建回程边界；它只在与主控端直接相邻时能进入，不会成为别人的出口（002 的行为）；方块不提供"识别"，不能接管或被接管 |
| 旧主控端，新被控端 | 被控端从 Hello 里看不到 `CAP_GRID_V1`，走原来的路径（按进入的那条边建回程边界） |
| 新主控端，新被控端 | 被控端只按 `ExitEdges` 建边界；主控端每次进入都发 `ExitEdges` |
| 旧手动连接，对方是新版本但没有指纹 | 可以进入、可以当出口（按能力位判断），但不推排列、不参与换主控端 |

### 5.7 新事件在 Rust 里的形状（`roamkey-proto/src/lib.rs`）

第 2a 轮的五个包都以这里为准；T003、T004 实现时如有改动，完成后回写本节。

```rust
pub const CAP_GRID_V1: u32 = 1 << 4;
pub const CAP_GROUP_V1: u32 = 1 << 5;
/// 事件 32–36 的版本字节
pub const GRID_VERSION: u8 = 1;
pub const GROUP_LAYOUT_MAX_ENTRIES: usize = 10;
pub const GROUP_NAME_MAX: usize = 63;

// EventType 追加：ExitEdges = 32, ExitEdgesAck = 33, EdgeExit = 34,
//                 GroupLayout = 35, GroupControl = 36

pub enum ProtoEvent {
    // ……现有变体不变……
    /// 主控端 → 被控端。report_mask：左 1、右 2、上 4、下 8（`1 << Position 取值`）
    ExitEdges { serial: u32, rev: u32, report_mask: u8, host_side: Option<Position> },
    /// 被控端 → 主控端
    ExitEdgesAck { serial: u32, rev: u32 },
    /// 被控端 → 主控端。fraction 为 None 对应 present = 0
    EdgeExit { serial: u32, side: Position, fraction: Option<f32> },
    /// 主控端 → 被控端，排列的一个分片
    GroupLayout(GroupLayoutPart),
    /// 双向
    GroupControl(GroupControl),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupLayoutPart {
    pub epoch: u32,
    pub seq: u32,
    pub part: u16,
    pub parts: u16,
    pub host_fp: [u8; 32],
    pub entries: Vec<GroupLayoutEntry>, // 1..=10 条
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupLayoutEntry {
    pub fp: [u8; 32],
    pub x: i16,
    pub y: i16,
    pub os: GroupOs,
    pub name: String, // 至多 63 字节
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, TryFromPrimitive, IntoPrimitive)]
#[repr(u8)]
pub enum GroupOs { Unknown = 0, Macos = 1, Windows = 2, Linux = 3 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupControl { pub id: u64, pub op: GroupOp }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroupOp {
    Identify { secs: u8 },                         // 1
    LayoutAck { epoch: u32, seq: u32 },            // 2，id 固定为 0
    TakeoverRequest,                               // 3
    TakeoverGrant { epoch: u32 },                  // 4
    TakeoverGrantAck,                              // 5
    TakeoverDeny { reason: TakeoverDenyReason },   // 6
    OwnerTransfer { new_fp: [u8; 32], name: String }, // 7
    OwnerTransferAck,                              // 8
    Dismiss { round: u32 },                        // 9
    DismissAck,                                    // 10
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, TryFromPrimitive, IntoPrimitive)]
#[repr(u8)]
pub enum TakeoverDenyReason { Other = 0, NotHost = 1, NotMember = 2, Busy = 3 }

pub fn encode_group_layout(event: &ProtoEvent) -> Result<Vec<u8>, ProtocolError>;
pub fn decode_group_layout(buf: &[u8]) -> Result<ProtoEvent, ProtocolError>;
pub fn encode_group_control(event: &ProtoEvent) -> Result<Vec<u8>, ProtocolError>;
pub fn decode_group_control(buf: &[u8]) -> Result<ProtoEvent, ProtocolError>;
/// 把整份排列切成每片至多 10 条的分片；entries 至少 1 条（含主控端自己）
pub fn split_group_layout(
    epoch: u32, seq: u32, host_fp: [u8; 32], entries: Vec<GroupLayoutEntry>,
) -> Vec<ProtoEvent>;
```

- 变长编解码函数的签名照现有的 `encode_display_layout_event`、`decode_display_layout_event`：传入不对应的事件时编码函数 panic（与现有写法一致）。
- 指纹的 32 个原始字节与规范化指纹文本（`aa:bb:…`）之间的转换放在 `roamkey-ipc/src/group.rs`（`fingerprint_bytes`、`fingerprint_text`），由 T023 提供，后台两头都用它。

实现后回写（T003、T004，2026-12-21），后面的轮次以此为准：

- 另有公开常量 `GROUP_LAYOUT_MAX_SIZE = 1057`（一片 `GroupLayout` 的最大字节数，编译期断言小于 1200）；`GroupOp` 实现了 `Display`。
- 新的错误类型：`InvalidGrid(u8)`（三个定长事件的版本号不认识）、`InvalidGroupFrame(&'static str)`（其余校验不通过，包括变长帧被截断、帧尾有多余字节、传入了别的事件编号、超过 1057 字节）。serial 为 0 沿用 `InvalidHandoverSerial`，比例非法沿用 `InvalidCrossFraction`。
- 编码函数对解码端会拒绝的内容同样返回 `InvalidGroupFrame`，不发出去：`encode_group_layout` 的片号、条目数（0 或超过 10）、名称超过 63 字节；`encode_group_control` 的 `secs` 不在 1–30、名称超长。调用方要处理这个错误。
- `split_group_layout`：传入空列表返回空 `Vec`；片数超过 `u16::MAX` 时 panic（实际不会出现）。
- `LayoutAck`：编码时不论结构体里的 `id` 是多少都写 0；解码时原样返回线上的值。
- 定长事件先查长度、后查版本（`decode_fixed_event` 现有的顺序）：将来的版本如果连长度也变了，报的是 `InvalidEventLength`。两种情况都只跳过这一帧。
- 各 `GroupControl` 操作的帧长（字节）：12、19、11、15、11、12、44–107、11、15、11，依次对应操作 1–10。

### 5.8 取壁纸（文件通道，2026-12-22 新增）

在现有文件通道（TLS over TCP，`roamkey/src/file_transfer/`）上新增请求种类 `REQ_WALLPAPER_V1 = 4`。请求头沿用现有格式：`STREAM_MAGIC`、种类 u8、编号 u64。编号填手里那张图的 `Picture::id`，没有时填 0。

| 回答 | 内容 |
| --- | --- |
| 拒绝 | `STATUS_DENIED`，然后关闭 |
| 没有壁纸 | `STATUS_OK`，u8 `0` |
| 没变 | `STATUS_OK`，u8 `1` |
| 一张图 | `STATUS_OK`，u8 `2`，长度 u32（大端），JPEG 字节 |

- 回答方只对"证书已授权，并且此刻有一条已建立的连入会话"的对端回答，其余一律 `STATUS_DENIED`。允许名单由后台主循环维护，会话断开时立即去掉。
- 不看 `file_send` 与 `clipboard_send`：那是用户对文件和剪贴板的开关。
- 请求方：长度超过 `PICTURE_MAX_BYTES` 时不读，直接断开；收完后必须以 JPEG 结束标记结尾、能完整解码、两边都不超过 1024 像素，否则丢弃并记日志。整次请求限时 15 秒。同一台同时只有一个请求。
- 只向 Hello 带 `CAP_WALLPAPER_V1` 的对端发。
- 取图的时机见 `research.md` 的 R16.1。取图不弹通知、不影响文件传输的状态。

## 6. 信任与连接

在 002 的 S01–S05 之后继续。

| 编号 | 约定 |
| --- | --- |
| S06 | 被控端只接受"归属的那台主控端"那条入站会话上的 `GroupLayout` 与主控端方向的 `GroupControl`（会话的证书指纹等于本机的 `owner`）。其他会话发来的一律丢弃并记日志 |
| S07 | 主控端只接受拨号会话上、对方指纹已核对过（S03）、并且在排列里的电脑发来的 `GroupControl`；不要求它是当前控制的目标（采集任务对非当前目标放行编组帧，9.2）。拨号会话上收到的 `GroupLayout` 一律丢弃并记日志 |
| S08 | 跟随新主控端（托管推导 T1）：通知来自本机的 `owner`（S06）、新主控端在本机保存的排列里、本机没有点过"断开"，就改为归属新主控端，不询问；开了"加入前需要我确认"的改为询问。先回 `OwnerTransferAck`，再改归属（data-model 3.1 第 6 步） |
| S09 | 当时离线的成员回来后跟随：原主控端正在广播"角色为成员、`owner` = 新主控端"，新主控端正以主控端身份广播，新主控端在本机保存的排列里，本机没有点过"断开"；其余同 S08。不满足时按 002 的规则处理 |
| S10 | 被移除的电脑：`declined_rounds` 里记着这台主控端且它广播的 `r` 与记下的值相同时，不把它当候选（data-model E04） |
| S11 | 原主控端不在线时不能接管（托管推导 T4）；两台各自点"设为主控端"仍按 002 处理 |
| S12 | （2026-12-21 随 002 修订新增，托管推导 T14）换主控端时，新主控端把收到 `TakeoverGrant` 时写盘的那份排列里的成员（除自己）记进 `handover_approved`，视为已经允许：002 修订的 S02"只给用户允许过的电脑建自动连接"对它们成立，建连接时 `entered` 为真，不显示"等待你允许"。只对这份名单有效；之后新出现的电脑照常要允许；经"先断开、再设为主控端"成为主控端的不写名单（data-model E05） |

- 安全性：广播可以伪造，但授权一个指纹只放行真正持有那份私钥的电脑。S09 最坏的情况是成员被诱导改认组内另一台真实的电脑，不会把控制权交给组外。S12 的名单来自新主控端自己写盘的那份排列，而那份排列是原主控端经已核对指纹的加密会话推来的（S06），里面只有原主控端上允许过的电脑（"等待你允许"的电脑不在排列里），所以不会把组外的电脑放进来。
- 与 002 新增的三条安全规则相容：
  - 被控端的粘性记忆（本机没有归属期间，本次运行见过两台及以上自称主控端的电脑后不再自动加入，改为询问）：S08 是原主控端亲自通知的移交，不属于自动加入，不受这条限制；S09 发生时本机仍归属原主控端，不处在"没有归属期间"，同样不受限制。`roles.rs` 里 S08、S09 与"自动加入"分开判断，不读 `hosts_seen`。
  - 主控端的数据门槛（自动建立的连接在第一次进入之前不互通剪贴板和文件，连接上持久化的 `entered` 标记，手动连接不受限）：不相邻电脑的剪贴板分发对象是"已启用、且通过门槛"的连接（`client.rs` 的 `send_targets_for`）；换目标进入某台时照样发 `ICaptureEvent::ClientEntered`，经由别的电脑进入同样打上 `entered`（托管推导 T13）。002 修订后，点"允许"建的连接与 S12 建的连接一开始 `entered` 就为真，没有门槛；T13 只对修订前留下的、`entered` 仍为假的自动连接起作用。
  - 主控端的"允许"（2026-12-21 随 002 修订新增；002 contracts 的 S02 修订、FR-026）：主控端只给用户允许过的电脑建自动连接；没有允许过的电脑不进排列、不进路由表、不收 `GroupLayout` 与 `ExitEdges`、不是任何电脑的出口，也不在剪贴板分发对象里（没有出站连接）。003 新增的各条路径都不绕过这一条：新电脑落位（只在 Q14 之后 `insert`）；移除之后点"发现"（自动连接已删，要重新允许，FR-023）；换主控端（只有 S12 的名单视为已允许）；S07 只接受"在排列里"的电脑发来的 `GroupControl`，没允许过的电脑不在排列里。
  - 被控端跟随主控端的规则（S08、S09、S10）不受这次修订影响：002 修订没有改被控端的加入规则（`roles.rs`）。被移除或被忽略的电脑若仍归属本机，在被控端上看到的是"等待主控端连接"（002 修订的 T21）。

## 7. 配置文件新增的键

全部是可选键；取缺省值时不写出；旧版本会忽略。

```toml
dismissed = ["aa:bb:…:ff"]          # 主控端：被移除或被忽略、下次"发现"之前不再出现；空时不写
discover_round = 7                   # 主控端：发现轮次；0 时不写
handover_to = "aa:bb:…:ff"           # 原主控端：移交进行中才有
handover_approved = ["aa:bb:…:ff"]   # 新主控端：移交时继承、还没连上的成员，视为已允许（S12）；空时不写

[declined_rounds]                    # 被控端：主控端指纹 = 被移除时的轮次；空时不写
"aa:bb:…:ff" = 7

[arrangement]                        # 主控端和被控端都写；没有排列时整表不写
epoch = 3
seq = 41

[[arrangement.cell]]
fp = "aa:bb:…:ff"
x = 1
y = 0
name = "sample-mini"
os = "macos"

[[clients]]                          # 已有的连接条目
# ……原有的键……
cell = [2, 0]                        # 只在没有指纹的旧手动连接上出现
```

- `position`（已有）继续读写，规则见 data-model 第 4 节。
- `dismissed` 的三种来源（移除、忽略、在设置里删掉自动连接）写进同一个键，不区分来源（data-model E04）。002 修订的"已允许"集合不写进配置。
- 写配置在阻塞线程池里做（现有的 `spawn_blocking`），不挡事件处理。

## 8. 测试用环境变量、dummy 脚本与日志

### 8.1 新增的环境变量

| 编号 | 名称 | 作用 |
| --- | --- | --- |
| L05 | `ROAMKEY_WALLPAPER_FILE` | 仅供测试：把这张图当作本机壁纸（同一台电脑上的多份实例各用一张）；改动这个文件会被当作"换了壁纸"。色块与清晰图都取自它 |
| L06 | `ROAMKEY_NO_WALLPAPER` | 仅供测试：当作取不到壁纸，广播里不带 `wp`，也没有清晰图 |
| L07 | `ROAMKEY_DUMMY_SCREEN` | 仅供测试：dummy 后端的虚拟桌面。格式 `宽x高`，多块屏用分号隔开并带原点，例如 `1920x1080` 或 `1920x1080@0,0;1280x800@1920,0`。**不设置时整个虚拟桌面功能关闭**，dummy 后端的行为与 002 完全相同（起草时写的"不设置时为 `1920x1080`"已作废，见本节末尾的回写） |
| L08 | `ROAMKEY_DUMMY_LOG_CURSOR` | 仅供测试：设为 `1` 时 dummy 回放端在每次移动后额外记一行 `cursor` |
| L12 | `ROAMKEY_TEST_APPEARANCE` | 仅供测试（2026-12-22 新增）：一个文件的路径，内容是 `light` 或 `dark`，每次检查壁纸时重新读，代替系统外观；内容不认识时按系统外观。同时 L05 指向 HEIC 文件时，macOS 上走系统解码 |

都只在显式设置时起作用。L05 设置了时 L06 不起作用。`scripts/dev-instance.sh` 把这四个变量原样传给实例。

### 8.2 dummy 采集脚本（L02）新增的指令

```text
begin <left|right|top|bottom> <fraction>   # 带比例触边；不带比例的旧写法仍然可用
waitfile <path>                            # 等到这个文件出现才继续（与测试脚本同步）
```

- 设置了 L07 时，dummy 采集端还会订阅同一进程里虚拟桌面的碰边事件：碰到"只报告"的位置发 `EdgeReport`，碰到回程边界发带比例的 `Begin`。

### 8.3 dummy 日志（L03）新增的记录

| `kind` | 其余字段 | 谁写 |
| --- | --- | --- |
| `warp` | `x`、`y`（虚拟桌面坐标） | 回放端，把光标放到某点时 |
| `edge` | `side`、`fraction` | 回放端，虚拟光标碰到桌面边缘时 |
| `cursor` | `x`、`y` | 回放端，每次移动后（只在设置了 L08 时写，避免日志过大） |
| `capture_release` | `x`、`y`（可空） | 采集端，释放时的落点 |

- 采集端与回放端在同一个进程里写同一个文件，每行一次追加写入，行不会交错。

**实现后回写（T016–T020）**：

- L07 的写法：单屏可以省略原点（`1920x1080` 或 `1920x1080@-100,5`）；多屏每块都要带原点；原点可以是负数；屏幕之间不能重叠；两侧空格忽略。写错时记一条警告并当作没设置，不会悄悄换一种行为。L08 只有同时设置了 L07 才起作用。
- 没有设置 L07 时：`display_layout` 仍为空、不支持按比例落到边上、不订阅碰边队列、不写任何新记录。002 的本机验证脚本不设 L07，所以不受影响。
- 设置了 L07 但没有给采集脚本（L02）的实例，采集端保持安静（原来没有脚本时会播放演示动作；虚拟桌面下只回放的实例不该自己乱动）。
- 脚本指令：`begin <side> <fraction>` 的比例必须在 0–1 之间，事件里的归一坐标是 左 `(0, f)`、右 `(1, f)`、上 `(f, 0)`、下 `(f, 1)`。`waitfile <path>` 每 20 毫秒查一次，路径只能是一个词；文件出现后脚本的时钟从那一刻重新算，后面的 `wait 300` 从文件出现时开始计。
- 日志记录的确切写法（都在 L03 指向的同一个文件里）：
  - `{"t_ms":N,"handle":null,"kind":"warp","x":X,"y":Y}`：虚拟桌面的绝对坐标。
  - `{"t_ms":N,"handle":H,"kind":"edge","side":"right","fraction":0.3}`：比例按整个桌面的外接矩形、由夹住之后的坐标算出。
  - `{"t_ms":N,"handle":H,"kind":"cursor","x":..,"y":..}`
  - `{"t_ms":N,"handle":null,"kind":"capture_release","x":..,"y":..}`：没有落点时两个都是 `null`；只在后端真的释放时写，脚本里的 `release` 指令不写这一条。
  - 一次移动里的先后是 `motion`、`edge`、`cursor`。虚拟光标贴在边上继续往外推时，每次移动都会再记一条 `edge` 并再进一次队列。
  - 采集端与回放端的 `t_ms` 用同一个起点。
- 碰边时：那条边已经 `create` 过的，"只报告"的发 `EdgeReport`，否则发带比例的 `Begin`；没有 `create` 过的边直接丢弃，光标留在边内。`destroy` 会清掉那条边的模式。
- 虚拟桌面与碰边队列在 `input-event/src/dummy_desktop.rs`：`parse_screen_spec`、`configured_layout`、`apply_motion`、`EdgeQueue`（进程内全局一份，测试用私有的）。

## 9. 后台内部：新增的请求与事件

名称在实现后以代码为准。

### 9.1 `input-capture`（`input-capture/src/lib.rs`）

| 名称 | 说明 |
| --- | --- |
| `CaptureEvent::EdgeReport { normalized_cursor: Option<(f32, f32)> }` | 只报告的边被碰到；`normalized_cursor` 是碰边点在整个虚拟桌面外接矩形里的归一坐标（与 `Begin` 同一口径） |
| `Capture::set_report_only(pos, on) -> Result<bool, CaptureError>` | 后端接口新增的方法，缺省返回 `Ok(false)`（不支持）。macOS、Windows、dummy 实现；Linux 各后端不改，走缺省 |
| `async InputCapture::set_report_only(pos, on) -> bool` | 返回后端是否支持；记录每个位置的模式（后端接口是异步的，所以这里也是 `async fn`） |
| `InputCapture::release_to_edge(pos, fraction)` | 按比例把光标放到本机某条边上再释放；比例为空时等同 `release_no_host_warp` |
| `InputCapture::pressed_keys_snapshot() -> Vec<scancode::Linux>` | 只读当前按着的键，不清空 |

- `set_report_only(pos, on)` 的语义：
  - 该位置必须先 `create` 过；没有 `create` 过时返回 `false` 并记一条警告，不建任何边界。
  - 已有普通抓取的位置切换为"只报告"（或反过来）是同一条边界换模式，不拆、不重建，也不触发 `create` 里对重复编号的断言。
  - 位置被 `destroy` 后模式一并清除；再次 `create` 时恢复为普通抓取。
  - 只报告的位置碰边时产生 `EdgeReport`，不进入抓取状态（`capture_pos` 不变，不吞本机输入，光标留在边内）。
- `EdgeReport` 不经过"按住修饰键才穿越"的判断，也不参与撞墙推算：修饰键是主控端一侧按连接设置的选项，由主控端在决定是否换目标时判断（data-model 3.2 的前提 5）。
- `release_to_edge(pos, fraction)`：落点按整个虚拟桌面的外接矩形算（与 `Begin`、`EdgeReport` 的比例同一口径）——左右两边取 `y = top + fraction·height`，上下两边取 `x = left + fraction·width`，再贴到那条边上；像 `release` 一样清空按着的键并重置撞墙推算的状态。
- 不改 `CaptureEvent::Begin`、`Input`、`AutoRelease` 的形状：Linux 各后端会构造这些变体，本机无法编译检查 Linux 代码。
- 新增 `EdgeReport` 变体会让 `roamkey/src/capture.rs` 里逐个列举 `CaptureEvent` 的 match 编译不过，所以第 1 轮由 T010 在那里只加一条分支（记 debug 日志后返回）；第 2a 轮 T013 改为正式处理。

**实现后回写（T008–T010）**：

- `Capture::set_report_only` 的缺省实现是按 `#[async_trait]` 展开后的签名手写的（返回装箱的 future）。直接写带缺省体的 `async fn` 会让 `async_trait` 要求 `Self: Send`，而 `InputCapture` 持有的 `dyn Capture` 不满足。各后端仍在 `#[async_trait] impl` 里照常写 `async fn set_report_only`。
- `InputCapture::set_report_only` 的三种结果：后端返回 `Ok(true)` 才记录模式；`Ok(false)` 视为不支持并清掉记录；后端出错时记警告、返回 `false`、保留原来的记录。
- `release_to_edge` 的落点由 `edge_landing` 计算：先按外接矩形取比例，再用已有的 `DisplayLayout::project_fraction` 贴到那条边的实际轮廓上，所以阶梯形多屏布局里落在缺口处的比例会落到最近的真实屏幕上。后端已经自行释放时只做收尾，不再移动光标（与 `release` 一致）。
- macOS：同一条边两次 `EdgeReport` 至少间隔 150 毫秒（`EDGE_REPORT_MIN_INTERVAL`，光标顶在边上不动时不会刷屏）；用 `try_send` 发出，队列满就丢弃这一条（下一次碰边会再报）；回调返回“保留事件”，由系统把光标留在边内。只报告的边不做锁屏检查、不走文件拖拽的穿越逻辑（带文件换目标由 T013 处理）；某条边正在被抓取时切成只报告，不打断当前这次抓取，从下一次碰边起生效。
- 第 1 轮结束时只有 macOS 实现了 `set_report_only`；dummy（T019）与 Windows（T028、T030）在后面的轮次实现，此前走缺省的“不支持”。第 1 轮的测试 `unsupported_backend_returns_false` 有一半是拿真实 dummy 后端测的，T019 实现后要相应改写。
- macOS 回调里“只报告”分支本身（不开始抓取、队列满丢弃、保留事件）只有编译保证，没有用合成事件驱动回调去测：万一落到普通抓取路径，会真的移动并隐藏正在使用的光标。系统是否真的把光标卡在边内（research U2）留到真机实测。

### 9.2 主控端采集任务（`roamkey/src/capture.rs`）

| 名称 | 说明 |
| --- | --- |
| `CaptureType::ExitReport` | 被控端的"只报告"边界；后端不支持只报告时退化为"抓取后立即放开" |
| `CaptureRequest::SetRoutes(RouteTable)` | 新的路由表（data-model E08） |
| `CaptureRequest::SetPeerSettings(handle, PeerSettings)` | Command→Control 与穿越修饰键，按对端保存，不再只存在本机边界上 |
| `CaptureRequest::PeerRemoved(handle)` | 用户停用或移除一台：它是当前目标就释放 |
| `CaptureRequest::Destroy(handle)` | 语义改为"只拆本机边界，不释放"；拆的是正在抓取的边界时延后到释放之后 |
| `ICaptureEvent::CaptureBegin` | 新增 `normalized_cursor: Option<(f32, f32)>`，供被控端朝主控端那一侧带上比例 |
| `ICaptureEvent::EdgeReport { handle, side, normalized_cursor }` | 被控端的只报告边界被碰到 |
| `ICaptureEvent::Group { handle, msg: ProtoEvent }` | 拨号会话上收到的 `GroupLayout` 或 `GroupControl`，原样转交上层，由后台按 S07 过滤 |
| `Capture::set_routes`、`set_peer_settings`、`peer_removed` | 发上面三个请求的方法（`pub(crate)`，与现有的 `destroy` 同样写法） |

- 给后端用内部边界编号（同一台对端的新旧两个边界可以同时存在，避免 `InputCapture::create` 对重复编号的断言）。
- 非当前目标发来的事件：现有代码（`capture.rs` 的放行名单）只放行 `Hello`、`HostInputStateAck`、`FileReturn`、`FilePreview{return_offer}`、`HandoverLeave`、`HandoverLeaveAck`。本 feature 在名单里加上 `GroupLayout`、`GroupControl`：主控端正在控制 C 时，B 发来的 `LayoutAck`、`TakeoverRequest`、`TakeoverGrantAck`、`DismissAck`、`OwnerTransferAck` 必须送达，否则推送一直重发、接管请求被吞。来自旧目标的 `EdgeExit`、`ExitEdgesAck` 照旧丢弃。
- 采集任务还没收到过 `SetRoutes` 时，一律按 002 的旧行为（不发 `ExitEdges`、不关撞墙推算、`EdgeExit` 按"回主控端"处理）。

### 9.3 被控端回放任务（`roamkey/src/emulation.rs`）

| 名称 | 说明 |
| --- | --- |
| `EmulationEvent::Entered` | 新增 `exits: Option<ExitSpec>`、`grid: bool` |
| `EmulationEvent::ExitEdgesChanged { addr, session, exits }` | 当前归属的 `serial` 收到了新的出口规格 |
| `EmulationEvent::Group { addr, session, fingerprint, msg: ProtoEvent }` | 监听会话上收到的 `GroupLayout`、`GroupControl`，原样转交上层，由后台按 S06 过滤 |
| `EmulationRequest::ReportEdge { addr, session, side, fraction }` | 发 `EdgeExit`；只有当前归属的 `serial` 存在才发；不撤销归属；按 `(serial, 边)` 限速 150 毫秒。方法 `Emulation::report_edge` |
| `EmulationRequest::Release` | 新增 `side: Option<Position>`、`fraction: Option<f32>`：`side` 不为空、会话支持 `CAP_GRID_V1` 且不是带文件返回时，把原来的 `HandoverLeave{RELEASE_ONLY}` 换成 `EdgeExit`，仍立即撤销归属并放进离开重发队列；`side` 为空时照旧发 `HandoverLeave` |
| `Emulation::send_leave_event` | 新增 `side`、`fraction` 两个参数，原样放进 `Release`。第 2a 轮收口时 `service.rs` 的调用处先传 `None`（行为与 002 相同），第 3 轮 T044 传真实值 |

### 9.4 纯函数模块

| 文件 | 主要内容 |
| --- | --- |
| `roamkey/src/route.rs` | `Node`、`RouteTable::from_cells`、`neighbor(from, side, routable)`、`ExitSpec`、`exit_spec(table, target, routable)`、`ExitDecision`（回主控端 / 转到某台 / 忽略及原因）、`decide_exit`、`HopCtx`、`hop_timeout`、`mask_bit`、`reachable_from_host` |
| `roamkey/src/exit_edges.rs` | `plan_barriers(spec) -> Vec<(Side, BarrierKind)>`、`diff_barriers`、`accept_exit_edges`、`fraction_for(side, (nx, ny))`、`EdgeReportLimiter` |
| `roamkey/src/wallpaper.rs` | 各系统取壁纸、受保护目录的判断、来源签名、Linux 设置文本的解析（第 9.6 节） |
| `input-event/src/dummy_desktop.rs` | 虚拟桌面：解析 L07、`apply_motion(layout, cursor, dx, dy) -> (新坐标, 碰到的边与比例)`、进程内的碰边队列 |

**实现后回写（T011、T014）**。两个模块都是 `pub(crate)` 的同步纯函数，本轮没有调用方。

`route.rs`：

- `RouteTable::from_cells(cells)` 只收 `(连接编号, Cell)`；主控端固定在 `(0, 0)`，不传。`rev` 不放在表里，由采集任务自己计数（data-model E08）。同一格或同一编号出现两次时先到先得，后面的丢弃并记警告。另有 `cell_of(编号)`。
- `neighbor(from: Node, side, routable)` 沿直线一格一格走：遇到主控端或可路由的电脑就返回；遇到不可路由的继续往前；遇到空格返回空。
- `reachable_from_host(routable)` **不包含**"与主控端直接相邻的旧版本对端"（它们从主控端自己的边界进入）；界面上的"可达"要由调用方补上这一类。
- `ExitSpec { report_mask, host_side }`，`reports(side)`，与线上格式互转用 `to_wire`、`from_wire`。`exit_spec(table, target, routable)` 返回 `Option<ExitSpec>`：目标不在表里时为空，调用方按"进入的那条边作 `host_side`、掩码为 0"兜底。
- `decide_exit(table, from, side, fraction: Option<f32>, ctx: &ExitContext) -> ExitDecision`。`ExitContext` 里除了 `buttons` 都是按连接编号判断的闭包：`routable`、`cooling`、`supports_file_drag`、`modifier_ok`。`buttons` 是三种状态的 `HeldButtons`（没按、普通按着、主控端发起的文件拖拽），用来落实前提 4。修饰键按"下一台"的连接设置判断（前提 5）。
- `ExitDecision`：`ReturnHost { host_edge, fraction }`（回主控端不看任何前提）、`Retarget { to, entry, fraction }`（比例为空时取 0.5）、`Ignore(原因)`。原因有：来源不在表里、没有邻居、冷却中、按着键、对方不支持文件拖拽、没按修饰键。前提 2 没有单独的原因：`neighbor` 本身就越过不可路由的电脑，表现为"去更远那台"或"没有邻居"。
- `decide_exit` **不检查会话与 `serial`**：H7、H8 要求的"会话、`serial` 与当前一致"和 H10 的"等待确认时忽略"都由调用方在调用前判断。
- `HopCtx::new(prev, prev_session, to, side, fraction, now)`；`hop_timeout(hop, now, failed) -> HopTimeout`，三种结果：继续等、退回上一台（带要冷却的电脑与截止时间、上一台及其会话、重新进入的边与比例、下一段等待的上下文）、放回主控端。超时 600 毫秒，冷却 5 秒。退回时调用方要分配新的 `serial`。
- 方向统一用 `roamkey_ipc::Position`（`Cell::step` 用它，也能做哈希键）；`roamkey_proto::Position` 只在线上格式转换时出现。

`exit_edges.rs`：

- `plan_barriers(spec) -> Vec<(Position, BarrierKind)>`，`BarrierKind` 是 `Return`（朝主控端的回程边界）或 `ReportOnly`。
- `diff_barriers(current, wanted, cursor_here) -> BarrierDiff { destroy, create }`。多出的 `cursor_here` 落实 data-model 3.4：光标还在本机时保留朝主控端的回程边界；保留期间同一侧想要的"只报告"边界不建，光标离开后调用方要再比较一次。
- `accept_exit_edges(stored: Option<(serial, rev)>, serial, rev) -> bool` 只判断新旧（含回绕）。会话双方是否都有 `CAP_GRID_V1` 由 T015 检查；重复的那份照样要回确认。
- `fraction_for(side, (nx, ny)) -> Option<f32>`：夹到 0–1；坐标不是有限值时为空（协议拒收这样的比例）。
- `EdgeReportLimiter`：`new`、`allow(serial, side, now)`、`clear`。每侧只记最近一个 `serial`，换了 `serial` 就不受上一次的限制；间隔 150 毫秒。
- `serial_is_newer` 在这里有一份私有的副本（原来那份在 `emulation.rs` 里也是私有的），T015 合并成一份。

给 T013 的提醒：主控端本机各条边上该不该有边界，也要用 `neighbor(Node::Host, side, 谓词)` 来算，否则"主控端、B、C 排成一排而 B 离线"时主控端那条边上不会有通往 C 的边界，越过离线电脑（托管推导 T2）就落空。这里的谓词用"在线"，不是"可路由"：旧版本的对端只要与主控端直接相邻就可以进入。

### 9.5 组状态（`roamkey/src/group.rs`）的输入与动作

在 002 第 8 节的基础上：

| 新增的输入 | 含义 |
| --- | --- |
| `Request(ArrangeDrop / ArrangeStep / RemoveDevice / IdentifyDevice / TakeOverHost)` | Q09–Q13 |
| `PeerCaps { fingerprint, grid, group }` | 某台电脑完成 Hello 后的能力位（入站、出站都报） |
| `GroupFrame { from: 指纹, via: 拨号或监听, msg }` | 收到的 `GroupLayout`（已拼齐）或 `GroupControl`；接线方先按 S06、S07 过滤 |
| `Wallpaper(Option<Thumb>)` | 本机壁纸色块变化 |

| 新增的动作 | 接线方要做的事 |
| --- | --- |
| `ArrangementChanged(Arrangement)` | 重建路由表交给采集任务；按差异增删主控端本机边界（只给相邻、在线的电脑建，不释放当前控制）；给各成员排上一次推送 |
| `StoreArrangement(...)` | 把排列、`dismissed`、`discover_round`、`declined_rounds`、`handover_to`、`handover_approved` 放进配置。`dismissed` 因 Q15（忽略）变化时同样发出 |
| `SendGroup { to: 指纹, msg }` | 经对应会话发 `GroupControl`；重发由组状态在 `Tick` 里给出 |
| `ShowIdentify { name, secs }` | 发 V08；没有界面时走系统通知 |
| `DeleteClient { handle }` | 删除一条自动连接（移除时）。这条连接就是"允许"的记录（002 的托管推导 T16），删除它同时等于撤销允许：之后这台电脑再出现，要重新允许 |

- 002 修订已有的输入 `Request(AllowDevice / IgnoreDevice)`（Q14、Q15）保留，003 不改它们的判定，只改结果：Q14 之后 `insert` 落位（1.3.1），Q15 之后 `StoreArrangement`。
- `CreateClient` 只为已允许的电脑发出（002 修订的 S02）："已允许"指配置里已有它的自动连接、002 修订的内存集合"已允许"里有它、或在 `handover_approved` 里（S12）。后两种新建的连接 `entered` 为真；接线方照 002 修订以 `entered = true` 调用 `add_managed_connection`。连接出现后把它从"已允许"集合与 `handover_approved` 里去掉（后者变化时发 `StoreArrangement`）。
- `CreateClient` 的 `side` 改为 `cell`；`SetClientSide` 删除，由 `ArrangementChanged` 取代。这两处在第 2a 轮（T026）就改：它们是后台内部的类型，`service.rs` 里逐个列举 `Action` 的两处 match（`action_effects`、`run_group_action`）由 2a 收口（T027）补齐。
- `Advert` 新增 `wallpaper: Option<Thumb>`、`round: Option<u32>`；`AdvertContent` 新增 `round: Option<u32>`。`discovery.rs` 里的字面量构造由 2a 收口先填 `None`，第 2b 轮 T033 填真实值。
- `KnownClient` 新增 `cell: Option<Cell>`：旧手动连接写在自己条目里的格子（data-model E03）。`client.rs` 里的构造由 2a 收口先填 `None`，第 3 轮 T043 填真实值。

### 9.6 只在某个系统上调用、但所有系统都编译的代码

本机只能编译 macOS、交叉检查 Windows，没法编译检查 Linux 专属的代码。所以：

- Linux 上才需要的新逻辑，只要用到的是标准库和跨平台的库，就写成所有系统都会编译的普通函数，用运行时的 `cfg!(target_os = "linux")` 选择是否调用，在 macOS 上做单元测试。例：解析 `gsettings get` 的输出、按 `color-scheme` 选 `picture-uri` 或 `picture-uri-dark`、解析 KDE 的 `plasma-org.kde.plasma.desktop-appletsrc`、识别窗口在 Linux 上改发系统通知。
- 需要系统专属库的（macOS 的 AppKit、Windows 的 Win32）照旧放在模块级 `cfg` 下：macOS 的会被本机编译，Windows 的由交叉检查覆盖。
- Linux 的采集后端（libei、layer-shell、X11）一律不改，走上层通用的"抓取后立即放开"退化路径。

## 10. 界面文字（中文稿与英文稿，键名在实现时确定）

| 位置 | 中文 | 英文 |
| --- | --- | --- |
| 画布提示 | 拖动电脑，摆成和桌面上一样的位置 | Drag the computers to match how they sit on your desk |
| 菜单：左移一格 | 左移一格 | Move Left |
| 菜单：右移一格 | 右移一格 | Move Right |
| 菜单：上移一格 | 上移一格 | Move Up |
| 菜单：下移一格 | 下移一格 | Move Down |
| 菜单：识别 | 识别 | Identify |
| 菜单：移除 | 移除 | Remove |
| 移不动时的提示 | 这边没有可以放的位置 | There's no room on that side |
| 到不了 | 要经过的电脑离线，暂时到不了 | A computer on the way is offline, so this one can't be reached right now |
| 离线标记 | 离线 | Offline |
| 放大后的按钮 | 适合窗口 | Fit to Window |
| 移除确认标题 | 移除“{name}”？ | Remove “{name}”? |
| 移除确认说明（2026-12-21 修订，原为"它会回到首屏。下次点'发现'时可以再加进来。"/"It goes back to its home screen. Click Discover to add it again later."） | 它会回到首屏。下次点“发现”后它会再次出现，点“允许”就能加回来。 | It goes back to its home screen. After you click Discover, it shows up again and you can click Allow to add it back. |
| 被控端：接管按钮 | 改由这台电脑做主控端 | Make This the Host Instead |
| 接管进行中 | 正在接管… | Taking over… |
| 接管失败：没有回应 | 接管失败：主控端没有回应 | Couldn't take over: the host didn't answer |
| 接管失败：被拒绝 | 接管失败：主控端拒绝了 | Couldn't take over: the host declined |
| 不可用：原主控端离线 | 主控端不在线。可以先断开，再设为主控端 | The host is offline. Disconnect first, then make this the host |
| 不可用：原主控端版本旧 | 主控端的漫键版本较旧，不支持接管 | The host runs an older version of RoamKey that can't hand over |
| 不可用：正在移交 | 主控端正在移交给另一台电脑 | The host is handing over to another computer |
| 跟随新主控端的询问 | 原主控端已交给“{name}”。要加入它吗？ | The host has handed over to “{name}”. Join it? |
| 识别窗口 | {name} | {name} |
| 方块的无障碍标签 | {name}，在主控端{position}，{status} | {name}, {position} of the host, {status} |
| 相对位置（无障碍用） | 右侧 / 左侧 / 下方 / 上方 / 右侧 {n} 格、下方 {m} 格 | to the right / to the left / below / above / {n} right and {m} down |

- 删除 002 的这些键：`host-waiting-arrange`、`host-waiting-reason`、`host-move-left`、`host-move-right`、`host-move-top`、`host-move-bottom`、`device-status-waiting-arrangement`。
- **保留** 002 修订新增的全部文字（"发现了新电脑"一栏的标题与后果句、"允许""忽略"、`device-status-waiting-approval`、发现结果的 `home-found-awaiting`、`home-found-some-awaiting`、被控端的 `controlled-approve-hint` 等，以 002 contracts 第 7 节修订表与实际代码为准）。删除上面那批键时逐个核对，不要连带删掉它们。
- 主控端标记沿用 002 的 `host-badge`（主控端 / Host）。
- 包住计算机名的引号沿用 002 的写法（中文弯引号）。
