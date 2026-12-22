# 技术研究：Windows 电脑支持文件拖拽与文件粘贴

- 需求：`specs/005-windows-file-transfer/spec.md`（已确认，2026-12-21）
- 日期：2026-12-21
- 前提：本 feature 在 003（排列与多跳）全部交付之后实施。凡是 003 会改的代码，以 `specs/003-screen-arrangement/` 的文档为准（尤其 `contracts/interfaces.md` 第 9 节、`data-model.md` 3.2 节）。起草时按提交 `b08da61` 读的代码；2026-12-21 复核时 003 第 1 轮（提交 `5ec4077`）与 002 的补充修复（提交 `375e4ea`）已经提交，`input-capture/src/lib.rs`、`roamkey-proto/src/lib.rs`、`roamkey/src/service.rs` 的行号因此变了。下文的行号一律是"约 N 行"，已按复核时的工作区改过一遍，开工前 T002 还要再复查。
- 依据的标注：
  - **[代码]**：读过代码核实的（起草时读提交 `b08da61`，复核时读 2026-12-21 的工作区），写明文件与大致行号。
  - **[文档]**：查过微软或 Rust 官方文档核实的，写明出处。
  - **[未核实]**：凭经验或公开讨论得出、没有找到官方说法，或必须在 Windows 桌面会话里实测才能确认的。汇总在文末"未核实事项"。
  - **[推测]**：设计上的判断，没有直接证据。
- 标有"托管推导"的会改变用户能感知的行为，汇总在文末，并已追加到 spec 的"托管推导与待定事项"。
- 起草时标有"待主 Agent 确认"的 13 处（C1–C13）已由主 Agent 于 2026-12-21 全部按起草者的建议确认，下文改标为"主 Agent 已确认（2026-12-21）"，汇总在 `plan.md` 末尾。

## R01 现有 macOS 文件传输的结构：哪些能直接用，哪些是 macOS 专属

**问题**：Windows 版要从零写，还是能复用 Mac 版的大部分？

**查到的事实**（全部 [代码]）：

| 部分 | 位置 | 与系统的关系 |
| --- | --- | --- |
| TLS 文件通道（TCP，与 DTLS 同端口号；服务端只接受已授权指纹，客户端钉住 DTLS 会话上看到的指纹） | `roamkey/src/file_transfer/tls.rs` 全文 | 与系统无关，rustls + ring |
| 请求格式（`MHXFER01` + 种类 + 8 字节编号；`FETCH`、`PUSH`、`DRAG_FETCH_V1`）与状态码 | `file_transfer/mod.rs` 58–65、880–999 行 | 与系统无关；但 `REQ_DRAG_FETCH_V1` 的常量和服务端分支被 `#[cfg(target_os = "macos")]` 关着（61、926 行） |
| 归档流（`MHFILES1`；目录、文件、符号链接三种条目；按块流式读写；收端拒绝 `..`、绝对路径、经符号链接写入；拖拽时拒收符号链接） | `file_transfer/archive.rs` 全文 | 基本与系统无关。`read_drag_archive` 被 macOS 关着（219 行）；`sanitize` 拒收含 `\` 的路径（175 行）；收端不做任何文件名改写 |
| 复制粘贴：只广播元数据（`FileOffer`），粘贴时才拉取；中转设备原样转发流 | `file_transfer/mod.rs` 1–21、440–620 行 | 与系统无关；"能否粘贴"由能力位决定（`local_file_transfer_supported`，126–131 行） |
| 拖拽的一次性标识（只给指定接收者、150 秒过期、只能取一次）、中转 | `file_transfer/drag.rs` 13–120 行 | 与系统无关，但整个 `drag` 模块被 macOS 关着（`mod.rs` 25 行；连带 `Ctx::drags` 字段与初始化约 319、341 行） |
| 进度（只写日志）、取消（`ActiveStreams` 按对端指纹中止） | `mod.rs` 185–311、717–738 行 | 与系统无关 |
| 15 秒自动粘贴、50 MB 开始通知（只在粘贴路径） | `mod.rs` 73–77、533–583 行 | 与系统无关 |
| 粘贴暂存目录 | `mod.rs` 691–715 行：macOS 为 `~/Library/Caches/RoamKey/received`，其他系统为 `%TEMP%\roamkey\received` | 路径按系统 |
| 拖入应用的缓存与一天清理 | `drag.rs` 256–263、347–365 行（`drops` 目录，`.roamkey-` 前缀） | 清理逻辑与系统无关，目录按系统 |
| 落点判定（辅助功能树、Finder、桌面） | `drag.rs` 208–230 行、`drop.m` 31–91 行 | macOS 专属 |
| 原子不覆盖的发布（`renamex_np(RENAME_EXCL)`，重名加 ` (n)`） | `drag.rs` 367–396 行 | macOS 专属（系统调用） |
| 拖影（子进程 `--roamkey-native-drop --preview`，文件名走管道） | `drag.rs` 136–190 行、`drop.m` 185–296 行 | 子进程这个做法可复用，画法是 AppKit |
| 拖入应用（子进程发起原生拖放，固定在松手点；输入计数器判断有没有新点击） | `drag.rs` 289–341、398–452 行、`drop.m` 109–183 行 | macOS 专属 |
| 来源端：识别正在拖文件（拖拽粘贴板的变化计数）、撤销本机拖动（发一个带标记的 Esc）、按压状态机 | `input-capture/src/file_drag.rs` | 状态机（`Press`、`Files`、`Release`、120 秒）与系统无关；读拖拽粘贴板和发 Esc 是 macOS 专属 |
| 粘贴键拦截 | `input-capture/src/paste_hook.rs`（全局开关，与系统无关）；`macos.rs` 约 1465–1495 行（本机 ⌘V，约 1235 行调用）；`file_transfer/paste_filter.rs`（转发来的 ⌘V，只认 Meta） | 拦截本机按键是 macOS 专属；过滤器写死了 Meta |
| 剪贴板上的文件 | `input-capture/src/pasteboard_files.rs`（读写文件列表、重放 ⌘V）；`input-capture/src/clipboard.rs` 145–176 行只在 macOS 上读文件列表 | macOS 专属 |
| 通知 | `roamkey/src/notify.rs`：macOS 用 `osascript`，其他系统只写日志 | Windows 上目前用户看不到 |
| 能力位 | `roamkey-proto/src/lib.rs` 约 76–89 行：`CAP_FILE_DRAG_V1`、`CAP_DRAG_PREVIEW_V1` 只在 macOS 写入 `PROTOCOL_CAPABILITIES`（003 第 1 轮已在前面加了 `CAP_GRID_V1`、`CAP_GROUP_V1`） | 一处开关 |
| 服务层、采集层、回放层的接线 | `service.rs`、`capture.rs`、`emulation.rs` 里约 60 处 `target_os = "macos"`（含几处没有空格的写法，位置见 contracts 4.10） | 接线逻辑本身与系统无关，只是被关着 |
| 防火墙 | `roamkey/src/firewall.rs` 17–18、65–79 行：Windows 规则按程序放行 TCP 和 UDP | 文件通道在 Windows 上已经放行 |
| TCP 监听 | `FileTransfer::new`（`mod.rs` 372 行）在所有系统上都启动 | Windows 上已经在监听 |

**决定**：

- 传输协议、TLS 通道、归档流、一次性标识、中转、取消、15 秒与 50 MB 的规则、一天清理全部复用，只放开 `cfg`。
- 按压状态机从 `input-capture/src/file_drag.rs` 里拆成与系统无关的部分，macOS 读拖拽粘贴板的部分搬到 `file_drag/macos.rs`，Windows 另写 `file_drag/windows.rs` 风格的探测（见 R03）。
- `roamkey/src/file_transfer/drag.rs` 拆成与系统无关的核心（一次性标识、收发、`receive_into` 的骨架）与 `drag/macos.rs`（原样搬走的落点判定、发布、拖影、拖入应用）、`drag/windows.rs`（新写）。
- 新增与系统无关的纯函数模块：文件名改写（R08）、失败分类与通知文字（R09）、后台与 Windows 辅助进程之间的行协议（R16）。

**没选的方案**：

- 另写一套 Windows 专用的传输：重复 TLS、信任与中转，违反"数据通路不绕行"，并且 Mac 与 Windows 之间无法互通。
- 不拆 `drag.rs`、只在里面加 `#[cfg(windows)]` 函数：宪章原则四要求模块级隔离，避免逐函数的 `cfg`。

## R02 协议：需不需要新事件、要不要升版本

**问题**：Windows 加入后，线上格式要不要变？

**查到的事实**：

- [代码] 文件拖拽用到的事件 `FileDrop`、`FileReturn`、`FileHover`、`FilePreview` 与剪贴板帧 `ClipboardFileOffer`、`ClipboardFilePull` 都已存在，编码与系统无关（`roamkey-proto/src/lib.rs` 约 366–376 行定义、约 596–602 行事件类型、约 857–880 行解码）。
- [代码] 对端是否支持只看 Hello 里的能力位（`file_transfer/mod.rs` 122–131 行；界面上的"暂不支持"也由这个答案决定，`DOC.md` 145–155 行）。
- [代码] 003 的"带着主控端发起的文件拖拽时允许换目标"要求目标的 Hello 带 `CAP_FILE_DRAG_V1`（`specs/003-screen-arrangement/data-model.md` 3.2 节前提 4）。

**决定**：

- 不新增事件、不改任何已有事件和归档流的编码，协议标识 `ROAMKEY1` 不变。唯一的协议层改动：Windows 也在 `PROTOCOL_CAPABILITIES` 里写入 `CAP_FILE_DRAG_V1 | CAP_DRAG_PREVIEW_V1`。这不是序列化格式的变化，所以按 AGENTS.md 不需要升版本；能力位本身就是协商手段。
- 写入能力位放在最后一轮（plan 第 3 轮），在 Windows 的收发都接好之后，避免中间版本对外宣称支持而实际不支持。
- FR-027（不再显示"暂不支持"）因此自动成立：界面只看后台给的 `LocalFileTransfer(bool)` 与对端的支持情况，不看系统。

**新旧版本共存**（[推测]，由能力位的现有用法推出）：新 Windows 与旧 Mac 之间可以互传（旧 Mac 看到能力位就会发拖拽与通告）；旧 Windows（没有能力位）与新 Mac 之间仍显示"暂不支持"；新 Windows 与旧 Windows 不互传。详见 contracts 第 1 节。

**没选的方案**：

- 给拖拽加"总大小"字段，好让 50 MB 通知在开始时就带上大小：要么改 `FileDrop`、`FilePreview` 的编码（要升版本），要么加新事件与新能力位。本 feature 用"收到满 50 MB 时通知"代替（R10），不改协议。
- 加一种"来源读不出"的归档条目，让接收端分清"连接断了"和"来源文件读不出来"：改归档流的格式，需要能力位协商；本 feature 改为来源端自己通知（R09）。

## R03 Windows 作为拖拽来源（FR-002、FR-015、FR-016）

**问题**：用户在资源管理器里按住文件拖到屏幕边缘时，怎样知道拖的是磁盘上已有的文件、拿到路径，越过边缘后怎样撤销本机那次拖动？

**查到的事实**：

