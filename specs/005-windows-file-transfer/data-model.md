# 数据模型：Windows 电脑支持文件拖拽与文件粘贴

- Feature 与需求：`specs/005-windows-file-transfer/spec.md`；已确认（2026-12-21）
- 日期与状态：2026-12-21；设计稿。`plan.md` 末尾的 13 条设计取舍（C1–C13）已由主 Agent 于 2026-12-21 全部按起草者的建议确认；同日经过一次独立复核
- 存储与平台：本 feature **不新增配置键**，也不新增网络事件（research R02）。新增的都是运行期间的状态：采集线程里的按压与试探状态、一次传输的记录、落点会话（Windows 辅助进程）、改名结果、失败类别与通知。磁盘上只有暂存目录、接收文件夹与一份"待清理"清单。
- 设计依据：spec 的 FR-001–FR-028 与 Key Entities；`research.md` R01–R18 与托管推导 D1–D17；现有实现见 `roamkey/src/file_transfer/`、`input-capture/src/file_drag.rs`；多跳的状态以 `specs/003-screen-arrangement/data-model.md` 3.2 节为准。

## 1. 关系图

这张图回答：一次文件传输由哪些东西组成，哪些是已有的、哪些是本 feature 新增的。

```mermaid
erDiagram
    press["E02 按压状态（来源端采集线程）"] ||--o| probe["E03 试探结果（仅 Windows）"] : "按着键越界前"
    press ||--o| selection["已有：Selection 路径与拖影"] : "带着文件时"
    selection ||--|| dragoffer["已有：一次性标识（drag::Offers）"] : "松手时登记"
    dragoffer ||--|| transfer["E01 一次文件传输"] : "接收端拉取"
    fileoffer["已有：FileOffer（复制通告）"] ||--|| transfer : "粘贴时拉取"
    transfer ||--|| target["E04 落点"] : "拖拽"
    transfer ||--o| session["E05 落点会话（Windows 辅助进程）"] : "需要界面判定或投递时"
    transfer ||--|| staging["E08 暂存目录"] : "写入"
    transfer ||--o{ rename["E06 改名记录"] : "收端按本机规则"
    transfer ||--o| failure["E07 失败类别"] : "失败时"
    transfer ||--o{ notice["E09 通知"] : "开始、完成、失败、改名、跳过链接"
    staging ||--o| dropsdir["E08 接收文件夹"] : "放不进落点时"
```

## 2. 实体

### E01 一次文件传输（运行期间，接收端；来源端只有一次性标识或通告）

对应 spec Key Entities 的"一次文件传输"。不持久，不在电脑之间传递；用于决定通知内容与 L11 日志。

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `mode` | `Drag` / `Paste` | 发起方式 |
| `peer_name` | 文字 | 来源电脑的显示名（服务层按连接解析，取不到时用"另一台电脑"） |
| `subject` | 文字 | 单项时为名称，多项时为"N 个项目"（与现有 `describe` 同规则） |
| `received_bytes` | u64 | 已写入暂存目录的字节数 |
| `big_notified` | 布尔 | 已发过"正在接收"通知（R10） |
| `renames` | 改名清单（E06），每项原相对路径与新相对路径 |
| `skipped_links` | u32 | 跳过的符号链接条目数。只在"粘贴且这台接收电脑是 Windows"时可能大于 0（托管推导 D15）；拖拽与 Mac 接收的粘贴恒为 0 |
| `state` | 见 3.4 | 进行中、完成、取消、失败（带 E07） |

不变量：

- I1 每次 `Failed` 恰好对应一条失败通知（FR-020）；`Cancelled`（松手前 Esc）不通知（与 macOS 现状一致：按 Esc 什么都不发生）。
- I2 `received_bytes` 首次达到 50 MB 时恰好通知一次；粘贴路径在开始时按通告里的总大小判断（R10）。拖拽的通知时机与 FR-017 原文"传输开始时"有出入，待用户决定，答复前按此实现（plan 待用户决定第 1 条）。
- I3 `peer_name`、`subject`、改名清单只进通知与日志，L11 日志里只写类别与数量。
- I3a 符号链接（含 Windows 的目录联接）按发起方式与两端系统处理（research R09 第 8 条）：
  - 拖拽，任何方向：接收端读到链接条目即整次失败，原因 `ContainsLink`（E07 的 `Other` 类），不留下文件（I17），通知一次。这是 spec 边界情形原文，不是推导。
  - 粘贴，Mac 接收：与现状相同，原样建出链接，不通知。来源是 Windows 时流里本来就没有链接（见下一条）。
  - 粘贴，Windows 接收（托管推导 D15）：跳过、不建链接、`skipped_links` 计数；不算失败；`skipped_links > 0` 时传完恰好通知一次。
  - 粘贴，Windows 作来源（托管推导 D15）：打包时不放进链接条目，来源端计数；整次发完且计数大于 0 时，在来源电脑上恰好通知一次；发送失败时只发失败通知。
  - 经主控端中转时，中转的电脑不改变上面任何一条（它原样转发字节流）。

