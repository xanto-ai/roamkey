# 数据模型：极简首屏与主控端自动发现

- Feature 与需求：`specs/002-host-home-discovery/spec.md`；已确认（2026-12-21）
- 日期与状态：2026-12-21；待评审
- 存储与平台：本项目没有数据库。持久数据是用户配置目录下的 `config.toml`。其余都是运行期间的状态，由后台维护，通过前后台之间的事件交给界面。
- 设计依据：spec 的 FR-001–FR-025 与 Key Entities；`specs/002-host-home-discovery/research.md` 的 R01–R10；`specs/001-default-on-sharing/data-model.md`（D02 出站连接、D03 入站授权是本文的前序实体）。
- 相对上一版的调整：2026-12-21 按用户答复修订（主控端的"允许"与"忽略"，research 的 R19）：E02 补充 `entered` 在"允许"时直接为真；E05 新增状态 `waiting_approval`；新增 E07"主控端对新电脑的决定"。配置文件格式不变，没有新增键。

## 1. ER 图

这张图回答：本 feature 新增了哪些需要保存或在运行期间维护的东西，它们与已有的连接、授权是什么关系。

```mermaid
erDiagram
    local["E01 本机身份与角色"] {
        string fingerprint PK
    }
    client["E02 出站连接（已有，新增两列）"] {
        string fingerprint UK "自动连接必填"
    }
    incoming["E03 入站授权（已有，不改结构）"] {
        string fingerprint PK
    }
    advert["E04 局域网广播"] {
        string fingerprint PK
    }
    device["E05 主控端的电脑列表项"] {
        string key PK
    }
    host["E06 附近的主控端"] {
        string fingerprint PK
    }
    decision["E07 主控端对新电脑的决定（运行期间）"] {
        string fingerprint PK
    }
    local ||--o{ client : "作为主控端时拥有"
    advert ||..o| decision : "归属本机、还没有连接时生成"
    decision ||..o| client : "允许后新建，此后连接本身就是记录"
    local ||--o| incoming : "作为被控端时授权给归属的主控端"
    local ||--|| advert : "对外宣告"
    advert ||..o| device : "主控端据此生成"
    advert ||..o| host : "待命或被控的电脑据此生成"
    client ||..o| device : "显示为"
```

## 2. 实体

### E01 本机身份与角色（持久，`config.toml` 顶层）

| 字段 | 类型 | 缺省 | 说明 |
| --- | --- | --- | --- |
| `role` | `standby` / `host` / `member` | 缺省时按内容推断（research R02） | 当前角色 |
| `owner` | 字符串（证书指纹） | 无 | 归属的主控端 |
| `owner_name` | 字符串 | 无 | 归属的主控端的计算机名，离线时显示用 |
| `require_join_confirm` | 布尔 | 假 | 加入前需要我确认 |
| `suspended` | 布尔 | 假 | 用户点过"断开"，本机操作之前不自动恢复 |

- 身份标识：本机证书的指纹（已有，证书文件 `roamkey.pem`）。不新增字段。
- 写出规则：沿用现有做法，取缺省值的键不写出。`role` 在第一次真正变化时才写出。
- 状态变化（这张图回答：角色之间怎样转换、由什么触发）：

```mermaid
stateDiagram-v2
    [*] --> standby: 没有任何连接的新安装
    standby --> host: 用户点"设为主控端"
    host --> standby: 用户点"退出主控端"
    standby --> member: 自动加入，或用户选择、确认了一台主控端
    member --> standby: 用户点"断开"（同时 suspended 为真）
    member --> standby: 归属的主控端退出了主控角色
    standby --> member: 归属的主控端重新成为主控端（suspended 为假时）
```

- 约束：
  - `role = host` 时忽略 `owner`（主控端不加入别的主控端）。
  - `suspended` 为真时不做任何自动加入；用户在本机选择重新连接或设为主控端时清除。
  - `owner` 一旦记录，只在用户同意改为加入另一台主控端时才改变。

### E02 出站连接（已有，新增两列）

| 字段 | 类型 | 缺省 | 说明 |
| --- | --- | --- | --- |
| `fingerprint` | 字符串（证书指纹） | 无 | 对方的身份。自动连接必填；旧的手动连接在认领后补上（research R02） |
| `managed` | 布尔 | 假 | 由自动发现建立 |

- 其余字段不变（见 `specs/001-default-on-sharing/data-model.md` 的 D02）。自动连接用 `ClientConfig::new_connection()` 的默认值，四个共享开关为真。
- 约束：同一份配置里 `fingerprint` 不重复。按指纹查找优先于按主机名查找。
- 地址与端口：自动连接的地址、端口来自局域网广播，随广播更新；手动连接仍以用户填写的为准。
- （2026-12-21 修订）一条带指纹的自动连接存在，就表示用户允许过这台电脑（托管推导 T16）。退出主控端只停用、不删除，所以记录一直在；在设置里删掉它就是撤销允许。
- （2026-12-21 修订）`entered`（T068 加入，只在为真时写出）：用户点"允许"时新建的连接直接为真，不再等第一次进入（托管推导 T18）。修订前留下的、`entered` 仍为假的自动连接照旧等第一次进入。字段名不变，含义扩为"已经可以共享：鼠标进入过，或是用户允许后建立的"。

### E03 入站授权（已有，不改结构）

- 自动加入时新增一条：指纹为主控端的指纹，名称为主控端的计算机名，取 `IncomingPeerConfig::new_authorized` 的默认值。
- "断开"时移除归属的主控端那一条。

### E04 局域网广播（运行期间，TXT 记录）

