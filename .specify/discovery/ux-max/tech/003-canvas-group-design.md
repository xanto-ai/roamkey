# 003 排列、编组、壁纸、识别与画布：技术设计（设计子代理原文）

> 来源：2026-12-21 由一位只读的设计子代理（Opus）产出，主 Agent 未改动正文。不含多台串联穿越，那部分见同目录的 `003-multihop-design.md`。
> 行号是当时读到的代码位置（提交 `929b2d5` 之上，002 第 1、2 轮进行中），会随代码变化。
> 标注：**[证实]** 读代码证实；**[推断]** 推断或未验证；**[按文档假定]** 当时 002 还没写出来的部分。
> 文末"未确认事项"都没有在真机上验证过；采纳情况以 `specs/003-screen-arrangement/research.md` 为准。

## 结论摘要

1. **排列模型**：新建纯函数模块 `roamkey-ipc/src/arrangement.rs`，界面预览和后台共用一份。键用证书指纹，主控端固定在 `(0,0)`，每次改动后整体平移归一。002 的"四侧 + 等待排列"模型整套换成"格子"：`side`、`next_free_side`、`move_to_side`、`WaitingArrangement`、`MoveDevice` 都改或删。原型里的算法有 6 处含糊，下文逐条定了规则。最重要的一处：落单的一组怎么补位，改成"被拖的那块所在的那一片不动，其余各片贴过来"，否则虚线框会和最终落点不一致。
2. **持久化**：`config.toml` 顶层新增 `[arrangement]`（`epoch`、`seq`、`[[arrangement.cell]]`），另加 `dismissed`、`declined_rounds`、`handover_to`。没有指纹的旧手动连接，位置写在它自己的 `[[clients]]` 条目里（`cell = [x, y]`），因为连接编号重启后不稳定。全部沿用"取缺省值就不写出"的惯例。
3. **排列属于整组**：主控端用一个新的变长 DTLS 帧 `GroupLayout`（事件 35，分片，有确认）推给每个被控端；被控端只接受来自 `owner` 那条会话的帧。另一个变长帧 `GroupControl`（事件 36）承载识别、接管、移交、移除和各种确认。新增能力位 `CAP_GROUP_V1 = 1<<5`。
4. **换主控端**：B 请求，A 授予，B 确认后 A 再把各成员移交给 B，A 自己降为 B 的成员。只有原主控端在线时才能接管，因此**不需要任期号**；`epoch` 只用来给排列版本排先后。当时离线的成员回来后，按"名单加原主控端自己的广播"规则自动跟随。
5. **壁纸**：你的"8×5 平均色网格放进 TXT"方案**基本成立**，但有 4 处要改：
   - 改用 base64url（160 字符），不用十六进制，给整包省空间；
   - TXT 总体积可能超过 1500 字节而被分片，要给 `name` 和 `if_` 项设上限；
   - mdns-sd 只发两次宣告，之后最长 1 小时不再查询，所以壁纸变化后要再补宣告两次；
   - macOS 读壁纸文件可能触发"访问桌面/文稿文件夹"的授权弹窗，要按路径回避。
   取图由**后台进程**做，macOS 那一步必须在后台主线程上调用。
6. **识别**：界面进程在窗口隐藏后仍在，就由它显示。macOS 用原生不抢焦点的面板，Windows 用原生置顶、点击穿透、不激活的分层窗口，Linux 降级为系统通知。GTK4 没有置顶接口。
7. **画布**：自定义 `gtk::Widget` 子类，方块作为子控件、由画布自己定位。拖动用画布上的 `GestureDrag`，虚线框用 `append_cairo` 画，动画用 `adw::TimedAnimation`。可以用 `ui_snapshot` 出静态图验收。

**最大的三个风险**

- R1：mDNS 宣告丢包或被分片后，壁纸、甚至整条广播都可能长时间收不到（mdns-sd 不会主动重宣告）。
- R2：接管与移交是多方状态变化。A 在中途崩溃、或成员当时离线时，可能出现两个主控端或成员悬空；这部分只能靠 3 份隔离实例加状态机单元测试覆盖。
- R3：002 正在写的 `group.rs`、`service.rs`、`device_tile.rs`、主窗口都要在 003 里重改，与多跳的 P1、P6、P7、P8 争用同样几个文件，排队不当会大面积冲突。

---

## 1. 排列模型与算法

### 1.1 结论

**放在哪里**：`roamkey-ipc/src/arrangement.rs`（新文件）。`roamkey-ipc` 被界面和后台共同依赖，界面可以本地算预览，后台按同一份代码算权威结果。

**类型（建议）**

- `pub struct Cell { pub x: i32, pub y: i32 }`，可序列化、可比较。
- `pub struct Arrangement { cells: BTreeMap<String, Cell> }`，键是规范化指纹，或者旧手动连接的 `legacy:<n>`（只在本机、本次运行内有效）。主控端自己也在其中。
- `pub enum DropKind { Stay, Move, Swap(String) }`。

**函数签名**（全部是纯函数，不碰时钟和 IO）

| 函数 | 作用 |
|---|---|
| `normalize(&mut self, host: &str)` | 整体平移，使主控端位于 (0,0) |
| `is_valid(&self, host) -> bool` | 检查下面的不变量 |
| `auto_place(&self) -> Cell` | 新电脑的落点（4.2 规则） |
| `drop_candidates(&self, mover) -> Vec<Cell>` | 拖动时可以落下的格子 |
| `pick_target(&self, mover, center: (f64, f64)) -> Cell` | `center` 以"格"为单位：横向除以（格宽+间距），纵向除以（格高+间距） |
| `apply_drop(&self, host, mover, target) -> (Arrangement, DropKind)` | 含交换、补位与归一 |
| `apply_step(&self, host, mover, dir: Position) -> Option<Arrangement>` | 方向键和菜单移动 |
| `insert(&self, key) -> Arrangement`、`remove(&self, host, key) -> Arrangement` | 加入与移除 |
| `heal(&mut self, anchor: &str)` | 把落单的各片贴回 |
| `seams(&self) -> Vec<(String, String, Position)>` | 画蓝色接缝用 |
| `neighbor(&self, key, side) -> Option<&str>` | 相邻查询 |

**不变量**（每个公开函数返回前都用 `debug_assert!(is_valid)` 检查）

- I1：没有两个键占同一格。
- I2：所有格子按上下左右四连通。离线电脑照样计入，因为位置要保留。
- I3：主控端在其中，且位于 (0,0)。
- I4：除 `insert` 和 `remove` 外，键的集合不变。
- I5：交换和原地放下不改变被占格子的集合，所以连通性天然保持。

