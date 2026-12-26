# 接口约定：点一下，所有电脑一起升级

编号 U01 至 U12，代码、测试和任务按编号引用。文件字段见 `../data-model.md`。

## U01 能力位与两个新事件（`roamkey-proto`）

- `CAP_UPDATE_V1 = 1 << 9`，所有系统都声明。只向声明过的一方发送下面的事件；没有声明的被控端算“需要手动升级的旧版”。
- 事件 41 `UpdateOrder`（主控端 → 被控端）、42 `UpdateReport`（被控端 → 主控端），多字节整数大端，首字节事件号，第二字节版本 1，变长，不超过 128 字节。版本不认识、长度不符、取值越界一律报错丢弃，不影响连接。

`UpdateOrder { run: u64, attempt: u8, step: UpdateStep, secs: u8, can_lead: bool, version: String }`

| step | 值 | 含义 |
| --- | --- | --- |
| `Query` | 1 | 只要求回报；`run = 0`，`version` 为空 |
| `Prepare` | 2 | 下载并核对 `version` |
| `Hold` | 3 | 已准备好的继续等着 |
| `Countdown` | 4 | 还有 `secs` 秒开始安装 |
| `Install` | 5 | 现在安装 |
| `Cancel` | 6 | 放弃这一次，清掉下载的文件 |

`version` 为空或三段版本号，不超过 32 字节。要求里没有地址、没有文件。

`UpdateReport { run: u64, attempt: u8, rev: u32, version: String, support: u8, state: u8, percent: u8, error: u8, flags: u8 }`

- `rev` 每次发送加 1，主控端丢弃同一连接上更小的编号。
- `flags`：1 = 正在传文件；2 = 缺少系统权限，键鼠不能用。
- `support`、`state`、`error` 的取值见 U03。

## U02 收发规则

- 主控端：每条连接建立后和每 30 秒发 `Query`，没有得到回报时每 2 秒重发；升级期间每秒向每台参加的电脑发当前步骤。
- 被控端：只处理来自自己主控端的 `UpdateOrder`（沿用 S06 的判断），其他来源记日志后丢弃。每收到一条就回报一次；状态变化时立即回报。
- `can_lead`：主控端能发起升级（macOS 或 Windows，且有发布公钥）时为真。被控端在 40 秒内收到过 `can_lead = true` 才把用户引到主控端，否则显示自己的升级按钮。
- 同一 `(run, attempt)` 的 `Prepare` 重复到达不重新开始；`attempt` 变大才重试；`run` 不同且本机正忙，回报 `Busy`。
- `Install` 只在同一 `run` 且已准备好时执行。其他状态忽略并回报。
- 参加中的被控端 30 秒没有收到要求，自行取消并清理；已经在安装的不受影响。

## U03 共用取值（`roamkey-ipc/src/update.rs`，协议里用同样的数值）

- `UpdateSupport`：0 `Yes`、1 `Platform`（Linux 等）、2 `DiskImage`、3 `NotWritable`、4 `NotInstalled`（不是安装包装的）、5 `NoKeys`。
- `ComputerStage`：0 `Idle`、1 `Downloading`、2 `Checking`、3 `Ready`、4 `Installing`、5 `Done`、6 `Failed`、7 `RolledBack`。
- `UpdateError`：0 无、1 `NoInfo`（取不到新版信息）、2 `BadInfo`（签名或内容不对）、3 `NotOffered`（没有这个版本或已撤下）、4 `Download`、5 `Corrupt`（校验值不符）、6 `Publisher`（系统签名不符）、7 `NoSpace`、8 `NotWritable`、9 `SystemTooOld`、10 `Install`、11 `DidNotStart`、12 `Busy`、13 `Interrupted`、14 `Offline`、15 `Missing`（装完没有连回来）、16 `Other`。

## U04 界面事件与请求（`roamkey-ipc`）

- `FrontendEvent::Update(Box<UpdateView>)`：完整快照，变化时发送，`Sync` 时重发。
- `FrontendEvent::QuitForUpdate`：界面收到后立即退出，不再询问。
- 请求：`CheckForUpdate`、`StartUpdate { version }`、`RetryUpdate`、`UpdateWithoutFailed`、`CancelUpdate`、`SkipUpdate { version }`、`SetUpdateCheck(bool)`、`DismissUpdateResult`、`UpdateSeen { version }`（用户在窗口里看过这个版本，不再为它发系统通知）。

`UpdateView` 字段：本机版本 `current`、`auto_check`、`support`、`check`（`Never` / `Checking` / `UpToDate` / `Available` / `Failed(UpdateError)`）、`offer`（版本、日期、各语言更新内容、网页、是否被用户跳过）、`lead`（`Here` 或 `Host { name }`）、`computers[]`、`run`。

- `computers[]` 列出本机和已接入的电脑：`key`、`name`、`this`、`version`、`plan`（`Update`、`Current`、`Offline`（没连上，或还没回报版本，这次都不升级）、`Manual(UpdateSupport)`、`TooOld`（没有升级功能的旧版））、`stage`、`percent`、`error`、`needs_permission`。
- `run`：`version`、`started_by`、`phase`（`Preparing`、`WaitingForFiles`、`Blocked`、`Countdown { secs }`、`Installing`、`Finished`）。
- 有可升级的内容 = 至少一台 `plan = Update`。