- [代码] Windows 采集后端只有低级钩子（`WH_MOUSE_LL`、`WH_KEYBOARD_LL`），在钩子过程里判断是否越过边缘、立即开始抓取，此后吞掉所有鼠标键盘事件（`input-capture/src/windows/event_thread.rs` 388–517 行）。它不记录鼠标键是否按着，没有任何拖拽相关的逻辑；按着左键碰到边界时现在会照常越到对方电脑。越界判断用钩子给出的未被夹住的坐标（`display_util.rs` 的 `entered_barrier`，内部调用私有的 `moved_across_boundary`）。构造 `CaptureEvent::Begin` 在约 454 行，只写了 `cursor` 与 `normalized_cursor`。003 的 T028 还会在这个文件里加"只报告"的边界与进入比例。
- [代码] macOS 的做法：左键按下时记下拖拽粘贴板的变化计数；按着键越过边缘时，若计数变了且粘贴板上是文件网址，就开始抓取并发一个带标记的 Esc 让 Finder 撤销本次拖动；不是文件时光标留在本机（`input-capture/src/macos.rs` 约 1195–1340 行，`file_drag.rs` 约 150–218 行）。按压来自本进程（回放出来的）时视为"被控端带文件返回"。
- [文档] Windows 上的拖放是 OLE 拖放：来源调用 `DoDragDrop`，在它的模态循环里对光标下的窗口调用已注册的 `IDropTarget`；Windows 没有全局"当前拖拽内容"可查。Esc 由 `DoDragDrop` 检测并以 `fEscapePressed = TRUE` 交给来源的 `IDropSource::QueryContinueDrag`，文档规定此时应返回 `DRAGDROP_S_CANCEL`、不发生投放（<https://learn.microsoft.com/en-us/windows/win32/api/oleidl/nf-oleidl-idropsource-querycontinuedrag>）。
- [文档] 低级鼠标钩子的 `MSLLHOOKSTRUCT.pt` 是"按每显示器感知的屏幕坐标"；`flags` 的 `LLMHF_INJECTED` 表示事件是注入的；`dwExtraInfo` 原样带着注入者给的附加值（<https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-msllhookstruct>）。
- [代码] Windows 回放端调用 `SendInput` 时 `dwExtraInfo` 一律为 0（`input-emulation/src/windows.rs` 268、304、321、345 行），采集端目前分不出"回放出来的按压"与本机按压。
- [文档] 文件拖拽的数据格式是 `CF_HDROP`，路径用 `DragQueryFileW` 读出（`learn.microsoft.com/windows/win32/shell/clipboard#cf_hdrop`，arboard 源码注释引用了同一页）。

**决定**：

1. **识别"正在拖文件"用试探窗口**：Windows 采集线程在左键按着、光标将要越过某条已登记的边界时，**先不开始抓取**，而是把一个只有几个像素、几乎全透明、置顶、不抢焦点的"试探窗口"放到光标所在的边缘处，放行这次移动。这个窗口用 `RegisterDragDrop` 注册了自己的 `IDropTarget`。资源管理器的拖放循环在下一次移动时会对它调用 `DragEnter`，交出 `IDataObject`：
   - 带 `CF_HDROP` → 读出全部路径，记为"是文件"；之后再碰到这条边时开始抓取（与 macOS 的 `Crossing::New` 等价）。
   - 不带 `CF_HDROP`（文字、网址、压缩包查看器里的虚拟条目） → 记为"不是文件"，本次按压内不再越界，光标留在本机，本机的拖动不受影响（FR-015）。
   - 按着键却在 300 毫秒内没有收到 `DragEnter`（拖窗口、拖选文字、画图等不是 OLE 拖放的按压） → 同样记为"不是文件"。
   试探窗口在按压结束、越界完成或判定完成时立即隐藏。
2. **拿到的是绝对路径，只留在本机**：路径进入一次性标识表（`drag::Offers`），线上只发随机标识，与 Mac 相同（FR-025）。只接受绝对路径、且文件名可转成 UTF-8 的条目（与 macOS 的 `read_drag` 检查一致）。
3. **撤销本机那次拖动（FR-016）**：开始抓取之后，钩子过程向本线程投递一条"撤销"消息，由消息循环用 `SendInput` 注入一次 Esc 按下与抬起（不在钩子过程里直接注入，见第 6 条），`dwExtraInfo` 写上"取消标记"。自己的键盘钩子见到这个标记就原样放行、不转发、不当作用户的 Esc。资源管理器的 `DoDragDrop` 收到 Esc 后取消，不发生复制或移动。试探窗口收到 `DragLeave`，不投放。
4. **区分"回放出来的按压"**：Windows 回放端给所有 `SendInput` 的 `dwExtraInfo` 写上"回放标记"。采集线程看到带回放标记的左键按下，记为 `replay = true`，越界时走"被控端带文件返回主控端"的路径（`Begin{returning_files}` → `FileReturn`/`FilePreview`），与 macOS 用进程号判断的语义相同。
5. **主控端在 Windows 上松手**：抓取期间、按压状态为"带着文件"时，钩子吞掉左键抬起并发 `FileDrop{Files::Local}`（与 macOS `macos.rs` 约 1203–1225 行相同）。按 Esc（本机键盘，钩子里判断）取消，之后那次抬起照样吞掉。
6. **试探窗口放在单独的线程**（主 Agent 2026-12-21 决定，开工前就按此设计）：采集线程是装低级钩子、有消息循环的专用线程（`event_thread.rs` 295–329 行），它**不**调用 `OleInitialize`。`drop_probe.rs` 另起一个 STA 线程：`OleInitialize`、建隐藏的试探窗口、`RegisterDragDrop`、跑自己的消息循环；`DragEnter` 由 OLE 送到这个线程。钩子过程里不做任何窗口操作，只向试探线程投递"显示 / 隐藏"消息（钩子过程必须很快返回，`event_thread.rs` 443–449 行的注释说明了原因）。
   - 为什么不放在同一线程 [未核实，推理]：`DragEnter` 里向资源管理器取 `CF_HDROP` 是跨进程的 COM 调用，单线程套间在等待返回时会继续派发消息，若试探窗口与钩子同线程，低级钩子过程可能在 `DragEnter` 里重入；`event_thread.rs` 的状态都在线程局部的 `RefCell` 里，重入时若正借用着会 panic；`DragEnter` 慢了还会让钩子超时、被系统摘掉。所以：`DragEnter` 不借用钩子线程的任何线程局部状态，两边只经线程消息与共享的小单元（原子量记状态与代次、路径放在只在读写时持有的锁里，钩子侧只 `try_lock`）交换状态（contracts 2.3、data-model I9、I9a）。

**限制与风险**：

- [未核实] 资源管理器的拖放循环在光标被屏幕边缘夹住、但鼠标仍在往外推时，是否持续对光标下的窗口做命中测试并调用 `DragEnter`。设计上依赖"放行后的下一次移动"，必须在桌面会话里实测（未核实事项 U1）。
- [未核实] 几乎全透明（不透明度 1/255）的分层窗口能否被命中测试找到。文档说分层窗口的命中测试按形状与透明度，全透明处会被穿透；所以不能用 0。需实测（U2）。
- [未核实] 撤销时注入的 Esc 是否一定由资源管理器的拖放循环收到（而不是前台窗口）。拖放循环持有鼠标捕获并自己处理按键，按常理会收到；需实测（U3）。
- 左键抬起被吞掉后，系统记录的左键状态仍是"按下"，直到下一次物理按键。macOS 也吞掉这次抬起（`drop.m` 136 行注释）。Windows 上的影响需实测，必要时在释放抓取后补一个带取消标记的抬起（U4）。
- 来源进程以管理员身份运行（例如以管理员身份打开的资源管理器）时，非提权的试探窗口收不到 `DragEnter`（UIPI，见 R06 的出处），表现为"不是文件"、光标留在本机。记入已知限制。

**没选的方案**：

- 轮询"当前拖拽内容"：Windows 没有这样的接口。
- 只看鼠标键是否按着、越界后再去读剪贴板：拖放不经过剪贴板，读不到。
- 在整条屏幕边缘常驻一条细窗口：会挡住贴边的任务栏、滚动条和窗口边框的点击，平时也会参与命中测试。
- 用 UI 自动化查询资源管理器里选中的文件：拿到的是"选中"而不是"正在拖的"，拖未选中的文件时会错，还需要额外的权限与开销。
- 用 `LLMHF_INJECTED` 判断回放出来的按压：其他注入工具（远程桌面、自动化脚本）也会带这个标志，会把用户的真实操作误判为回放。

## R04 Windows 接收拖来的文件（FR-001、FR-006、FR-012、FR-014）

**问题**：文件从别的电脑拖进 Windows、在桌面或资源管理器窗口里松手，怎样把文件放到那里，同时不要求管理员权限、不出现新的系统提示？

**查到的事实**：

- [代码] macOS 的做法分两类：能识别出目录（Finder 窗口、桌面）时，在目标目录里建隐藏的暂存目录，收完后用"不覆盖"的原子改名逐个放进去，重名加 ` (n)`；识别不出目录（网页、聊天窗口）时收进缓存目录，再在松手点发起一次原生拖放（`drag.rs` 245–345 行）。
- [代码] 接收端在松手时才向来源要文件（`FileDrop` 只带一次性标识），松手前什么都不传（`emulation.rs` 965–1010 行，`capture.rs` 1574–1600 行）。所以"松手前文件还没传完"不会出现；松手前按 Esc 时连请求都不会发（FR-014）。
- [文档] 取资源管理器窗口当前文件夹的标准做法：用 `ShellWindows` 枚举外壳窗口，按窗口句柄找到对应项，经 `SID_STopLevelBrowser` 拿到 `IShellBrowser`，取活动视图的 `IFolderView::GetFolder`，经 `IPersistFolder2::GetCurFolder` 得到 PIDL，再用 `SHGetPathFromIDList` 转成路径；非文件系统位置（"此电脑"、库、回收站）会失败（Raymond Chen，<https://devblogs.microsoft.com/oldnewthing/20040720-00/?p=38393>；`IFolderView::GetFolder` 的参考页）。这些都是同一用户会话里的普通 COM 调用，不需要提权。
- [文档] `std::fs::rename` 在 Windows 上会替换已存在的目标文件（Rust 文档"replacing the original file if `to` already exists"；Win10 1607 以上若文件系统支持 `FileRenameInfoEx` 则行为同 Unix），所以不能用它做"不覆盖"（<https://doc.rust-lang.org/std/fs/fn.rename.html>）。
- [文档] `MoveFileExW` 可以移动文件和目录（目录要求同一卷）；只有带 `MOVEFILE_REPLACE_EXISTING` 才替换已存在的文件（<https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefileexw>）。不带该标志时目标已存在会失败——文档没有写出具体错误码，按惯例是 `ERROR_ALREADY_EXISTS`（183）或 `ERROR_FILE_EXISTS`（80）[未核实，由 Windows 实机单元测试确认，U5]。
- [文档] 路径默认上限 `MAX_PATH` = 260；Win10 1607 起可以经注册表或组策略解除，但资源管理器等外壳程序不一定支持（<https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file>）。
- [代码] 后台进程没有声明 DPI 感知（仓库里没有清单文件，也没有调用 `SetProcessDpiAwareness*`；`grep -rn dpi` 无结果）。

**决定**：

1. **落点判定放在辅助进程里**（理由见 R16）：后台在收到 `FileDrop`（被控端）或本机松手（主控端，带钩子给出的物理坐标）时，启动 `roamkey.exe --roamkey-native-drop --session`。辅助进程先声明"每显示器感知 v2"，再按物理坐标（没有给坐标时用 `GetCursorPos`）做判定：
   - `WindowFromPoint` 取命中窗口，向上找到顶层窗口，看窗口类：
     - `Progman` 或 `WorkerW`（桌面） → 桌面文件夹（`SHGetKnownFolderPath(FOLDERID_Desktop)`）。
     - `CabinetWClass`（资源管理器窗口） → 按上面的标准做法取当前文件夹；Windows 11 的标签页：同一顶层窗口下有多个外壳窗口项时，取"其 `IShellBrowser::GetWindow` 句柄是命中窗口祖先"的那一项 [未核实，U6]。取不到路径（"主文件夹"、"此电脑"、库、回收站、搜索结果、压缩包内部） → "这里放不了"。
     - `Shell_TrayWnd`、`Shell_SecondaryTrayWnd`（任务栏）、开始菜单等外壳界面 → "这里放不了"。
     - 本进程的窗口 → "这里放不了"。
     - 其他 → "程序窗口"（R06）。
   - 输入桌面不是 `Default`（锁屏、UAC 安全桌面）或会话已锁定 → "这里放不了"（spec 边界情形）。