### 1.2 原型算法的精确规则（读 `prototype.html` 第 162–344 行得出）

**自动落位 `auto_place`**

- 原型 `nextFreeCell` 的做法：曼哈顿半径 r 从 1 起递增；同一半径内，坐标轴上的格子按右、左、下、上的顺序在前，其余格子在后；候选必须空着且紧挨任意已有格子。
- **含糊 1**：原型的原点是 (0,0)，不是主控端当前所在的格子。主控端被拖走以后，"离主控端最近"就算错了。
  **规则**：每次改动后都 `normalize`，主控端永远在原点。
- **含糊 2**：原型只搜到 `r < 8`，找不到时返回 `undefined`。
  **规则**：半径不设上限。已有 n 台时，`r ≤ n` 之内必有可用的格子，可以证明一定终止。
- **含糊 3**：不在坐标轴上的格子，原型的先后靠枚举顺序（x 从小到大，再 y 从小到大），等于"左上优先"，与"右→左→下→上"的精神相反。
  **规则**：排序键为 `(r, 是否不在轴上, 轴上：右0 左1 下2 上3；非轴上：|y| 小者优先, x>0 优先, y>0 优先)`。例如 r=2 的四个斜角依次是 (1,1)、(1,-1)、(-1,1)、(-1,-1)。
- 几台同时加入时，按 002 的出现顺序逐台调用，结果确定。

**拖动落点 `pick_target`**

- 候选包括三类：被拖方块原来的格子；其他方块占着的格子（落上去就交换）；与其他方块相邻的空格（相邻关系不把被拖方块自己算在内）。
- 距离用"格"作单位的欧氏距离，取被拖方块的**中心**而不是指针位置（与原型一致），横纵两向每格权重相同。
- **含糊 4**：距离相等时原型依赖 Map 的插入顺序。
  **规则**：原格子优先，其次是有方块的格子（交换），再按 `(y, x)` 从小到大。
- "远处空白自动吸附"就是取最近的候选，不需要单独的分支。

**交换**：目标格有方块时两者互换。不需要补位（I5）。

**补位 `heal`**（原型 `healIslands`）

- 原型的做法：以主控端所在的那一片为主体，每次取一片落单的，平移到第一个不重叠、且紧挨主体的位置。平移量按曼哈顿长度 r 从小到大试，同一 r 内 `dx` 从 -r 到 r、`dy` 先正后负。最多 20 轮，r 小于 30。
- **含糊 5（实质问题）**：固定主控端那一片时，如果被拖方块落在一块"已经被切出去的"电脑旁边，被拖方块会跟着那一片一起被移走，最终落点和虚线框不一致，违反 FR-010。
  例：主控端 H 在 (0,0)，B 在 (1,0)，C 在 (2,0)。把 B 拖到 C 下方 (2,1) 后，{C, B} 这一片会被整体左移，B 最后落在 (1,1)。
  **规则**：锚点就是被拖方块所在的那一片，它不动，其余各片向它贴。两片时这和原型结果只差整体平移，归一后完全相同（上例都得到 H(0,0)、C(1,0)、B(1,1)），但虚线框相对周围方块的位置是准确的。没有被拖方块时（移除、离线），锚点是主控端那一片。
- **含糊 6**：几片的处理顺序依赖插入顺序。
  **规则**：先处理大的，同样大时按片内最小的键排；平移量的试探顺序沿用原型。
- 终止性：每贴回一片，片数减一。平移长度的上限取"全体外接矩形半周长 + 片的宽高"，必然能找到。轮数不设 20 的上限。
- "一排三台抽走中间、右边那台左移补位"：锚点是 B 落下后所在的那一片（含主控端），C 以 dx=-1 先试到，结果与原型自测一致。

**界面预览**：指针每跨进一个新的候选格时，界面调用一次 `apply_drop`。虚线框画在结果里被拖方块的位置，其余方块用动画移到结果位置。16 台的计算量可以忽略。

**方向键与菜单（US7）**：目标格是当前格加一步。

- 目标格有方块：交换。
- 目标格是候选：等同 `apply_drop`。
- 都不是：返回 `None`，界面提示"这边没有可以放的位置"。
- 002 菜单里的"移到左侧"（相对主控端）在 003 里改成"左移一格"。

**离线**：离线电脑计入连通性和占位，可以被拖（边界情形已覆盖），但路由不会经过它（见 1.4）。

### 1.3 与 002 模型的衔接：要改的类型 [证实]

| 位置 | 现状 | 003 改为 |
|---|---|---|
| `roamkey-ipc/src/group.rs:110-123` 的 `DeviceTile.side: Option<Position>` | 四侧之一 | `cell: Option<Cell>`，加 `wallpaper: Option<Thumb>`；`None` 只用于还没加入的待命电脑 |
| `group.rs:103-104` 的 `DeviceStatus::WaitingArrangement` | 四侧满了以后的状态 | 删除（US3 场景 5） |
| `group.rs:126-176` 的 `SIDE_ORDER`、`next_free_side`、`move_to_side` | 四侧规则 | 删除，由 `arrangement.rs` 取代 |
| `roamkey/src/group.rs:128` 的 `KnownClient.side: Position` | 读的是配置里的 `pos` | 改为 `cell`。`pos` 由 service 推导：与主控端相邻时取那一侧，否则保留旧值、不建边界（见多跳 3.4） |
| `roamkey/src/group.rs:211-218、234-237`：`Action::CreateClient{side}`、`SetClientSide` | 四侧 | 改为 `CreateClient{cell}`、`ArrangementChanged(Arrangement)` |
| `roamkey/src/group.rs:280-283` 的 `Pending.side`；`884-907` 的落位分支 | `next_free_side` | `Pending.cell`；落位优先用排列里已有的格子（回来的电脑），没有再 `auto_place` |
| `roamkey/src/group.rs:677-707` 的 `move_device` | `move_to_side` | `arrange_drop`、`arrange_step`、`remove_device` |
| `roamkey/src/group.rs:1131-1138` | 没有空位时显示等待排列 | 删除这一分支 |

`GroupState` 新增字段：`arrangement`、`dismissed: BTreeSet<String>`（持久化，替代只在内存里的 `user_removed`）、`discover_round: u32`、`handover`（见第 2 节）。

### 1.4 键、存储与离线

**键**：规范化指纹（`normalize_fingerprint`，`roamkey-ipc/src/group.rs:187`）。

