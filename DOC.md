# General Software Architecture

## Events

Each instance of roamkey can emit and receive events, where
an event is either a mouse or keyboard event for now.

The general Architecture is shown in the following flow chart:
```mermaid
graph TD
    A[Wayland Backend] -->|WaylandEvent| D{Input}
    B[X11 Backend] -->|X11Event| D{Input}
    C[Windows Backend] -->|WindowsEvent| D{Input}
    D -->|Abstract Event| E[Emitter]
    E -->|Udp Event| F[Receiver]
    F -->|Abstract Event| G{Dispatcher}
    G -->|Wayland Event| H[Wayland Backend]
    G -->|X11 Event| I[X11 Backend]
    G -->|Windows Event| J[Windows Backend]
```

### Input
The input component is responsible for translating inputs from a given backend
to a standardized format and passing them to the event emitter.

#### macOS 上用远程软件接管本机

跨屏后，远程软件向这台 Mac 注入键鼠事件时，RoamKey 会把识别出的首个事件留在本机，
显示光标，并通过 `AutoRelease` 结束转发、通知对端释放按键。远程指针触边时仍留在本机。
用实体鼠标再次跨屏即可恢复转发。

RoamKey 根据 macOS 提供的事件来源判断，无需配置软件名单。其他进程注入的事件和
未提供进程号的私有事件源都会触发接管，因此自动化工具模拟的输入也会留在本机。
RoamKey 自身回放的鼠标移动仍可触发跨屏返回。

如果远程软件通过虚拟 HID 模拟实体设备，系统可能只提供与本地键鼠相同的来源信息。
这时可先使用 RoamKey 的释放快捷键，默认同时按左 Control、左 Shift、左 Command 和左 Option。

双机复测时，两端各打开一个可编辑的文本窗口，分别用不同远程软件重复以下步骤。

1. 从甲机跨到乙机，不移回。远程控制甲机，单击定位、按住拖选、松开后再移动。
   甲机应停止拖选，乙机的插入点和选区应保持不变。甲机日志应出现一次`external input took over this machine`。
2. 再次跨屏，先用远程键盘输入文字，再滚动页面并将指针移到边缘。
   确认只有甲机响应。用实体鼠标从两端分别跨屏、输入文字并移回。
3. 在跨屏转发期间按住 Shift 或鼠标左键，断开连接后松开，重新连接。
   检查两端都能正常单击、输入小写字母和再次跨屏。

#### macOS 键盘留在主控机时的临时诊断

先停止输入敏感内容，记下发生时间和两台机器的角色。交接号比墙钟更可靠。两台机器的时区、时钟偏差可能不同。

**在用的旧版**可以在主控 Mac 的仓库根目录运行以下命令。需要可用的系统 Python 3 和已有的 RoamKey 日志目录。不要另起第二个主控进程。

```sh
/usr/bin/python3 -B scripts/diagnose-macos-routing.py --seconds 86400
```

终端打印进程号和该次文件路径。保持终端打开，按 Control+C 提前结束。默认 1800 秒，允许 1 到 86400 秒。每次在 `~/Library/Logs/RoamKey/` 新建权限 0600 的 `routing-*.jsonl`，到期或接近 16 MiB 停止。查完只删除该次文件。没有启动项。脚本不订阅键盘事件。

- `secure` 是主控机安全输入状态，约每 100 毫秒检查，变化时单独写一行。`owner` 是稍后查询到的占用进程号，空值表示未知或没有占用。持有者与实际收到键盘的应用可能不同。
- 每秒的 `sample` 记录已安装的 `/Applications/RoamKey.app` 的监听状态、进程号和最大采样间隔 `gap_ms`。`not_seen`、`ambiguous`、`unknown` 均不能证明监听已停。`motion` 只统计原日志的 `wp-motion` 行。禁用原有调试日志、跨过轮转、发生读取缺口或没有输出该行时，零不代表鼠标未动。
- `serial` 从已有的交接确认推断。启动最多回看 1 MiB，不把历史移动算入新样本。`source` 或 `missing` 后可能缺少交接，跨过交接的样本可能包含两段活动。原记录用 `at`，读取时刻用 `utc_ms`。`stop` 给出终止原因。缺少结束行时检查最后心跳，不把缺失当作正常。
- `internal=false` 表示脚本只能读系统状态和已有汇总，无法回填旧版没有记录的回调。需要确认哪个应用收到输入时，按对应主机的时间核对 WindowServer 投递目标，不收集键值。

**含内部诊断的主控版本**可在启动时给已有的 `ROAMKEY_LOG_LEVEL` 加上 `key_path=debug`，例如 `info,key_path=debug`。默认过滤器不开启此项，全局 debug 也会开启。恢复原过滤器并重新启动该版本后停止。输出复用主控端 `roamkey.log` 及其轮转策略，文件日志被禁用时只写标准错误。

1. 查找 `key_path`，用 `previous`、`serial`、`client`、`session` 对齐交接。交接变化、采到安全输入变化或间隔过长时额外输出。核对 `span_ms`、`max_gap_ms`，比采样间隔短的变化可能漏记。`secure=None` 表示未能查询。
2. `motion/down/up/flags` 是区间内接管时的移动、按下、松开、修饰变化计数。`down` 含自动连发。`pass_external` 是外部接管放行，`pass_tagged` 是带内部标记的放行，`local_route` 表示上层仍跨屏时回调已按本机处理。`blocked` 是回调要求阻断的按下次数，其中可能有已过滤连发 `filtered` 或转换失败 `unmapped`。`channel_ok/channel_closed` 是送入后端通道的结果。`disabled` 是接管时收到的停用事件数。不同计数跨采样边界可相差一次回调，需看相邻行。
3. `key_progress=Some((入队, 尝试发送, 已确认))` 是当前可靠交接中非修饰键按下的累计数。重复发送不重复计数，确认进入前重映射可能调整数量。`None` 表示没有当前可靠队列。交接收尾和断线以两端 `handover` 最终汇总为准。
4. 看到鼠标活动且按键为零，先核对主控机是否有系统投递。看到回调但进度不变，核对过滤、映射和通道。尝试发送领先确认时核对网络与接收端。回调决定不能证明系统最终去向，协议确认也不能证明具体控件收到了文字。

#### macOS 跨机拖放文件

参与拖放的 Mac 都要运行支持文件拖拽的版本。权限看每条连接的文件发送和文件接收开关（`file_send`、`file_receive`），与文字剪贴板开关无关。
要双向拖放，每台机器都要允许向对应设备发送文件、从对应设备接收文件。文件通过与键鼠服务同端口号的 TCP 连接传输。

1. 在 Finder 或桌面选中一个或多个本地文件、文件夹，按住鼠标左键，拖过配置好的屏幕边缘。
2. 跨屏后，光标旁会显示访达列表样式的小图标和圆角文件名标签。多选时会显示堆叠图标和总数。
   继续按住左键，移到目标目录或应用的文件接收区。
   由中间一台 Mac 控制左右两台时，也可以从一侧拖回中间，再拖到另一侧。
3. 松开左键开始复制。松开前按 Esc 取消。源文件保留，普通剪贴板不变。

松在访达窗口、文件夹图标或桌面上时，目的地在松手的一刻就确定，之后可以随意操作或关掉窗口。
辅助功能接口能认出文件夹就直接用；新系统的访达窗口已经不提供所在文件夹，这时向访达投递一个“文件承诺”
（`NSFilePromiseProvider`，`roamkey/src/file_transfer/finder.m`），访达告知目的地后答复“取消”，不留下任何东西。
数据先收进 `~/Library/Caches/RoamKey/drops/`，收完再放入（`place.rs`）：同盘直接改名；跨盘先复制到系统提供的
同盘临时目录再改名；exFAT 不支持排他改名，改为加锁确认没有同名后改名。同名文件保留原件，新文件名加序号。
目的地不在了、磁盘满了或放不进去时，文件在接收文件夹保留一天。
逐项放入的中途程序被结束时，已放入的都完整，剩下的同样保留一天，但在接收文件夹的 `.roamkey-` 隐藏目录里，下次启动不会提示。

拖到网页、聊天窗口时，RoamKey 会在文件到齐后在松手位置发起原生文件拖放。松手后可以移开鼠标。
传输期间再次点击、按键、滚动或切换目标窗口会取消投递，避免误发；文件保留一天，可以从传输小窗里打开。
**拖入应用为实验性功能。** 实际接收行为由目标应用决定，包括 Finder 的重名提示和聊天软件是否直接发送文件。
如果应用未确认接收且鼠标仍在原落点，RoamKey 会在 Finder 中显示临时副本。先确认应用里没有附件，再从 Finder
拖入。RoamKey 不会自动重发。
仅支持已有本地文件的拖拽。纯文本、网页链接、符号链接及包含符号链接的文件夹不受支持。
应用拖放缓存位于
`~/Library/Caches/RoamKey/drops/`，后续应用拖放会清理一天前的缓存。

协议通过 `CAP_FILE_DRAG_V1` 协商。双方支持 `CAP_DRAG_PREVIEW_V1` 时，经过已授权屏幕会传递首项文件名、
目录标记和总数，接收机用系统图标重建拖影。自定义图标、照片缩略图和源应用的精确排列不会跨机传输。
旧版只显示通用提示。松开时才向当前交接的目标发出文件请求。
从受控端返回时传递一次性标识，跨第三台时由控制端中转。协议不传递源机绝对路径。
单次跨屏拖拽最长 120 秒。文件传输失败时可查看 `~/Library/Logs/RoamKey/roamkey.log`。

三机复测时，先用包含中文名和嵌套目录的测试文件验证去程、回程以及左右两端互传。
对比文件内容，确认中间电脑没有额外副本。再验证同名落点、Esc 取消、断网重连、
拖动普通窗口、剪贴板粘贴和远程接管。应用测试应使用本地上传测试页或不对外发送的聊天草稿。

使用 `electron scripts/test-macos-file-drop.cjs` 可对构建后的调试程序做本地回归。
测试会短暂显示隔离的 Electron 输入框，检查指针偏移 80 点仍能在原位置读到一份完整附件，
并验证新操作和错误窗口会阻止投递。测试期间请让鼠标停在屏幕中间，不操作键鼠。

**传输小窗**（`window.m`、`transfers.rs`）。Mac 接收文件的进度、完成与失败由漫键自己的辅助进程显示
（`--roamkey-native-drop --transfers`），不走系统通知。后台经管道逐行发 JSON，小窗把点击传回来；
它反复起不来时退回系统通知。运行满 1 秒才显示。消息格式见 `specs/005-windows-file-transfer/contracts/interfaces.md` 第 9 节。

**在访达里粘贴**。拦下 ⌘V 后由辅助进程问访达“现在粘贴会放到哪里”（需要用户允许漫键控制访达），
得到文件夹就按上面的办法放入，不写剪贴板、不重放按键。最前面的不是访达、正在输入文字、用户不允许、
或那里不是磁盘上的文件夹时，走原来的流程（15 秒内自动粘贴，超过则提示再按一次；
这一次才询问用户并被拒绝的，不自动粘贴，一律提示再按一次）。

在 macOS 上可用以下命令离屏检查拖影尺寸、文件名截断、多选角标与屏幕边界。

```sh
clang -fobjc-arc -fblocks -framework AppKit -framework CoreText -framework ApplicationServices \
  -framework QuartzCore -framework UniformTypeIdentifiers scripts/test-macos-drag-preview.m -o target/test-drag-preview
target/test-drag-preview
```

#### Windows 跨机拖放与粘贴文件

> Windows 这一部分是新的。到目前为止，验证过的是编译、在 Windows 上跑过的单元测试（不含需要桌面的几项），以及 macOS 上能跑的共享部分，
> 没有在真实的 Windows 桌面上完整跑过。

协议没有变化：`CAP_FILE_DRAG_V1`、`CAP_DRAG_PREVIEW_V1` 在 Windows 上也写入 `PROTOCOL_CAPABILITIES`，
TCP 请求、`MHFILES1` 归档流、配置键都照旧。开关仍是每条连接的 `file_send`、`file_receive`。

**与旧版本共存。** 没有能力位的对端（旧版 Windows、Linux）仍显示“暂不支持”，键鼠与文字剪贴板不受影响。
新 Windows 与已有拖拽能力的旧 Mac 双向可用：发送端照发原名，改名只在接收端按本机规则做，
旧 Mac 作接收端不改名，超长名字按旧行为失败。