2. **桌面与文件夹窗口直接写文件系统**：沿用 macOS 的做法，在目标文件夹里建暂存目录（名字以 `.roamkey-` 开头，并设"隐藏"属性），收完后对每个顶层条目用 `MoveFileExW(暂存路径, 目标路径, 0)`（不带替换标志）放进去；目标已存在就换成 `名字 (1).扩展名`、`(2)`……，最多 1000 次（FR-012，与 macOS `publish` 同规则）。不经过资源管理器，所以不会出现它的"替换或跳过"对话框、复制进度框（US1 场景 1 要求"没有需要用户处理的系统提示"）。
3. **先建暂存目录再要文件**：暂存目录建不起来（没有写入权限）时立即失败并通知"不能放到这个文件夹：没有写入权限"，不向来源要文件，别处不留东西（US5 场景 5）。
4. **路径长度**：按最终路径检查（目标文件夹 + 改名后的相对路径 + 可能的序号），超过 259 个 UTF-16 单位就让这次传输失败，原因"路径过长"，暂存目录整个删掉（spec 边界情形；托管推导 D4）。不启用 `\\?\` 长路径：即使能写进去，资源管理器和多数程序也打不开。
5. **桌面图标的位置**：文件放进桌面文件夹后，图标位置由资源管理器自动排列决定，不保证出现在光标处。与 macOS 现状一致（`publish` 只改名，Finder 自己摆放）[代码]。spec 边界情形"文件落在用户看到光标所在的位置"按"落点判定不因缩放和多显示器而偏移"理解——由第 1 条的物理坐标保证。主 Agent 2026-12-21 定为托管推导 D17。

**限制**：

- 资源管理器窗口里松手在子文件夹图标上时，文件放进窗口当前的文件夹，而不是那个子文件夹（macOS 会放进图标对应的文件夹，`drop.m` 72–81 行）。要做到相同需要用 UI 自动化做命中测试，代价大且不稳。记为托管推导 D2。
- 启用了 Windows 安全中心的"受控文件夹访问"（默认关闭）时，向桌面、文档等受保护文件夹写入会被拦截，并由系统弹出拦截通知。这是系统提示，违反 FR-006 的精神但无法在不提权的前提下绕开。记入已知限制与风险 [未核实，U7]。
- 杀毒软件扫描新文件期间删除暂存目录可能失败。删除时重试（最多约 10 秒），仍失败就记日志并把路径记进"待清理"清单，下次启动时再删（R09）。

**没选的方案**：

- **由本进程对资源管理器发起一次系统拖放（`DoDragDrop` + `CF_HDROP`）**：资源管理器自己决定重名时的处理（弹"替换或跳过"对话框），违反 FR-012 与 US1 场景 1；它还会弹复制进度框。只用于程序窗口（R06）。
- **虚拟文件 / 延迟提供内容（`CFSTR_FILEDESCRIPTOR` + `CFSTR_FILECONTENTS`，内容在资源管理器读取时才从网络流过来）**：拖影阶段就能放出"真实的"系统拖放，但资源管理器自己处理冲突与进度、失败时是否留下半截文件由它决定（FR-019 无法保证），还要实现 `IStream` 与跨进程的长时间阻塞读取；网络慢时资源管理器的界面线程会被拖住。
- **先收进接收文件夹，再交给外壳复制到落点**：同一份数据多写一次，跨卷时 1 GB 要多复制一遍，难以满足 SC-004（不超过 Mac 之间的 1.5 倍）；交给外壳复制又回到第一条的对话框问题。
- **在后台进程里直接做落点判定**：后台进程没有 DPI 感知，多显示器、缩放不同的情况下坐标会被虚拟化 [文档：`MSLLHOOKSTRUCT.pt` 是每显示器感知坐标，与非感知进程的坐标系不同]；在后台进程里为此改 DPI 感知会影响 003 以前的全部 Windows 坐标代码，范围外。

## R05 光标旁的图标与名称（FR-013）

**问题**：文件拖进 Windows、松手之前，怎样在光标旁显示图标、名称与数量？

**查到的事实**：

- [代码] 发送方每 100 毫秒经当前会话发 `FilePreview{名称, 是否文件夹, 数量}`（支持 `CAP_DRAG_PREVIEW_V1` 时）或 `FileHover`；接收方显示拖影，700 毫秒没有刷新就隐藏（`capture.rs` 1118–1135 行，`drag.rs` 136–190 行，`emulation.rs` 984–998 行）。拖影由子进程画，文件名经匿名管道传入。
- [文档/未核实] `SHGetFileInfoW` 带 `SHGFI_USEFILEATTRIBUTES` 时只按扩展名和属性取系统图标，不要求文件存在（Win32 文档的常见用法）。

**决定**：

- Windows 上沿用"子进程画拖影"的做法：`roamkey.exe --roamkey-native-drop --preview`，从标准输入读 `数量\n是否文件夹\n名称`（与 macOS 相同的格式）。
- 窗口：置顶、`WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`，整体不透明度约 0.92（`SetLayeredWindowAttributes`），不参与命中测试、不抢焦点、不出现在任务栏和 Alt+Tab。每秒约 60 次按 `GetCursorPos` 跟随光标，靠右边缘时贴边（与 macOS `dragOrigin` 相同的规则）。
- 内容：系统小图标（按扩展名，文件夹用文件夹图标；多个时叠 3 层）、圆角底色上的白色文件名（中间截断，最宽 300 逻辑像素）、多于 1 个时的红色数量角标；尺寸按所在显示器的 DPI 缩放。用 GDI 画在普通窗口上（整体透明度由分层属性给），不用逐像素透明，避免 GDI 文字丢失透明度的问题。
- 生命周期：父进程退出、标准输入关闭或 121 秒后自动退出（与 macOS 相同）。

**没选的方案**：在后台进程里开一个窗口线程画拖影——后台没有 DPI 感知，缩放下会模糊、位置偏；子进程崩溃也不会带倒后台（R16）。

## R06 拖进程序窗口（实验性，FR-022、FR-023、US6）

**问题**：落点是浏览器、记事本等程序窗口时怎么投递？怎样做到"用户有新操作就不投递"、"目标权限更高时说明原因"？

**查到的事实**：

- [文档] `DoDragDrop` 在模态循环里对光标下的窗口调用 `IDropTarget`；来源的 `IDropSource::QueryContinueDrag` 返回 `DRAGDROP_S_DROP` 就投放、返回 `DRAGDROP_S_CANCEL` 就取消（出处同 R03）。是否投放由来源自己决定，不要求鼠标键真的按着 [推测，依据是 `QueryContinueDrag` 的返回值语义；U8 实测]。
- [文档] 拖放依赖窗口消息，受"用户界面特权隔离"约束：低完整性级别的进程不能把拖放送进以管理员身份运行的窗口；微软建议目标不要以管理员身份运行（<https://learn.microsoft.com/en-us/archive/blogs/patricka/q-why-doesnt-drag-and-drop-work-when-my-application-is-running-elevated-a-mandatory-integrity-control-and-uipi>）。
- [代码] macOS 用输入计数器（按下鼠标键、按键、滚轮的累计次数）在传输前后对比，有变化就不投递；投递前再核对落点窗口没变（`drop.m` 109–183 行）。macOS 的拖放事件只进辅助进程自己的队列，坐标固定在松手点，所以松手后可以移开鼠标。

**决定**：

1. **判定**：落点判定（R04）结果为"程序窗口"时，辅助进程同时记下：顶层窗口句柄、进程号、是否以更高权限运行（`OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` + `OpenProcessToken(TOKEN_QUERY)` 取 `TokenElevation` 或完整性级别；打不开令牌时当作"更高"）[未核实：非提权进程能否查询提权进程的令牌，U9]。
2. **目标权限更高**（US6 场景 5）：照常把文件收进接收文件夹，通知"这个窗口以管理员身份运行，不能直接放入。文件已保存到接收文件夹"，并在资源管理器中显示。
3. **监视新操作**（FR-023）：辅助进程在落点判为"程序窗口"、回出 `target app` 的那一刻装上自己的低级鼠标与键盘钩子（只计数、一律放行），累计鼠标键按下、按键按下、滚轮次数（本机与回放出来的都算，因为被控端上用户的点击是回放出来的），并记下当时的前台窗口。钩子不记录按了哪个键、点在哪里，不写日志，也不把任何内容交给后台；`deliver` 有结果、收到 `end`、标准输入关闭或会话超时时卸下；落点是文件夹或"这里放不了"时不装。**主 Agent 已确认（2026-12-21，C11）**，作为托管推导 D14 写进 spec。文件到齐、要投递前，计数有变化或前台窗口变了 → 不投递，通知"传输期间有新操作或目标窗口变化，已取消投递"，文件留在接收文件夹并在资源管理器中显示（US6 场景 4）。
4. **投递**：用暂存的文件构造外壳数据对象（`SHCreateDataObject`，或对暂存目录的 `IShellFolder::GetUIObjectOf(IID_IDataObject)`，二者都带 `CF_HDROP`），在辅助进程里调用 `DoDragDrop`，自己的 `IDropSource` 前几次返回 `S_OK`、让目标收到 `DragEnter`/`DragOver`，随后返回 `DRAGDROP_S_DROP`；4 秒内没有结束就取消（与 macOS 的 4 秒相同）。`DoDragDrop` 用的是真实光标位置，所以：
   - 投递前光标仍在松手点 8 个物理像素以内、且命中的顶层窗口仍是原来那个 → 投递。
   - 光标已经移开 → 不投递，文件留在接收文件夹并显示，通知"光标已离开松手的位置，文件已保存到接收文件夹"。这一点与 macOS（可以移开）不同，记为托管推导 D1，**主 Agent 已确认（2026-12-21，C1）**：接受这个差异，理由是把真实光标临时挪回松手点再投递，会和用户此刻的移动打架；而在网页非上传区域误投会让浏览器直接打开文件、离开当前页面。
5. **目标没有接收**（US6 场景 3）：`DoDragDrop` 返回后若效果为"无"，就在资源管理器中显示接收文件夹里的这份文件，通知"程序没有确认接收，请检查后从资源管理器拖入"；不自动重发。
6. **以 `DragAcceptFiles` 方式接收文件的老程序**：OLE 的 `DoDragDrop` 对带 `WS_EX_ACCEPTFILES` 的窗口会转成 `WM_DROPFILES` [未核实，U10]。记事本（US6 场景 2）在 Windows 11 上的实现方式未核实。
7. 文档与界面标明"实验性"（FR-022）。界面位置：每条连接的"接收文件"开关的说明文字（`roamkey-gtk/resources/client_row.ui`、`key_row.ui` 里 `file_receive_row` 的 `subtitle`），**主 Agent 已确认（2026-12-21，C10）**，托管推导 D13。

**没选的方案**：

- 直接取得目标窗口的 `IDropTarget`：它以未公开的窗口属性保存，不能依赖。
- 向目标窗口发 `WM_DROPFILES`：只适用于老式程序，浏览器等用 OLE 拖放的程序收不到；跨进程构造 `HDROP` 也不可靠。
- 把真实光标挪回松手点再投递：见第 4 条。
- 用 `GetLastInputInfo` 判断新操作：鼠标移动也会更新它，会把"移开鼠标"误判为新操作。

## R07 Windows 上的文件复制粘贴（FR-004、FR-018，US3）

**问题**：Windows 上复制的文件怎样通告出去？别处复制的文件怎样在 Windows 上用 Ctrl+V 粘贴？15 秒规则怎样落地？

**查到的事实**：

- [代码] 剪贴板监视器在 Windows 上每 500 毫秒读一次文字，只有 macOS 读文件列表（`input-capture/src/clipboard.rs` 95–176 行）。
- [代码] 依赖里已有 `arboard` 3.6.1（经 `clipboard-win` 5.4.1）：`Clipboard::get().file_list()` 在 Windows 上读 `CF_HDROP`，`Clipboard::set().file_list(&paths)` 写 `CF_HDROP`（`arboard-3.6.1/src/platform/windows.rs` 646–790 行，本机 cargo 缓存）。写入时不带 `Preferred DropEffect`，资源管理器按"复制"处理 [推测]。
- [代码] 收到对端通告时，只有本机支持才"布防"（`offer_remote`，`mod.rs` 496–516 行）；布防后本机 ⌘V 由 macOS 事件监听拦截（`macos.rs` 约 1235、1465–1495 行），转发来的 ⌘V 由回放端的 `PasteFilter` 拦截（`emulation.rs` 的 `consume_input`，约 498–515 行；`paste_filter.rs` 只认 Meta+V）。拦截后下载，15 秒内完成就写剪贴板并重放 ⌘V，超过就只通知（`mod.rs` 562–571 行），用户再按一次时已解除布防，按键照常到达应用、粘贴剪贴板上已有的文件，不重新传输。
- [代码] "Command 当作 Ctrl"在主控端（采集端）把 Meta 换成 Ctrl 后再发出（`capture.rs` 约 356–430 行的 `CommandCtrlMapper`）。所以 Windows 被控端收到的就是 Ctrl+V。
- [代码] 本机复制了文字会解除布防（`service.rs` 约 1721、1805 行），US3 场景 5 已由现有代码满足。
- [文档] Windows 有 `GetClipboardSequenceNumber`，剪贴板每变一次加一 [未核实具体页面，函数名与语义为常识，U11]。

**决定**：

1. **通告**：Windows 的监视循环先比较 `GetClipboardSequenceNumber`，没变就跳过（与 macOS 的变化计数同样的省电做法）；变了就先读文件列表（`arboard` 的 `file_list`），有文件就走现有的"文件"分支（隐私名单、去重、`ClipboardEvent::Files`），否则读文字。资源管理器"剪切"的文件同样当作复制（spec 边界情形）：传输从不删除来源。
2. **本机 Ctrl+V 拦截**：Windows 键盘钩子在"没有在抓取"且已布防时，遇到"只按着 Ctrl（左或右）、没有 Shift/Alt/Win"的 V 按下，吞掉它并调用 `paste_hook::trigger()`；之后这个 V 的自动重复与抬起一并吞掉。没有订阅者时放行（与 macOS 相同）。带回放标记的按键（主控端经回放端按的）不在这里拦，它们已经由第 3 条的 `PasteFilter` 判断过，否则主控端转来的粘贴键会再触发一次本机拦截（复核补充，主 Agent 2026-12-21 已同意）。
3. **转发来的 Ctrl+V 拦截**：`PasteFilter` 增加"本机粘贴修饰键"参数：macOS 为 Meta，Windows 为 Ctrl。US3 场景 6（Mac 键盘、Windows 开了"Command 当作 Ctrl"）因此成立，因为到达 Windows 的已经是 Ctrl。
4. **写剪贴板并重放**：下载完成后用 `arboard` 写 `CF_HDROP`，同时告诉监视器"这是自己写的"（`update_last_files`，避免再通告回去）；15 秒内完成时重放 Ctrl+V：若此刻 Ctrl 没有按着，注入"Ctrl 按下、V 按下、V 抬起、Ctrl 抬起"，按着时只注入 V；`dwExtraInfo` 写"粘贴重放标记"，自己的键盘钩子放行它。超过 15 秒只通知"'{文件名}'已准备好，再按一次粘贴键即可粘贴"，不重放（FR-018）。
5. **右键菜单里的"粘贴"不触发**（spec 假设）：只拦截快捷键。

**没选的方案**：

- **延迟渲染 `CF_HDROP`（`SetClipboardData(CF_HDROP, NULL)`，应用要时再在 `WM_RENDERFORMAT` 里同步下载）**：会把粘贴的程序卡住直到下载完成，大文件时资源管理器无响应；右键"粘贴"也会触发，违反 spec 的假设；15 秒规则无从落地。
- **虚拟文件（`CFSTR_FILEDESCRIPTOR`/`CFSTR_FILECONTENTS`）**：同 R04 的理由。
- 拦截 Win+V：那是 Windows 的剪贴板历史，不是粘贴。

## R08 文件名在两个系统之间的差异（FR-009、FR-010、FR-012）

**问题**：Mac 上合法而 Windows 上不合法的名字、两边规则不同的长度与大小写、Unicode 规范化，怎样处理才能"照常到达、换成可用的名字并告知"？

**查到的事实**：

- [文档] Windows 文件名不得含 `< > : " / \ | ? *`、NUL 与 1–31 的控制字符；不得是 `CON PRN AUX NUL COM1–COM9 COM¹ COM² COM³ LPT1–LPT9 LPT¹ LPT² LPT³`，带扩展名也不行（`NUL.txt`、`NUL.tar.gz` 等同于 `NUL`）；不得以空格或句点结尾；不要假设区分大小写；路径默认上限 260（出处同 R04）。
- [代码] 现在的收端完全不改名：`sanitize` 只拒收空、含 NUL、含 `\`、非普通组件的路径，然后直接 `create_dir`/`create_new`（`archive.rs` 174–183、263–293 行）。在 Windows 上，`PathBuf::from("a:b")` 会把 `a:` 解析成盘符前缀，于是整次传输以"路径越界"失败 [推测，依据 Rust 的 Windows 路径解析规则]。
- [已否定，2026-12-21 实测：APFS 上限按 255 个 UTF-16 单位算，255 个汉字的名字能建] 原推测：APFS 单个名字上限 255 个 UTF-8 字节，NTFS 是 255 个 UTF-16 单位。Windows 上 100 个汉字的名字（200 个 UTF-16 单位以内、合法）到 Mac 是 300 字节，超出上限。
- [推测] Mac 上来自旧 HFS+ 卷或部分程序的名字是分解形式（NFD）；NTFS 不做规范化，分解形式的韩文到 Windows 上会显示成散开的字母。依赖里已有 `icu_normalizer` 2.2.0（经 `url`/`idna` 引入，许可证 `Unicode-3.0`，在 `deny.toml` 允许名单里）[代码：`Cargo.lock` 1763 行、cargo 缓存里的 `Cargo.toml`]。

**决定**：新增纯函数模块 `roamkey/src/file_transfer/names.rs`，所有系统都编译、在本机做单元测试；收端按**本机**的规则改写，发送端照发原名（FR-025：对方只得到名字和内容）。

| 情形 | Windows 收端 | macOS 收端 |
| --- | --- | --- |
| 非法字符 `< > : " \ | ? *` 与 1–31 | 换成 `_` | 不变（`/` 不可能出现在单个组件里；`\` 维持现状，见下） |
| 保留名（不分大小写，含带扩展名的） | 在主干后加 `_`：`CON.txt` → `CON_.txt` | 不变 |
| 结尾的空格与句点 | 去掉；去掉后为空则为 `_` | 不变 |
| 单个名字过长 | 超过 255 个 UTF-16 单位时截短主干、保留扩展名，不在代理对中间截断 | 超过 255 个 UTF-16 单位时同样截短（原写 UTF-8 字节，见上），不在字符中间截断 |
| Unicode 规范化 | 转成 NFC | 不变 |
| 同一目录里改写后重名（含仅大小写不同） | 后到的加 ` (n)`，按不分大小写比较 | 按现状（`create_new` 失败让整次传输失败）——Mac 与 Mac 之间的行为不变 |
| 与落点里已有的文件重名 | ` (n)`（R04、FR-012） | 现状 |
| 整个路径过长 | 超过 259 个 UTF-16 单位就失败，原因"路径过长" | 现状 |