没有指纹的旧手动连接：

- 连接编号来自 `Slab::insert`（`roamkey/src/client.rs:87-88`），重启后不稳定 [证实]，所以不能当持久的键。
- 规则：它的格子存在自己的 `[[clients]]` 条目里（新键 `cell = [x, y]`），运行时在排列里的键是 `legacy:<handle>`。
- 被认领、补上指纹之后（002 的 `ClaimClient`），格子迁进 `[arrangement]`，同时删掉 `cell`。
- 这类条目不推给成员，换主控端后不会出现在新主控端上，因为新主控端没有被它授权。

**`config.toml`**

- 惯例 [证实]：`ConfigToml` 的字段都是 `Option`（`config.rs:182-216`）；用 `toml_edit::ser` 写出时 `None` 不出现（`config.rs:973-977`）；没有 `deny_unknown_fields`（grep 没有结果），旧版会忽略新键。
- 新增的键：

```toml
dismissed = ["<fp>", ...]            # 空时不写
handover_to = "<fp>"                 # 只在移交进行中存在
[declined_rounds]                    # 被移除的成员一侧：主控端指纹 = 当时的 r 值
[arrangement]                        # 主控端和被控端都写；没有排列时整表不写
epoch = 3
seq = 41
[[arrangement.cell]]
fp = "<fp>"
x = 1
y = 0
name = "sample-mini"                 # 最后一次见到的名称，离线时显示用
os = "macos"
```

- 迁移：没有 `[arrangement]` 时由旧配置生成。主控端在 (0,0)，各连接按 `position` 放到对应一侧的格子。
  旧版允许两条连接同在一侧，第二条起改用 `auto_place`。这一点是 [推断]：`position` 没有唯一性校验，我没读到有校验的代码。

**离线与移除（FR-021、FR-023）**

- 离线：格子保留，方块显示离线。路由表照样收这个格子，能否经过由多跳设计的 `routable` 回调实时判断（多跳设计第 7 节）。
- 移除时主控端做的事：从排列删掉它，以主控端为锚补位；`dismissed` 加入它的指纹；停用并删除它的托管连接；向它发 `GroupControl::Dismiss{round}`。
- 被控端收到后：回到首屏；移除对主控端的授权；清空 `owner`；在 `declined_rounds` 里记下 `{主控端指纹: round}`。
- 为什么需要 round：只要 `owner` 为空、附近只有一台主控端，002 的规则就会立刻自动再加入（`roles.rs:102` 的 `decide_join`，"属于谁都不属于、只看到一台"的分支）[证实]。所以主控端在 TXT 里新增 `r=<发现轮次>`，每点一次"发现"加一，同时清空 `dismissed`。被控端看到 `r` 变了，才把这台主控端重新算作候选。这样正好满足"下次点'发现'之前不自动加回"。

### 1.5 从排列变化到穿越生效（FR-015、SC-002）

1. 界面松手，发 `ArrangeDrop{key, cell}`（JSON 走 IPC）。
2. 后台 `GroupState` 调 `apply_drop`，`seq` 加一。
3. 输出的动作依次是 `ArrangementChanged`、`SaveConfig`、`Notify(Devices)`。
4. service 收到 `ArrangementChanged` 后做三件事：
   - 构造 `RouteTable::from_cells((0,0), [(handle, cell)…], rev = seq)`，只收有连接编号的格子，发 `CaptureRequest::SetRoutes`（多跳 P6）；
   - 按多跳 3.4 的差异只增删主控端本机的边界（相邻、在线的电脑），不释放当前的抓取；
   - 给各成员排上一次 `GroupLayout` 推送。
- 写配置在阻塞线程池里做（`config.rs:986-1007` [证实]），不挡事件循环。整条链路是同一进程里的 IPC 加几次通道转发，预计几十毫秒，远小于 1 秒 [推断]。
- 界面只认事件，不认本地预览：以后台回来的 `Devices` 为准，避免和同时加入的新电脑抢写。

**需要的单元测试（`arrangement.rs`）**

1. 前 4 台依次落在右、左、下、上；第 5–8 台落在 (1,1)、(1,-1)、(-1,1)、(-1,-1)。
2. 主控端被拖到别处后，新电脑仍然按离主控端的距离落位（验证归一）。
3. 30 台、100 台连续加入，`is_valid` 始终为真，且不会因半径上限找不到位置。
4. 拖到别的方块上就交换；交换后连通性不变，不触发补位。
5. 拖到相邻的空格就落进去；拖到远处空白就吸附到最近的候选。
6. 距离相等时的先后：原格子、交换、`(y, x)`。
7. 一排三台抽走中间（原型自测的场景）结果一致。
8. "拖到被切出去的那台旁边"时，被拖方块相对邻居的位置与虚线框一致（含糊 5 的回归测试）。
9. 一次拖动切出三片时，补位顺序确定，结果唯一。
10. 移除后以主控端为锚补位；移除主控端返回错误。
11. 方向键在有方块时交换、在候选格移动、两者都不是时返回 `None`。
12. 原地放下等于什么都不变。
13. 旧配置迁移：两条连接同在左侧时，第二条改为自动落位。
14. 随机拖动 1 万次的性质测试：I1–I5 始终成立。可以用固定种子的手写线性同余发生器，不新增依赖。
15. 序列化往返；归一前后的相邻关系相同。

---

## 2. 排列属于整组；换主控端

### 2.1 现有变长通道 [证实]

- 定长事件最长 26 字节（`roamkey-proto/src/lib.rs:17`）。
- 已有的变长帧：
  - `Clipboard` 系列，上限 4 KiB（`lib.rs:23`）；
  - `DisplayLayout`，小于 1200 字节（`lib.rs:25-35`）；
  - `FilePreview`，小于 1200 字节（`lib.rs:1061`）。
- 三者都是一条 DTLS 数据报，单独编解码：
  - 拨号一侧：发送在 `connect.rs:447-466`，接收缓冲区就是 4 KiB（`connect.rs:1084`），解码分派在 `connect.rs:1190-1197`；
  - 监听一侧：发送在 `listen.rs:319-321`，解码在 `listen.rs:933-940`。
- 不认识的帧跳过、不断开（`connect.rs:1090-1099`）。
- 被控端一侧的事件带地址和会话，指纹在 `ListenEvent::Accept` 里（`listen.rs:84-102`）。
- 另一条通道是 TLS-TCP 文件通道（`file_transfer/tls.rs:1-8`）。它可靠，但要另外建连；排列不大，用不上。