| 键 | 内容 | 说明 |
| --- | --- | --- |
| `v` | `1` | 广播内容的版本 |
| `fp` | 证书指纹 | 身份 |
| `name` | 计算机名（UTF-8） | 显示用 |
| `os` | `macos` / `windows` / `linux` | 系统类型 |
| `role` | `standby` / `host` / `member` | 角色 |
| `owner` | 证书指纹或空 | 归属的主控端 |
| `join` | `auto` / `ask` / `off` | 可自动加入 / 需要确认 / 已断开 |
| `primary`、`if_<ip>` | 已有 | 不变 |

- 实例名：主机名加指纹前 8 位。端口在 SRV 记录里。
- 主机名：取 SRV 记录里的目标主机名（去掉结尾的 `.local.`），不另设 TXT 键。只用于认领旧的手动连接（research R02、R15）。
- 没有 `v` 的广播（改动之前的版本）：只用于给手动连接补充地址，不参与发现和加入。
- 单条 TXT 记录不超过 255 字节：`name` 超长时截断到合法的 UTF-8 边界。

### E05 主控端的电脑列表项（运行期间）

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `key` | 字符串 | 有指纹用指纹，没有则用连接编号 |
| `handle` | 连接编号，可空 | 已建立出站连接时有值 |
| `fingerprint` | 可空 | 手动添加且尚未连上过的为空 |
| `name` | 字符串 | 计算机名；手动连接没有广播时用主机名或地址 |
| `os` | 可空 | 系统类型 |
| `address` | 可空 | 当前地址 |
| `side` | 右 / 左 / 下 / 上，可空 | 所在的一侧；"等待排列"时为空 |
| `status` | 见下 | 状态 |

- `status` 取值：`connected` 已连接、`connecting` 连接中、`offline` 离线、`disconnected` 对方已断开、`waiting_arrangement` 等待排列、`waiting_confirm` 等待对方确认、`waiting_approval` 等待你允许（2026-12-21 修订新增，见 E07）。
- `waiting_approval` 的项：`handle`、`side` 都为空；界面不把它画在方块区，只放在"发现了新电脑"一栏（research R19.4 第 9 条）。
- 排序：按加入的先后，稳定不变。
- 上限：四侧各一台可用，其余为"等待排列"。数量不设上限（`specs/003-screen-arrangement` 取消四台的限制）。

### E06 附近的主控端（运行期间，待命或被控的电脑一侧）

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `fingerprint` | 字符串 | 身份 |
| `name` | 字符串 | 计算机名 |
| `address` | 可空 | 地址 |
| `os` | 可空 | 系统类型 |

- 附带一个"待决定事项"：无 / 请选择一台 / 是否改为加入某台 / 是否重新连接到某台。

### E07 主控端对新电脑的决定（运行期间，2026-12-21 修订新增）

只在主控端上有意义，全部在内存里，由 `roamkey/src/group.rs` 的 `GroupState` 维护。持久的部分只有 E02 的自动连接本身。

| 集合 | 内容 | 何时加入 | 何时移出 |
| --- | --- | --- | --- |
| 已允许（`approved`） | 用户点了"允许"、但连接还没出现在 `Input::Clients` 里的指纹，最多 32 个 | Q14 作用于一台"等待你允许"的电脑 | 它的连接出现在 `Input::Clients` 里；`ExitHost`；它的连接被用户删掉 |
| 忽略（原 `user_removed`，建议改名 `dismissed`） | 用户点了"忽略"，或在设置、命令行里删掉了自动连接的指纹 | Q15；`set_clients` 发现一条自动连接不见了 | `BecomeHost`、`Discover`（清空） |

- "等待你允许"不是单独记的集合，而是按条件算出来的（research R19.4 第 1 条）：在场、角色不是主控端、`owner` 是本机、`join` 不是 `off`、没有它的连接、不是旧连接的认领候选、不在上面两个集合里。
- 状态变化（这张图回答：一台归属于本机的电脑在主控端上会经过哪些状态）：

```mermaid
stateDiagram-v2
    state "等待你允许" as waiting
    state "已忽略" as ignored
    state "已允许（还没有连接）" as approved
    state "有连接" as linked
    [*] --> waiting: 第一次以"归属本机"出现，本机没有它的连接
    waiting --> approved: 用户点"允许"（Q14）
    waiting --> ignored: 用户点"忽略"（Q15）
    waiting --> [*]: 对方离开网络（回来后重新出现）；本机退出主控端
    ignored --> waiting: 用户点"发现"或重新"设为主控端"，且对方仍在
    approved --> linked: 有空位、没有争议，新建连接（entered 为真）
    approved --> approved: 四侧已满或有争议时等待（显示"等待排列"或"连接中…"）
    approved --> [*]: 本机退出主控端（没来得及建连接的，下次再问）
    linked --> ignored: 用户在设置里删掉这条连接（撤销允许）
    linked --> linked: 重启、换地址、离线又回来、退出后再设为主控端：不再询问
```

- 约束：
  - 只有"已允许"集合里的电脑会得到 `CreateClient`（S02 的修订）。
  - Q14、Q15 只对"等待你允许"的电脑起作用（托管推导 T26）。
  - 应用重启后两个集合都是空的：忽略过的电脑会再次提示（托管推导 T17），四侧已满时允许过的电脑会再问一次（T19）。`specs/003-screen-arrangement` 把忽略集合持久化为配置键 `dismissed`。

## 3. 与旧数据的关系

- 不做数据迁移。旧配置没有新增的键，按缺省值和 research R02 的推断规则处理。
- 回滚到本 feature 之前的版本：旧版本会忽略不认识的键（需在实施时确认配置解析没有开启"拒绝未知键"；若开启了，回滚需要手工删掉这些键，并写进 `README.md`）。