- 改名是按目录记的：目录被改名后，它下面的条目按改写后的父目录继续。每次改名记下（原相对路径, 新相对路径）。收完后按 FR-010 通知"有 N 个名字在这台电脑上不能用，已自动改名："并逐行列出"原名 → 新名"；通知放不下时只列前几个，末行写"另有 M 个，完整清单见 RoamKey 日志"，完整清单写进日志（主 Agent 2026-12-21 决定；截断规则与上限见 contracts 第 8 节：Windows 气泡 255 个 UTF-16 单位，macOS 取 200；"只列前几个"是托管推导 D16）。
- 替换字符选 `_` 而不是全角的同形字符（`：？＊`）：结果可预期、不引入看起来相同的"混淆字符"；缺点是不如全角好读。**主 Agent 已确认（2026-12-21，C2）**：用 `_`，托管推导 D3。
- `sanitize` 改为先按 `/` 拆成组件、再逐个校验与改写；Windows 收端不再因为 `\` 拒收整次传输，而是把它换成 `_`。macOS 收端维持"含 `\` 就拒收"的现状，以守住 FR-026；这是 Mac 与 Mac 之间已有的问题，列为后续事项（**主 Agent 已确认（2026-12-21，C9）**；行为不变，不算托管推导）。
- 依赖：`roamkey` 直接依赖 `icu_normalizer`（锁文件已有同一版本 2.2.0，不新增包）。**主 Agent 已确认（2026-12-21，C8）**。

**没选的方案**：

- 在发送端按对方的规则改好名字再发：发送端要知道接收端的系统（Hello 里没有），而且中转时（Windows → Mac 主控端 → Windows）中间那台会按错误的规则改。
- 发现非法名字就让整次传输失败：违反 FR-010。
- 用私用区字符（SMB 的 SFM 映射）保留原字符：资源管理器里显示为方框，用户看不懂。
- 新增 `unicode-normalization` 包：锁文件里没有，`icu_normalizer` 已有。

## R09 失败、取消与清理（FR-019–FR-021，US5）

**问题**：各种失败怎样分类、怎样通知、怎样保证落点不留半截文件？"已传到但放不进去"的文件放在哪里？

**查到的事实**：

- [代码] 现在拖拽失败时 macOS 按 `io::ErrorKind` 给出几种笼统的中文提示（`drag.rs` 79–90 行）；粘贴失败时通知英文的 `Failed to receive …: {e}`（`mod.rs` 572–578 行）。
- [代码] 拖拽的暂存目录是 `tempfile::TempDir`，失败时析构自动删除；落到程序窗口时 `keep()` 保留在 `drops` 目录，一天后由下一次拖放清理（`drag.rs` 266–268、339–341、347–365 行）。
- [代码] 拖拽流整体超时 1 小时（`drag.rs` 270–274 行）；粘贴下载没有超时；中途断网时 TCP 读会一直等，直到 1 小时或连接被系统判死。`ActiveStreams` 只在取消授权时中止（`mod.rs` 593–599 行）。
- [代码] 来源端读文件失败时（文件被删、被改小、被占用、云端占位文件读不出），`write_archive` 返回错误、连接被直接关闭，接收端只看到流意外结束（`archive.rs` 147–163 行；`drag.rs` 47–52 行只记日志）。
- [推测] Rust 的 `io::ErrorKind::StorageFull` 已稳定（工具链 1.95）；Windows 的 `ERROR_DISK_FULL`（112）、`ERROR_HANDLE_DISK_FULL`（39）会映射到它 [未核实映射表，单元测试改用原始错误码兜底，U12]。

**决定**：

1. **失败分类**：新增纯函数模块 `roamkey/src/file_transfer/failure.rs`，把错误分成 FR-020 的八类：连接中断、空间不足、位置不能写入、这里放不了文件、目标程序没有接收、目标程序权限更高、路径过长、其他。判断顺序：显式的业务原因（落点判定、投递结果、路径检查）优先；否则看 `ErrorKind`（`StorageFull` → 空间不足；`PermissionDenied` → 不能写入；`TimedOut`/`ConnectionReset`/`ConnectionAborted`/`UnexpectedEof`/`BrokenPipe` → 连接中断）；再看 Windows 原始错误码（112、39 → 空间不足；5 → 不能写入；206 → 路径过长）；其余为"其他"。
2. **通知**：每次失败都通知一次，文案取交互设计第 8 节（contracts 第 8 节列全）。拖拽与粘贴共用一套。Mac 接收端的拖拽失败通知、粘贴的三条通知（开始接收、已准备好、没有收到）也改用这套文字（**主 Agent 已确认（2026-12-21，C3）**：会改变 Mac 与 Mac 之间的通知文字，但不改变行为；否则 Windows → Mac 的失败无法满足 FR-020；托管推导 D10）。
3. **空闲超时**：文件流 30 秒没有任何字节就判为"连接中断"并中止（包一层读写包装，与 `Tracked` 同样的写法）。拖拽与粘贴共用，Mac 也生效（**主 Agent 已确认（2026-12-21，C7）**；否则拔网线后最长要等 1 小时才失败，US5 场景 2 与 SC-005 无法验证）。**这会改变 Mac 与 Mac 之间已有的行为**（现在拖拽 1 小时超时、粘贴没有超时），作为托管推导 D11 写进 spec。代价 [推测]：来源是"只在云端"的占位文件（OneDrive、iCloud）且系统要先下载 30 秒以上才能交出第一块数据时，会被误判为连接中断。
4. **来源端也通知**：来源端发送失败（读不出、被改小、被占用）时，来源电脑通知"没有发出'{文件名}'：文件读不出来或在发送时被改动"。接收端那边只能看到流断了，按"连接中断"通知，文字与 contracts 第 8 节一致："没有收到{文件名或数量}：与'{电脑名}'的连接中断了"。两边合起来满足"每一次失败都有用户可见的通知"（托管推导 D8）。
5. **不留半截文件**（FR-019）：
   - 文件夹落点：一切写在隐藏的暂存目录里，只有全部收完才逐个移出；失败时整个删掉。删除失败（杀毒软件占用）时最多重试约 10 秒；仍失败就把路径写进 `%LOCALAPPDATA%\RoamKey\Cache\pending-cleanup.txt`，下次启动时再删 [推测：杀毒软件的占用时长]。
   - 移出到一半失败（例如第三个顶层条目移出时空间不足——同一卷改名不占空间，实际只可能是权限或路径过长）：已移出的保留（它们是完整的），未移出的删掉，通知说明。
   - 粘贴：暂存在 `Cache\received\<编号>`，失败时整个删掉（现有逻辑）。
6. **接收文件夹**（FR-021）：Windows 上为 `%LOCALAPPDATA%\RoamKey\Cache\drops`（macOS 现为 `~/Library/Caches/RoamKey/drops`，不变）。"放不了"、"程序没有接收"、"程序权限更高"、"有新操作"、"光标已离开"时，文件留在这里的一个子目录里，并用 `SHOpenFolderAndSelectItems` 在资源管理器中选中显示（由辅助进程做，见 R16）。超过一天的子目录在下一次拖放时清理（沿用 `prune_cache`）。粘贴暂存改为 `%LOCALAPPDATA%\RoamKey\Cache\received`（原为 `%TEMP%\roamkey\received`），两处放在一起、跟日志目录同级 [代码：日志在 `%LOCALAPPDATA%\RoamKey\logs`，`README.md` 约 603 行；配置也在 `%LOCALAPPDATA%\RoamKey\`，`roamkey/src/config.rs` 约 76 行]。**主 Agent 已确认（2026-12-21，C13）**，托管推导 D12。
7. **传输进行中删除或改动了来源文件**：见第 4 条；接收端暂存删除，不留半截。主 Agent 2026-12-21 定为托管推导 D8（不与需求条文冲突）。
8. **符号链接**（spec 边界情形第 4 条原文；粘贴且有一端是 Windows 的缺口为托管推导 D15，主 Agent 2026-12-21 决定，同日收窄）

   **现状（复核时只读了代码，工作区 2026-12-21）**：
   - 读过的文件：`roamkey/src/file_transfer/archive.rs`（`summarize` 约 50–69 行、`write_archive` 约 106–171 行、`read_archive` 与 `read_drag_archive` 约 210–225 行、`unpack` 约 227–306 行、测试 `drag_rejects_top_level_and_nested_symlinks_before_creation` 约 393–412 行）；`roamkey/src/file_transfer/drag.rs`（`Offers`/`register_drag` 约 7–39 行、`push_drag` 约 41–54 行、`receive_drop` 的通知约 78–90 行、`serve` 约 107–120 行、`receive_into` 约 245–340 行）；`roamkey/src/file_transfer/mod.rs`（`offer_local` 约 442–470 行、`start_download` 的通知约 540–580 行、`serve_offer` 约 828–857 行、文件头说明中转"原样转发、不落盘"约 18–20 行）；`roamkey-proto/src/lib.rs`（`FileOffer` 约 1489–1494 行、`GroupOs` 约 1680–1685 行）。
   - 发送端没有任何预先检查：开始拖、越过边缘、松手时都不看内容里有没有链接（`register_drag` 只记下路径）。`write_archive` 把链接原样作为链接条目发出（约 120–127 行）。
   - 拖拽时由**接收端在松手之后、接收过程中**发现：`read_drag_archive` 以 `allow_links = false` 调 `unpack`，读到链接条目就返回 `InvalidData` "跨机拖放不支持符号链接"（约 294 行）。链接之前的条目已经写进暂存目录，暂存目录是 `tempfile` 的临时目录，出错时连同里面的东西一起删掉，落点不留下文件；测试约 393–412 行只核对了"链接本身没有建出来"。
   - **用户看不到原因，与 spec 135 行"并让用户知道原因"对不上**：`receive_drop` 把错误写进日志（"文件拖放失败，跨机拖放不支持符号链接"），通知按 `ErrorKind` 选文字，`InvalidData` 落到兜底分支，用户看到的是"文件拖放未完成，详情请查看 RoamKey 日志"（`drag.rs` 约 82–88 行）。"跨机拖放不支持符号链接"这句只出现在日志里，没有哪句现成的通知文字可以沿用。
   - 来源电脑：接收端中止后来源的写入失败，只写一条 `warn` 日志"发送拖拽文件失败"（`drag.rs` 约 49–51 行），没有通知。
   - 粘贴：`read_archive` 以 `allow_links = true` 调 `unpack`，unix 上原样建出链接（约 295–298 行），非 unix 上只写日志跳过（约 299–300 行），用户看不到。
   - 中转：主控端中转粘贴（`serve_offer` 约 849–853 行）与拖拽（`drag.rs` 约 114–117 行）都是 `tokio::io::copy` 原样转发字节流，不解包。
   - 文件公告 `FileOffer` 只有 `id`、总字节、个数、名字，不带来源电脑或系统；接收端只知道直接的上游（中转时是主控端），不知道来源是哪台。

   **005 的做法**：
   - 拖拽（原文，不是推导）：沿用现有的判定时机——由接收端在接收过程中发现，整次取消，不留下文件，通知原因。Windows 作来源时同样不做预先检查，`write_archive` 照旧把链接（含目录联接）作为链接条目发出，由接收端拒收；Windows 作接收端时 `read_drag_archive` 同样拒收，暂存目录删除（删不掉时进待清理清单，data-model E08），落点不留下文件。唯一的改动是把这个错误标成显式原因 `Reason::ContainsLink`，通知文字说明原因（contracts 第 8 节"拖拽里有链接"一行），补上 135 行要求的"让用户知道原因"。Mac 接收端的这条通知随 C3/D10 一起改，Mac 之间拖拽的行为（不传输、不留文件）不变。来源电脑一侧不加通知：对方中止属于 contracts 4.5"对方中止或断开"，不发 `send_failed`。代价：链接排在大文件后面时，要等前面的内容传完才知道这次不传；开始拖之前就检查要在越过边缘时把整个文件夹走一遍（与 D5 的代价相同），本 feature 不做，记为后续工作。
   - 复制粘贴，Mac 与 Mac 之间：不改。经主控端中转时，因为中转原样转发，结果只取决于来源与接收两台，中转的主控端是 Windows 也不影响。
   - 复制粘贴，有一端是 Windows（托管推导 D15）：由 Windows 那一端处理，不改归档格式与协议。
     - Windows 接收：`read_archive` 遇到链接条目读出目标后丢弃、不建链接、计数，其余照常；传完在 Windows 上通知"有 N 个链接没有传输"。现在非 unix 上已经是"只写日志跳过"，改动只是加计数与通知。
     - Windows 作来源：`write_archive` 在 Windows 上为粘贴打包时不放进链接条目，只计数；整次发完后在 Windows 上通知"有 N 个链接没有发出"。Mac 接收端收到的流里没有链接，照常完成、不另外提示。拖拽打包仍然放进链接条目（为了让接收端按原文整次拒收），所以 `write_archive` 要多一个参数区分这两种用法。
     - Windows 的目录联接在 Rust 里同样当作符号链接（[推测：标准库在 Windows 上把"名字替代"类重解析点——符号链接与挂载点——都算作 `is_symlink`，没有核实]，T084 在打包机的测试目录里建一个目录联接核对）。
   - 为什么来源是 Windows 时不在 Mac 接收端跳过并提示：接收端分不清链接条目来自哪个系统（文件公告与文件流都不带来源；按直接上游的系统判断，经主控端中转时会判错——Windows 主控端中转两台 Mac 之间的粘贴会被误当成"有一端是 Windows"）。要在 Mac 接收端提示，得在文件公告或文件流里加来源系统或链接数，属于序列化变更，要升协议版本、照顾旧版本。代价：Windows → Mac 粘贴时，"有 N 个链接没有发出"出现在 Windows 屏幕上，用户此刻看的是 Mac。

**没选的方案**：

- 每种 `io::Error` 原样显示：用户看不懂，也不满足"说明属于哪一类"。
- 用 DTLS 会话断开来中止文件流：会话可能在文件流仍正常时短暂断开重连（例如换网卡），误杀传输；空闲超时只看文件流本身。

## R10 大文件通知（FR-017）

**问题**：超过 50 MB 的传输开始时通知"正在接收什么、来自哪台电脑"。粘贴路径已经有（但不带来源电脑名）；拖拽路径没有，而且接收端事先不知道总大小。

**查到的事实**：[代码] 粘贴的 `FileOffer` 带总大小，`start_download` 在开始时判断 50 MB（`mod.rs` 546–552 行）。拖拽的 `FileDrop`、`FilePreview` 不带大小（R02）；归档流里每个文件条目才带自己的大小（`archive.rs` 8–15 行）。

**决定**：

- 粘贴：沿用开始时判断，文案加上来源电脑名（服务层把对端显示名交给下载任务）。
- 拖拽：接收端累计收到的字节数，**首次达到 50 MB 时**通知"正在接收来自'{电脑名}'的{文件名或 N 个项目}…"（不带总大小）。对 1 GB 的文件，这在开始后不到一秒就会出现 [推测：局域网千兆约 100 MB/s]。Mac 接收端同样生效。**与 FR-017、US5 场景 1 的"传输开始时"有出入，待用户决定，答复前按此实现。** 两种做法的代价：照原文做要在开始时知道总大小——要么改协议（新能力位，`FileDrop`/`FilePreview` 或文件流开头带总大小，新旧版本协商，旧对端仍按现方案），要么让来源电脑在越过屏幕边缘时先把整个选中内容走一遍统计大小（复制粘贴现在就在复制时这样统计，`archive.rs` 的 `summarize`；文件夹很大时越过边缘会明显变慢）；现方案不改协议，代价是通知晚约 1 秒、不带总大小。
- 托管推导 D5；**主 Agent 已确认（2026-12-21，C3 的一部分）**：这样做不改协议；代价是通知不显示总大小，也不是"传输一开始"就出现。spec FR-017、US5 场景 1 写的是"传输开始时"，这一出入已列进 plan 复核记录，请用户确认。

**没选的方案**：给拖拽事件加总大小——要改协议（R02）。

## R11 Windows 上的通知怎样让用户看到

**问题**：FR-017、FR-018、FR-020、FR-010 都要求"通知"，而后台的 `notify()` 在 Windows 上只写日志（[代码] `notify.rs` 8–22 行；003 的 quickstart 第 6 节也记着"后台的系统通知在 Windows 上目前只记日志"）。

**查到的事实**：

- [代码] Windows 上界面进程已经有通知区域图标（`roamkey-gtk/src/windows_tray.rs`，用 `Shell_NotifyIconW` 的 `NIM_ADD`/`NIM_MODIFY`；`roamkey-gtk/Cargo.toml` 已开 `Win32_UI_Shell`）。关闭窗口后程序留在通知区域继续工作（`README.md` 325–334 行）。
- [文档] Win32 桌面程序发"Toast"通知需要应用标识（AUMID），旧文档要求开始菜单里有带该标识的快捷方式，新文档的示例把标识登记在 `HKEY_LOCAL_MACHINE\Software\Classes\AppUserModelId\<AUMID>`（需要管理员）；点击通知回到程序还要注册 COM 激活器（<https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/send-local-toast-other-apps>，`quickstart-sending-desktop-toast` 页）。登记在 `HKEY_CURRENT_USER` 下是否同样有效 [未核实，U13]。
- [未核实] 通知区域图标的气泡（`NIF_INFO`）在 Windows 10/11 上以系统通知的样式显示，归属于这个程序，不需要应用标识（U14）。

**决定**：

- Windows 上，后台的 `notify(text)` 把文字经前后台通道发给界面（新事件 `FrontendEvent::DesktopNotice`，contracts 第 5 节），界面在通知区域图标上弹气泡（`NIM_MODIFY` + `NIF_INFO`）。没有界面连着时只写日志。
- macOS 不变（后台直接 `osascript`）；Linux 不在范围（只写日志，与现状相同）。
- 托管推导 D6：只开后台、没开界面时（例如命令行 `roamkey daemon`），Windows 上看不到通知。
- **主 Agent 已确认（2026-12-21，C4）**：走通知区域气泡。理由：不写注册表、不需要快捷方式、不新增系统提示，用的是已有的图标；Toast 要么需要管理员写 `HKLM`，要么依赖未核实的 `HKCU` 登记。

**没选的方案**：后台直接用 WinRT 的 `ToastNotificationManager`（理由同上）；后台自己再建一个通知区域图标（与界面的图标重复，任务栏上出现两个）。

## R12 权限与信任（FR-006、FR-024、FR-025）

**问题**：Windows 上用文件传输会不会要求管理员身份或产生新的系统提示？信任与加密是否与 Mac 之间相同？

**查到的事实与决定**：

| 环节 | 事实 | 结论 |
| --- | --- | --- |
| 文件通道 | [代码] 同一套 TLS 配置：服务端只接受已授权指纹（`tls.rs` 61–84 行），客户端钉住 DTLS 会话的指纹（115–134 行）；`FETCH` 与 `DRAG_FETCH_V1` 还要求本机对该对端开着 `file_send`（`mod.rs` 928–960 行） | Windows 与 Mac 完全相同（FR-024） |
| 防火墙 | [代码] 001 的规则按程序放行 TCP 与 UDP（`firewall.rs` 17–18、65–79 行）；TCP 监听在 Windows 上早已启动 | 不产生新的防火墙提示 |
| 低级钩子、`SendInput`、OLE 拖放、剪贴板、`ShellWindows`、`DoDragDrop`、通知区域气泡 | [文档/推测] 都是同一用户会话、同一完整性级别内的普通调用，不需要提权，不弹出授权框 | 符合 FR-006；以管理员身份运行的目标窗口按 R06 处理 |
| 辅助进程 | 同一个 `roamkey.exe` 以同一身份启动；`main.rs` 已是 GUI 子系统（`#![cfg_attr(windows, windows_subsystem = "windows")]`），启动子进程不会闪出控制台 [代码] | 不产生提示 |
| 受控文件夹访问 | 见 R04：开启时系统会拦截并提示 | 已知限制，不能在不提权的前提下避免 |
| 路径不出本机 | [代码] 线上只有一次性标识、通告里的名字与归档里的相对路径；Windows 的 `CF_HDROP` 绝对路径只进本机的标识表 | 符合 FR-025 |
| 辅助进程的参数 | 文件名、路径一律经标准输入输出的管道传，不放进命令行（命令行对同一用户的其他进程可见），与 macOS 拖影的做法相同（`drag.rs` 153 行注释） | 隐私 |