### 2.2 结论：两个变长帧加一个能力位

**`GroupLayout`（35，主控端到被控端）**

- 格式：`[35][ver=1][epoch u32][seq u32][part u16][parts u16][host_fp 32B][count u8]`，后跟若干条 `[fp 32B][x i16][y i16][os u8][name_len u8][name ≤48B]`。
- 每片不超过 1100 字节，最坏约 12 条一片。片数用 u16，不构成实际的数量上限。

**`GroupControl`（36，双向）**

- 格式：`[36][ver=1][op u8][id u64][payload]`。
- 各 op：

| op | 名称 | 方向 | 内容 |
|---|---|---|---|
| 1 | `Identify` | 主控端 → 被控端 | `secs u8` |
| 2 | `LayoutAck` | 被控端 → 主控端 | `epoch`、`seq` |
| 3 | `TakeoverRequest` | 被控端 → 主控端 | 无 |
| 4 | `TakeoverGrant` | 主控端 → 被控端 | `epoch u32` |
| 5 | `TakeoverGrantAck` | 被控端 → 主控端 | 无 |
| 6 | `TakeoverDeny` | 主控端 → 被控端 | `reason u8` |
| 7 | `OwnerTransfer` | 主控端 → 被控端 | `new_fp 32B`、`name` |
| 8 | `OwnerTransferAck` | 被控端 → 主控端 | 无 |
| 9 | `Dismiss` | 主控端 → 被控端 | `round u32` |
| 10 | `DismissAck` | 被控端 → 主控端 | 无 |

- 指纹有 32 字节，放不进定长事件，所以这些操作统一走变长帧。识别本来可以用定长事件，为了少一套编解码也放在这里。

**能力位与兼容**

- `CAP_GROUP_V1 = 1<<5`，排在多跳的 `CAP_GRID_V1 = 1<<4` 之后。
- 协议标识不变，旧对端会跳过这两个新帧。
- 对方 Hello 里没有这个能力位时：主控端不推排列；对应方块不提供"识别"；对方也不能被接管或主动接管。

**只接受谁发来的**

- 主控端发往成员的帧：只认监听会话里证书指纹等于本机 `owner` 的那一条，用 `Accept` 事件建立"地址/会话到指纹"的映射。
- 成员发往主控端的帧：只认拨号会话，对方指纹已核对过（002 S03），并且在排列里。

**何时推送、怎样重发**

- 时机：排列变了；或者某个成员的 Hello 刚完成。
- 每 500 ms 重发全部分片，直到收到 `seq` 相同的 `LayoutAck`；会话断开就停，重连后再推。
- 成员只接受比已有版本新的 `(epoch, seq)`，按字典序比较；收齐所有分片才写入 `[arrangement]`。重复的照样回确认。

**转发路径（数据通路不绕行）**

- 成员一侧：监听事件由回放任务处理，在 `emulation.rs` 加一个分支，转发成新的 `EmulationEvent::Group{addr, session, msg}`（枚举在 `emulation.rs:249`）。
- 主控端一侧：拨号收到的事件在 `capture.rs` 的循环里处理，加一个分支转发成 `ICaptureEvent::Group{handle, msg}`。
- 两处都只是转发，判断都在 service 里。

### 2.3 换主控端流程

**前提**：B 的角色是成员；`owner` A 当前有入站会话；A 的 Hello 带 `CAP_GROUP_V1`。不满足时按钮置灰并给出原因。**A 离线时不能接管**，提示"原主控端不在线；可以先断开，再设为主控端"，也就是走 002 已有的路径，其他成员会各自询问。

1. B 发 `TakeoverRequest`（重发，3 秒内没有回应就算失败）。
2. A 检查：自己是主控端；B 是在线的托管成员；当前没有别的移交在进行。不满足就回 `TakeoverDeny`。满足时：
   - 先写下 `handover_to = B` 并保存；
   - `epoch` 加一；
   - 发 `TakeoverGrant{epoch}`，最多等 5 秒的 `TakeoverGrantAck`；超时就撤销 `handover_to`，B 显示"接管失败"。
3. B 收到授权后依次：
   - 把排列以自己为原点重新归一，`epoch` 设为授权里的值，`seq` 归零，写盘；
   - 角色改为主控端，`owner` 清空，从授权名单里移除 A；
   - 回 `GrantAck`；
   - 广播 `role=host`。
4. A 收到 `GrantAck` 后：
   - 给其余每个在线成员发 `OwnerTransfer{B 的指纹, 名称}`，重发 5 秒；
   - 然后自己改为成员：`owner = B`，授权 B，停用全部托管连接（沿用 002 退出主控端的做法，保留配置）；
   - 清除 `handover_to`。
5. 成员 C 收到 `OwnerTransfer`：
   - 发送方是自己的 `owner`、B 在自己保存的排列名单里、自己没有处于 `suspended`：授权 B，`owner = B`，移除 A 的授权，回确认，广播 `owner=B`；
   - 开了 `require_join_confirm`：改为显示"原主控端已交给 B，是否加入"，也就是 `JoinPrompt::Confirm`。
6. B 的 `GroupState` 看到 A、C 的广播 `owner == 自己`，按排列里已有的格子建立连接（002 的 S02 原样适用），用 `GroupLayout` 推送新版本。A 的窗口显示"已连接到主控端 B"（US5 场景 3）。

**当时离线的成员 D**：D 回来时仍然 `owner = A`。新增跟随规则，写在 `roles.rs`：

- 条件全部满足才自动改为加入 H：A 在广播、角色不是主控端、广播里的 `owner = H`；H 正以主控端身份广播；H 在 D 保存的名单里；D 没有 `suspended`。开了确认就先询问。
- 不满足时退回 002 的规则：A 不再是主控端时 D 回首屏，并询问是否加入 B（`group.rs:809-821` 的 stepped_down 分支，加上 `roles.rs:201` 的陌生主控端规则）[证实]。
- 安全性 [推断]：mDNS 广播可以伪造，但授权一个指纹只放行真正持有那份私钥的一方。最坏的情况是 D 被诱导改认组内的另一台真实电脑，不会把控制权交给组外。

**002 信任规则的扩展**

- 002 的规则是"已加入 A 后，别的主控端出现必须在本机同意"。由 A 本人通过加密会话授予，或者依据 A 自己的广播加上 A 推送过的名单，属于"原主控端代为同意"。
- 这是托管推导，要写进 003 spec 的"托管推导"一节。US5 场景 1 要求 C 上什么都不用点，本身就需要这条扩展。