### E02 按压状态（运行期间，来源端采集线程；从 `input-capture/src/file_drag.rs` 拆出的与系统无关部分）

已有的状态（macOS）不变，Windows 复用同一个状态机，只在 `Local` 里多一个试探子状态。

| 状态 | 含义 | 已有/新增 |
| --- | --- | --- |
| `Idle` | 没有按着左键 | 已有 |
| `Cancelled` | 带着文件时按了 Esc 或被打断，等那次抬起被吞掉 | 已有 |
| `Local { generation, replay }` | 左键在本机按下、没有在抓取。macOS 的 `generation` 是拖拽粘贴板的变化计数；`replay` 表示按压是回放出来的（被控端） | 已有；Windows 的 `generation` 换成 E03 |
| `Forwarded(pos)` | 抓取期间按下（按压在对方电脑上） | 已有 |
| `Carry { edge, files, preview, started }` | 主控端带着文件（本机的，或对方带回来的） | 已有 |

不变量：

- I4 一次左键按压最多交付一次（`finish` 之后回到 `Idle`）。
- I5 `Carry` 超过 120 秒后松手只吞掉抬起、不交付（spec 边界情形）。
- I6 `Cancelled` 只吞掉与之配对的那一次抬起。
- I7 锁内不做任何系统调用（粘贴板、窗口、网络、文件），与现有注释一致。

### E03 试探结果（运行期间，仅 Windows 采集线程）

| 值 | 含义 | 越界时的处理 |
| --- | --- | --- |
| `NotStarted` | 还没有碰到边界 | 不越界；放出试探窗口，进入 `Pending` |
| `Pending { since }` | 试探窗口已放出，等 `DragEnter` | 不越界；超过 300 毫秒转 `NotFiles` |
| `Files { selection }` | `DragEnter` 交来了 `CF_HDROP`，路径都是绝对路径 | 越界：`replay` 为假时进入 `Carry`，为真时 `Begin{returning_files}` |
| `NotFiles` | 没有 `CF_HDROP`，或超时 | 本次按压内不越界（FR-015） |

不变量：

- I8 只在"左键按着、未在抓取"时存在；按压结束（抬起）即清空并隐藏试探窗口。
- I9 钩子过程里只读这个值、重置它的代次、投递线程消息，不创建或移动窗口、不调用 OLE、不 `SendInput`（钩子必须很快返回）。
- I9a 试探窗口、`OleInitialize` 与 `IDropTarget` 都在单独的试探线程上；这个值放在两个线程共享的小单元里（原子量记状态与代次，路径放在只在读写时持有的锁里，钩子侧只 `try_lock`），不用线程局部变量。`DragEnter` 只写这个单元，不借用钩子线程的任何状态；代次已变的结果丢弃（主 Agent 2026-12-21 决定）。
- I10 `Files` 里的路径只留在本机（FR-025）。

### E04 落点（运行期间，接收端）

对应 spec Key Entities 的"落点"。

| 变体 | 判定来源 | 写入方式 |
| --- | --- | --- |
| `Folder(path)` | 桌面、资源管理器窗口的当前文件夹（R04）；macOS 为 Finder 与桌面；L09 时恒为该目录 | 在 `path` 里建暂存目录，收完后不覆盖地移出 |
| `App { hwnd, pid, elevated, release_point, input_epoch, foreground }` | 其他程序窗口（R06）。macOS 已有的 `App { pid, window, input_epoch }` 不变 | 收进接收文件夹，再投递 |
| `Unsupported(reason)` | 任务栏、外壳界面、本进程窗口、非文件系统位置、锁屏或安全桌面 | 收进接收文件夹并显示（FR-021） |