## R13 与 001 的开关、隐私名单，以及 002 的数据门槛的关系（FR-005）

- [代码] 文件的收发只看每条连接的 `file_send`、`file_receive`，与文字剪贴板的开关无关（`DOC.md` 163–182 行；`emulation.rs` 39–53 行；`service.rs` 约 1840、2023、2049 行）。Windows 沿用，不新增开关。
- [代码] 剪贴板隐私名单（按前台程序抑制）在监视器里对文件分支同样生效（`clipboard.rs` 158–166 行）；前台程序识别在 Windows 上已实现（`frontmost_app.rs` 354 行起）。Windows 打开文件分支后自然覆盖。
- [代码] 002 的数据门槛：自动建立、还没进入过的连接，不互通剪贴板文字、文件通告与文件拉取（`DOC.md` 330–351 行）。拖拽本身没有单独的门槛，因为拖拽开始时光标已经在对方电脑上，算进入过；003 的多跳也把"经别的电脑进入"算作进入（003 托管推导 T13）。Windows 不改这条规则，也不需要另加。
- [代码] `ROAMKEY_NO_CLIPBOARD`（L04）下对端的文件通告一律忽略、不写剪贴板（`service.rs` 约 2663、1894 行），Windows 同样适用。

## R14 经过主控端与不相邻电脑（FR-003、FR-007，依赖 003）