**`suspended` 的成员**：A 和它没有会话，收不到移交；它的 `owner` 仍是 A；A 不再是主控端，所以不会出现"重新连接"的提示。保持 002 现有的行为。

**两台都自称主控端**：只能通过 002 的路径出现，比如用户先断开再设为主控端，或者两台各自点了"设为主控端"。仍按 002 处理，各成员询问。

**A 在第 2 到第 4 步之间崩溃**：重启时看到 `handover_to = B`，并且 B 正以主控端身份广播，就继续执行第 4 步；B 不在广播就清除 `handover_to`，保持主控端。所以不需要任期号。

---

## 3. 壁纸

### 3.1 对"8×5 平均色网格放进 TXT 的 `wp` 键"的核对

| 检查项 | 结论 | 依据 |
|---|---|---|
| 单条 TXT 不超过 255 字节 | 成立。base64url 无填充，`wp=` 加 160 字符共 163 字节；十六进制要 243 字节，也合法但更占空间 | mdns-sd 在构造时就拒绝超过 255 字节的项（`service_info.rs:203-211`）[证实] |
| 整个 TXT 和整包大小 | **有风险** | 包的硬上限是 8972 字节（`dns_parser.rs:290`、`1497`）[证实]。现在每个可路由地址都写一条 `if_<ip>`，包括全局 IPv6 地址（`discovery.rs:264-287`，`network.rs:107-125`）[证实]；macOS 上每块网卡可能有多个临时 IPv6 地址 [推断]。按 002 字段估算：一般约 520 字节，加 `wp` 约 690 字节，整包约 1 KB；`name` 255 字节加 10 个 IPv6 地址时 TXT 约 1300 字节，整包超过 1500 字节，会在 IP 层分片。Wi-Fi 上分片的组播常被丢弃，丢的是整条广播，不只是壁纸 [推断] |
| 更新 TXT 的做法 | 直接再调一次 `register` 即可，不必先注销（`service_daemon.rs:422-423`）[证实]。现在的代码是先注销再注册（`discovery.rs:250-251`）[证实]，002 R04 已计划修掉 [按文档假定] | |
| 对端能否收到更新事件 | 能。新内容的 TXT 作为新记录插入缓存，标为已更新（`dns_cache.rs:309-326`）；PTR、SRV、TXT 有变化就重新解析并再发 `ServiceResolved`（`service_daemon.rs:2812-2826`、`2953` 起）[证实] | 002 的发现模块要把重复的 `ServiceResolved` 当作更新处理 [按文档假定] |
| 丢包后多久恢复 | **有风险**。注册时只发两次主动宣告，间隔 1 秒（`service_daemon.rs:2022-2031`）；浏览查询的间隔按 2 倍退避，最长 1 小时（`3427-3431`）；TXT 的生存期是 4500 秒（`service_info.rs:24`）[证实]。两次宣告都丢了，主控端最长 1 小时看不到新壁纸 | |
| 隐私（SC-006） | 成立。40 个平均色块里没有可辨认的文字或人脸。但 TXT 是明文发给整个局域网的，访客也能看到这 40 个色块；FR-007 只要求低清晰度，可以接受，需要写进文档 | |

**改进后的方案（采纳）**

- `wp=1<base64url(120 字节)>`：第一个字符是格式版本；120 字节是 8×5 个 sRGB 像素，行优先。
- 发布前估算 TXT 总长：
  - `name` 在 TXT 里截到 63 字节；
  - `if_` 只为 IPv4 和每块网卡的第一个 IPv6 地址写；
  - 估算仍超过 900 字节就不写 `wp`，主控端改用渐变色，并记一条日志。
- 后台每 20 秒检查一次壁纸来源（路径加修改时间，没变就不解码）。变化后重新注册，20 秒和 40 秒后各再注册一次，相当于 6 次宣告。从换壁纸到主控端更新最慢约 21 秒，满足 FR-006 的 1 分钟 [推断]。
- 不需要新通道，加入之前就能显示，这两点理由成立。没有采用早先调研提的 `REQ_WALLPAPER` 文件通道拉取：它要求先加入、要建 TCP 连接，对 120 字节来说太重。

### 3.2 各系统怎样取壁纸

**由谁做**：后台进程。理由：要发布到 TXT 的是后台；界面关了也要更新；Linux 有只跑后台的 systemd 用户服务（`service/roamkey.service`）[证实]。

后台的入口是 `new_current_thread` 加 `block_on`，跑在进程主线程上（`main.rs:174-180`、`381`）[证实]，所以 macOS 那一步可以在本地任务里拿到 `MainThreadMarker`。

**macOS**

- 做法：`NSScreen::screens(mtm)` 的第一块，也就是有菜单栏的那块；用 `NSWorkspace::sharedWorkspace().desktopImageURLForScreen(&screen)` 取到地址；在阻塞线程池里用 `NSBitmapImageRep` 读出（JPEG、PNG、HEIC 都走 ImageIO），用 core-graphics 画到 64×40 的位图，再按 8×8 的块取平均得到 8×5。
- 依赖：
  - `NSScreen` 标记为只能在主线程用（`objc2-app-kit-0.3.2/src/generated/NSScreen.rs:20、33`）；`desktopImageURLForScreen` 要求打开 `NSScreen` 特性（`NSWorkspace.rs:524-527`）[证实]。
  - `input-capture` 已经用了 objc2-app-kit 0.3 的 `NSWorkspace`、`NSImage`、`NSBitmapImageRep`（`input-capture/Cargo.toml`）[证实]。`roamkey/Cargo.toml` 的 macOS 部分要新增直接依赖 `objc2 0.6`、`objc2-foundation 0.3`、`objc2-app-kit 0.3`，特性加 `NSScreen`。这几个包锁文件里已有，许可证是 MIT；core-graphics 0.25 本来就是依赖 [证实]。
- 风险：壁纸放在"桌面""文稿""下载"或 iCloud 文件夹里时，读文件会弹出系统授权对话框 [推断]。规则：在这些目录下就不读，直接用渐变色。
- 动态壁纸（多帧 HEIC）只取主图 [推断]。视频或航拍壁纸（macOS 14 起）返回的地址不确定，可能为空，为空就用渐变色 [推断，未验证]。
- 主线程上那次调用在没有创建 `NSApplication` 的进程里能否正常工作：[推断] 可以，后台已经在用 CGEvent 和 CGDisplay。不行就退回界面进程去取，再通过 IPC 交给后台。
- 多显示器：只取主屏。