`reason` 取值与 contracts 4.6 的 `NoDropReason` 一致：`Taskbar`（任务栏）、`Shell`（开始菜单等外壳界面）、`Virtual`（"主文件夹""此电脑"、库、回收站、搜索结果、压缩包内部，D9）、`Own`（本进程的窗口）、`Locked`（锁屏或安全桌面）、`Unknown`。都对应失败类别"这里放不了文件"。macOS 不产生这个变体（现在识别不出落点时直接报错，行为不变）。

### E05 落点会话（运行期间，Windows 辅助进程）

后台与 `roamkey.exe --roamkey-native-drop --session` 之间的一次对话（协议见 contracts 4.6）。状态机见 3.2。

| 字段 | 说明 |
| --- | --- |
| `point` | 物理像素坐标；主控端本机松手时由钩子给出，被控端时为空（辅助进程取 `GetCursorPos`） |
| `target` | E04 |
| `epoch` | 辅助进程自己的低级钩子累计的"鼠标键按下 + 按键按下 + 滚轮"次数，开始时为 0。钩子只在 `target` 为 `App` 时装，只计数、不记录内容（C11、D14） |
| `foreground` | 开始时的前台窗口 |
| `deadline` | 3600 + 150 秒；超时自行退出 |

不变量：

- I11 文件名、路径只经标准输入输出传，不进命令行（research R12）。
- I12 父进程退出或标准输入关闭时，辅助进程立即退出，不投递。
- I12a 低级钩子的生命周期不超出一次会话：装上之后，无论投递成功、取消、出错还是超时，退出前都先卸下。

### E06 改名记录（运行期间，接收端；纯函数 `names.rs` 产出）

| 字段 | 说明 |
| --- | --- |
| `rules` | `Windows` / `MacOs`，按本机 |
| `dirs` | 原相对目录 → 改写后的相对目录 |
| `used` | 每个目录下已用的名字（Windows 按不分大小写比较） |
| `renames` | 改名清单：每项（原相对路径, 新相对路径），按收到的顺序 |

规则见 research R08 的表。不变量：

- I13 改写后的每个组件在本机规则下合法，且不是 `.`、`..`、空。
- I14 改写只取决于原名与同目录里已出现的名字，同样的输入顺序得到同样的结果（可重现，便于测试）。
- I15 macOS 收端对所有现有 Mac 能产生的合法名字不做任何改写（FR-026）。
- I15a 改名清单完整写进日志；通知按 contracts 第 8 节的截断规则只列放得下的前几项，其余写"另有 N 个"（FR-010、D16）。

### E07 失败类别（纯函数 `failure.rs`）

| 类别 | FR-020 的说法 | 典型来源 |
| --- | --- | --- |
| `ConnectionLost` | 连接中断 | 空闲超时、连接重置或中止、流意外结束、来源端关闭 |
| `NoSpace` | 空间不足 | `StorageFull`；Windows 112、39 |
| `NotWritable` | 位置不能写入 | 建暂存目录或移出时 `PermissionDenied`；Windows 5 |
| `CannotDropHere` | 这里放不了文件 | E04 的 `Unsupported` |
| `NotAccepted` | 目标程序没有接收 | 投递效果为"无"；有新操作；光标离开（D1） |
| `TargetElevated` | 目标程序权限更高 | E04 的 `App{elevated: true}` |
| `PathTooLong` | 路径过长 | 最终路径超过 259 个 UTF-16 单位 |
| `Other` | 其他 | 其余，包括对方拒绝（没开文件发送）、标识过期；**拖拽内容里有符号链接**也归这一类，带显式原因 `ContainsLink`，通知用专门的文字（contracts 第 8 节"拖拽里有链接"）。另：粘贴时跳过链接（D15，只在有 Windows 一端时）不是失败，但它的两条提示归在这一类（文字具体，见 E09 的 `LinksSkipped`、`LinksNotSent`） |

不变量：I16 分类只看错误本身与显式原因，不看平台以外的状态；同一个错误永远得到同一类。

### E08 暂存目录与接收文件夹（磁盘）