**试探窗口（采集端，`input-capture/src/windows/drop_probe.rs`）。** Windows 不提供“正在拖的是不是文件”
的查询，所以光标按着左键碰到边缘时，在光标下放一个 8×8 物理像素、置顶、不激活的隐藏窗口，
由拖拽源把数据交给它的 `IDropTarget`，读出 `CF_HDROP`。这件事在单独的 STA 线程里做，
钩子线程只投递线程消息、读原子量；不是文件、或 300 毫秒内没有 `DragEnter`，就不越界，按普通按压处理。
窗口在第一次 `DragEnter`、按压结束、自带的定时器到期或线程结束时消失，`Drop` 一律拒收。

**辅助进程（`roamkey.exe --roamkey-native-drop <模式>`，`roamkey/src/file_transfer/win_helper/`）。**
凡是要接触桌面的事都交给它，后台经标准输入输出与它按行协议对话（`helper_proto.rs`，UTF-8，
制表符分隔，路径里的 `%`、制表符、换行写成 `%25`、`%09`、`%0A`、`%0D`）。后台对它 `kill_on_drop`；
标准输入关闭、父进程退出或 3750 秒后它自己退出。模式：

- `--preview`：拖影窗口，标准输入写数量、是否文件夹、名称；父进程退出、被结束或约 121 秒后消失。
- `--session [x y]`：判定落点并投递。回出 `target folder|app|none`；落点是程序窗口时才装只计数的键鼠钩子
  （不记录按键与位置，一律放行），文件到齐后收到 `deliver`，只有计数没变、前台窗口没变、光标距松手点不超过 8 像素、
  悬停至少 200 毫秒时才用 `DoDragDrop` 投递，结果是 `accepted`、`not_accepted`、`input_changed`、
  `moved_away`、`window_changed`、`timeout`、`elevated`、`error` 之一；投递最长 4.5 秒。
- `--reveal`：在资源管理器中选中显示。

辅助进程只接受接收文件夹之内的路径。纯函数（会话状态机、窗口分类、路径核对）在
`helper_proto/rules.rs`，所有系统都能测。

**发布方式。** 落点是文件夹时，先在落点目录下建隐藏的暂存目录收齐，再逐项用
`MoveFileExW`（不带替换标志）移进去；目标已存在就换 `names::numbered` 的序号名，最多 1000 次，
原有文件不动。落在程序窗口、“这里放不了”、窗口权限更高、传输期间有新操作或光标已离开时，
文件留在 `%LOCALAPPDATA%\RoamKey\Cache\drops\` 下的子目录里，并经辅助进程在资源管理器中显示；
超过一天的子目录在下一次拖放时清理。暂存目录删不掉（杀毒软件占用）时重试约 10 秒，
再不行写入待清理清单，下次启动时再删。粘贴暂存在 `%LOCALAPPDATA%\RoamKey\Cache\received\`
（原来是 `%TEMP%\roamkey\received`），保留最近两份。放进暂存的名字先按 Windows 规则改写
（非法字符换 `_`、保留名加 `_`、去结尾空格与句点、截短、不分大小写的重名加序号、NFD 转 NFC），
最终路径超过 259 个 UTF-16 单位整次失败，不启用 `\\?\` 长路径。
改名在 `names.rs`，失败分类与通知文字在 `failure.rs`，都在所有系统上编译。

**粘贴。** 采集端的键盘钩子在已布防、没有在抓取时拦下纯 Ctrl+V（不带 Shift、Alt、Win），
触发下载；下载在 15 秒内完成才由 `post_paste_shortcut` 重放 Ctrl+V，否则只通知。文件列表用 `arboard`
写进剪贴板。带 `CANCEL_TAG`、`PASTE_TAG`、`WINDOWS_EMULATION_TAG` 的注入事件不再被拦。
下载期间用户又复制了别的东西，收到的文件不再放上剪贴板，只写日志（Mac 上原来会覆盖，这是行为变化）。
Windows 不建符号链接，也不打包符号链接与目录联接：接收时跳过并通知，作来源时不发并在来源电脑上通知，
整次不失败。拖拽里有任何链接则整次不传输。

**超时。** 文件流只计“在等对方”的时间，本机写盘慢、中转时另一段慢都不算：
平时读 30 秒没有数据即判为连接中断；归档的第一个数据最长 120 秒（来源端先试着打开文件，
让系统授权提示在这段时间内弹出）；写方向 300 秒，断网由接收端发现。这套超时 Mac 之间同样生效
（原来拖拽 1 小时、粘贴没有超时）。另有：辅助进程判定落点最长 5 秒，后台等它最长 10 秒；
整次拖拽携带最长 120 秒（`file_drag.rs` 的 `CARRY_LIMIT`）。
来源是只在云端的占位文件，系统下载超过 120 秒才给出第一块数据时会被判为连接中断。

**测试接缝。** 都只在显式设置时起作用，`scripts/dev-instance.sh` 原样传给实例。

| 编号 | 环境变量 | 作用 |
|---|---|---|
| L09 | `ROAMKEY_TEST_DROP_DIR=<目录>` | 接收拖拽时不判定落点、不起辅助进程，一律当作在这个文件夹里松手。所有系统 |
| L10 | `ROAMKEY_FAKE_CLIPBOARD=<目录>` | 剪贴板换成该目录里的 `text` 与 `files`（每行一个绝对路径，UTF-8），不读写系统剪贴板；文件通告照常布防；重放粘贴键改为在 L11 记 `paste_replayed`，并把下载好的路径写进 `files`。启动时日志有 `clipboard replaced by ROAMKEY_FAKE_CLIPBOARD (test isolation)`。`ROAMKEY_NO_CLIPBOARD`（L04）同时设置时以 L04 为准。在与别人共用的电脑上跑测试实例时必须设 L04 或 L10 之一 |
| L11 | `ROAMKEY_TEST_FILE_LOG=<文件>` | 文件传输的里程碑逐行写成 JSON 追加到这个文件，只写类别与数量，不含路径、文件名、电脑名 |
| L13 | `ROAMKEY_TEST_TRANSFER_WINDOW=<程序>` | 用这个程序代替传输小窗，标准输入收消息、标准输出发操作。不设时测试实例不显示小窗。仅 macOS |
| L14 | `ROAMKEY_TEST_PASTE_DIR=<目录>` | 把这个目录当作访达答复的文件夹，不去问访达。仅 macOS |

L11 的 `kind`：`preview_shown{count}`、`preview_hidden`、`drop_target{target: folder|finder|app|none|test_dir}`、
`paste_target{target: finder|not_finder|editing|denied|no_folder|error|test_dir}`、`cancelled`、
`receiving`、`delivered{count, renamed, skipped_links}`、`failed{failure, reason?}`
（`failure` 为 `connection_lost`、`no_space`、`not_writable`、`cannot_drop_here`、`not_accepted`、
`target_elevated`、`path_too_long`、`other`）、`notice{notice, ...}`、`paste_replayed`、`drag_blocked`。
每行另有 `t_ms`（进程内首条记录起的毫秒数）。`drag_blocked` 由 dummy 采集后端直接追加到同一个文件，
`t_ms` 从它自己的第一条记录起算。`scripts/dev-instance.sh` 设了 L10 时不加 `ROAMKEY_NO_CLIPBOARD=1`，
改为在日志里找上面那一句，找不到就停掉实例；与 `ROAMKEY_DEV_REAL_CLIPBOARD=1` 同时设置时拒绝启动。

dummy 采集脚本（`ROAMKEY_DUMMY_SCRIPT`）的文件拖拽指令，只影响下一次碰边，不向系统要拖拽，也不发真的 Esc：

```text
dragfiles <path>[|<path>...]       # 之后的 begin 视为“按着这些文件越过边缘”；路径是绝对路径，用 | 分隔，可含空格
dragfiles-back <path>[|<path>...]  # 同上，但这次按压是替主控端回放的：碰边时把文件交还主控端
dragtext                           # 之后的 begin 视为“按着的不是文件”：不越界，L11 记一条 drag_blocked
drop                               # 松手；带着文件时发 FileDrop，没有时等同于 button 272 up
```

Esc 用 `key 1 down` / `key 1 up`。被控端收到的粘贴键来自主控端脚本里的 `key 29 down`、`key 47 down`、
`key 47 up`、`key 29 up`（Ctrl+V，Linux 键码）；Mac 被控端用 `key 125`（Meta）。示例（两份隔离实例，
路径用示例值）：

```text
# 主控端脚本（ROAMKEY_DUMMY_SCRIPT 指向它）
dragfiles /tmp/sample-tree
begin right 0.5
move 5 0
drop
```

```sh
# 被控端实例：不判定落点，一律放进这个文件夹，并记录里程碑
ROAMKEY_TEST_DROP_DIR=/tmp/sample-drop ROAMKEY_TEST_FILE_LOG=/tmp/sample-file.log \
  scripts/dev-instance.sh start sample-b 4253
```

在拖拽进行时 `drop` 之前发 `key 1 down`、`key 1 up` 可测 Esc 取消：L11 里没有 `drop_target`，文件夹不变。
预先在落点放一个同名项，再拖一次，应得到 `sample-tree (1)`，原有的不变。

Windows 的完整复测仍需要可以操作桌面的 Windows：试探窗口、拖影、落点判定、向程序窗口投递、通知气泡
都要在真实桌面上看。只能经 SSH 跑不带界面程序的机器只能验证协议、文件处理和 L09–L11 路径。

### Emitter
The event emitter serializes events and sends them over the network
to the correct client.

### Receiver
The receiver receives events over the network and deserializes them into
the standardized event format.

### Dispatcher
The dispatcher component takes events from the event receiver and passes them
to the correct backend corresponding to the type of client.


## Requests

// TODO this currently works differently

Aside from events, requests can be sent via a simple protocol.
For this, a simple tcp server is listening on the same port as the udp
event receiver and accepts requests for connecting to a device or to
request the keymap of a device.

```mermaid
sequenceDiagram
    Alice->>+Bob: Request Connection (secret)
    Bob-->>-Alice: Ack (Keyboard Layout)