## U05 新版信息（`roamkey/src/update/feed.rs`）

- `Feed::open(text, keys, seen_sequence) -> Result<Feed, FeedError>`：信封 → 大小（256 KiB）→ 签名 → 内容 → 序号，依次检查。签名内容 = `b"roamkey-update-feed-v1\n"` + `payload` 原文。
- `latest()`、`release(version)`；安装包按 `platform()` 从 `packages` 取，更新内容由界面按语言取。
- 非 https 地址、含路径分隔符的文件名、重复版本等使整份作废。

## U06 取新版信息（`roamkey/src/update/fetch.rs`）

- 同时请求两个地址，单个 15 秒超时；先通过 U05 的结果生效。需要指定版本时，先到的一份里没有该版本就继续等另一份；先到的一份写明它已撤下时直接采用。
- 都失败时：两边都是“内容不对”报 `BadInfo`，否则 `NoInfo`。

## U07 下载（同一文件）

- 多个地址时各取开头 256 KiB 试速，最多 4 秒，按速度排序；只有一个地址时不试。
- 20 秒没有数据、连接断开或返回错误就换下一个，用 `Range` 从断点继续；对方不支持续传则从头。连续两轮所有地址都没有带来新数据才报 `Download`；续传有进展时重新计轮，另有总次数上限。
- 超过 `size` 立即中止。完成后算 SHA-256；不符时删掉、换另一个地址从头再试一次，仍不符报 `Corrupt`。
- 重定向最多 5 次，只允许 https。进度每 1% 或每 500 毫秒报告一次。

## U08 安装（`roamkey/src/update/install/`）

- `support() -> UpdateSupport`：只读检查，不留文件。
- `preflight(package)`：系统版本、空间（安装包的 1 倍，加 400 MB）、写权限。
- `stage(package_file) -> Staged`：解开新版到应用旁边并核对发布者；失败时清掉。
- `launch_swap(staged, journal)`：写安装记录，启动替换步骤，然后由调用方退出本进程。
- 替换步骤：等所有从安装位置运行的漫键退出（10 秒后强制结束）→ 交换 → 启动 → 等确认 40 秒 → 失败则换回并启动旧版。入口是隐藏参数 `--roamkey-apply-update <安装记录>`，在其他初始化之前处理。
- `finish_startup()`：启动时处理上次留下的安装记录；`confirm()`：U09 条件满足时调用；清理不再需要的文件。

## U09 正常启动的条件

后台进入主循环满 3 秒；原来有界面时还要有一个界面连上。只对 `to_version` 等于自己版本的 `starting` 记录起作用。

已知限制（macOS）：替换步骤在等待确认的 40 秒内被强制结束（例如断电），而新版又恰好打不开时，没有程序再来换回旧版，需要重新安装。程序本身仍是完整的一份，符合 spec 的边界条件；FR-023 的自动恢复不包括这种情况。Windows 有登录后的修复步骤。

## U10 整组协调（`roamkey/src/update/group_run.rs`）

纯状态机，时间由参数传入，不做收发。阶段：

| 阶段 | 离开条件 |
| --- | --- |
| 准备 | 全部准备好 → 等文件；有失败或离线满 15 秒，且其余都有结果 → 停下 |
| 等文件 | 没有任何参加的电脑在传文件 → 倒数；有电脑离线或失败 → 停下 |
| 停下 | 重试（失败的 `attempt + 1`）→ 准备；先升其他 → 去掉失败的，继续；取消 → 结束 |
| 倒数 10 秒 | 归零 → 安装；取消 → 结束；有电脑离线、失败或开始传文件 → 退回停下或等文件 |
| 安装 | 其他电脑都回报“安装中”、或离线、或满 5 秒 → 写 D04，本机最后安装 |
| 重启后 | 每台：版本等于目标 → 完成；回报 `RolledBack` → 失败；满 180 秒没有连回来 → `Missing` |

- 本机也是参加者之一，走同一套要求与回报，不经过网络。
- 没有加入任何一组，或主控端不在线的被控端：参加者只有本机。
- 参加者在点击时确定：在线、`support = Yes`、版本低于目标。之后上线的不加入。

## U11 发版脚本（`scripts/release-update.py`）

- `keygen`、`publish`、`withdraw`、`verify` 四个子命令。下载点写在 `scripts/packaging/update-channels.json`，每个有 `enabled`，加入或停用 Gitee 只改这份文件。
- `publish`：检查安装包 → 上传到每个启用的下载点 → 从公开地址重新下载并比较 SHA-256 → 全部一致才生成、签名并替换新版信息 → 再取回来验签。任何一步不符即停，此前的新版信息不变。启用 Gitee 时，Gitee 上没有这个仓库或这个版本的标签就在上传前停下。
- 签名由 `roamkey/examples/update_feed.rs` 完成，私钥从 macOS 钥匙串经标准输入传入，不出现在参数和文件里。

## U12 文字与界面

- 新增语言文件 `update.ftl`，18 种语言齐全。
- 主窗口有一张升级卡片：提示、列出每台电脑、进度、倒数、停下时的三个按钮、结果。不弹窗、不抢焦点。
- 设置里“关于”一栏加“自动检查新版”开关和“检查新版”。
- 系统通知在界面窗口没有显示时每个版本最多一次。