| 名称 | macOS（不变） | Windows（新） | 生命周期 |
| --- | --- | --- | --- |
| 拖拽暂存目录 | 落点里的 `.roamkey-XXXXXX` | 落点里的 `.roamkey-XXXXXX`，带"隐藏"属性 | 成功移出后删除；失败时删除（重试约 10 秒） |
| 接收文件夹 | `~/Library/Caches/RoamKey/drops/.roamkey-XXXXXX` | `%LOCALAPPDATA%\RoamKey\Cache\drops\.roamkey-XXXXXX` | 保留，超过一天的在下一次拖放时清理（FR-021） |
| 粘贴暂存 | `~/Library/Caches/RoamKey/received/<编号>` | `%LOCALAPPDATA%\RoamKey\Cache\received\<编号>`（原 `%TEMP%\roamkey\received`；主 Agent 已确认 C13，托管推导 D12） | 保留最近两份，更早的在下一次下载时清理；启动时全部清理 |
| 待清理清单 | — | `%LOCALAPPDATA%\RoamKey\Cache\pending-cleanup.txt`，每行一个暂存目录的绝对路径 | 启动时逐个删除，删掉的从清单去掉 |

不变量：

- I17 落点里除了暂存目录与最终移出的完整条目，不出现任何别的东西（FR-019）。
- I18 待清理清单里只会有本模块建的、以 `.roamkey-` 开头的目录；启动时删除前再核对一次名字前缀。
- I19 L09 下的目录同样遵守 I17。

### E09 通知（运行期间）

| 字段 | 说明 |
| --- | --- |
| `kind` | `Receiving`、`PasteReady`、`Renamed`（逐个列出"原名 → 新名"，放不下时"另有 N 个"）、`LinksSkipped`（Windows 接收的粘贴，"有 N 个链接没有传输"）、`LinksNotSent`（Windows 作来源的粘贴，在来源电脑上，"有 N 个链接没有发出"）——这两条都是 D15、FR-020 的"其他"类，Mac 之间不会出现；`Failed(E07)`（拖拽含链接时为 `Failed(Other)` 加原因 `ContainsLink`）、`SendFailed` |
| `text` | 按 contracts 第 8 节的模板填好的文字 |

投递：macOS 由后台直接显示（现有）；Windows 经 V11 交给界面，在通知区域图标上弹出（research R11）；没有界面时只写日志。设置了 L11 时另写一条 `{"kind":"notice","notice":<kind>}`（`links_skipped`、`links_not_sent` 另带 `count`）。

### E10 粘贴状态（运行期间，已有，Windows 开启）

已有的 `FileTransfer.armed`、`downloading`、`paste_hook` 的全局布防标志不变。Windows 上新增两处使用者：采集线程的本机 Ctrl+V 拦截、写剪贴板与重放 Ctrl+V。

| 状态 | 进入 | 离开 |
| --- | --- | --- |
| 未布防 | 启动；本机复制了任何东西；收到对端的文字；下载结束 | 收到对端的文件通告且本机支持 |
| 已布防 | 同上 | 本机或转发来的粘贴键 → 下载中 |
| 下载中 | 拦截到粘贴键 | 完成（15 秒内：写剪贴板并重放；超过：写剪贴板并通知）；失败（通知，粘贴键还给用户） |

不变量：I20 被拦下的那次粘贴键的自动重复与抬起一并吞掉，不留半个按键在应用里（与 `PasteFilter` 现有测试一致）。

## 3. 状态变化

### 3.1 Windows 作为拖拽来源：采集线程

这张图回答：用户在资源管理器里按住文件拖到屏幕边缘，采集线程每一步做什么；不是文件时为什么光标留在本机。

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Local: 左键按下且未在抓取（带回放标记则 replay=真）
    Idle --> Forwarded: 抓取期间左键按下
    Local --> Probing: 将要越过已登记的边界（不越界，放出试探窗口）
    Probing --> HasFiles: DragEnter 带 CF_HDROP
    Probing --> NotFiles: 没有 CF_HDROP，或 300 毫秒内没有 DragEnter
    NotFiles --> Idle: 左键抬起（照常交给系统）
    HasFiles --> Carry: 再碰边界且 replay=假：开始抓取，注入带取消标记的 Esc
    HasFiles --> Returning: 再碰边界且 replay=真：开始抓取，注入 Esc，Begin 带 returning_files
    Returning --> Idle: 交给上层（FileReturn），按压结束
    Carry --> Cancelled: 本机 Esc
    Carry --> Idle: 左键抬起：吞掉，发 FileDrop（未超过 120 秒）
    Cancelled --> Idle: 左键抬起：吞掉
    Forwarded --> Carry: 对端带文件返回（arm_return）
    Local --> Idle: 左键抬起