**Windows**

- 做法：`SystemParametersInfoW(SPI_GETDESKWALLPAPER)` 取路径；先读 `%APPDATA%\Microsoft\Windows\Themes\TranscodedWallpaper`，它是系统转码后的 JPEG，能覆盖"聚焦"和幻灯片 [推断]。路径为空（纯色桌面）就用渐变色。
- 依赖：`roamkey/Cargo.toml` 的 windows 0.61 特性里要加 `Win32_UI_WindowsAndMessaging`（现在只有 Foundation、Security、Storage、Console [证实]；界面包已经开了这个特性，不会引入新包）。
- 解码：`image 0.25`，`default-features = false`，开 `jpeg`、`png`、`bmp`。锁文件里已有 0.25.10，经 arboard 引入 [证实，`cargo tree -i image`]；许可证 MIT/Apache-2.0。jpeg 用的 zune-jpeg 是 MIT/Apache/Zlib 三选一，已在依赖树里（经 tiff），能通过 `deny.toml:104-112` 的许可证白名单 [证实]。
- 后台是界面的子进程，在同一个用户会话里（`main.rs:183-187`）[证实]，可以读当前用户的设置。

**Linux**

- GNOME：`gsettings get org.gnome.desktop.background picture-uri`；深色模式下读 `picture-uri-dark`，由 `org.gnome.desktop.interface color-scheme` 决定。
- KDE：解析 `~/.config/plasma-org.kde.plasma.desktop-appletsrc` 里 `[Wallpaper][org.kde.image][General]` 下的 `Image=`。
- 用 `image` 解码，加开 `webp` 特性；`.xml` 幻灯片和 SVG 用渐变色。
- 命令放进阻塞线程池（宪章原则五）。

**取不到时的专属渐变色**

- 放在 `roamkey-ipc/src/thumb.rs`，界面和后台共用：对规范化指纹做 FNV-1a 64 位哈希 `h`；`hue1 = h % 360`；`hue2 = (hue1 + 30 + (h >> 16) % 60) % 360`；HSL 取 s=0.55、l=0.42；方向 135°。
- 002 的方块"按指纹得出的颜色"应当调用同一个函数，否则 002 和 003 的颜色会对不上。这需要改 002 将要写的 `device_tile.rs` [按文档假定]。

### 3.3 界面怎样画（GTK 0.9，v4_6）

- `append_scaled_texture` 要 v4_10，不能用；`append_texture`、`push_blur`、`append_cairo`、`append_linear_gradient`、`append_layout` 都可以用（`gtk4-0.9.7/src/auto/snapshot.rs:41、120、131、259-262、293、355`）[证实]。
- 每块只做一次：8×5 先用双三次插值放大到 64×40，再做 3 遍半径 3 的盒式模糊，生成 `gdk::MemoryTexture`（格式 `R8g8b8`）缓存起来。之后每帧只做 `push_rounded_clip` 加 `append_texture`，由渲染器线性拉伸到方块大小。不在每帧用 `push_blur`，保证 16 块时拖动也跟手（SC-003）[推断]。
- 文字可读（FR-004）：
  - 取 8×5 里文字所在区域（下面两行）的最大线性亮度 `Lmax`，蒙层不透明度 `a = clamp(1 − 0.18/Lmax, 0.25, 0.85)`，保证白字对比度至少 4.5:1，再叠一条底部渐变；
  - 标签加 CSS `text-shadow`；
  - 计算放在 `thumb.rs`，并做单元测试：纯白壁纸时 `a` 不小于 0.82。

---

## 4. 识别（FR-025）

**消息**：主控端发 `GroupControl::Identify{secs = 4}`。被控端后台收到后发新的界面事件 `V08 Identify{name, secs}`。没有界面连着（只跑后台）时调用 `notify::notify`；这个函数目前只有 macOS 真正弹通知，其他系统只记日志（`notify.rs:8-22`）[证实]。

**进程关系** [证实]

- 界面是父进程，后台是子进程，由界面拉起并守护（`main.rs:183-187`、`217` 起）。
- 关窗只是隐藏，进程常驻；Windows 上前提是托盘图标创建成功（`gtk-frontend-map.md` 第 4 节，`lib.rs` 约 438 行）。

**GTK4 能不能做置顶无边框窗口**：不能。gtk4-rs 里没有 `keep_above`（grep `gtk4-0.9.7/src` 没有结果）[证实]。另外 GTK 的 `present` 会激活应用，抢走用户当前窗口的焦点，违反"不影响正在进行的操作"[推断]。

**推荐做法**

- macOS：在界面进程的主线程用 objc2-app-kit 建 `NSPanel`：
  - 样式：无边框，不激活应用的面板；
  - 层级：`NSStatusWindowLevel`；
  - 不接收鼠标事件；
  - 出现在所有桌面空间，也覆盖全屏应用；
  - 调用 `orderFrontRegardless`，不成为主窗口；
  - 每块屏一个，4 秒后关掉。
  - 依赖：`roamkey-gtk` 的 macOS 部分新增 objc2、objc2-app-kit、objc2-foundation，都已在锁文件里。`macos_status_item.rs` 已经有手写 objc 调用的先例 [证实]。
- Windows：用 `CreateWindowExW` 建窗口：
  - 扩展样式：`WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`；
  - 用 `ShowWindow(SW_SHOWNOACTIVATE)` 显示；
  - 用 GDI 画字；
  - 计时器到点后销毁。
  - 依赖：界面包已开 `Win32_UI_WindowsAndMessaging`、`Win32_Graphics_Gdi` [证实]。
- Linux：发系统通知（`gio::Notification`，经 `adw::Application::send_notification`）。Wayland 下普通窗口做不到置顶；layer-shell 只在 wlroots 和 KDE 上有，GNOME 没有，不值得 [推断]。

**降级顺序**：原生覆盖窗口；系统通知；日志。

---

## 5. 画布控件

**结论**：自绘容器 `roamkey-gtk/src/arrangement_canvas.rs`（加 `imp`），是 `gtk::Widget` 的子类。

- 子控件：每台电脑一个 002 的 `DeviceTile` 控件 [按文档假定]，由画布在 `size_allocate` 里调用 `child.allocate(w, h, -1, Some(transform))` 定位并缩放。
- 画布自己的 `snapshot` 依次画：
  1. 背景；
  2. 蓝色接缝：`seams()` 的结果，每条是一个 `append_color` 的细长矩形，加一层 `append_outset_shadow` 发光；
  3. 虚线框：`append_cairo` 里用 `set_dash` 画；
  4. 各子控件：`snapshot_child`，被拖的那块最后画，加 CSS 类 `.lifted`（放大 1.04 倍并加深阴影）。