**查到的事实**：

- [代码] "从被控端拖起、拖回主控端"：被控端越过朝主控端的那条边时带上文件（`Begin{returning_files}`），回放端在离开时发 `FileReturn`/`FilePreview{return_offer}`；主控端据此把按压状态改为"带着文件"（`capture.rs` 1344–1366 行；`emulation.rs` 1251–1300 行）。
- [代码] "经过主控端拖到另一台"：主控端带着对端的文件越到第三台、松手时把它包装成中转（`Source::Relay`），第三台向主控端拉取，主控端再向原来的被控端拉取（`service.rs` 约 2006–2060 行；`mod.rs` 约 1383–1452 行的三机测试）。
- [文档] 003 的规定：按着鼠标键的普通拖动不越到另一台被控端；"主控端发起的文件拖拽"在目标的 Hello 带 `CAP_FILE_DRAG_V1` 时可以经过一台被控端到达更远一台（先按能做到去实现，做不到就记为与 003 FR-019 的出入）；"从一台被控端把文件拖到另一台被控端"不是现有能力，不做（`specs/003-screen-arrangement/spec.md` 236、242 行；`data-model.md` 3.2 节前提 4；`.specify/discovery/ux-max/tech/003-multihop-design.md` 260–262 行）。

**决定**：

- FR-003 的三种走向都由现有的与系统无关的接线完成，Windows 只需要提供 R03（来源）与 R04（接收）两端的系统部分；Windows 当主控端时，按压状态机、拖影、本机松手落点在 Windows 上同样运行。
- FR-007 按 003 的结果成立的范围：
  - 主控端 → 途经一台 → 不相邻的 Windows：依赖 003 的"带着文件换目标"。Windows 写入能力位后自动满足前提 4。
  - Windows 当主控端 → 途经一台 → 不相邻的电脑：003 T013 写明"带着文件换目标"只在 macOS 上做（复核时核对 003 tasks），Windows 当主控端时要由本 feature 的 T036 放宽，并让 003 的 `HeldButtons` 在 Windows 上经 `file_drag::carrying()` 认出文件拖拽。
  - 不相邻的 Windows → 主控端方向：光标要先越到中间那台被控端，这是"从被控端拖到另一台被控端"，003 不支持；光标停在 Windows 的边内。用复制粘贴代替。记为托管推导 D7。**复核核对（2026-12-21）：这不是 Windows 特有的限制，而是 003 对所有系统的范围限制，005 没有新增限制。** 依据：003 spec 已知限制（"从一台被控端把文件拖到另一台被控端不是现有能力……这种情况用复制粘贴"）；003 data-model 3.2 前提 4 只对"由主控端发起、仍在进行的文件拖拽"放行换目标；`roamkey/src/route.rs` 的 `HeldButtons` 只有 `None`、`Plain`、`HostFileDrag` 三种，`decide_exit` 遇到 `Plain` 一律不换目标，且这段代码不分系统。在不相邻的被控端 C 上按住文件，主控端看到的是转发过去的按键（`Plain`，不是主控端发起的文件拖拽），C 朝中间那台报告碰边时被忽略；不相邻的 C 朝主控端那一侧是 003 的"只报告"边界，不是原来的回程边界，所以被控端"带文件返回"（`Begin{returning_files}`）也不会触发。Mac 当 C 时结论相同。复制粘贴在这种排列下可用：003 让不相邻的成员也进入剪贴板分发对象，被控端发往主控端的方向本来就不看边界（003 研究记录 R09），文件粘贴走同一条路、由主控端中转。**这一条与 005 FR-007 原文有出入，待用户决定。**
  - 复制粘贴：003 已让不相邻的成员也在剪贴板分发对象里（`specs/003-screen-arrangement/research.md` R09），Windows 打开文件粘贴后自然覆盖。
- 风险：若 003 最终没能实现"带着文件换目标"（003 研究记录 U5），FR-007 的拖拽部分在 Windows 上同样不成立，验收时如实记录。

## R15 需要的 Windows 接口与依赖

**查到的事实**：