```

- "放出试探窗口""隐藏试探窗口"是钩子线程向试探线程投递的消息；`DragEnter` 在试探线程上把结果写进共享单元（I9a），钩子线程下一次越界前读取。
- 带"取消标记"与"粘贴重放标记"的注入事件，键盘与鼠标钩子一律原样放行，不转发、不改变状态。
- `Carry` 时光标可以继续越到别的电脑（与 macOS 的 `Crossing::Continue` 相同），换目标的规则按 003 data-model 3.2 节前提 4。

### 3.2 Windows 接收拖拽：后台与落点会话

这张图回答：文件在 Windows 上松手之后，后台与辅助进程各做什么，失败时文件去哪里。

```mermaid
stateDiagram-v2
    [*] --> Resolving: 收到 FileDrop（被控端）或本机松手（主控端）
    Resolving --> Folder: 辅助进程回 target folder
    Resolving --> App: 回 target app
    Resolving --> NoDrop: 回 target none
    Folder --> Receiving: 在落点建隐藏暂存目录
    Folder --> Failed: 建不起来（不能写入），不向来源要文件
    App --> Receiving: 在接收文件夹建暂存目录
    NoDrop --> Receiving: 同上
    Receiving --> Failed: 断开、空闲 30 秒、空间不足、路径过长、来源读不出
    Receiving --> Publish: 收完（Folder）
    Receiving --> Deliver: 收完（App，未提权）
    Receiving --> Reveal: 收完（NoDrop；App 且提权）
    Publish --> Done: 逐个不覆盖地移出，重名加序号
    Deliver --> Done: 计数未变、光标未离开、窗口未变，且目标接收
    Deliver --> Reveal: 有新操作、光标离开、窗口变了、目标没有接收或超时
    Reveal --> Done: 在资源管理器中选中显示，并通知原因
    Failed --> [*]: 删除暂存目录，通知类别
    Done --> [*]: 有改名时通知改名清单；有跳过的链接时通知数量
```

- L09（`ROAMKEY_TEST_DROP_DIR`）时跳过 `Resolving`，直接进入 `Folder`。
- 每条进入 `Failed` 或 `Reveal` 的边都对应一条通知（I1）。

### 3.3 Windows 上的文件粘贴

```mermaid
sequenceDiagram
    participant A as Mac A（复制）
    participant W as Windows W（粘贴）
    participant U as 用户
    A->>W: Clipboard{FileOffer}（只有元数据）
    Note over W: 已布防（paste_hook）
    U->>W: Ctrl+V（本机键盘：钩子拦下；来自主控端：PasteFilter 拦下）
    W->>A: FETCH 或 FilePull → PUSH（TLS）
    A-->>W: 归档流
    alt 15 秒内收完
        W->>W: 写 CF_HDROP，注入 Ctrl+V（带粘贴重放标记）
    else 超过 15 秒
        W->>U: 通知"已准备好，再按一次粘贴键"
        U->>W: Ctrl+V（已解除布防，照常交给资源管理器）
    end
```

### 3.4 一次文件传输（E01）的状态

| 状态 | 进入 | 通知 |
| --- | --- | --- |
| 进行中 | 接收端发出拉取请求 | 粘贴且总大小 ≥ 50 MB 时立即通知；拖拽在收满 50 MB 时通知 |
| 完成 | 全部条目到位（或已投递、已显示）；Windows 接收的粘贴已跳过链接条目（I3a） | 有改名时通知改名清单；有跳过的链接时通知数量（只在 Windows 接收的粘贴）；粘贴超过 15 秒时通知"已准备好" |
| 取消 | 松手前 Esc（根本没有发请求）；粘贴期间本机又复制了别的（下载结果仍写剪贴板，现状） | 不通知 |
| 失败 | 见 3.2；拖拽读到链接条目（I3a） | 一条，带 E07 类别（拖拽含链接时为 `Other` 加原因 `ContainsLink`） |

## 4. 与旧数据、旧版本的关系

- 不新增配置键，旧配置原样可用；回滚到本 feature 之前的版本时没有需要迁移的东西。
- Windows 粘贴暂存目录从 `%TEMP%\roamkey\received` 改到 `%LOCALAPPDATA%\RoamKey\Cache\received`；旧目录不再使用，本 feature 不去删它（它在系统临时目录里，由系统清理）。
- 与旧版本对端的组合见 contracts 第 1 节。