**交互**

| 操作 | 做法 |
|---|---|
| 拖动 | 画布上一个 `GestureDrag`。按下时找出点到的方块，移动超过 8 像素才开始拖；松手发 `ArrangeDrop`。移动中按 1.2 节本地预览，跨格时用 `adw::TimedAnimation`（libadwaita 1.0 就有，`libadwaita-0.7.2/src/auto/timed_animation.rs`）[证实] 让其他方块滑到预览位置 |
| 点击 | 选中 |
| 右键或长按 | 弹出 `PopoverMenu`：左移、右移、上移、下移一格，识别，详情，移除 |
| 自动缩放 | `scale = min(1, 可用宽/所需宽, 可用高/所需高)`，内容居中（与原型的 `fit()` 相同） |
| 放大、平移 | `scale` 算下来使方块宽度小于 96 像素时打开：Ctrl 或 ⌘ 加滚轮、`GestureZoom` 用来缩放；空白处拖动或普通滚动用来平移；右下角一个"适合窗口"按钮 |
| 键盘 | 方块可获得焦点，Tab 依次切换；方向键发 `ArrangeStep`；Shift 加方向键平移画布 |
| 无障碍 | 每块用 `update_property(Label)` 设置标签，例如"sample-mini，在主控端右侧，已连接"，角色为按钮。GTK 4.6 没有 `announce`（4.14 才有），移动后改写标签和描述 |

**与 002 的衔接**

- 002 主窗口里主控端画面的"中间一格加四侧加等待排列列表"，整体换成这个画布 [按文档假定]。
- "等待对方确认"的待命电脑没有格子，仍列在画布下方。
- 被控端画面增加"改由这台电脑做主控端"，响应 V09。

**离屏出图**

- `ui_snapshot.rs` 的做法是把窗口真正显示出来，但完全透明，然后离屏重新渲染（第 14–20 行）[证实]。
- 可以新增这些截图：3 台；8 台；30 台（放大后）；拖动中（经 `dev_snapshot` 注入假的拖动状态和预览）；离线；纯白壁纸（检查可读性）；没有壁纸（渐变色）；识别窗口（只有 Linux 和 GTK 的降级形态能截）。
- 拖动跟手只能用单元测试（命中测试、坐标换算）加人工试用来验证。

---

## 6. 前后台接口增量（在 002 `contracts/interfaces.md` 的基础上）

| 类别 | 增改 | 序列化影响 |
|---|---|---|
| 共用类型 | `Cell`、`Thumb([u8;120])`；`DeviceTile`：去掉 `side`，加 `cell`、`wallpaper`；`LocalIdentity` 加 `wallpaper`；`DeviceStatus` 去掉 `WaitingArrangement`；G09、G10 删除 | IPC 是同一个可执行文件内部的 JSON，界面和后台同版本，不需要版本号 |
| 请求 | Q08 `MoveDevice` 改为 Q09 `ArrangeDrop{key, cell}`、Q10 `ArrangeStep{key, dir}`；新增 Q11 `RemoveDevice{key}`、Q12 `IdentifyDevice{key}`、Q13 `TakeOverHost` | 同上 |
| 事件 | V04 的内容变了；新增 V08 `Identify{name, secs}`、V09 `TakeOver(Available / Unavailable(原因) / InProgress / Failed(原因))` | 同上 |
| 配置 | `[arrangement]`、`dismissed`、`declined_rounds`、`handover_to`、`[[clients]].cell` | 都是新增的可选键；旧版忽略（没有 `deny_unknown_fields`） |
| TXT | `wp=1…`（任何角色）、`r=<u32>`（只在主控端）；`name` 截到 63 字节；`if_` 项设上限 | `v` 保持 1：新键可选，读取方忽略不认识的键 |
| 协议 | `CAP_GROUP_V1 = 1<<5`；事件 35 `GroupLayout`、36 `GroupControl`，都是变长 | 追加的编号，旧对端跳过；协议标识不变 |
| 测试用环境变量 | L05 `ROAMKEY_WALLPAPER_FILE`：同一台 Mac 上的多份实例各用一张图；L06 `ROAMKEY_NO_WALLPAPER` | 只在显式设置时生效 |

---

## 7. 实施拆分

文件互不重叠。"P"指多跳设计里的工作包。

| 包 | 文件 | 难度 | 依赖 | 验证 |
|---|---|---|---|---|
| A1 排列纯函数 | `roamkey-ipc/src/arrangement.rs`（新） | 高 | 无 | 1.5 节的 15 项单元测试 |
| A2 缩略图与配色 | `roamkey-ipc/src/thumb.rs`（新） | 一般 | 无 | 编解码往返；纯白、纯黑时的蒙层；渐变色确定且分散 |
| A3 取壁纸 | `roamkey/src/wallpaper.rs`（新）、`roamkey/Cargo.toml` | 高（三个系统） | A2 | 降采样的单元测试；白天在本机用隔离实例看 TXT（实例里的 dns-sd 浏览结果可读到 `wp`）；Windows 未测 |
| A4 协议 | `roamkey-proto/src/lib.rs` | 一般 | **P1 合入之后** | 往返、长度、分片、非法值测试 |
| A5 收发分派 | `roamkey/src/connect.rs`、`roamkey/src/listen.rs` | 一般 | A4；**002 第 2 轮改完这两个文件之后** | 解码单元测试 |
| A6 转发分支 | `roamkey/src/emulation.rs`、`roamkey/src/capture.rs` 各一个分支 | 一般 | A4；**与 P7、P6 同一执行者，或排在它们之后** | 双实例看日志 |
| A7 组状态 | `roamkey/src/group.rs`、`roamkey/src/roles.rs`、`roamkey-ipc/src/group.rs`、`roamkey-ipc/src/lib.rs` | 高 | A1；**002 验收通过之后** | 换主控、移除、跟随、两主控收敛的状态机单元测试 |
| A8 配置 | `roamkey/src/config.rs` | 一般 | A1；002 第 2 轮之后 | 写出与读回；旧配置迁移；回滚后旧版能读 |
| A9 广播 | `roamkey/src/discovery.rs` | 一般 | A2；002 第 2 轮之后 | TXT 长度估算的单元测试；双实例看到更新 |
| A10 后台接线 | `roamkey/src/service.rs` | 高 | A3、A5–A9；**排在 P8 之后，最好同一执行者** | 3 份隔离实例做接管、移除、识别事件；dummy 后端验证改排列后从新的一侧进入 |
| A11 画布 | `roamkey-gtk/src/arrangement_canvas.rs`（加 imp，新）、`roamkey-gtk/resources/style.css` | 高 | A1、A2；002 的 `device_tile.rs` 写完之后 | `ui_snapshot` 出图；命中测试和缩放的单元测试 |
| A12 方块外观 | `roamkey-gtk/src/device_tile.rs`（002 的文件） | 一般 | A2；002 验收之后 | 出图 |
| A13 识别覆盖窗口 | `roamkey-gtk/src/identify_overlay.rs`（新）、`roamkey-gtk/Cargo.toml` | 一般 | 无 | 本机用开发示例显示（不涉及键鼠，白天可做）；其他 Mac 上夜里看 |
| A14 界面接线 | `roamkey-gtk/src/lib.rs`、`main_window.rs`、`main_window/imp.rs`、`main_window.ui`、i18n 文字、`examples/ui_snapshot.rs` | 一般 | A7、A11–A13 | 出图；在隔离实例上用界面走一遍 |
| A15 脚本与文档 | `scripts/` 下新脚本（可与 P9 合并）、`README.md`、`DOC.md` | 一般 | A10 | 脚本自身 |