```

## Frontend and daemon messages

The GUI and the daemon talk over the local IPC socket using the types in
`roamkey-ipc/src/lib.rs`. The sharing, file-transfer and login settings use these
messages.

Requests (`FrontendRequest`), frontend to daemon:

| Request | Effect |
|---|---|
| `SetClientFileSend(handle, bool)` | `file_send` of an outgoing client |
| `SetClientFileReceive(handle, bool)` | `file_receive` of an outgoing client |
| `SetIncomingPeerFileSend(fingerprint, bool)` | `file_send` of an authorized incoming peer |
| `SetIncomingPeerFileReceive(fingerprint, bool)` | `file_receive` of an authorized incoming peer |
| `SetLaunchAtLogin(bool)` | Setting `launch_at_login`; the daemon updates the login item and answers with `LaunchAtLogin` |

Each change takes effect at once, is written to `config.toml`, and is echoed back
as the client's state or the authorized-peers table. The text switches keep
their own requests (`SetClientClipboardSend` and friends).

The arrangement canvas adds these requests, all handled by the host's group state
(`roamkey/src/group.rs`): `AllowDevice(fingerprint)`, `AllowDeviceAt { fingerprint, cell, push }` and
`IgnoreDevice(fingerprint)` for a computer in `WaitingApproval`; `ArrangeDrop { key, cell, push }` (a tile was dropped
on a cell, or, with the optional `push`, between two computers, the side named
by `push` making room; the daemon checks the cell and the push again against the
allowed drop targets);
`ArrangeStep { key, dir }` (one cell by arrow key or tile menu; answered with the new
arrangement, or with a "no room" notice); `RemoveDevice { key }`;
`IdentifyDevice { key }`; and, on a controlled computer, `TakeOverHost`. A
manual connection without a fingerprint cannot be removed this way (the daemon
ignores the request); it is deleted in Settings.

Events (`FrontendEvent`), daemon to frontend:

| Event | Meaning |
|---|---|
| `LaunchAtLogin(bool)` | Whether RoamKey is registered to start at login. Sent on sync and after `SetLaunchAtLogin` |
| `LocalFileTransfer(bool)` | Whether this device supports file transfer. Sent on sync |
| `IncomingPeerFileTransfer { fingerprint, supported }` | Whether an incoming peer supports file transfer. `Some` after its handshake, `None` once when it disconnects |
| `FileTransferNotice(FileTransferNotice)` | `PeerUnsupported { peer }`: files were dragged towards a peer without file transfer. `LocalUnsupported { source }`: a peer copied files that this device cannot take, sent once per offer |

For outgoing clients the same answer travels in `ClientState::file_transfer_supported`
(`Option<bool>`, `None` until the handshake). Support is decided by the daemon from
the peer's capability bits (`CAP_FILE_DRAG_V1`, see `file_transfer::peer_supports_file_transfer`);
a platform gains file transfer by advertising that bit in
`roamkey_proto::PROTOCOL_CAPABILITIES`, which currently happens on macOS and Windows.
The frontend never looks at capability bits. A `PeerUnsupported` notice also
produces a system notification on macOS (`roamkey/src/notify.rs`). On Windows the daemon
has no notification of its own: `notify` sends the text to the frontend as
`FrontendEvent::DesktopNotice(String)`, which shows it as a tray-icon balloon
(`roamkey-gtk/src/windows_tray.rs`, text cut to 255 UTF-16 units). Without a frontend the
log gets a fixed English line without the text, which can contain file and computer names.

`ClientConfig::new_connection()` and `IncomingPeerConfig::new_authorized(description)`
build the initial value of a new connection or authorization with all four sharing
switches on. The `Default` implementations stay all-off, because older stored
formats deserialize through them. Authorizing a fingerprint that already exists only
updates its description.

## Sharing permissions

Text and files are checked against different switches, and each direction is
checked on its own side:

| Content | Outgoing (we send) | Incoming (we accept) |
|---|---|---|
| Clipboard text | `clipboard_send` | `clipboard_receive` |
| File offers, file pulls, file drags | `file_send` | `file_receive` |

Both switches exist per outgoing client (`ClientConfig`) and per authorized incoming
peer (`IncomingPeerConfig`). For an incoming peer, `*_send` governs what is sent back
over its inbound connection and `*_receive` what is accepted from it. The checks are
in `roamkey/src/emulation.rs` (`incoming_may_send`, `incoming_may_receive`, which
pick the key from the `ClipboardPayload` variant) and `roamkey/src/service.rs`
(`handle_clipboard_received` for frames from outgoing clients, `handle_file_pull`,
the drop handling), plus `RoamKeyConnection::may_send_drag` / `may_receive_drag` for
drags. A pull for files we offered is allowed only while `file_send` is on.

On top of these switches, a connection that discovery created (`managed`) carries no clipboard text or file traffic in either direction until `ClientConfig::entered` is true. A connection created by the user adding the computer (`AllowDevice` or `AllowDeviceAt`) starts with `entered = true`; an older discovery connection gets it once the pointer has entered it. See [Data gate](#data-gate-for-automatic-connections).

`config.toml` serialization: the file keys are always written; a stored entry without
them takes the clipboard value of the same entry once on load (`TomlClient` to
`ClientConfig` in `roamkey/src/config.rs`, and the `Deserialize` implementation of
`IncomingPeerConfig`). Top-level `launch_at_login` (absent means true, only `false`
is written) and `firewall_prompted` (absent means false, only `true` is written)
live in the same file.

## Discovery, joining and trust

This is how a host finds computers, how a computer decides to join a host, and
what each side remembers. The user-facing description is in
[the guide](./docs/GUIDE.md#getting-started). The state logic is plain code that does
not touch the network or the clock: `roamkey/src/roles.rs` (the join decision) and
`roamkey/src/group.rs` (the host and controlled state). `roamkey/src/service.rs`
feeds it events and carries out its actions.

### What a computer announces

Each RoamKey instance announces itself over mDNS (`_roamkey._udp.local.`) with
these TXT keys. `primary` and `if_<ip>` existed before; the rest are new.

| Key | Content |
|---|---|
| `v` | Version of the announcement, `1` |
| `fp` | Certificate fingerprint, the identity of the computer |
| `name` | Computer name (UTF-8; cut at a valid character boundary so one entry stays within 255 bytes) |
| `os` | `macos`, `windows` or `linux` |
| `role` | `standby`, `host` or `member` |
| `owner` | Fingerprint of the host this computer belongs to, empty when none. A host always announces it empty |
| `join` | `auto` (may join automatically), `ask` (**Ask before joining a host** is on), `off` (the user pressed **Disconnect**) |
| `wp` | Wallpaper colour blocks: 161 characters, a format character `1` followed by 160 base64url characters for 8 x 5 sRGB blocks (120 bytes, row by row, R, G, B). Any role writes it. Left out when the wallpaper cannot be read or when the record would exceed the budget below; a reader that cannot parse it treats it as absent |
| `r` | Discovery round of a host, decimal `u32` (see [Discovery rounds](#discovery-rounds)). Only a host writes it, and only once a round number exists. A reader that cannot parse it reads 0 |
| `primary`, `if_<ip>` | Addresses. With `v` present, `primary` is the local-network address described under [Name and address](#the-name-and-address-shown-on-this-computer) |

`v` stays `1`: `wp` and `r` are optional keys and readers ignore keys they do not
know. `name` is cut to 63 bytes in the announcement, again at a valid character
boundary.

**Size budget.** An announcement over about 1500 bytes is split at the IP layer,
and split multicast is often dropped whole on Wi-Fi, which would break discovery
itself. Before registering, the total TXT size is estimated (each entry counts
`1 + len(key) + 1 + len(value)` bytes) and `wp` is left out, with a log line, when
the total would pass 900 bytes (`TXT_BUDGET` in `roamkey/src/discovery.rs`).
Nothing else is ever dropped, because peers draw a gradient tile without `wp`.

**Sharp wallpaper picture.** The `wp` blocks are only the fallback. A host shows
the real wallpaper from a separate, private picture (JPEG, longest side at most
640 pixels, at most 512 KB, sRGB, rotated upright; `roamkey-ipc/src/picture.rs`,
contracts V13, 5.2 and 5.8, research R16). It comes from the same decode as the
blocks (JPEG quality 80, lower only when the result is over the size limit) and
never goes into the announcement, a log or a file. Its id is the FNV-1a 64-bit
hash of the bytes (0 becomes 1).

- *Request.* File channel (TLS over TCP, same port number as the input
  connection), request kind `REQ_WALLPAPER_V1 = 4`; the header is the usual
  `STREAM_MAGIC`, kind `u8`, id `u64`, the id being the `Picture::id` the host
  holds (0 for none). Answers: `STATUS_DENIED`; `STATUS_OK` + `0` (no
  wallpaper); `STATUS_OK` + `1` (unchanged); `STATUS_OK` + `2` + length `u32`
  big-endian + JPEG. The requester refuses a length over `PICTURE_MAX_BYTES`
  without reading it, discards a picture that does not decode completely or
  is over 1024 pixels on a side, and gives up after 15 s. One request at a
  time per computer.
- *Capability.* `CAP_WALLPAPER_V1 = 1 << 6` in the Hello, set on every
  platform. A host only asks a computer that announced it; an older build drops
  the connection on an unknown request kind, so the bit has to be checked
  first.
- *Who is refused.* The server side answers only a peer whose certificate is
  authorized **and** that has an established incoming session with this
  computer right now (the service keeps that list and removes the peer when the
  session ends). Certificates that are not authorized (a computer waiting to
  be added, controlled computers among themselves) already fail the TLS
  handshake; an authorized peer that is not connected gets `STATUS_DENIED`. `file_send` and `clipboard_send` do not apply.
- *When the host asks* (`roamkey/src/pictures.rs`). Only a host with at least
  one frontend connected, and only a computer whose session announced the
  capability. On connect, when a frontend connects, when the computer's `wp`
  blocks change, and otherwise every 30 s (the id of the held picture goes
  along, so "unchanged" costs two bytes). One failure is logged, repeats are
  not; the old picture stays and the next try follows in 30 s. The held picture
  is dropped when the computer is removed from the arrangement, when it answers
  "no wallpaper", and when this computer stops being the host; it is kept while
  the computer is offline.
- *Frontend.* `FrontendEvent::WallpaperPicture { fingerprint, picture }` (V13)
  is sent on Sync (this computer's own and every one held) and whenever one
  changes; `None` makes the tile fall back to the blocks or the gradient. Only
  the main window takes it. The picture is processed once, in
  `roamkey-gtk/src/wallpaper_art.rs`, away from the main thread: cropped to the
  tile's aspect ratio, scaled to 2x the tile, a blurred copy made from it, and
  the darkness of the text shade computed per row (white text keeps a contrast
  of at least 4.5:1). A frame then only pastes textures; hovering fades the
  blurred copy in over 200 ms (`adw::TimedAnimation`, which jumps to the end
  when the system turns animations off).
- *Frontend socket.* `roamkey-ipc/src/listen.rs` gives every frontend its own
  write task and queue; `broadcast` only queues and no longer waits. A frontend
  more than 16 MB behind (`MAX_BACKLOG`) is disconnected and can connect again.
  A full Sync with the pictures of 20 computers is about 2 MB.

**Re-announcing.** Besides the usual "only when the content changed" rule, a new
wallpaper forces two more registrations 20 s and 40 s after the change, even if
the content is the same. The service looks at the wallpaper source (path,
modification time and light or dark) every 20 s and decodes only when it changed,
so a new wallpaper reaches the host in about 20 s. The wallpaper is never read from the
Desktop, Documents or Downloads folders, iCloud, other apps' containers or
volumes under `/Volumes` and `/Network`, so that macOS does not show a
permission prompt (`wallpaper::resolve_readable`); such a computer announces no
`wp`.

**Wallpapers with a light and a dark version.** The tile shows the version that is
on the desktop, and follows a switch at the next look at the source.

- *macOS.* The user's fixed choice from System Settings wins, otherwise the system
  setting (`AppleInterfaceStyle`) decides. The choice is read from the wallpaper
  `Index.plist`; if it cannot be read, or desktops with the same wallpaper differ,
  the system setting is used. In an HEIC with several pictures the numbers of the
  light and the dark one come from its `apple_desktop` metadata (`apr`, `h24`,
  `solar`); without a usable mark the main picture is taken. For a `.madesktop`
  file the `<name> Light` or `<name> Dark` picture next to its thumbnail is used if
  there is one. Wallpapers that change with the time of day are not followed
  through the day; only their light and dark pictures are used.
- *KDE Plasma.* For a wallpaper package with `contents/images_dark`, a `#light` or
  `#dark` at the end of the configured address wins; otherwise the window
  background in `kdeglobals` decides, by the same rule as Plasma. Without colours
  in that file it counts as light.
- *GNOME* has a setting of its own for the dark picture, which is used. *Windows*
  has no such wallpapers.

The instance name is the host name plus the first 8 characters of the
fingerprint, so two computers with the same host name, or two instances on one
computer, do not overwrite each other. The port is in the SRV record.
A manual connection takes the announced addresses of the computer with the same
`fp`, whatever its host name is now; the user's own addresses are kept. Only when
the connection or the announcement has no fingerprint is the SRV target (without
the trailing `.local.`) compared with the host name of the connection. The
registration is only renewed when its content changed, so peers do not see a
withdraw and re-announce every 30 seconds. The one exception: the mDNS library
looks for new local addresses every few seconds and does not announce a service on
an address it does not know yet, so the same content is registered again once the
library reports one of its addresses (`spawn_address_watch`).

An announcement without `v` (an older version) or with an unknown `v` is only
used to add addresses to a manual connection; it takes no part in discovery or
joining. An announcement whose `fp` is not a valid fingerprint is ignored, and
so is your own. Fingerprints are accepted in one form only: 32 pairs of
hexadecimal digits separated by colons, lower-cased.

Turning **mDNS Discovery** off (`mdns_discovery = false`) disables all of this.

### How a computer decides to join

The controlled side decides, never the host. The rules are evaluated top to
bottom in `roles::decide_join`:

| This computer | Hosts it sees | Result |
|---|---|---|
| is a host | any | nothing; a host never joins a host |
| has pressed Disconnect (`suspended`) | any | nothing; if its own host is present, offer "Reconnect" |
| belongs to a host | that host | nothing to decide: the authorization already exists; the host connects once the user has allowed this computer on the host (see [How a host connects](#how-a-host-connects)) |
| belongs to a host, but the authorization was removed | that host | offer "Reconnect" (an authorization the user deleted is not silently restored) |
| belongs to a host | someone else | ask whether to join it instead |
| belongs to none | exactly one, and no other host seen this run | join it (ask first when `require_join_confirm` is on) |
| belongs to none | exactly one, but two or more seen this run | ask whether to join it (`JoinPrompt::Confirm`) |
| belongs to none | two or more | let the user choose; declining one does not turn the others into an automatic join |

"Belongs to a host" means `owner` is set. For a configuration written before
owners existed, any authorized fingerprint counts, so such a computer asks before
joining any other host. A host that the user declined is not asked about again
until RoamKey restarts.

**Hosts seen this run.** Announcements are unauthenticated, so a host that
looks alone may be alone only because others were made to look gone. A computer
with no owner and no legacy authorization therefore records every host
fingerprint it sees in `Group::hosts_seen`, up to `roles::MAX_REMEMBERED_HOSTS`
(32). Past the limit `hosts_seen_full` is set and the count handed to
`decide_join` as `JoinContext::hosts_seen` is `MAX_REMEMBERED_HOSTS + 1`. In
`decide_join`, `seen_several = hosts_seen.max(hosts.len()) > 1` turns the single
host case into a prompt, the same as `require_join_confirm`. The set lives only
in memory: a restart clears it, and hosts seen while the computer had an owner
are not recorded. `JoinHost` and `Reconnect` requests from the user do not go
through this rule.

**Observation period.** Any decision about a host that is not already trusted
waits 3 seconds (`roles::OBSERVATION_MS`), counted from when the earliest such host
started announcing the host role. This way, two computers becoming hosts at
almost the same moment are both seen before anything happens. The host this
computer already belongs to takes effect immediately.

The only path that grants control without asking is: no owner, no old
authorization, not disconnected, **Ask before joining a host** off, exactly one
non-declined host in view when the observation period ends, and no other host
seen since start-up. When it fires the
computer writes the host's fingerprint to its authorized list (with the sharing
defaults of a new authorization), records `owner` and `owner_name`, sets its role
to `member` and updates its announcement.

**Disconnect** removes that authorization, closes the host's established
incoming connections and aborts its running file transfers, sets
`suspended` and returns to standby, but keeps `owner` so "Reconnect" can be
offered. When joining another host, the previous one is revoked in the same way
first. The listener also re-checks the authorized list when it accepts a
connection, so one that was mid-handshake when the authorization was removed is
refused.

**Revoking access.** Removing an authorization closes that fingerprint's
inbound sessions and aborts its file transfers at once, whichever way it
happens: `Service::revoke_access` does it. It is called when the user removes the
key (`FrontendRequest::RemoveAuthorizedKey`, only when the key is no longer
allowed afterwards), when the group state asks for it (`Action::CloseIncoming`,
as for **Disconnect** and switching hosts), and when a reloaded configuration
file lacks a fingerprint the old one had (`revoked_fingerprints`, compared in
normalized form so a re-cased key is not a removal).

### How a host connects

A host builds an automatic connection only for a computer whose announcement says
`owner` equals the host's own fingerprint and whose role is not `host`, **and**
that the user has allowed. The record of an allowance is the connection itself:
a `[[clients]]` entry carrying that computer's fingerprint (`managed = true`);
there is no separate list.

A computer that says `owner` is the host's fingerprint but has no such connection
is not dialed. It appears in the host's device list with the status
`DeviceStatus::WaitingApproval` ("Waiting to be added"), with no handle
and no side, and the GTK frontend shows it as a card in the **Computers waiting
to be added** section; the user drags the card into the arrangement to add it,
or closes it (**Don’t Add**). Nothing is sent to it: no
connection, no input events, no clipboard text, no file notices, and anything it
sends toward this computer's clipboard is not accepted, because there is no
session for it.

Three frontend requests act on it, all keyed by the normalized fingerprint:

- `AllowDeviceAt { fingerprint, cell, push }` (Q17). Sent when a card is dropped
  on the arrangement. Same precondition and same steps as `AllowDevice`, except
  that the computer is placed by `Arrangement::apply_entry` with the dropped
  `DropTarget { cell, push }` (a free cell next to a computer, or between two
  computers with `push` naming the side that makes room) instead of the automatic
  cell. A target that is no longer valid falls back to the nearest legal spot.
  Ignored, with a log line, for anything not in `WaitingApproval`.
- `AllowDevice(fingerprint)` (Q14). Now sent by the card's **Add** menu item.
  Only for a fingerprint currently in
  `WaitingApproval`. It creates the automatic connection with `entered = true`
  (`ClientManager::add_managed_connection` takes an `entered` argument), inserts
  it into the arrangement at the free cell nearest to the host that touches a
  computer already there (`Arrangement::insert`; computers allowed one after the
  other land in that order), enables it, saves the configuration, and the tile
  goes Connecting, then Connected. There is no "waiting to be arranged" state any
  more and no limit on the number of computers. While the claims for that fingerprint are
  disputed (see [Offline](#offline)) it can be allowed, but no connection is made
  until the dispute ends.
- `IgnoreDevice(fingerprint)` (Q15). Sent by the card's close button and its
  **Don’t Add** menu item. Only for a fingerprint currently in
  `WaitingApproval`. It adds the fingerprint to `Group::dismissed`, the set that
  also holds computers the user removed from the canvas or whose connection the
  user deleted; the entry leaves the device list and nothing is sent to that
  computer. The set is cleared by **Discover** and by becoming a host (both start
  a round), and it is written to the configuration (`dismissed`), so it survives a
  restart.

The host window draws `WaitingApproval` entries as cards below the canvas (a
`DeviceTile` in the canvas size with the advertised, blurred wallpaper). It does
not draw `WaitingConfirm` entries at all; they are still part of the device list.

A waiting entry survives a short withdrawal of the computer's announcement. The
rows without a connection (`WaitingApproval`, `WaitingConfirm`) and
`awaits_approval` use `Peer::online`: advertising, or withdrawn less than
`OFFLINE_GRACE_MS` (10 s) ago, the same grace a connected computer already had.
Within that time the entry is unchanged and no new device list is sent; after it
the entry is dropped. An `AllowDevice` during the grace is recorded and the entry
shows Connecting without a side, but the connection is only created once the
computer advertises again: `reconcile_host` still requires `peer.present`, so the
grace never widens what the host dials. This exists because the mDNS library
checks the local interfaces every five seconds and, when the addresses of one
change, reports every service learned through it as removed and resolves them
again about a second later (occasionally not at all until a new query).

For the same reason the daemon asks the network again by itself after a
withdrawal: `discovery::RequeryAfterGone` schedules one `Discovery::rediscover()`
1.5 s after the first `Gone` of a burst (run from the 500 ms group tick, so
1.5–2 s in practice), never closer than 10 s to the previous automatic one, and
not while discovery is off. It is not a **Discover** round: the ignore set is
kept, no round starts, and nothing is shown. Controlled computers do the same.

When a computer is resolved again its address list is incomplete for a second or
two (the preferred IPv4 address first, the IPv6 addresses later), and the host
gets an `UpdateClientAddress` for each step. Such an update only replaces the
candidates the dialer tries next time. It does not close an established
session: that session was verified by fingerprint when it was dialled and may
run over an address the incomplete list lacks. Only a changed port closes it at
once, because then the peer restarted or moved its listener
(`readdress_requires_reset` in `service.rs`). A peer that really moved to
another address is noticed by the connection's ping timeout within a few
seconds and redialled from the new list.

The other place that closes a healthy session on purpose is the `Fastest`
connection mode (the default): every ~5 s the service probes each candidate
address, and a candidate that beats the active path three times in a row makes
`maybe_upgrade_fastest` reset the connection so the redial picks it. A reset
releases capture, which throws the pointer back to this computer, so two guards
apply (`pointer_on_client` and `fastest_switch_allowed` in `service.rs`):

- No switch while the pointer is taken to be on that client. The service only
  learns of an entry (`ClientEntered`), not of a plain release, so "on that
  client" means: capture last entered this client, on the session that is still
  current, less than `CAPTURE_TARGET_MAX_AGE` (1 h) ago. A closed or replaced
  session, a disabled capture backend, a pointer handover from another peer,
  re-enabling capture and deactivating or deleting the client all end it early.
- At most one switch per client every `FASTEST_SWITCH_COOLDOWN` (5 min), so two
  paths that keep overtaking each other cannot make the connection flap.

While either guard holds, the streak is cleared; a switch then needs three fresh
wins. A switch that lands in the few tens of milliseconds before
`ClientEntered` is handled still drops that entry.

A request for a fingerprint that is not waiting (the computer left more than the
grace ago, already has a connection, no longer names this host, or this computer
is not a host) does nothing except write a log line. Becoming not-a-host clears every waiting entry.
There is no command-line equivalent.

Because the allowance is the connection, deleting the connection in Settings
withdraws it; the computer is waiting again after the next **Discover** or the
next time this computer becomes a host. A computer whose certificate fingerprint
changes is a new computer and is asked about again. The host window not being
visible changes nothing: no window is raised and no notification is sent.

What follows describes a computer that has been allowed:

- The connection takes its address and port from the announcement and follows
  them when they change. A computer is recognised by fingerprint, so a new
  address keeps the same tile, side and settings.
- A new computer is placed by the arrangement rules (see
  [Arrangement and crossing several computers](#arrangement-and-crossing-several-computers)),
  not on a side.
- `join = off`, or an announcement that now names another owner or the host role,
  switches that connection off and the tile reads Disconnected.
- A manual connection that has no fingerprint is claimed rather than duplicated:
  an enabled one with the same host name or an overlapping address gets the
  fingerprint once the peer connects and presents that same fingerprint.
- After the handshake and before the connection is registered, the host compares
  the peer's certificate fingerprint with the recorded one. A mismatch drops the
  dial, shows the tile as Offline and logs a warning; the dial is retried with the
  usual back-off. Connections without a recorded fingerprint are not compared.
- Whenever this computer is a host, every 500 ms it asks each enabled but
  unconnected connection to dial in the background, under the usual back-off
  (before, the dial happened on the first event sent). Other roles keep the old behaviour, and a computer that is
  not a host switches its automatic connections off.
- A connection the user deleted (in Settings, in the file, or by **Remove** on
  the canvas) is not re-created by the host until **Discover** is pressed or the
  computer becomes a host again (`Group::dismissed`, saved as `dismissed`, so a
  restart does not clear it). After that it waits for the user to add it
  again, because deleting the connection withdrew the allowance.
- Announcements are reduced per fingerprint by `discovery::ClaimBook` (see
  [Offline](#offline)). When the claims for one fingerprint disagree, the
  advertisement carries `Advert.disputed = true`. `reconcile_host` skips such a
  computer: it creates no connection, claims no manual connection, does not
  update the address and does not switch the connection off. An existing
  connection stays as it is. `Group` logs the start and the end of a dispute once
  (`disputed_warned`).
- A computer that changed its network and host name can leave its old announcement
  behind, which disputes the new one. So when a dispute starts, the instances
  claiming the fingerprint are asked to confirm themselves (`DisputeChecks`);
  one that does not answer within 10 seconds is dropped, which ends the dispute.
  The checks are limited in number and rate, because announcements can be forged.

A computer that already belongs to the host but is not connected yet has no new
state. Its title changes from "Connecting to the host…" to "Waiting for the host
to connect" (key `controlled-connecting`), with a line under it, "On “<host>”,
drag this computer into the arrangement" (key `controlled-approve-hint`). It cannot tell whether the host has not dialed
yet, is waiting for the user to add it, or has no free side, so the line applies
to all three.

The host side still believes unauthenticated announcements, so a device can still
appear as a card, and an announcement flood can fill the section (denial of
service, not control). The card shows the name and address, which can be
forged, and not the certificate fingerprint. The one-sided join of a controlled
computer that sees a single host is unchanged. Connections added by IP address and
the claiming of an older manual connection (which takes place when that peer
connects and presents the same fingerprint) do not go through the adding step.

#### Data gate for automatic connections

A connection with `managed = true` and `entered = false`
(`ClientConfig::awaits_first_entry`) is held back, because it exists only on the
word of an unauthenticated announcement. The host enforces it; the controlled
computer does not know about it.

The meaning of `entered` changed when adding was introduced. A connection created by the
user adding the computer is written with `entered = true` from the start, so the gate
does not apply to it: clipboard and files are shared under the usual switches as
soon as it connects, and `Service::on_client_entry` has nothing to open.
Clipboard text copied before the allowance is not sent at that point; it goes out
on the next copy. The gate remains for `managed = true, entered = false`
connections, which are those that an earlier version created automatically and
that were never entered; they are treated as already allowed and keep the
"first entry" rule below.

- Sending: `ClientManager::send_targets_for` leaves out such clients for clipboard
  text, file offers and file pulls. `withheld_targets_for` lists them, for
  logging.
- Receiving: `Service::handle_client_clipboard` drops every clipboard frame from
  such a client (text, file offer, file pull) before the usual receive switches.
- Opening (older connections only): when capture begins for a client whose session is up,
  `Service::on_client_entry` calls `mark_entered`, saves the configuration,
  broadcasts the client and sends it `last_clipboard` alone
  (`send_current_clipboard`, under the usual send switches). Entering with no
  session up does not count.
- Not covered: manual connections (`managed = false`), connections from before
  the key existed, and manual connections claimed by discovery (they keep
  `managed = false`). Keyboard and mouse events are not gated. The macOS drag
  path has no gate of its own; it starts with the pointer on the other
  computer, so by then the connection has been entered.

### Offline

Only the mDNS library's removal notice counts: a missing announcement for a while
is not taken as offline, because the library reports changes, not heartbeats.
After a removal notice the computer still counts as present for 10 seconds
(`OFFLINE_GRACE_MS`). If it neither announces again nor has a connection by then,
its tile shows Offline. A controlled computer whose host disappears this way shows
"The host is offline" and keeps its owner, so it recovers when the host returns.
`ClaimBook` keeps one claim per mDNS service instance, because anyone can
publish an instance carrying another computer's fingerprint and withdraw it
again. A fingerprint is reported gone (`DiscoveryEvent::Gone`) only when its last
instance is withdrawn; an instance that starts claiming another fingerprint
re-evaluates the old one. This also covers a computer whose instance name changed
with its host name. If the claims for a fingerprint differ in `role`, `owner`,
`join`, `port` or `addresses` (`same_claim`), the reported advertisement is
`disputed`, and it is the most recent host-role claim if there is one, else the
most recent claim. Taking the host claim means a computer that only joins hosts
counts a fingerprint as a host whenever anyone says so. The dispute ends when the
claims agree again, for example when the impostor withdraws.

A host that stays on the network but stops announcing the host role sends its
controlled computers back to the home screen, still owned.

### Discovery rounds

A round re-sends the mDNS query and ends after 15 seconds
(`DISCOVERY_MAX_MS`), or once at least one new computer was found and 4 seconds
(`DISCOVERY_QUIET_MS`) passed without another. "New" means a fingerprint that was
not in the list when the round started. A host that was already a host at start-up
does not begin a round by itself.

A round starts by clearing the host's ignore set (`dismissed`), so ignored and
removed computers are prompted again, and by adding one to the round counter
(`discover_round`, announced as `r`). A computer that was removed remembers the
round in which it was removed (`declined_rounds`) and does not join that host
again until the host announces a different `r`. When it finishes, `FrontendEvent::DiscoveryFinished` carries
`new_devices` and `awaiting_approval` (the latter `#[serde(default)]`).
`new_devices` counts the computers that first appeared in this round and are
still listed when it ends; one that was ignored or left meanwhile is not counted. If
`awaiting_approval` equals `new_devices` the result reads "Found N new computers;
drag them into the arrangement to add them"; if it is smaller but non-zero, "Found
N new computers, M waiting to be added"; if it is zero, the usual "Found N
computers" or "No new computers nearby". The frontend shows the two "waiting"
texts only while a card is still waiting and falls back to "Found N computers"
afterwards; it hides "No new computers nearby" while cards are waiting
(`visible_discovery_message`). A card that sent a request (dropped on the canvas,
**Add** or **Don’t Add**) is greyed and cannot be used, and becomes usable again
after five seconds if the daemon's list still has it (`approval_clickable`), so a
request the daemon dropped can be repeated.

## Arrangement and crossing several computers

The arrangement is the set of grid cells the computers occupy: `Arrangement` in
`roamkey-ipc/src/arrangement.rs` (pure rules: automatic placement ring by ring
around the host, one-cell moves, swaps, closing gaps, `seams`), the host and
member state in `roamkey/src/group.rs`, the routing table and hop decisions in
`roamkey/src/route.rs`, and the exit edges a controlled computer builds in
`roamkey/src/exit_edges.rs`. The host is always at cell `(0, 0)`. The arrangement
belongs to the whole group: the host pushes it to every member (`GroupLayout`),
so after a change of host nothing has to be arranged again. A controlled
computer keeps the received copy in its `[arrangement]` table.

### Capabilities and events 32–36

Protocol id `ROAMKEY1` and all existing events are unchanged; new events are only
appended. An older peer skips an event number it does not know, without closing
the connection. Two bits are appended to the capability word of `Hello`, and
`PROTOCOL_CAPABILITIES` sets both on every system (`roamkey-proto/src/lib.rs`):

| Bit | Name | Meaning |
|---|---|---|
| `1 << 4` | `CAP_GRID_V1` | Events 32–34: crossing several computers |
| `1 << 5` | `CAP_GROUP_V1` | Events 35 and 36: arrangement push and group notices |

Bits 0–3 are the earlier ones (`CAP_ATOMIC_HANDOVER`, `CAP_TRANSACTIONAL_HANDOVER`,
`CAP_FILE_DRAG_V1`, `CAP_DRAG_PREVIEW_V1`). All integers are big-endian. In every
new event the second byte is a version byte, currently `1` (`GRID_VERSION`); another
value is rejected with `ProtocolError::InvalidGrid(version)` and only that datagram
is skipped. `Position` values are left 0, right 1, top 2, bottom 3; an edge mask has
bit `1 << Position`.

| Tag | Event | Direction | Length | Content after the tag and version byte |
|---|---|---|---|---|
| 32 | `ExitEdges` | host to controlled | 12 | `serial u32` (not 0), `rev u32`, `report_mask u8` (low 4 bits), `host_side u8` (0–3, or `0xFF` for none; not also in the mask) |
| 33 | `ExitEdgesAck` | controlled to host | 10 | `serial u32` (not 0), `rev u32` (copied from the `ExitEdges` it confirms) |
| 34 | `EdgeExit` | controlled to host | 12 | `serial u32` (not 0), `side u8` (0–3), `present u8` (0 or 1), `fraction f32` (finite, 0–1 when `present` is 1; zero and ignored otherwise) |
| 35 | `GroupLayout` | host to controlled | 47 + entries, at most 1057 | Variable frame, see below |
| 36 | `GroupControl` | both ways | 11 + body | Variable frame, see below |

Events 32–34 use the fixed-size encoder (`MAX_EVENT_SIZE` = 26 bytes; the length
table in `decode_fixed_event` is 12, 10, 12). Events 35 and 36 are variable frames,
like `DisplayLayout`, with their own functions (`encode_group_layout`,
`decode_group_layout`, `encode_group_control`, `decode_group_control`); the fixed
encoder panics on them and the fixed decoder answers `BufferTooSmall`. Both the
dialling side (`connect.rs`) and the listening side (`listen.rs`) dispatch on the
first byte, and both frames are sent even when the peer has input emulation off
(`sendable_without_emulation`). A frame that fails structural checks (truncated,
bytes left over, a field out of range, a name that is not UTF-8 or longer than 63
bytes) is rejected with `InvalidGroupFrame` and skipped; the length and serial
checks of events 32–34 reuse `InvalidEventLength`, `InvalidHandoverSerial` and
`InvalidCrossFraction`.

**`ExitEdges`, `ExitEdgesAck`, `EdgeExit`.** With `ExitEdges` the host tells a
controlled computer which of its edges lead to another controlled computer
(`report_mask`: the computer only reports that the pointer hit that edge) and
on which side the host is (`host_side`: the return edge, which hands the pointer
back at once). The controlled computer then builds exactly those boundaries. The
`rev` is a counter of the host's capture task, raised each time it rebuilds the
routing table; it is independent of the arrangement's `seq`, otherwise a change of
the exit edges during control (a computer going offline) would look like an old
message. A controlled computer takes an `ExitEdges` only when both sides have
`CAP_GRID_V1`, it is a transactional session, and `serial` is newer than what it
holds, or equal with a newer `rev`. `EdgeExit` carries the side hit and where on
that edge (`fraction` of the edge of its whole desktop, 0 = left or top); the host
looks the neighbour up in its routing table and either hands the pointer to the
next computer (`HandoverEnter` with the matching edge and fraction, plus a new
`ExitEdges`) or takes it back.

**`GroupLayout`** (host to controlled): a 47-byte header, `epoch u32`, `seq u32`,
`part u16`, `parts u16`, the host's fingerprint (32 bytes) and `count u8` (1–10),
then `count` entries of 38 bytes plus the name: fingerprint (32), `x i16`, `y i16`,
`os u8` (0 unknown, 1 macOS, 2 Windows, 3 Linux), `name_len u8` (0–63), name. At most
10 entries go in one frame, so one frame is at most 1057 bytes, below the 1200-byte
budget of the other variable frames, and an arrangement of any size is cut into
parts (`split_group_layout`). The host's own entry is always included, at `(0, 0)`.
The receiver assembles by `(epoch, seq)`, drops an unfinished older version when a
newer one starts, and only then checks the whole (no duplicate fingerprint, the
host at `(0, 0)`, the arrangement rules); an invalid arrangement is dropped without
an answer.

**`GroupControl`**: header `[tag 36][ver 1][op u8][id u64]`, then the body of the `op`:

| op | Name | Direction | Body | Length |
|---|---|---|---|---|
| 1 | `Identify` | host to controlled | `secs u8` (1–30; the host sends 4) | 12 |
| 2 | `LayoutAck` | controlled to host | `epoch u32`, `seq u32`; `id` is always 0 | 19 |
| 3 | `TakeoverRequest` | controlled to host | none | 11 |
| 4 | `TakeoverGrant` | host to controlled | `epoch u32` | 15 |
| 5 | `TakeoverGrantAck` | controlled to host | none | 11 |
| 6 | `TakeoverDeny` | host to controlled | `reason u8` (0 other, 1 not the host, 2 not a member, 3 busy) | 12 |
| 7 | `OwnerTransfer` | host to controlled | `new_fp` (32 bytes), `name_len u8` (0–63), name | 44 + `name_len` |
| 8 | `OwnerTransferAck` | controlled to host | none | 11 |
| 9 | `Dismiss` | host to controlled | `round u32` | 15 |
| 10 | `DismissAck` | controlled to host | none | 11 |

`id` is chosen by the sender and copied by the answer; a repeated request (same `id`)
is answered again but carried out once. An unknown `op`, a length that does not match
the `op`, `secs` outside 1–30 or `reason` above 3 is rejected with
`InvalidGroupFrame`.

### Resending

Every message that needs an answer is repeated until it is confirmed; nothing is
repeated forever.

| Message | Repeated | Until |
|---|---|---|
| `ExitEdges` | on the existing 100 ms timer, sent whenever a `HandoverEnter` goes out and again with a higher `rev` when the exit edges of the current target change | an `ExitEdgesAck` with the same `serial` and `rev` |
| `EdgeExit` toward the host (the return edge) | on the 100 ms leave timer | the host's `HandoverLeave` or `HandoverLeaveAck` for that `serial`; if all are lost, the host's next input gets `OwnershipLost` and it releases itself |
| `EdgeExit` for a report-only edge | not repeated; at most one per `(serial, edge)` per 150 ms, and pushing again reports again | none |
| `GroupLayout` | every 500 ms, all parts | a `LayoutAck` with the same `(epoch, seq)`; stops when the session ends and starts again on reconnect or after the next change |
| `TakeoverRequest` | every 500 ms | a grant or a refusal; failure after 3 s |
| `TakeoverGrant` | every 500 ms | a `TakeoverGrantAck`, or the new host announcing the host role; handover is withdrawn after 5 s |
| `OwnerTransfer`, `Dismiss` | every 500 ms | the matching ack, or 5 s |
| `Identify` | not repeated | none |

The host accepts `ExitEdgesAck` and `EdgeExit` only for its current target and
current `serial`; those from any other computer are dropped. `GroupLayout` and
`GroupControl` are let through from computers that are not the current target
(otherwise a `LayoutAck` or `TakeoverRequest` would be lost while the pointer is on
another computer). A controlled computer accepts `GroupLayout` and the host's
`GroupControl` only from the session of its owner; the host accepts `GroupControl`
only from dialled sessions whose fingerprint was checked and that are in the
arrangement, and drops any `GroupLayout` that arrives on a dialled session.

Hop timing on the host (`route.rs`): a hop to the next computer that is not
acknowledged within 600 ms is undone (back to the previous computer, with the
same fraction), and the computer that failed is not tried again for 5 s. A
crossing is ignored when a mouse button is held, except for a file drag that
started on the host, and when the required crossing modifier of the target is not
held.

### Mixing with older versions

| Host | Controlled | Behaviour |
|---|---|---|
| new | old (no `CAP_GRID_V1`) | The host sends no event 32, 35 or 36. The old computer builds the return edge on the edge it was entered through, as before, so it can be entered only when it touches the host, and it is never an exit toward another computer. Its tile has no **Identify**, and it can neither take over nor be taken over |
| old | new | The new computer sees no `CAP_GRID_V1` in `Hello` and builds the return edge on the edge it was entered through, as before |
| new | new | The controlled computer builds its boundaries only from `ExitEdges`; the host sends one on each entry |
| new | manual connection without a fingerprint, new version | Can be entered and used as an exit (by capability bit), but gets no arrangement push and takes no part in a change of host. Its cell is stored in its `[[clients]]` entry (`cell`) |

A peer counts as routable when it has a session, has sent `Hello`, and the `Hello`
has `CAP_ATOMIC_HANDOVER`, `CAP_TRANSACTIONAL_HANDOVER` and `CAP_GRID_V1`.

### Changing the host and removing a computer

The state machine of `group.rs` for **Make This the Host Instead**: the
controlled computer B sends `TakeoverRequest`; the old host A, when the conditions
hold (it is the host, B is an online member, no other handover is running), writes `handover_to` and raises `epoch`, answers
`TakeoverGrant` and waits for the `TakeoverGrantAck` (or B announcing the host
role). B writes the arrangement with itself as the origin, `epoch` from the grant,
`seq = 0`, and puts every other computer of it into `handover_approved`. A then
sends `OwnerTransfer` to every online member; each member answers with
`OwnerTransferAck` first and then joins B (it follows without asking if the sender
is its owner, B is in its saved arrangement and it was not disconnected by the user;
with **Ask before joining a host** on it asks). A then becomes a member of B, and B
removes its authorization of A once A announces itself as a member of B. A member
that was offline follows on return when A announces "member, owner is B", B
announces the host role and B is in its saved arrangement. `handover_approved` is
what keeps B from asking the user about computers that were already allowed on A: B
needs an allowance to create a connection, and only those listed there get one
without a prompt. Each entry leaves the list when its connection exists.

A removal sends `Dismiss{round}` to the computer (repeated every 500 ms for at most
5 s); the computer returns to the home screen, drops the authorization of the host
and records `declined_rounds[host] = round`. The host deletes the computer's
connection, adds it to `dismissed` and closes the gap in the arrangement. If the
computer is offline the host still removes it; the computer then shows "Waiting for
the host to connect". After the next **Discover** (`r` changes) the computer is a
candidate again and appears under **Computers waiting to be added**.

## Reliable key input (events 38–40)

Keys and clicks are not lost when UDP datagrams are lost, reordered or delayed, and
a connection that breaks while the user types is picked up again. Event numbers 38–40
and the capability bit are appended like the earlier ones; an older peer skips them.

| Bit | Name | Meaning |
|---|---|---|
| `1 << 8` | `CAP_RELIABLE_INPUT_V1` | Events 38–40: numbered, acknowledged input during a control |

| Tag | Event | Direction | Content |
|---|---|---|---|
| 38 | `InputFrame` | host to controlled | version byte `1`, `serial u32`, `first_seq u64`, `held_keys` (at most 32), `items`; variable, at most 1200 bytes |
| 39 | `InputAck` | controlled to host | `serial u32`, `applied_seq u64`; fixed size |
| 40 | `InputLeave` | host to controlled | `serial u32`, `mode u32`, `last_seq u64`; fixed size, answered with `HandoverLeaveAck` |

`items` are the existing input events in their existing encoding, numbered from 1 in
each control (`serial`), so mouse moves and clicks keep their order relative to key
presses. `InputAck` is cumulative: `applied_seq` is the last item executed in order, and
0 means none. A frame that is malformed, has an unknown version, a `serial` of 0 or
the wrong length is dropped without ending the connection; its text form shows
numbers only, never keys.

**Mechanism.** Both sides must have `CAP_RELIABLE_INPUT_V1` when the pointer enters;
otherwise `HandoverInput` and `HandoverLeave` behave as in 0.19.1, and the choice does
not change during a control. The host numbers every input and keeps it until
`InputAck` covers it; there is no timeout that drops a single input. Each frame
carries all items that are not yet acknowledged, so one lost datagram is repaired by the
next, and a timer repeats the frame (10–100 ms, longer after repeated failures) when
nothing new is typed. The controlled computer executes only items that continue
`applied_seq` without a gap, skips duplicates, and advances `applied_seq` only after the
system call that injects the input has succeeded. `held_keys` lets it release a key
whose release was lost and press one whose press was lost. Auto-repeat is bound to the
link: while a key is held the host sends a frame at least every 100 ms, the controlled
computer pauses repeating after 250 ms without one, releases all keys after 1 s and the
mouse buttons after 6 s (when the host can't come back any more), but keeps the control. `InputLeave` carries `last_seq`; the controlled computer executes
up to it (moves are only counted once the pointer has left) before it releases the keys
and confirms.

**Broken or silent connection.** The host keeps taking over and queuing input and dials
again at once. The controlled computer keeps `applied_seq`, and a frame with a known
`serial` on the new connection, recognised by the certificate and not the address,
continues where it stopped; an unknown `serial` is answered with `OwnershipLost`. After
5 seconds without any acknowledgement, the control returns to the host, the pending
key presses are counted and `notify-keys-undelivered` tells the user how many, and for
which computer, never which keys. Nothing is typed afterwards on its own. The
shortcut that takes the mouse back works in every phase. Each side writes one
log line per control with counts only (`items`, `keys`, `applied`, `resent`, `undelivered`).

**Old peers.** A new host with an old controlled computer, or the other way round,
behaves exactly as before: no numbering, no acknowledgements and no notification.

## Updates (events 41 and 42)

The code is in `roamkey/src/update/`; the service only forwards to `Updater`.

| Part | What it does |
|---|---|
| `feed.rs`, `keys.rs` | The signed information about new versions: Ed25519, two release keys built in (one kept offline), a sequence number that only goes up |
| `fetch.rs` | Asks GitHub, Gitee and roamkey.ai at once and takes the first genuine answer; downloads from the fastest address, resumes and changes to another one when it stalls; checks size and SHA-256 |
| `store.rs` | `update/state.json` and `update/run.json` next to `config.toml` |
| `install.rs`, `install/` | Checks the publisher, swaps the installed copies, goes back if the new one does not start; `update/install.json` is the journal |
| `local.rs` | This computer taking part in an update |
| `group_run.rs` | The host's side: a state machine without I/O or clock |
| `updater.rs` | Joins the above and builds the `UpdateView` for the frontend |

**Between computers.** `CAP_UPDATE_V1` (bit 9) is announced on every platform. A host
sends `UpdateOrder` (event 41), which names the step a computer should be at
(`Query`, `Prepare`, `Hold`, `Countdown`, `Install`, `Cancel`) and a version, and nothing
else. The computer answers with `UpdateReport` (event 42). Orders are repeated every
second, so a lost one does no harm, and a computer only installs on `Install`, never
because a countdown it knows of ran out. It takes orders from its own host only and gives
up a preparation after 30 seconds without one. Both events have a version byte and a
variable length (`roamkey-proto/src/update.rs`); older peers skip them.

**Replacing the program.** The new version is unpacked next to the installed one while
RoamKey keeps running. To install, the daemon writes the journal, starts itself with
`--roamkey-apply-update <journal>` as a separate process and exits, and so does the
frontend. That process waits for them, swaps the two copies (`renamex_np` with
`RENAME_SWAP` on macOS, two renames and a `RunOnce` entry for a power failure in between
on Windows), and opens the new version. The new daemon confirms once its main loop ran
for 3 seconds and, if there was a frontend before, one has connected. Without that within
40 seconds the copies are swapped back and the old version is opened.

**Frontend.** `FrontendEvent::Update(UpdateView)` always carries the whole state;
`FrontendEvent::QuitForUpdate` asks the frontend to exit at once. Requests:
`CheckForUpdate`, `StartUpdate`, `RetryUpdate`, `UpdateWithoutFailed`, `CancelUpdate`,
`SkipUpdate`, `SetUpdateCheck`, `DismissUpdateResult`, `UpdateSeen`.

**Trying it out.** The cargo feature `update-test`, which released builds do not have,
lets environment variables replace the release keys (`ROAMKEY_UPDATE_KEYS`), the
addresses (`ROAMKEY_UPDATE_SOURCES`, also `http://127.0.0.1:…`) and the publisher check
(`ROAMKEY_UPDATE_ALLOW_UNSIGNED=1`). Such a build ends at once unless
`ROAMKEY_UPDATE_TEST=1` is set, and never asks for system permissions.
`ROAMKEY_TEST_VERSION`, set while building, changes the version.
`cargo run -p roamkey --example update_feed` makes keys and signs;
`scripts/test-update-macos.py` tries out whole updates on one Mac.

## Roles and joining configuration keys

The following keys are in `config.toml`. They are read and written by RoamKey;
stop RoamKey before editing them by hand.

| Key | Where | Meaning | Default | Written when |
|---|---|---|---|---|
| `role` | top level | `"standby"`, `"host"` or `"member"` | Inferred when absent: any `[[clients]]` entry gives `host`; otherwise any authorized fingerprint gives `member`; otherwise `standby` | Only once it differs from the inferred value. After that it is always written, including `standby`, so that a host that stepped down is not inferred to be a host again by its leftover connections |
| `owner` | top level | Fingerprint of the host this computer belongs to | none | When it joins a host. Kept after **Disconnect** and after the host steps down; changed only when the user agrees to join another host. Ignored while `role = "host"`; becoming a host does not clear it |
| `owner_name` | top level | Computer name of `owner`, so the name can be shown while the host is offline | none | Together with `owner` |
| `require_join_confirm` | top level | **Ask before joining a host**: new hosts are asked about first | `false` | Only `true` is written |
| `suspended` | top level | The user pressed **Disconnect**; nothing joins automatically until the user acts on this computer | `false` | Only `true` is written. Cleared by **Join**/**Reconnect** and by making the computer a host |
| `dismissed` | top level | List of fingerprints. On a host: computers that are not to be prompted or connected until the next **Discover** (or until this computer becomes a host again). It holds three kinds of entry without telling them apart: computers removed from the canvas, computers dismissed with **Don’t Add**, and computers whose connection was deleted in Settings or in the file | none | Only when not empty |
| `discover_round` | top level | Discovery round counter of a host, announced as `r` (see [Discovery rounds](#discovery-rounds)) | `0` | Only when not 0 |
| `declined_rounds` | `[declined_rounds]` table | On a controlled or standby computer: host fingerprint = the round `r` in which that host removed this computer. While that host still announces the same `r`, it is not treated as a candidate and is not asked about | none | Only when not empty |
| `handover_to` | top level | On the old host: fingerprint of the computer it is handing the host role over to; present only while the handover is in progress, so it can be completed after a restart | none | Only during a handover |
| `handover_approved` | top level | On the new host: fingerprints of the computers that were in the arrangement it received when it took over, and that have no connection yet. They count as already allowed (`approved`), so they connect without a prompt and with `entered = true`. A fingerprint leaves the list when its connection exists. Nothing else writes to this list: a computer that becomes host through **Disconnect** and **Make This the Host** does not get one | none | Only when not empty |
| `[arrangement]` | table | `epoch` and `seq` (`u32`; the version of the arrangement) and one `[[arrangement.cell]]` per computer, with `fp`, `x`, `y` (grid cell; a cell outside the `i16` range is kept in the file but the arrangement is then not pushed to the others, with a warning), `name` (absent when empty) and `os` (`macos`, `windows`, `linux`; absent when unknown). Written by hosts and controlled computers alike; the host is at `(0, 0)` | none | When an arrangement exists. A controlled computer keeps the copy it received. Not read again while RoamKey runs, and overwritten at the next save |
| `cell` | `[[clients]]` | `[x, y]`: the cell of a manual connection that has no fingerprint (it cannot be listed in `[arrangement]`) | none | Only on such connections |
| `fingerprint` | `[[clients]]` | Certificate fingerprint the peer must present. Required for an automatic connection | none (manual connections are not verified) | When the connection is created automatically, or when an old connection is claimed |
| `managed` | `[[clients]]` | The connection was created by discovery | `false` | Only `true` is written |
| `entered` | `[[clients]]` | `bool`. Clipboard text and files are shared with this computer. Only meaningful with `managed = true`; manual connections ignore it | `false` | Only `true` is written. Written as `true` when the connection is created by the user adding the computer; on a connection from an earlier version, set by the host on the first entry with a session up. Read by the host (`awaits_first_entry`) on every clipboard or file send and receive |

A fingerprint in the configuration that is not in the accepted form is kept, but
can never match anything: it still counts as "belongs to a host", so it can only
stop an automatic join, never allow one. A value of `owner` or `owner_name` that is
empty is dropped on save.

```toml
role = "member"
owner = "<fingerprint of the host>"
owner_name = "Sample Host"
require_join_confirm = true

[[clients]]
position = "right"
fingerprint = "<fingerprint of the controlled computer>"
managed = true
entered = true
```

No data is migrated. A configuration without the new keys is read with the
defaults above. An older RoamKey ignores keys it does not know, but drops them the
next time it saves the file.

## The name and address shown on this computer

The home screen and the host window show a computer name and a local-network
address (`roamkey/src/identity.rs`). Both are read again every 5 seconds and the
frontend is only told when something changed, so a network that comes up later
fills in the address without restarting.

| System | Computer name |
|---|---|
| macOS | The "Computer Name" of the system (`scutil --get ComputerName`), else the host name |
| Windows | The computer name (the host name the system reports) |
| Linux | `PRETTY_HOSTNAME` from `/etc/machine-info`, else the host name |

The host name is not used directly because it can be meaningless (on some
Macs it is the IP address). If nothing can be read the name is `roamkey`.
`ROAMKEY_DEVICE_NAME` overrides all of this (test only, see below). When two
computers show the same name, the window appends the last segment of the address,
for example `Office PC (.23)`.

The address is the first IPv4 address of a wired interface, else of a Wi-Fi
interface. Tunnels (VPN), loopback, link-local, IPv6 and interfaces whose kind is
unknown are never chosen. With no such address the screen reads "Not connected to
a network". This is deliberately not the address of the default route, which is a
tunnel while a VPN is up.

## macOS permissions guide

The "Set Up RoamKey" window (`roamkey-gtk/src/permissions_window.rs`, UI in
`roamkey-gtk/resources/permissions_window.ui`) is a separate window, not part of the
main window. It is compiled on macOS only.

The logic is split so that the window can be rendered from fake data:

- `macos_privacy::PermissionStatus { accessibility, input_monitoring }` is plain data.
  `PermissionStatus::current()` reads the real state (`AXIsProcessTrusted`,
  `CGPreflightListenEventAccess`); `missing()` lists what is not granted, in display
  order. `Permission::open_settings()` opens the matching System Settings pane.
- `macos_privacy::relaunch_decision(at_launch, now)` is a pure function returning
  `RelaunchDecision::{NotNeeded, Wait { missing }, RelaunchNow}`. It is keyed on the
  state at launch: a process that started with everything granted never restarts, so
  the restarted process cannot loop.
- `macos_privacy::should_show_guide_at_launch(at_launch)` opens the guide only when
  Accessibility is missing; a false Input Monitoring preflight alone does not.
- `macos_privacy::offer_manual_restart(at_launch, now, since_accessibility_granted)`
  turns on the "Restart RoamKey" button when Accessibility was missing at launch, is
  granted now, Input Monitoring still reads not granted, and at least
  `MANUAL_RESTART_AFTER` (10 s) have passed.
- `PermissionsWindow::show_state(status, GuidePhase)` only renders. `GuidePhase` is
  `Waiting`, `Relaunching` or `ReopenManually` (the build is not inside an `.app`
  bundle, see `can_relaunch()`).

`permissions_window::show_guide` re-checks every second, registers Input Monitoring in
the same process once Accessibility is on (`register_after_accessibility_granted`),
and restarts via `relaunch_bundle()` when `relaunch_decision` says `RelaunchNow`.
Nothing is persisted: every launch re-checks. `watch_accessibility_state` still quits
the process when Accessibility is revoked while running.

## Launch at login and hidden start

`roamkey/src/autostart.rs` registers the login item: a LaunchAgent plist on macOS, the
`HKCU\...\Run` value `RoamKey` via `reg.exe` on Windows, and
`autostart/com.roamkey.RoamKey.desktop` on Linux. All three launch with `--hidden`.
Paths are derived from `HOME` / `XDG_CONFIG_HOME`, so an instance with its own `HOME`
never touches the real login items. `is_dev_build` skips registration for programs
below a `target` directory and, on macOS, outside an `.app` bundle. The service calls
`autostart::sync(config.launch_at_login())` at each start and after
`SetLaunchAtLogin`.

`--hidden` is a global argument. The GUI passes it to `roamkey_gtk::RunOptions`; the
daemon child receives the same arguments and ignores it. `ROAMKEY_HIDDEN` has the same
effect. `show_main_window_at_startup(hidden, has_tray)` still shows the window when
there is no tray icon (Windows tray creation failed).

On Windows, `ensure_firewall_rule` in `roamkey/src/main.rs` runs before the daemon is
started: unless `firewall_prompted` is set, it checks the rule with
`netsh advfirewall firewall show rule name=RoamKey verbose`, and if the program is not
allowed for both TCP and UDP it runs `roamkey firewall` elevated through PowerShell
`Start-Process -Verb RunAs`, then records `firewall_prompted = true`. The rule commands
and output parsing in `roamkey/src/firewall.rs` are pure functions tested on every OS.

## Importing the Mousehop configuration

`config::import_legacy_config(new_dir, legacy_dir)` runs from `Config::new()` when
`--config` is not given. It copies `config.toml` and `mousehop.pem` (as `roamkey.pem`)
from the `mousehop` directory next to RoamKey's own when RoamKey has no configuration yet
(no `roamkey.pem`, and `config.toml` missing or blank). The source is only read; on
failure the files written so far are removed so the next start retries.

## Interface languages

The interface is available in 18 languages (list in `roamkey-i18n/src/lib.rs`, `Language::ALL`,
in the order shown in the settings). User-facing behaviour is in docs/GUIDE.md; this section is
for people who change texts or code.

**`roamkey-i18n`.** Shared by the GTK frontend and the daemon (system notifications). The
command line and the log do not use it and stay English.

```
roamkey-i18n/
  src/lib.rs        Language, Choice, locale matching, tr!, the process-wide current language
  src/checks.rs     checks K01-K14 (test code only); src/checks/ holds their helpers
  glossary.toml     fixed translations of the main terms, read by K07 and K08
  locales/<tag>/    one folder per language, tag = en, zh-Hans, zh-Hant, es, ar, id, pt-BR,
                    fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi
    main.ftl  settings.ftl  peers.ftl  dialogs.ftl  shell.ftl  notify.ftl
  examples/locales.rs   prints the system languages and the language picked from them
build-aux/macos/<tag>.lproj/InfoPlist.strings   macOS permission prompts (see K13)
```

The files are Fluent (`.ftl`) and are embedded in the binary. `en` is the source and the
fallback: a message missing in another language is shown in English, and a key missing
everywhere is shown as the key and logged. Which key goes in which file is decided by its
prefix (`KEY_PREFIXES` in `checks.rs`, enforced by K02).

**Choosing the language.** `Choice` is `System` or `Fixed(Language)`; its config form is the
`ui_language` key in `config.toml` (`Choice::from_config` / `to_config`; absent means System,
an unknown code counts as System and is logged). `pick_language` walks the system's language
list and takes the first one `match_locale` supports, else English. Variants map to one
translation (`pt-PT` to `pt-BR`, `zh-TW`, `zh-HK`, `zh-MO` and `zh-Hant` to `zh-Hant`, other
`zh` to `zh-Hans`). The GTK `i18n::init` asks Pango whether the fonts cover the languages
that need it (`Language::needs_font_check`); an unusable language is not offered in the
picker and, if chosen in the config, the interface uses the system language and then English
while the stored choice is kept.

**Using texts in code.**

```rust
use roamkey_i18n::tr;
tr!("home-make-host");                       // plain text
tr!("home-found-count", n = 3);              // variables; plurals are selected in the .ftl
```

In the GTK crate (`roamkey-gtk/src/i18n.rs`), text without variables is tied to its widget once
and follows the language from then on:

```rust
i18n::bind(&*imp.language_row, "title", "language-title");   // object, property, key
i18n::bind_string_list(&list, &["key-a", "key-b"]);          // all items of a StringList
let _handle = i18n::connect_changed(move || label.set_label(&tr!("home-found-count", n = n)));
```

Text with variables uses `tr!` and is set again from a `connect_changed` callback; dropping the
handle unregisters it. `.ui` files hold no visible text (K11). Switching goes through
`i18n::switch`, which also sets the text direction (Arabic is right to left; the arrangement
canvas stays left to right). Toasts that are already on screen are not translated again.

**Adding or changing a text.**

1. Add the key to the English file of the right area, with a comment for translators right
   above it (where it appears, what the variables are; optionally `max-chars: N` and
   `plural: n`, see the header of `locales/en/main.ftl`).
2. Add the same key to the other 17 languages, in the same file name. Use the fixed terms of
   `glossary.toml`, write "RoamKey" (or 漫键 / 漫鍵 in Chinese), and branch on plural categories
   of the language.
3. Use it in the code with `tr!` or `bind`.
4. Run `cargo test -p roamkey-i18n`, then `ui_snapshot -- --check-layout` (below).

**Checks.** `cargo test -p roamkey-i18n` runs these on the shipped files and the source code;
each problem is one line naming the language, the file and the key. A second set of tests runs
every check on a small bad example to confirm that it finds what it should.

| Check | What it looks for |
|---|---|
| K01 | Every `.ftl` file parses: no syntax errors, byte order marks, terms, attributes or empty messages |
| K02 | All languages have exactly the English keys in each file, none twice or extra; English keys have a known prefix |
| K03 | Every key used in the code (`tr!`, `bind`, string lists) exists in English; strings that look like keys but are not need an entry in `NOT_KEYS` |
| K04 | Every English key is used by the code (the `macos-usage-*` keys are used by the app bundle instead) |
| K05 | A translation uses the same variables as the English text, and only the allowed Fluent features |
| K06 | Plural selection covers every plural category of the language and ends in `*[other]`; numbers appear in the formatted text for sample values |
| K07 | A translation is not left identical to English, and Chinese, Japanese, Korean, Russian, Arabic and Hindi texts contain no stray English words; exceptions are listed in `glossary.toml` |
| K08 | Main terms (host, controlled computer and so on) appear in one of their fixed translations |
| K09 | The brand name is right: "RoamKey" everywhere, 漫键 in `zh-Hans`, 漫鍵 in `zh-Hant`, never the other Chinese name |
| K10 | A text with `max-chars` stays within it with typical values filled in (3 characters for a count, 6 for other variables) |
| K11 | `.ui` files contain no user-visible text |
| K12 | No `<`, `>` or `&` (texts are plain text; `&` only where English has it) |
| K13 | The macOS permission prompts in `build-aux/macos/<tag>.lproj/InfoPlist.strings` equal the `macos-usage-*` messages of `shell.ftl` |
| K14 | Every English message has a comment for translators; other languages have no comments; `max-chars` and `plural` lines are spelled correctly |
| K15 | The fallback at run time (missing key gives English, then the key); a unit test in `lib.rs`, not in `checks.rs` |

**`glossary.toml`.** Fixes how the main terms are translated so that one concept has one word
per language. `[[term]]` entries give how the term is recognised in English text and the
accepted forms in each language (K08); `[same_as_english]` lists the messages that may rightly
equal English in given languages (K07), such as key names; a term can list keys to `skip` with
the reason.

**Frontend and daemon messages.** The language is kept by the daemon in `config.toml`:

- `FrontendRequest::SetUiLanguage(Option<String>)`: the user picked a language in the settings
  (a language code, `None` for System). The frontend switches at once; the daemon stores the
  value, applies it to its own notifications, and answers with exactly one `UiLanguage`.
- `FrontendEvent::UiLanguage { language, answer }` (V12): the stored value. `answer` is true for
  the reply to `SetUiLanguage` and false on sync. If the file could not be written, the answer
  carries the previous value; the frontend then switches back and shows a toast. While an answer
  is outstanding, values with `answer: false` are ignored; otherwise the frontend adopts a
  differing value (an edit of the config file reaches a running frontend). With several requests
  outstanding, only the last answer counts.

Only `request_ui_language` in `roamkey-gtk/src/lib.rs` sends `SetUiLanguage`, because
answers are counted. The daemon's notifications follow the stored choice; on Windows they are
translated by the daemon and shown by the frontend as `DesktopNotice`.

## Development tools

**Isolated daemon instances.** `scripts/dev-instance.sh` runs background instances that
each have their own `HOME`, config, log and pid file, with the dummy capture and
emulation backends, so they cannot disturb an installed RoamKey (it refuses port 4252).

```sh
export ROAMKEY_DEV_BASE="$(mktemp -d /tmp/rk.XXXXXX)"   # keep it short
cargo build -p roamkey
scripts/dev-instance.sh start a 4301
scripts/dev-instance.sh status
scripts/dev-instance.sh events a 2                      # print events for 2 s
scripts/dev-instance.sh ipc a '<one-line JSON request>' 2
scripts/dev-instance.sh path a config                   # home | config | socket | log | pid
scripts/dev-instance.sh stop a
```

`ROAMKEY_DEV_BASE` must be a short path: the IPC socket lives under the instance `HOME`
and the total path is limited to about 104 characters (the default macOS `mktemp -d`
directory is too long). `ROAMKEY_BIN` selects the binary (default `target/debug/roamkey`).
With `ROAMKEY_DEV_DEFAULT_CONFIG=1` no `--config` is passed, so the program looks in the
instance's default location, which is how the Mousehop import is exercised.

**Test-only environment variables.** These variables exist so that several
instances on one computer can be exercised without real input devices. They only
act when set, and they are for verification only: do not set them in normal use.

| Variable | Effect |
|---|---|
| `ROAMKEY_DEVICE_NAME` | Overrides the computer name, so instances on one machine show up as different computers |
| `ROAMKEY_DUMMY_SCRIPT` | File the dummy capture backend reads instructions from |
| `ROAMKEY_DUMMY_LOG` | File the dummy emulation backend appends every received event to |
| `ROAMKEY_NO_CLIPBOARD` | Any non-empty value: the system clipboard is neither watched nor written, and file offers from peers are ignored. The log shows `clipboard disabled by ROAMKEY_NO_CLIPBOARD (test isolation)` |
| `ROAMKEY_WALLPAPER_FILE` | Use this image as this computer's wallpaper (several instances on one computer can each use their own). Changing the file counts as a new wallpaper. JPEG, PNG or BMP; on macOS also HEIC. Takes precedence over `ROAMKEY_NO_WALLPAPER` |
| `ROAMKEY_NO_WALLPAPER` | Behave as if no wallpaper can be read: no `wp` in the announcement and no sharp picture to hosts |
| `ROAMKEY_TEST_APPEARANCE` | Path of a file containing `light` or `dark`, read again at every look at the wallpaper and used in place of the system setting (macOS and KDE Plasma). A choice fixed by the user still wins; any other content is ignored |
| `ROAMKEY_DUMMY_SCREEN` | Virtual desktop of the dummy backends, `<width>x<height>`; several screens are separated by `;` and carry an origin, for example `1920x1080` or `1920x1080@0,0;1280x800@1920,0`. A single screen may omit the origin; origins may be negative; screens must not overlap; spaces around the parts are ignored. An invalid value logs a warning and counts as not set. **Without it the whole virtual desktop is off** and the dummy backends behave as before |
| `ROAMKEY_DUMMY_LOG_CURSOR` | `1`: the dummy emulation backend also logs a `cursor` line after every movement. Only acts together with `ROAMKEY_DUMMY_SCREEN` |

Without `ROAMKEY_DUMMY_SCRIPT` the dummy capture backend fires one "begin capture"
on the left edge at its first poll and then emits a motion event every
millisecond. With it, the file is executed one instruction per line (`#` starts a
comment, blank lines are ignored, a line that cannot be parsed is logged and
skipped) and the backend stays silent afterwards. An unreadable file counts as an
empty script.

```text
wait <ms>                       # wait; the clock starts when the backend is created
begin <left|right|top|bottom>   # edge hit: start capturing on that edge
begin <side> <fraction>         # same, with the position along the edge, 0 to 1
waitfile <path>                 # wait until the file exists, then restart the script clock
move <dx> <dy>                  # relative pointer motion
key <code> <down|up>            # decimal scancode from input-event
button <code> <down|up>         # pointer button code
release                         # the backend ends the capture itself
```

With `begin <side> <fraction>` the normalized pointer position of the event is left
`(0, f)`, right `(1, f)`, top `(f, 0)` and bottom `(f, 1)`. `waitfile` looks for
the file every 20 ms (the path is one word, with no spaces and no `#`); once it
exists the script clock starts again from that moment, so a following `wait 300`
counts from there. It is how a script is synchronized with a test.

`move`, `key`, `button` and `release` are skipped while not capturing: before
the first `begin`, and after a `release` (from the script or from the layer
above) until the next `begin`. When the connection is dialled on demand, a script
therefore needs one `begin` to trigger the dial, a `wait` of a few seconds, and a
second `begin` before the real sending starts.

`ROAMKEY_DUMMY_LOG` gets one JSON object per line, flushed at once. Every line has
`t_ms` (milliseconds since the first dummy emulation backend of the process was
created), `handle` (`null` for `terminate`) and `kind`:

| `kind` | Other fields |
|---|---|
| `create`, `destroy`, `terminate` | none |
| `motion` | `dx`, `dy` |
| `button` | `button`, `state` |
| `scroll` | `axis`, `value`, `momentum` |
| `scroll_discrete` | `axis`, `value` (120 is one tick) |
| `key` | `key`, `state` (1 down, 0 up) |
| `modifiers` | `depressed`, `latched`, `locked`, `group` |
| `clipboard_text` | `len` (bytes only, never the text) |
| `clipboard_files` | `count` (never the paths) |
| `warp` | `x`, `y` (position on the virtual desktop); `handle` is `null`. Written when the host puts the pointer at an entry point |
| `edge` | `side` (`left`, `right`, `top`, `bottom`), `fraction` (0 to 1 along the bounds of the whole desktop). Written after the `motion` that pushed the virtual pointer into the desktop boundary; while the pointer keeps being pushed, every motion writes another one |
| `cursor` | `x`, `y`. Written after `motion` and `edge`, only with `ROAMKEY_DUMMY_LOG_CURSOR=1` |
| `capture_release` | `x`, `y` (landing point, both `null` when there is none); `handle` is `null`. Written by the capture side when the backend really releases, not for the script's own `release` |

`warp`, `edge`, `cursor` and `capture_release` only appear when `ROAMKEY_DUMMY_SCREEN`
is set. Capture and emulation write the same file from one process, one appended
line at a time, with the same `t_ms` origin.

With `ROAMKEY_DUMMY_SCREEN` set, the dummy emulation backend keeps a virtual pointer
and the dummy capture backend reports that desktop and supports report-only edges. A
boundary hit on an edge that was created becomes `EdgeReport` when the edge is
report-only, and a `Begin` with the fraction otherwise; a hit on an edge that was
never created is dropped. An instance with a virtual desktop but without a script
stays silent instead of playing the demo motion. The code is in
`input-event/src/dummy_desktop.rs` (`parse_screen_spec`, `configured_layout`,
`apply_motion`, `EdgeQueue`).

`scripts/dev-instance.sh` passes `ROAMKEY_DEVICE_NAME`, `ROAMKEY_DUMMY_SCRIPT`,
`ROAMKEY_DUMMY_LOG`, `ROAMKEY_WALLPAPER_FILE`, `ROAMKEY_NO_WALLPAPER`,
`ROAMKEY_TEST_APPEARANCE`, `ROAMKEY_DUMMY_SCREEN`, `ROAMKEY_DUMMY_LOG_CURSOR` and `ROAMKEY_LOG_LEVEL` to the
instance when they are set and non-empty. It sets
`ROAMKEY_NO_CLIPBOARD=1` for every instance by default: instances on one
computer share its clipboard and, because new connections have clipboard and file
sharing on, they would otherwise forward whatever you copy to each other and write
it back to the real clipboard. After the start it looks for the isolation message
in the instance log and stops the instance with an error if it is missing.
`ROAMKEY_DEV_REAL_CLIPBOARD=1` removes the isolation, and the instance then reads
and writes your real clipboard; use it only when you need that.

```sh
ROAMKEY_DEVICE_NAME="Sample A" ROAMKEY_DUMMY_SCRIPT=/tmp/rk-a.script \
  ROAMKEY_DUMMY_LOG=/tmp/rk-a.log scripts/dev-instance.sh start a 4301
```

**UI snapshots.** `roamkey-gtk/examples/ui_snapshot.rs` renders a screen with fake data
to a PNG without showing a window and without touching the daemon, the IPC socket, the
single-instance lock or the config:

```sh
cargo run -p roamkey-gtk --example ui_snapshot -- list
cargo run -p roamkey-gtk --example ui_snapshot -- <screen> <out.png> [width height] [--dark] [--scale N] [--lang CODE]
cargo run -p roamkey-gtk --example ui_snapshot -- --all-langs <dir> [screen...] [--dark] [--scale N]
cargo run -p roamkey-gtk --example ui_snapshot -- --check-layout [--lang CODE|all] [screen...] [--stretch KEY=N]
```

`--dark` selects the dark style, `--scale` sets the pixel density (default 2). `--lang` picks
one of the 18 language codes (default `en`). `--all-langs` writes `<dir>/<code>/<screen>.png` for
every language. `--check-layout` lays the screens out without taking pictures (default: all
screens, all languages) and prints one `FAIL` line per problem; the exit code is 1 if there is
one. Its rules are `ellipsis` (text cut short with "…"), `outside`, `overlap`, `button-wrap`,
`size`, `glyph` (missing font character), `mirror` and `canvas` (right to left). `--stretch`
repeats the text of one message to show that the check notices it.

The screens whose names contain `picture` (for example `host-pictures`, `host-pictures-hover`)
show wallpaper tiles with pictures painted by the program itself. To see one of your own instead,
set `UI_SNAPSHOT_PICTURE` to a JPEG of at most 640 pixels on a side; keep such screenshots out of
the repository.

**UI self-test.** `cargo run -p roamkey-gtk --example ui_selftest [-- --only GROUP]` drives the real
widgets of the main and settings windows with fake data and checks the requests that come out.
The groups are `requests` (what the controls send) and `switch` (changing the language while
windows are open, including `SetUiLanguage`). It prints one line per check and a final
`SUMMARY pass=N fail=M`; the exit code is non-zero if anything failed.

To add a snapshot
screen, write a function returning the `gtk::Window` and add one line to `SCREENS`;
widgets that are private to the crate are reached through `roamkey_gtk::dev_snapshot`.

## Problems
The general Idea is to have a bidirectional connection by default, meaning
any connected device can not only receive events but also send events back.

This way when connecting e.g. a PC to a Laptop, either device can be used
to control the other.

It needs to be ensured, that whenever a device is controlled the controlled
device does not transmit the events back to the original sender.
Otherwise events are multiplied and either one of the instances crashes.

To keep the implementation of input backends simple this needs to be handled
on the server level.

## Device State - Active and Inactive
To solve this problem, each device can be in exactly two states:

Either events are sent or received.

This ensures that
- a) Events can never result in a feedback loop.
- b) As soon as a virtual input enters another client, roamkey will stop receiving events,
which ensures clients can only be controlled directly and not indirectly through other clients.