- [代码] `windows` 0.61.3 已在三个包里使用：`input-capture`（`LibraryLoader`、`RemoteDesktop`、`Threading`、`Foundation`、`Graphics_Gdi`、`Input_KeyboardAndMouse`、`WindowsAndMessaging`）、`input-emulation`（同类）、`roamkey`（`Foundation`、`Security`、`Storage_FileSystem`、`System_Console`），界面包另开了 `Win32_UI_Shell`、`System_Registry`（各 `Cargo.toml`）。许可证 `MIT OR Apache-2.0`。实现 COM 接口用的 `#[implement]` 宏来自 `windows-implement` 0.60.2，已在锁文件里（`windows-core` 0.61.2 的依赖）。本机 cargo 缓存里 `windows` 0.61.3 的特性表有下面要用的全部特性。
- [代码] `arboard` 3.6.1、`clipboard-win` 5.4.1、`tempfile` 3.27.0、`icu_normalizer` 2.2.0 都已在锁文件里。`tempfile` 目前只在 `roamkey` 的 macOS 依赖里（`roamkey/Cargo.toml` 90–92 行）。
- [代码] `deny.toml` 的许可证允许名单：MIT、BSD-3-Clause、ISC、Apache-2.0、Apache-2.0 WITH LLVM-exception、Unicode-DFS-2016、Unicode-3.0；没有例外项；`targets` 为空（检查所有目标）。**已有的问题**：`clipboard-win` 的许可证是 `BSL-1.0`，不在允许名单里，而它早已经由 `arboard` 进入依赖树。本 feature 不新增它，但 `cargo deny` 若在用，应当早已报错；本机没有装 `cargo-deny`，无法确认（**主 Agent 已确认（2026-12-21，C12）**：作为既有问题记进验收记录，不在本 feature 里改 `deny.toml`）。

**决定**（全部是已有包的新特性或已在锁文件里的包，不引入新包）：

| 包 | 新增 | 用途 |
| --- | --- | --- |
| `input-capture` 的 `windows` | `Win32_System_Ole`、`Win32_System_Com`、`Win32_System_SystemServices`、`Win32_UI_Shell`、`Win32_System_DataExchange`、`Win32_System_Memory` | 试探窗口的 `RegisterDragDrop`/`IDropTarget`、`OleInitialize`、`CF_HDROP` 与 `DragQueryFileW`、`GetClipboardSequenceNumber`、`GlobalLock` |
| `roamkey` 的 `windows` | `Win32_UI_WindowsAndMessaging`、`Win32_Graphics_Gdi`、`Win32_UI_Shell`、`Win32_UI_Shell_Common`、`Win32_System_Com`、`Win32_System_Ole`、`Win32_System_Variant`、`Win32_System_SystemServices`、`Win32_UI_HiDpi`、`Win32_UI_Input_KeyboardAndMouse`、`Win32_System_Threading`、`Win32_System_StationsAndDesktops`、`Win32_System_LibraryLoader`、`Win32_Storage_FileSystem`（已有） | 辅助进程：拖影窗口、落点判定、`ShellWindows`、`DoDragDrop`、`SHOpenFolderAndSelectItems`、DPI 感知、低级钩子、进程令牌、输入桌面；后台：`MoveFileExW`、`SetFileAttributesW` |
| `roamkey` | `tempfile` 从 macOS 专属依赖改为 macOS 与 Windows 共用；新增直接依赖 `icu_normalizer = "2"`（锁文件已有 2.2.0） | 暂存目录；NFC |
| `roamkey-gtk` 的 `windows` | 无（`Win32_UI_Shell` 已开） | 通知区域气泡 |
| `input-emulation` | 无 | 只改 `dwExtraInfo` 的值 |

- 许可证核对：本机没有 `cargo-deny`。改依赖的任务（T006、T015、T023）由执行者对照 `Cargo.lock` 的差异，逐个到 cargo 缓存里查新增或新引用的包的 `license`，结果写进交接说明（与 003 plan 的 Technical Context 相同做法）。

## R16 Windows 上的界面操作放进辅助进程

**问题**：拖影、落点判定、投递、在资源管理器中显示，放在后台进程里还是辅助进程里？

**决定**：放进辅助进程 `roamkey.exe --roamkey-native-drop <模式>`（与 macOS 的做法一致），后台与它用标准输入输出上的行协议通信（contracts 第 4.6 节）。理由：

1. 后台没有 DPI 感知（R04）；辅助进程可以在第一行就声明"每显示器感知 v2"，坐标、窗口大小、文字都按物理像素处理。
2. `DoDragDrop`、`ShellWindows` 需要 STA 与消息循环，在 Tokio 线程里做会阻塞；放进单独进程最省心。
3. 辅助进程崩溃或被目标程序卡住时，后台照常工作；后台 `kill_on_drop` 即可回收。
4. 文件名与路径走管道，不进命令行（R12）。

**没选的方案**：后台里开专用的 STA 线程——要么整个后台改为 DPI 感知（影响 003 以前的 Windows 坐标代码，范围外），要么这个线程用 `SetThreadDpiAwarenessContext` 单独感知（可行，但卡住时会拖住后台的退出与资源回收）。

## R17 测试接缝（只在显式设置时起作用）

**问题**：项目手头的 Windows 电脑只能经 SSH 运行不带界面的程序，没有可操作的桌面；本机白天也不能碰系统剪贴板、不能停掉 Mousehop。怎样让尽量多的路径能自动化验证？

**决定**：新增三个测试用环境变量与三条 dummy 脚本指令（contracts 第 7 节），都只在显式设置时起作用：

- L09 `ROAMKEY_TEST_DROP_DIR=<目录>`：接收端不做落点判定、不启动辅助进程，一律当作"在这个文件夹里松手"。这样网络、归档、改名、发布、重名序号、失败清理、通知分类都能在无桌面的 Windows 与本机上端到端跑。
- L10 `ROAMKEY_FAKE_CLIPBOARD=<目录>`：剪贴板换成目录里的两个文件（`text`、`files`，后者每行一个路径），不读写系统剪贴板；文件通告**不**被忽略（与 L04 不同），重放粘贴键改为写一条记录。这样复制、通告、Ctrl+V 拦截（经 dummy 脚本发出的按键）、下载、15 秒规则、写回"剪贴板"都能在无桌面环境里端到端跑。
- L11 `ROAMKEY_TEST_FILE_LOG=<文件>`：后台把文件传输的里程碑逐行写成 JSON（拖影显示/隐藏、落点种类、完成的条目数与改名数、失败类别、通知类别、粘贴重放），只写数量和类别，不写文件名与路径。
- dummy 采集脚本新增 `dragfiles <路径>…`（下一次 `begin` 时视为"按着这些文件越过边缘"）、`drop`（松手）、`dragtext`（按着的不是文件，越界应被拦下）。Esc 用已有的 `key 1 down/up`。

**主 Agent 已确认（2026-12-21，C5）**：这些接缝进产品代码（与 002、003 的 L01–L08 同样的做法）。用户感知不到，不算托管推导。

## R18 怎样验证：无桌面会话时能验证到哪一层

**已知限制**：Windows 电脑是用户的 Jenkins 打包机（研究记录 Q16），只能经 SSH 运行本机交叉编译好的、不带界面的后台与测试程序（`cargo build -p roamkey --no-default-features --target x86_64-pc-windows-gnu`）；不在上面构建、不干扰上面的构建，不往共用目录写东西，不改它的环境变量与注册表，改动只限单独的测试目录与一条临时防火墙规则，测完删除并核对；不跑会碰真实剪贴板的测试（C6，主 Agent 已确认），不启动辅助进程或任何会建窗口的程序。凡是要真实拖拽、资源管理器窗口、真实剪贴板、真实通知与拖影的（D 层），在打包机上无法实测，一律记"未测"。

各层的定义：

- **A 纯函数**：本机 `cargo test`；同一批测试交叉编译后在 Windows 上运行（`cargo test --no-run --target x86_64-pc-windows-gnu` 产出的测试程序拷过去执行，不需要桌面）。
- **B Windows 系统调用、无界面**：只在 Windows 上编译的单元测试，在那台电脑上经 SSH 运行，临时文件一律落在测试目录里：`MoveFileExW` 的不覆盖语义与错误码、隐藏属性、NTFS 上的改名结果（保留名、结尾句点、大小写冲突）、路径长度、空间不足与权限不足的错误码映射（权限用测试目录里的拒绝写入目录；空间不足只用原始错误码构造，不在打包机上造小配额卷或写满磁盘）、暂存清理的重试（测试里自己持有一个句柄模拟占用）。`ShellWindows` 与辅助进程在打包机上不跑（会建窗口），退化路径记未测。
- **C 隔离实例端到端**：本机与 Windows 上各起后台实例（dummy 后端 + L09/L10/L11），走真实的 DTLS、TLS、归档、中转；拖拽用 dummy 脚本的 `dragfiles`/`drop`，粘贴用 L10 与脚本里的按键。
- **D 需要能看到桌面的 Windows**：试探窗口、注入 Esc 撤销、资源管理器与桌面的落点判定、拖影窗口、拖进程序窗口、真实剪贴板与 Ctrl+V 钩子、通知气泡、DPI 与多显示器。打包机做不了，除非用户另外提供一台可以操作桌面的 Windows，否则记未测。

| 用户故事 | 无桌面时能验证到的最高层 | 必须桌面会话的部分 |
| --- | --- | --- |
| US1 Mac → Windows 拖拽 | C：Mac 实例 `dragfiles` → Windows 实例（L09）落进目录、内容一致、重名带序号（场景 1、2、5 的传输与发布）；Esc 后无请求、无文件（场景 4，脚本里松手前发 Esc） | 场景 1–2 的真实桌面与资源管理器落点；场景 3 的拖影（只能核对 L11 里"拖影显示"的记录与数量） |
| US2 从 Windows 拖出 | C：Windows 实例 `dragfiles` 当主控端拖到 Mac 实例（场景 1 的传输）；Windows 作被控端带文件返回、经主控端中转到第三份实例（场景 2、3 的传输与中转）；来源文件不变（场景 4）；`dragtext` 不越界（场景 5 的状态机） | 真实资源管理器里拖起、试探窗口识别、Esc 撤销本机拖动（场景 1–5 的系统部分） |
| US3 复制粘贴 | C：L10 下双向复制、Ctrl+V（转发来的）、多文件与文件夹、15 秒规则（用 L11 计时与限速后的大文件）、复制文字后粘贴文字（场景 1–6 的逻辑） | 真实剪贴板 `CF_HDROP`、本机键盘的 Ctrl+V 钩子、资源管理器真的粘贴出来 |
| US4 文件夹、多文件、大文件、名字 | C：三层目录、中文与空格、空文件夹、20 个文件、1 GB、含 `:` `?` 的名字到 Windows 后改名并通知（L11）；SC-003 的来回 | 无（不需要桌面），1 GB 的用时比较需在真实网络上做 |
| US5 失败与提示 | C 与 B：断开实例（模拟断网）、空闲超时、来源删除文件、只读目录（不能写入）、路径过长、空间不足（B 层错误码映射）；落点无残留；L11 里每次都有失败类别 | 任务栏上松手（场景 4 的落点判定）、真实通知是否显示 |
| US6 拖进程序窗口 | A：投递决策（输入计数、光标距离、权限）的纯函数；B：令牌查询对本进程与普通进程的结果 | 全部投递行为 |

结论：无桌面时，传输、改名、发布、失败分类与清理、粘贴的逻辑可以验证到 C 层；所有"和 Windows 界面打交道"的部分（试探窗口、落点判定、拖影、投递、真实剪贴板、通知）只能验证到 A 层（决策函数）与编译检查，验收时如实记为"未测"并写明原因。

## 未核实事项