**与多跳合并后有先后的文件**

- `roamkey-proto/src/lib.rs`：P1，然后 A4。
- `capture.rs`：P6 包含 A6 的那一部分。
- `emulation.rs`：P7 包含 A6 的那一部分。
- `service.rs`：002 第 3 轮，然后 P8，然后 A10。
- `connect.rs`、`listen.rs`：002 第 2 轮，然后 A5。
- `group.rs`、`device_tile.rs`、主窗口：002 验收，然后 A7、A12、A14。

**接口**：`RouteTable::from_cells` 的输入由 A10 在每次 `ArrangementChanged` 后构造：主控端是 `(0,0)`；格子列表是排列里有连接编号的那些键；`rev` 取 `seq`。离线照样传入，由 `routable` 实时过滤。

**只能真机、夜里做**（要停掉用户正在用的 Mousehop）

- 改排列以后 1 秒内真实鼠标的方向（SC-002）；
- 换主控端以后用 B 的鼠标进入 A、C（US5 场景 2）；
- 离线以后不进入；
- 识别窗口在别的 Mac 上不抢焦点；
- 三台 Mac 各自的真实壁纸（HEIC、动态壁纸、放在受保护文件夹里的情形）；
- 真实 Wi-Fi 上 1 分钟内更新。
- Windows 相关的全部未测。

**白天可以做**（隔离实例加 dummy 后端）：算法；持久化和重启；推送与确认；接管、移交、离线成员跟随、移除和再次发现；识别事件送达；用 L05 让各实例有不同壁纸，验证 TXT 发布与更新；画布截图。

---

## 未确认事项

1. **TXT 整包在真实网络上被分片或丢失**：
   - 不成立（确实会丢）时：壁纸或整条广播长时间收不到，会连累 002 的发现。
   - 需要在真机上抓包测量包长；上限值可能要更保守。
2. **macOS 后台主线程能否直接调用 `NSScreen`，以及读壁纸文件会不会弹授权框**：
   - 前者不行时：改由界面进程取，再经 IPC 交给后台，只跑后台时没有壁纸。
   - 后者会弹时：必须按路径回避，否则用户会看到莫名其妙的授权请求。
3. **macOS 14 起视频和航拍壁纸时 `desktopImageURLForScreen` 返回什么**：返回陈旧的图片时，方块显示的是错误壁纸（不是降级为渐变色）。
4. **原生 `NSPanel` 和 Windows 不激活窗口真的不抢焦点**：不成立时，识别会打断用户正在输入的内容，需要退回系统通知。
5. **"中间那台离线，后面那台够不着"**（例如 H、B 离线、C 一排）：排列合法，但 C 实际进不去。
   - SC-004 只说"拖动"造成的情形，这种情形 spec 没有提到。
   - 我的设计是保留位置，并在 C 的方块上提示"经过的 B 离线"。如果用户期望自动绕开或自动挪位，就需要另定规则。
6. **002 的发现模块是否把重复的 `ServiceResolved` 当作更新处理，以及是否已改成"有变化才注册"**：不是时壁纸更新会失效，或者每次更新都造成一次"离线再上线"的闪烁。
7. **接管时的 5 秒确认等待和 500 ms 重发**：网络差时可能误判为"接管失败"。
8. **跟随规则扩展了 002 的信任规则**（原主控端代为同意）：用户确认 spec 时可能不接受，那样 US5 就要求在每台成员上点确认。
9. **旧配置里两条连接在同一侧的迁移**：我只推断了旧版允许这样，没有读到相应代码；不成立时这条迁移规则只是多余，无害。

## 没有读的部分

- `roamkey/src/service.rs`、`capture.rs`、`emulation.rs`：本次只读了 `EmulationEvent` 的定义；其余依赖多跳设计和调研文档的描述。
- `roamkey/src/listen.rs`：只读了事件类型和编解码入口；`connect.rs` 只读了接收循环的一段；`file_transfer/mod.rs` 没读。
- 002 的 `spec.md` 和 `tasks.md` 只用 grep 看了一部分；`quickstart.md`、`acceptance.md`、003 的 `checklists/` 都没读。
- 界面代码：`lib.rs`、`window.rs`、托盘三件、`i18n.rs` 都没读；托盘与进程常驻的结论来自 `gtk-frontend-map.md`，没有复核。
- mdns-sd 的 `resolve_service_from_cache` 在新旧 TXT 并存的那 1 秒内选哪一条，没有读。
- `image` 0.25 的 webp 等特性的具体依赖，以及加 `jpeg` 特性后是否引入新的许可证，没有用 `cargo deny` 实际核对。
- 原型的 CSS 和非算法部分只扫了一眼。

### Critical Files for Implementation
- /Volumes/Data/workspace/tool/mousehop/roamkey-ipc/src/arrangement.rs（新）
- /Volumes/Data/workspace/tool/mousehop/roamkey/src/group.rs
- /Volumes/Data/workspace/tool/mousehop/roamkey/src/service.rs
- /Volumes/Data/workspace/tool/mousehop/roamkey-proto/src/lib.rs
- /Volumes/Data/workspace/tool/mousehop/roamkey/src/discovery.rs