| 编号 | 内容 | 影响 | 怎样确认 |
| --- | --- | --- | --- |
| U1 | 光标被屏幕边缘夹住时，资源管理器的拖放循环是否会对试探窗口调用 `DragEnter` | R03 整个方案 | 桌面会话实测；不成立时改为"按着键接近边缘 N 像素时就预先放出试探窗口" |
| U2 | 不透明度 1/255 的分层窗口能否被拖放命中测试找到 | R03 | 桌面实测；不行就用 2–5 的不透明度 |
| U3 | 注入的 Esc 是否一定撤销资源管理器的拖动 | FR-016 | 桌面实测；来源文件位置不变 |
| U4 | 吞掉左键抬起后系统的左键状态是否残留"按下" | 拖完后的第一次点击 | 桌面实测；必要时释放抓取后补发带标记的抬起 |
| U5 | `MoveFileExW` 不带替换标志时，目标已存在的错误码 | 重名序号 | B 层单元测试 |
| U6 | Windows 11 资源管理器标签页时，怎样确定光标下是哪个标签 | R04 | 桌面实测；不成立时退化为"这里放不了" |
| U7 | "受控文件夹访问"开启时的表现 | FR-006 | 有条件时桌面实测，否则记入已知限制 |
| U8 | 不按鼠标键时 `DoDragDrop` 是否正常进入并按 `QueryContinueDrag` 投放 | R06 | 桌面实测 |
| U9 | 非提权进程能否查询提权进程的令牌（判断"权限更高"） | US6 场景 5 | B 层可测普通进程；提权进程需要桌面 |
| U10 | OLE 拖放对 `WS_EX_ACCEPTFILES` 窗口的兼容；新版记事本接收方式 | US6 场景 2 | 桌面实测 |
| U11 | `GetClipboardSequenceNumber` 在 SSH 会话的窗口站里的表现 | B 层的剪贴板测试能否跑 | 按 C6 不在打包机上做；需要另一台可用的 Windows，否则记未测 |
| U12 | `ERROR_DISK_FULL` 等到 `ErrorKind` 的映射 | 失败分类 | B 层单元测试 |
| U13 | Toast 的应用标识登记在 `HKCU` 是否有效 | 只影响没选的方案 | 不做 |
| U14 | 通知区域气泡在 Windows 11 上的显示（含专注模式） | R11 | 桌面实测 |

## 托管推导（会改变用户能感知的行为，已写入 spec）

| 编号 | 推导 | 依据 |
| --- | --- | --- |
| D1 | 拖进程序窗口时，若文件到齐前光标离开了松手的位置（约 8 个物理像素以外），不投递，文件保存在接收文件夹并在资源管理器中显示（Mac 上可以移开） | R06 第 4 条；C1，主 Agent 已确认（2026-12-21） |
| D2 | 在资源管理器窗口里松手在子文件夹图标上，文件放进窗口当前的文件夹 | R04 限制 |
| D3 | Windows 上不能用的文件名：不允许的字符换成 `_`；保留名后加 `_`；去掉结尾的空格与句点；过长的截短；同一次里改名后重名（含只差大小写）的加序号；分解形式的名字转为合成形式；通知按 FR-010 逐个列出（见 D16） | R08；C2，主 Agent 已确认（2026-12-21） |
| D4 | 落点的完整路径超过 259 个字符时整次失败，原因"路径过长"，不启用长路径 | R04 第 4 条 |
| D5 | 拖拽超过 50 MB 时，通知在收到满 50 MB 时出现，内容不含总大小；Mac 接收端同样有这条通知 | R10；C3，主 Agent 已确认（2026-12-21）。与 spec FR-017"传输开始时"有出入，**待用户决定**，答复前按此实现 |
| D6 | Windows 上的通知以通知区域图标的气泡出现，不用 Toast；只开后台、没开界面时看不到 | R11；C4，主 Agent 已确认（2026-12-21） |
| D7 | 不与主控端相邻的 Windows 向主控端方向拖文件（要经过另一台被控端）不支持，光标停在 Windows 边内；用复制粘贴代替 | R14；003 对所有系统的范围限制，005 没有新增；与 FR-007 原文有出入，**待用户决定** |
| D8 | 来源文件在发送中读不出、被改动或被删除时，这次失败；接收端通知"连接中断"，来源电脑另有一条通知说明原因 | R09 第 4、7 条；主 Agent 2026-12-21 定为托管推导 |
| D9 | 资源管理器的"主文件夹""此电脑"、库、回收站、搜索结果、压缩包内部当作"这里放不了"，文件保存到接收文件夹并显示 | R04 第 1 条 |
| D10 | Mac 接收端的文件通知（拖拽失败、粘贴的开始接收、已准备好、没有收到）改用与 Windows 相同的分类与文字 | R09 第 2 条；C3，主 Agent 已确认（2026-12-21） |
| D11 | 文件流 30 秒没有数据就判为连接中断；**Mac 与 Mac 之间同样生效，改变现有行为**（现在拖拽 1 小时超时、粘贴没有超时）；云端占位文件下载慢时可能误判 | R09 第 3 条；C7，主 Agent 已确认（2026-12-21） |
| D12 | Windows 的接收文件夹在 `%LOCALAPPDATA%\RoamKey\Cache\drops`；粘贴暂存从 `%TEMP%\roamkey\received` 挪到 `%LOCALAPPDATA%\RoamKey\Cache\received` | R09 第 6 条；C13，主 Agent 已确认（2026-12-21） |
| D13 | "实验性"写在每条连接"接收文件"开关的说明文字里 | R06 第 7 条；C10，主 Agent 已确认（2026-12-21） |
| D14 | 拖进程序窗口时，辅助进程临时装系统级键鼠钩子，只计数、一律放行、不记录内容；只在落点是程序窗口时装，投递结束或会话结束即卸 | R06 第 3 条；C11，主 Agent 已确认（2026-12-21） |
| D15 | 只管"复制粘贴且有一端是 Windows"：由 Windows 那一端处理——Windows 接收时跳过链接、其余照常、在 Windows 上通知"有 N 个链接没有传输"；Windows 作来源时打包不放进链接、在 Windows 上通知"有 N 个链接没有发出"；整次不失败。拖拽（任何方向）按 spec 边界情形原文整次不传输并通知原因；Mac 与 Mac 之间的粘贴不改 | R09 第 8 条；主 Agent 2026-12-21 决定，同日收窄到与 spec 135 行一致。"Windows 作来源时通知出现在来源电脑上"是复核时补的实现取舍，交主 Agent 确认 |
| D16 | 改名通知放不下时只列前几个"原名 → 新名"，末行"另有 N 个"，完整清单写日志；上限 Windows 255、macOS 200 个 UTF-16 单位 | R08；contracts 第 8 节；主 Agent 2026-12-21 决定 |
| D17 | 落在 Windows 桌面时，图标位置由系统自动排列，不一定在光标处（与 Mac 现状一致） | R04 第 5 条；主 Agent 2026-12-21 决定 |

C5、C6、C8、C9、C12 用户感知不到或行为不变，没有写成托管推导。

## 读过的文件与查过的外部文档

读过（全文或相关段落）：

- 需求与前序文档：`specs/005-windows-file-transfer/spec.md`、`checklists/requirements.md`；`specs/003-screen-arrangement/` 的 `plan.md`、`tasks.md`（开头、第 1–2 轮与依赖一节）、`research.md`（R01、R02、R09 与目录）、`data-model.md`（开头与 3.2–4 节）、`contracts/interfaces.md`（第 5.1、5.2、5.6、8、9 节）、`quickstart.md`（第 1、6、7 节）、`spec.md`（文件相关的几行）；`.specify/discovery/ux-max/tech/003-multihop-design.md`（文件相关段落）；`.specify/discovery/ux-max/design/interaction-design.md` 第 8 节；`specs/001-default-on-sharing/spec.md` FR-005、FR-006；`specs/002-host-home-discovery/spec.md` FR-018；`.specify/memory/constitution.md`；`AGENTS.md`；`DOC.md`（40–200、320–352、505–610 行）；`README.md`（Windows 小节）。
- 代码（起草时，提交 `b08da61`）：`roamkey/src/file_transfer/` 下全部六个文件；`input-capture/src/file_drag.rs`、`paste_hook.rs`、`pasteboard_files.rs`、`windows.rs`、`windows/event_thread.rs`、`windows/display_util.rs`（前半）、`clipboard.rs`（前 335 行）、`macos.rs`（1050–1290 行）、`lib.rs`（`grep`）；`input-emulation/src/windows.rs`（`grep`）、`clipboard.rs`（`grep`）；`roamkey/src/service.rs`（455–560、1600–1720、1860–1915、1985–2040、2645 行附近）、`capture.rs`（1100–1160、1335–1375、1570–1610、1715–1765 行与 `grep`）、`emulation.rs`（960–1012 行与 `grep`）、`notify.rs`、`main.rs`、`lib.rs`、`windows_console.rs`（开头）、`firewall.rs`（`grep`）；`roamkey-proto/src/lib.rs`（1–95、185–350 行与 `grep`）；`roamkey-gtk/src/windows_tray.rs`（开头）、`roamkey-gtk/Cargo.toml`；三个包的 `Cargo.toml`、`deny.toml`、`Cargo.lock`（`grep`）；本机 cargo 缓存里 `arboard` 3.6.1、`clipboard-win` 5.4.1、`windows` 0.61.3、`windows-core` 0.61.2、`icu_normalizer` 2.2.0 的清单与相关源码。

- 复核时（2026-12-21，工作区）另读过：`input-capture/src/windows.rs`、`windows/event_thread.rs`（全文）、`windows/display_util.rs`（函数列表）、`file_drag.rs`（前 220 行）、`paste_hook.rs`、`clipboard.rs`（90–180 行）、`lib.rs`（`cfg` 与 `Begin` 的构造处）、`macos.rs`（`grep`）；`input-emulation/src/windows.rs`（`grep` 与 170–190 行）；`roamkey/src/file_transfer/mod.rs`（`cfg` 各处、118–135、688–720、1240–1256 行）、`drag.rs`（1–350 行）、`archive.rs`（40–306 行）；`roamkey/src/service.rs`、`capture.rs`、`emulation.rs`（`grep` 与 `cfg` 各处的上下文）、`notify.rs`、`lib.rs`、`main.rs`（相关段落）；`roamkey-proto/src/lib.rs`（60–95 行与 `grep`）；`roamkey-gtk/src/lib.rs`（660–690 行）、`windows_tray.rs`（`grep`）、`resources/client_row.ui`（155–185 行）、`resources/key_row.ui`（`grep`）、`resources/i18n/zh-CN.ftl`（开头）；`input-capture/Cargo.toml`、`roamkey/Cargo.toml`、`deny.toml`、`Cargo.lock`（`grep`）；`specs/003-screen-arrangement/` 的 `tasks.md`、`plan.md`、`quickstart.md`、`research.md`、`data-model.md`、`contracts/interfaces.md`（`grep` 与第 6 节）。

查过的外部文档（请求里没有带任何与本项目有关的信息）：

- MSLLHOOKSTRUCT：<https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-msllhookstruct>
- IDropSource::QueryContinueDrag：<https://learn.microsoft.com/en-us/windows/win32/api/oleidl/nf-oleidl-idropsource-querycontinuedrag>
- Naming Files, Paths, and Namespaces：<https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file>
- MoveFileExW：<https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefileexw>
- Rust `std::fs::rename`：<https://doc.rust-lang.org/std/fs/fn.rename.html>
- Toast（未打包的桌面程序）：<https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/send-local-toast-other-apps>（页面本身抓取失败 404，内容来自搜索摘要；与之并列的 `quickstart-sending-desktop-toast`、`enable-desktop-toast-with-appusermodelid` 页同样只看了摘要）
- 资源管理器窗口的当前文件夹（Raymond Chen）：<https://devblogs.microsoft.com/oldnewthing/20040720-00/?p=38393>（只看了搜索摘要）
- 拖放与 UIPI：<https://learn.microsoft.com/en-us/archive/blogs/patricka/q-why-doesnt-drag-and-drop-work-when-my-application-is-running-elevated-a-mandatory-integrity-control-and-uipi>（只看了搜索摘要）
