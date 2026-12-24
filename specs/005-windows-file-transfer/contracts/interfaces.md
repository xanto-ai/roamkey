# 接口约定：Windows 电脑支持文件拖拽与文件粘贴

- 需求：`specs/005-windows-file-transfer/spec.md`；研究：`research.md`；数据：`data-model.md`
- 名称在实现后以代码为准；签名里的类型是约定的形状，执行者可以在不改变语义的前提下调整（改了要在交接说明里写明，主 Agent 回写本文）。
- 本文说的"文件传输平台"一律写作 `#[cfg(any(target_os = "macos", windows))]`。Rust 没有 `cfg` 别名，各处照写，不另加构建脚本。
- 中间轮次暂时没人调用的新代码加 `#[allow(dead_code)] // 005-R3`，第 3 轮收口（T043）统一删除（与 003 的 `003-R3` 同样做法）。
- 文中的行号一律是"约 N 行"，以 2026-12-21 复核时的工作区（提交 `5ec4077` 加未提交改动）为准；003 后面几轮还会改，T002 复查。

## 1. 网络协议

### 1.1 总则

- 协议标识 `ROAMKEY1` 不变。**不新增事件，不改任何已有事件、剪贴板帧、TCP 请求与归档流的编码**（research R02）。
- 唯一改动：`roamkey-proto/src/lib.rs` 的 `PROTOCOL_CAPABILITIES` 在 Windows 上也写入 `CAP_FILE_DRAG_V1 | CAP_DRAG_PREVIEW_V1`：

```rust
pub const PROTOCOL_CAPABILITIES: u32 = CAP_ATOMIC_HANDOVER
    | CAP_TRANSACTIONAL_HANDOVER
    | CAP_GRID_V1 | CAP_GROUP_V1            // 003 加的，照旧
    | if cfg!(any(target_os = "macos", windows)) {
        CAP_FILE_DRAG_V1 | CAP_DRAG_PREVIEW_V1
    } else {
        0
    };
```

- 这不是序列化格式的变化，不升版本；能力位本身就是协商手段（AGENTS.md 的要求由此满足，写法与 003 contracts 5.1 一致）。
- 这一行在第 3 轮（T038）才改，此前 Windows 不对外宣称支持。

### 1.2 TCP 文件通道（不变，列出以便核对）

| 请求 | 值 | 现状 | 本 feature |
| --- | --- | --- | --- |
| `REQ_FETCH` | 1 | 所有系统 | 不变 |
| `REQ_PUSH` | 2 | 所有系统 | 不变 |
| `REQ_DRAG_FETCH_V1` | 3 | 常量与服务端分支只在 macOS | 放开到文件传输平台 |

状态码 `STATUS_OK`/`UNKNOWN`/`DENIED` 不变。

### 1.3 归档流（不变）

`MHFILES1` 格式不变。发送端照发原名；改名只在接收端按本机规则做（第 4.1 节）。

### 1.4 与旧版本对端共存

| 组合 | 表现 |
| --- | --- |
| 新 Windows ↔ 新 Mac | 双向拖拽与粘贴 |
| 新 Windows ↔ 旧 Mac（有 `CAP_FILE_DRAG_V1`） | 双向可用：旧 Mac 看到能力位就会发拖拽与通告；旧 Mac 作为接收端不做改名，Windows 发来的名字在 Mac 上本来就合法（超长名字例外，按旧行为失败） |
| 新 Windows ↔ 旧 Windows（没有能力位） | 新 Windows 显示"对方暂不支持"（001 FR-005），与现状相同 |
| 新 Mac ↔ 旧 Windows | 同现状："暂不支持" |
| 新 Windows ↔ Linux | Linux 不写能力位，按"暂不支持"处理 |

## 2. `input-capture`

### 2.1 与系统无关的按压状态机（`input-capture/src/file_drag.rs`）

模块改为在文件传输平台上编译（原为只在 macOS）。公开接口保持现有名字：

```rust
pub enum Files { Local(Vec<PathBuf>), Peer { handle: u64, session: u64, offer_id: u64 } }
pub struct Selection { pub paths: Vec<PathBuf>, pub preview: Option<DragPreview> }

pub fn arm_return(edge: Position, handle: u64, session: u64, offer_id: u64,
                  preview: Option<DragPreview>) -> bool;
pub fn preview() -> Option<DragPreview>;
pub fn cancel();
/// 新增：是否有一次带着文件的按压在进行（003 换目标的前提 4 用）。
pub fn carrying() -> bool;

pub(crate) fn down(captured: Option<Position>, replay: bool);   // 本机左键按下
pub(crate) fn up() -> Release;                                   // 左键抬起
pub(crate) enum Release { Drop(Position, Files), Swallow, Pass }
pub(crate) enum Crossing { New { selection: Selection, replay: bool }, Continue }
pub(crate) fn crossing() -> Option<Crossing>;                    // 越界前问一次
pub(crate) fn crossed(edge: Position, crossing: Crossing) -> Option<Selection>;
```

- `crossing()` 里"本机是不是在拖文件"由平台函数回答：
  - macOS：`file_drag/macos.rs` 的 `fn probe(generation: isize, replay: bool) -> Option<Crossing>`（原 `read_drag`，原样搬过去）。
  - Windows：读 E03（试探结果）。`Pending` 与 `NotFiles` 都返回 `None`。
- `crossed()` 里"撤销本机那次拖动"由平台函数做：macOS 发带 `CANCEL_TAG` 的 Esc（原样搬过去）。Windows 上 `crossed()` 是在鼠标钩子过程里被调用的，不能在那里 `SendInput`（data-model I9）：平台函数只向采集线程投递一条"撤销"消息，由消息循环调用 `windows::paste::inject_cancel_escape()`（第 2.3 节）。
- macOS 现有的 `file_drag::CANCEL_TAG: i64`（`file_drag.rs` 约 16 行）随代码搬到 `file_drag/macos.rs`，`file_drag.rs` 再导出它，`macos.rs`（约 1119 行）不用改。Windows 的标记是第 2.3 节另外的 `usize` 常量，两者互不相干。
- `down()` 的 `generation` 字段：macOS 是拖拽粘贴板的变化计数；Windows 不用（置 0），改用 E03。
- 第 1 轮（T009）在 Windows 上先给一个"永远不是文件、撤销什么也不做"的临时平台实现，第 2 轮 T019 换成真实现；这样第 1 轮结束时 Windows 也能编译。
- dummy 后端（第 7.2 节）直接调用 `down`/`crossing`/`crossed`/`up` 的测试替身 `pub(crate) fn set_test_selection(Option<Selection>)`：设了以后 `crossing()` 返回 `New{selection, replay:false}`。只在 dummy 里调用。

### 2.2 `CaptureEvent`（`input-capture/src/lib.rs`）

不改形状，只放宽 `cfg`：

```rust
Begin {
    cursor: Option<(i32, i32)>,
    normalized_cursor: Option<(f32, f32)>,
    #[cfg(any(target_os = "macos", windows))]
    returning_files: Option<file_drag::Selection>,
},
#[cfg(any(target_os = "macos", windows))]
FileDrop { files: file_drag::Files, local_point: Option<(f64, f64)> },
```

- Linux 各后端不受影响（字段在 Linux 上不存在，本机也无法编译检查 Linux）。
- `local_point` 在 Windows 上是钩子给出的**物理像素**坐标（`MSLLHOOKSTRUCT.pt`），macOS 上仍是 Quartz 坐标。上层只把它原样交给本系统的落点判定，不做换算。
- `lib.rs` 测试里构造 `Begin` 的各处（约 1624、1763、1787、1811、1856、1910 行）的 `#[cfg(target_os = "macos")] returning_files: None` 改为文件传输平台；`Display` 里 `FileDrop` 那一支（约 120 行）同样放宽。
- **Windows 后端也构造 `Begin`**：`windows/event_thread.rs` 约 454 行现在只写了 `cursor`、`normalized_cursor`。字段放宽到 Windows 后这里必须补 `returning_files: None`（第 1 轮 T011 只改这一处），否则 Windows 编译不过；第 2 轮 T018 再按试探结果填。`dummy.rs` 里的各处由 T012 改；`macos.rs` 约 1334 行不受影响。

### 2.3 Windows 后端（`input-capture/src/windows/`）

> 第 2 轮实现后回写（2026-12-21，主 Agent 采纳，用户没有看过）：
>
> - 显示与隐藏试探窗口用 `PostMessageW` 投给窗口（COM 等待期间线程消息会丢）；`CF_HDROP` 用自己写的解析代替 `DragQueryFileW`；300 毫秒只限制"等到 `DragEnter`"，之后读数据慢不算超时。
> - 钩子重装时不一律取消正在带的文件：看门狗在 3 秒没有输入时就会重装，只有卸旧钩子失败（钩子真的丢了）才取消。

| 文件 | 内容 |
| --- | --- |
| `windows/event_thread.rs` | 不调用任何 OLE 函数（试探窗口在单独的线程，见下）；线程开头启动试探线程（`DropProbe::start`），结束时让它退出；鼠标钩子记录左键按下与抬起并调用 `file_drag::down`/`up`；越界前调用 `file_drag::crossing()`，`None` 且按着左键时不越界并请求试探（第 3.1 节状态机）；越界后 `file_drag::crossed()`；抓取期间 `Release::Drop` 时吞掉抬起、发 `CaptureEvent::FileDrop`；键盘钩子：带 `CANCEL_TAG`、`PASTE_TAG` 的注入事件直接放行；Esc 按下调用 `file_drag::cancel()`；未抓取且已布防时拦截 Ctrl+V（第 2.4 节） |
| `windows/drop_probe.rs`（新） | 单独的试探线程（STA）：`OleInitialize`、试探窗口、`IDropTarget`、自己的消息循环 |
| `windows/paste.rs`（新） | 注入 Esc、重放 Ctrl+V、写剪贴板文件列表 |
| `windows.rs` | 声明上面两个模块（`mod drop_probe;`、`pub(crate) mod paste;`，T016、T017 开工时先加）；实现 `file_drag` 的平台接口（T019） |
| `lib.rs`（T019 加一处） | `mod windows` 是私有的，`roamkey` 够不到 `windows::paste`。加一处 Windows 专用的公开出口，例如 `#[cfg(windows)] pub mod windows_clipboard { pub use crate::windows::paste::{post_paste_shortcut, write_file_list}; }`；名字由执行者定，写进交接说明，第 4.10 节的调用处跟着用 |

`drop_probe.rs`：

```rust
/// 试探线程的句柄。start() 起一个专用线程：OleInitialize（STA）→ 建隐藏的试探窗口并
/// RegisterDragDrop → 跑自己的消息循环。钩子线程与它之间只有线程消息和 ProbeCell。
pub(crate) struct DropProbe { /* thread id, join handle, Arc<ProbeCell> */ }
impl DropProbe {
    pub(crate) fn start() -> std::io::Result<Self>;
    /// 向试探线程投递"放到物理坐标 (x, y)"（窗口中心对准该点，边长 8 物理像素，置顶、显示、
    /// 不激活）。只调用 PostThreadMessageW，可以在钩子过程里调用。
    pub(crate) fn request_show(&self, x: i32, y: i32);
    pub(crate) fn request_hide(&self);                 // 同上，只投递消息
    pub(crate) fn stop(self);                          // 投递退出并 join，采集线程结束时调用
}
/// DragEnter 写入、钩子读取的结果。放在 Arc 共享的小单元里：一个原子量记状态
/// （NotStarted / Pending / Files / NotFiles）与一个"代次"，Files 时的路径放在一把只在
/// 读写这一个值时持有的 Mutex 里；钩子侧只用 try_lock，拿不到就当作 Pending。
/// 不使用任何线程局部变量（data-model I9a）。
pub(crate) struct ProbeCell { /* AtomicU8 state, AtomicU32 generation, Mutex<Option<Selection>> */ }
pub(crate) enum ProbeResult { NotStarted, Pending { since: Instant }, Files(Selection), NotFiles }
impl ProbeCell {
    pub(crate) fn snapshot(&self) -> ProbeResult;     // 钩子侧读取；try_lock 失败时返回 Pending
    pub(crate) fn reset(&self) -> u32;                // 按压结束，代次加一并返回新代次
}
pub(crate) const PROBE_TIMEOUT: Duration = Duration::from_millis(300);
/// 纯函数，单元测试：从 DragQueryFileW 读出的宽字符串列表生成 Selection；
/// 非绝对路径、没有文件名、不能转 UTF-8 的整体返回 None。
pub(crate) fn selection_from_paths(paths: Vec<OsString>, first_is_dir: bool) -> Option<Selection>;
```

- 线程关系：钩子线程（`event_thread.rs`）负责低级钩子与越界判断，试探线程负责 OLE 与试探窗口。钩子过程里只调用 `request_show`/`request_hide`（投递消息）与 `ProbeCell::snapshot`/`reset`；试探线程的 `DragEnter` 只写 `ProbeCell`，不碰钩子线程的任何状态，也不调用 `file_drag` 的函数。`DragEnter` 写结果时带上请求时的代次，代次已变（按压已结束）的结果丢弃。
- `IDropTarget::DragEnter`：`QueryGetData(CF_HDROP)` 成功则 `GetData` → `DragQueryFileW` 逐个读出 → `selection_from_paths`；返回 `DROPEFFECT_COPY`。不带 `CF_HDROP` 时记 `NotFiles`、返回 `DROPEFFECT_NONE`。
- `DragOver` 返回同样的效果；`DragLeave` 不改结果；`Drop` 一律返回 `DROPEFFECT_NONE`（不接收任何投放）。
- 第一个顶层条目是否为目录：`std::fs::symlink_metadata` 在 `DragEnter` 里做一次（只看第一个，与 macOS 只看第一个网址的目录标记对应）。

`paste.rs`：

```rust
pub const CANCEL_TAG: usize = 0x524B_4341_4E43_454C;   // "RKCANCEL"，dwExtraInfo
pub const PASTE_TAG: usize  = 0x524B_5041_5354_4500;   // "RKPASTE\0"
pub(crate) fn inject_cancel_escape();                   // SendInput Esc 按下、抬起，带 CANCEL_TAG；只在采集线程的消息循环里调用，不在钩子过程里
pub fn post_paste_shortcut() -> Result<(), String>;      // Ctrl 没按着时注入 Ctrl+V 全套，按着时只注入 V；带 PASTE_TAG
pub fn write_file_list(paths: &[PathBuf]) -> Result<(), String>;  // arboard set().file_list
```

- 回放标记 `WINDOWS_EMULATION_TAG` 定义在 `input-event`（第 3 节），因为采集与回放两个包都要用。
- macOS 已有的重放标记是 `paste_hook::PASTE_REPLAY_EVENT_TAG: i64`（`paste_hook.rs` 约 18 行），Windows 不复用它，另用上面的 `PASTE_TAG`。

### 2.4 本机 Ctrl+V 拦截（Windows 键盘钩子）

规则与 macOS 的 `paste_hook_swallows` 对齐：

- 只在"没有在抓取"且 `paste_hook::is_armed()` 时生效。
- V 按下时，若左或右 Ctrl 按着、Shift/Alt/Win 都没按着 → 吞掉，调用 `paste_hook::trigger()`；返回 `false`（没有订阅者）时放行。之后这个 V 的自动重复与抬起一并吞掉。
- 带 `PASTE_TAG`、`CANCEL_TAG` 的注入事件不受影响。
- 带 `WINDOWS_EMULATION_TAG` 的按键（回放端替主控端按的）也不做本机拦截：远端来的 Ctrl+V 已由回放端的 `PasteFilter` 判断过（第 4.9 节），这里再拦会在"刚好布防"的瞬间让一次粘贴触发两次。这条是复核时补的，主 Agent 已同意（2026-12-21）。macOS 现在没有对应的排除（`macos.rs` 约 1465 行只排除重放标记），本 feature 不改 macOS。
- 纯函数 `fn classify_local_paste(held: &HashSet<Linux>, key: Linux, down: bool, armed: bool, swallowing: bool) -> LocalPaste` 写在 `event_thread.rs` 里，单元测试覆盖。

### 2.5 剪贴板监视（`input-capture/src/clipboard.rs`）

- Windows：每次轮询先比较 `GetClipboardSequenceNumber`，没变就跳过；变了先 `arboard::Clipboard::get().file_list()`，有文件走现有的文件分支（`canonical_paths`、隐私名单、去重），否则读文字。
- L10（第 7.1 节）设置时：不创建 `arboard::Clipboard`，改读 `<目录>/files`（每行一个绝对路径，UTF-8）与 `<目录>/text`；按文件的修改时间与内容判断变化。日志打一行 `clipboard replaced by ROAMKEY_FAKE_CLIPBOARD (test isolation)`。所有系统都生效。
- L04（`ROAMKEY_NO_CLIPBOARD`）的语义不变，优先于 L10。

## 3. `input-event` 与 `input-emulation`

```rust
// input-event/src/lib.rs
/// Windows 回放端给每个 SendInput 写的 dwExtraInfo（"RKEMUL\0\0"）。采集端据此认出回放出来的按压。
pub const WINDOWS_EMULATION_TAG: usize = 0x524B_454D_554C_0000;
```

- `input-emulation/src/windows.rs`：`rel_mouse`、`mouse_button`、`scroll`、`key_event` 里的 `dwExtraInfo: 0`（约 268、304、321、345 行）全部改为 `WINDOWS_EMULATION_TAG`。`warp_cursor` 用的是 `SetCursorPos`（约 180 行），没有 `dwExtraInfo`，不改。没有其他行为变化。
- `input-emulation/src/clipboard.rs`：L10 设置时，`set(ClipboardEvent::Text)` 写 `<目录>/text`，`get()` 读它；不碰系统剪贴板。
- 32 位 Windows 不在支持范围（`usize` 为 64 位）；常量在 32 位上编译不过时由执行者截成 32 位并说明。

## 4. `roamkey` 内部

### 4.1 文件名改写（`roamkey/src/file_transfer/names.rs`，新，所有系统编译）

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NameRules { Windows, MacOs }
impl NameRules { pub(crate) fn local() -> Self; }   // cfg!(windows) ? Windows : MacOs

/// 一次接收内的改名状态（data-model E06）。
pub(crate) struct NameMapper { /* rules, dirs, used, renames */ }
impl NameMapper {
    pub(crate) fn new(rules: NameRules) -> Self;
    /// 把线上的相对路径（`/` 分隔）变成本机的相对路径。
    /// 拒收：空、含 NUL、组件为空/`.`/`..`、父目录没出现过（与现有 sanitize 同样的错误，ErrorKind::InvalidData）。
    /// macOS 规则下，含 `\` 仍拒收（维持现状，research R08）。
    pub(crate) fn map(&mut self, wire: &str, is_dir: bool) -> io::Result<PathBuf>;
    /// 改名的个数，等于 `renames().len()`；L11 的 `renamed` 字段用它（只记数量，不记名字）。
    pub(crate) fn renamed(&self) -> u32;
    /// 每一次改名的 (原相对路径, 新相对路径)，按收到的顺序；路径用 `/` 分隔。
    pub(crate) fn renames(&self) -> &[Rename];
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Rename { pub(crate) from: String, pub(crate) to: String }
/// 单个组件的改写，纯函数，供测试直接调用。返回 (新名字, 是否改过)。
pub(crate) fn fix_component(name: &str, rules: NameRules) -> (String, bool);
/// 同目录重名时的序号名：`报告 (1).txt`、`资料 (2)`；与 macOS publish 同规则。
pub(crate) fn numbered(name: &str, n: u32) -> String;
pub(crate) const WINDOWS_MAX_COMPONENT_UTF16: usize = 255;
pub(crate) const MACOS_MAX_COMPONENT_UTF16: usize = 255;
pub(crate) const WINDOWS_MAX_PATH_UTF16: usize = 259;
/// 最终路径是否超长（Windows：UTF-16 单位数 > 259；macOS：恒为 false）。
pub(crate) fn path_too_long(final_path: &Path, rules: NameRules) -> bool;
```

改写顺序（Windows）：NFC → 非法字符换 `_` → 去掉结尾空格与句点（空则 `_`）→ 保留名加 `_`（比较时去掉扩展名、不分大小写、含 `¹²³`）→ 截短（保留扩展名；扩展名本身超长时整体截短）→ 同目录重名（不分大小写）加序号。macOS：只截短（255 个 UTF-16 单位，不切断字符）。

> 第 1 轮实现后回写（2026-12-21，主 Agent 决定，用户没有看过）：
>
> - macOS 的上限原写 255 字节。在本机 APFS 上实测，255 个汉字（765 字节）的名字能建、256 个不能；按字节截短会改掉 Mac 之间本来能传的长名字，违反 FR-026。
> - Windows 上只差字符编码形式（NFD 转 NFC）的名字照样转换，但不进 `renames()`、不发改名通知：用户看到的前后两个名字一样。只写日志。
> - 截短后再查一次保留名；另挡 `CONIN$`、`CONOUT$`；扩展名超过 64 个单位时不保留。

### 4.2 归档读取（`roamkey/src/file_transfer/archive.rs`，改）

```rust
pub(crate) struct Unpacked { pub(crate) roots: Vec<PathBuf>, pub(crate) renames: Vec<names::Rename>,
                             pub(crate) skipped_links: u32 }   // 只有 Windows 上的 read_archive 会大于 0
/// 打包时怎样对待符号链接（含 Windows 的目录联接）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LinkMode { Emit, Skip }
/// 粘贴打包用的模式：Windows 为 Skip，其余系统为 Emit（Mac 现状）。拖拽打包一律 Emit。
pub(crate) fn paste_link_mode() -> LinkMode;
pub(crate) struct Packed { pub(crate) skipped_links: u32 }

pub(crate) async fn write_archive<W>(roots: &[PathBuf], w: &mut W, progress: &mut dyn Progress,
                                     links: LinkMode) -> io::Result<Packed>;   // 多了 links 参数与返回值

pub(crate) async fn read_archive<R>(r: &mut R, dest: &Path, progress: &mut dyn Progress)
    -> io::Result<Unpacked>;          // 返回值由 Vec<PathBuf> 改为 Unpacked（改名清单、跳过的链接数），内部用 NameMapper::new(NameRules::local())
#[cfg(any(target_os = "macos", windows))]
pub(crate) async fn read_drag_archive<R>(r: &mut R, dest: &Path, final_dir: Option<&Path>,
                                          progress: &mut dyn Progress) -> io::Result<Unpacked>;
```

- `final_dir`：文件夹落点时为落点目录，用于按最终路径检查长度（`names::path_too_long`），超长时返回 `io::Error::new(InvalidFilename 或 Other, PathTooLong 标记)`，由 `failure::classify` 认出；接收文件夹时为 `None`（不检查，接收文件夹路径短）。
- `progress` 新增给拖拽：用于 50 MB 通知（第 4.5 节）。
- 发送端 `write_archive`：归档格式不变。`Emit` 时链接照旧作为链接条目发出（现状，`archive.rs` 约 120–127 行）；`Skip` 时链接不写进流、`skipped_links` 加一，目录联接不进入（不跟随）。调用处：`drag::serve` 的 `Source::Local` 用 `Emit`；`serve_offer` 的本机分支用 `paste_link_mode()`；中转分支不经过 `write_archive`，原样转发。
- **符号链接**（research R09 第 8 条；spec 边界情形第 4 条原文，粘贴且有一端是 Windows 的部分为托管推导 D15）：
  - `read_drag_archive`（拖拽，macOS 与 Windows）：读到链接条目时返回 `failure::error(Reason::ContainsLink)`（现在是 `InvalidData` "跨机拖放不支持符号链接"，约 294 行；判定时机不变）。调用方删掉暂存目录，落点不留下文件。
  - `read_archive`（粘贴）：macOS 不变，原样建链接（约 295–298 行）；Windows 读出链接目标后丢弃、不建链接、`skipped_links` 加一，继续后面的条目（现在是只写日志，约 299–300 行）。
  - 两个函数都保留"写进已收到的链接里面"的检查：Windows 跳过的链接条目仍记进 `symlinks` 集合，后面若有条目在它下面，照旧整次拒收（这种流只可能是恶意构造的）。
  - `read_archive` 的返回值随之改为 `io::Result<Unpacked>`，调用处（`mod.rs` 的 `download`）跟着改。
- 改名清单与跳过的链接数都写进 `info` 日志（每次改名一行"原相对路径 → 新相对路径"）；L11 只记数量。

### 4.3 失败分类（`roamkey/src/file_transfer/failure.rs`，新，所有系统编译）

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FailureKind { ConnectionLost, NoSpace, NotWritable, CannotDropHere,
                              NotAccepted, TargetElevated, PathTooLong, Other }
/// 显式原因，优先于错误本身。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason { CannotDropHere, NotAccepted, MovedAway, InputChanged, TargetElevated, PathTooLong,
                         ContainsLink }   // ContainsLink 归 FailureKind::Other，文字见第 8 节"拖拽里有链接"
/// 把显式原因装进 io::Error（自定义负载），classify 能认出。
pub(crate) fn error(reason: Reason) -> io::Error;
pub(crate) fn classify(e: &io::Error) -> FailureKind;
/// 通知文字（第 8 节的模板）。peer、subject 已是显示用的文字。
pub(crate) fn failure_text(kind: FailureKind, reason: Option<Reason>, peer: &str, subject: &str) -> String;
pub(crate) fn receiving_text(peer: &str, subject: &str, bytes: Option<u64>) -> String;
pub(crate) fn paste_ready_text(subject: &str) -> String;
pub(crate) fn renamed_text(renames: &[names::Rename], limit: usize) -> (String, u32, u32); // 文字、列出几个、还有几个   // 规则见第 8 节
pub(crate) fn links_skipped_text(count: u32) -> String;      // Windows 接收的粘贴（D15）
pub(crate) fn links_not_sent_text(count: u32) -> String;     // Windows 作来源的粘贴，在来源电脑上（D15）
/// 本机通知正文的长度上限（UTF-16 单位）：Windows 255，macOS 200，其他系统 255。
pub(crate) fn notice_limit() -> usize;
pub(crate) const WINDOWS_NOTICE_MAX_UTF16: usize = 255;
pub(crate) const MACOS_NOTICE_MAX_UTF16: usize = 200;
pub(crate) fn send_failed_text(subject: &str) -> String;
```

`classify` 的判断顺序见 research R09 第 1 条；Windows 原始错误码 112、39 → `NoSpace`，5 → `NotWritable`，206 → `PathTooLong`；其余按 `ErrorKind`。

### 4.4 拖拽核心（`roamkey/src/file_transfer/drag.rs`，改；拆出 `drag/macos.rs`、`drag/windows.rs`）

> 第 2 轮实现后回写（2026-12-21，主 Agent 决定，用户没有看过）：
>
> - Mac 上拖进程序时，若有新操作、窗口变了或光标已移开，现有行为是删掉文件，与下面"已保存到接收文件夹"的文字不符。行为不改（FR-026），给 Mac 另写一套不提"已保存"的文字（T034）。
> - 一批文件发布到一半失败时，已放好的保留，其余删掉，通知只说没放成的那几项（research R09 第 5 条）。

`drag.rs` 留与系统无关的部分，在文件传输平台上编译：

```rust
pub(crate) enum Source { Local(Vec<PathBuf>), Relay { offer_id: u64, upstream: Upstream } }
pub(super) struct Offers(..);                      // 不变
impl FileTransfer {
    pub(crate) fn register_drag(&self, recipient: String, source: Source) -> u64;   // 不变
    pub(crate) fn push_drag(&self, addr: SocketAddr, fp: &str, id: u64, token: u64) -> bool; // 不变
    /// 最终签名（第 3 轮后）：多了 peer_name（通知用）；local_point 在 Windows 上是物理像素。
    /// 过渡：第 2 轮 T028 保留现有 4 参数的 receive_drop（drag.rs 约 56 行），新签名先叫
    /// receive_drop_named；第 3 轮 T034 删旧函数并改回本名，T035 同时改 service.rs 的两处调用。
    pub(crate) fn receive_drop(&self, id: u64, upstream: Upstream, expected: Option<String>,
                               local_point: Option<(f64, f64)>, peer_name: String);
}
pub(crate) fn hover_event(serial: u32, caps: u32, preview: DragPreview) -> Option<ProtoEvent>; // 不变
pub(super) enum Target { Folder(PathBuf), App(platform::AppTarget), Unsupported(Reason) }
/// 骨架：建暂存（Folder 时在落点、否则在接收文件夹）→ 拉流（带空闲超时与进度）→ 按目标收尾。
pub(super) async fn receive_into(ctx: &Arc<Ctx>, id: u64, upstream: &Upstream, expected: Option<String>,
                                 target: Target, notices: &Notices) -> io::Result<Delivered>;
pub(super) struct Delivered { pub(super) count: usize, pub(super) renames: Vec<names::Rename> }   // 拖拽不会跳过链接（含链接即整次失败），所以没有 skipped_links
pub(crate) use platform::{Preview, native_drop};
```

平台模块（模块级 `cfg`）都提供同样的几个名字：

| 名字 | `drag/macos.rs`（从现有代码原样搬走） | `drag/windows.rs`（新） |
| --- | --- | --- |
| `struct Preview { fn show(&mut self, &DragPreview); fn hide(&mut self); fn expire(&mut self) }` | 现有子进程实现 | 同样起 `--roamkey-native-drop --preview` 子进程，格式相同 |
| `async fn resolve_target(local_point) -> io::Result<Target>` | 现有 `target()`（`mh_drop_target`） | 起落点会话（第 4.6 节），读 `target` 行；L09 时直接 `Folder(L09)` |
| `fn publish(path: &Path, dir: &Path) -> io::Result<PathBuf>` | 现有 `renamex_np` 实现（约 368 行；现在返回 `io::Result<()>`，改为返回最终路径，规则不变） | `MoveFileExW(src, dst, MOVEFILE_FLAGS(0))`，目标已存在（183 或 80）就换 `names::numbered`，最多 1000 次 |
| `async fn deliver(app: AppTarget, dir: &Path) -> io::Result<()>` | 现有原生拖放子进程（退出码 0–7 的映射不变） | 经落点会话发 `deliver`，按 `result` 映射到 `failure::Reason` |
| `async fn reveal(paths: &[PathBuf]) -> io::Result<()>` | `open -R` | 经落点会话发 `reveal`（没有会话时新起一个 `--reveal` 会话） |
| `fn hide_staging(dir: &Path)` | 空操作（`.` 开头已隐藏） | `SetFileAttributesW(FILE_ATTRIBUTE_HIDDEN)` |
| `fn remove_staging(dir: &Path)` | `remove_dir_all` | 重试约 10 秒，仍失败写待清理清单（data-model E08） |
| `pub fn native_drop() -> i32` | 现有 | 辅助进程入口，转到 `win_helper::main()` |

- macOS 的 `receive_drop` 现有的提示文字（`drag.rs` 约 82–88 行）改为 `failure::failure_text`（主 Agent 已确认 C3，托管推导 D10）；其余 macOS 行为不变（FR-026）。
- macOS 现在识别不出落点时直接报错（`drag.rs` 约 229 行"无法确定鼠标所在的目标窗口"），没有"收进接收文件夹并显示"这条路；`Target::Unsupported` 只由 Windows 产生，macOS 维持现状。
- 接收文件夹：`fn drops_root() -> Option<PathBuf>`：macOS 不变；Windows 为 `%LOCALAPPDATA%\RoamKey\Cache\drops`。`prune_cache` 不变。

### 4.5 `roamkey/src/file_transfer/mod.rs`（改）

> 第 3 轮实现后回写（2026-12-21，主 Agent 采纳，用户没有看过）：
>
> - 空闲超时只计"正在等对方"的时间，本机写盘慢、中转时另一段慢不算：平时读 30 秒；归档第一个字节最多 120 秒（来源端先试着打开文件，让系统授权提示在这段时间内弹出）；写方向 300 秒，断网由接收端发现。
> - 下载期间用户又复制了别的内容，就不再把收到的文件放上剪贴板，只写日志。**Mac 上原来会覆盖，这是行为变化。** 剪贴板靠轮询发现变化，写入前的零点几秒内仍可能覆盖。
> - "已准备好"在剪贴板写成功之后才发；粘贴通知里的数量按顶层条目计。
> - 主控端丢下带回的文件时发一条失败通知（`return_lost`，归"其他"）。
>
> 独立复核之后的修正（2026-12-21，主 Agent 采纳，用户没有看过；除注明外 Mac 上同样生效）：
>
> - 粘贴的暂存保留最近两份（正在下载的与上一份），避免目标程序还在复制时来源被删；启动时全部清理。
> - 拖拽内容里的链接只发"这里有链接"，目标写空串，也不读取目标（FR-025）；接收端照旧整次拒收。
> - 用户松手后传不成时一律有一条失败通知（FR-020）：会话已更换或缺地址归"连接中断"；接收已关闭、取不到光标位置归"其他"；没能通知到目标电脑是新增原因 `not_sent`，归"其他"。同一次松手只通知一次。
> - Windows：采集端在取消拖拽 200 毫秒之后、抓取结束时，替用户补一次被吞掉的左键抬起；Esc 没发成功就不补。回放来的鼠标键抬起在抓取期间也放行给系统。会话结束时补发对端仍按着的键。
> - Windows：直接复制一个链接时按链接处理（跳过并通知），不再换成目标的内容。

| 项 | 改动 |
| --- | --- |
| `mod drag`（约 25 行）、`REQ_DRAG_FETCH_V1`（约 61 行）、`Ctx::drags` 与它的初始化（约 319、341 行）、`serve_connection` 的 `REQ_DRAG_FETCH_V1` 分支（约 926 行） | 放开到文件传输平台（第 2 轮 T028 做）；三条 macOS 拖拽测试（约 1326、1383、1454 行）在第 3 轮放开 |
| `mod names; mod failure; mod helper_proto;` | 所有系统（T003 先加） |
| `#[cfg(windows)] mod win_helper;` | T003 先加 |
| `staging_root()`（约 692 行） | Windows 改为 `%LOCALAPPDATA%\RoamKey\Cache\received`（主 Agent 已确认 C13，托管推导 D12）；新增 `cache_root()` 供 `drops`、待清理清单共用 |
| `IDLE_TIMEOUT: Duration = 30 秒` | 新增（主 Agent 已确认 C7，托管推导 D11；Mac 之间同样生效）；`struct Idle<S>` 包装读写，超过即 `TimedOut`。`open_stream` 返回的流、`serve_offer`/`drag::serve` 写出的流都包上 |
| `start_download` | 50 MB 通知带来源电脑名（服务层传入 `peer_name`）；失败通知改用 `failure_text` |
| `notify` 调用 | 全部改走 `notices`（第 4.8 节），便于 L11 记录 |
| 传完之后的提示 | 接收端：拖拽（`drag.rs` 的 `receive_into` 收尾处）与粘贴（`download` 之后）有改名时发 `renamed_text`（第 8 节的截断规则）；粘贴在 Windows 接收端另有：`skipped_links > 0` 时发 `links_skipped_text`，都有时先改名后链接。来源端：`serve_offer` 本机分支整次写完且 `Packed::skipped_links > 0` 时发 `links_not_sent_text`（只会在 Windows 上发生；每次被拉取各算一次）；中途失败只按下一行处理 |
| 拖拽里有链接 | 接收端 `receive_into` 得到 `Reason::ContainsLink` 时按失败处理：删暂存目录、发 `failure_text(Other, Some(ContainsLink), ..)`。来源端随后写入失败，属于"对方中止或断开"，不发 `send_failed` |
| 来源端发送失败 | `push`、`push_drag_stream`、`serve_connection` 的 `serve_offer`/`drag::serve` 失败且不是"对方中止或断开"时，发 `send_failed_text` 通知 |
| 启动时 | `cleanup_staging(None)` 之外，Windows 再按待清理清单删除 |
| 测试 `file_transfer_support_follows_the_drag_capability` | 改为 `cfg!(any(target_os = "macos", windows))` |

### 4.6 后台与 Windows 辅助进程的行协议（`roamkey/src/file_transfer/helper_proto.rs`，新，所有系统编译）

辅助进程：`roamkey.exe --roamkey-native-drop <模式>`。模式：`--preview`、`--session [x y]`、`--reveal`。

- 编码：UTF-8，一行一条，以 `\n` 结尾；字段用 `\t` 分隔。路径字段里的 `%`、制表符、换行、回车写成 `%25`、`%09`、`%0A`、`%0D`，解码时还原（第 1 轮实现后回写：原写"遇到就返回错误"）；空路径、含 NUL 或不是合法 Unicode 的路径返回错误。一行最长 256 KiB。
- `--preview`：标准输入只有一段 `数量\n是否文件夹(0/1)\n名称`（与 macOS 相同，1050 字节以内）。

`--session` 的对话：

| 方向 | 行 | 含义 |
| --- | --- | --- |
| 辅助 → 后台 | `target\tfolder\t<路径>` | 落点是文件夹 |
| 辅助 → 后台 | `target\tapp\t<hwnd>\t<pid>\t<elevated 0/1>` | 程序窗口；此后辅助进程开始计数新操作 |
| 辅助 → 后台 | `target\tnone\t<taskbar/shell/virtual/own/locked/unknown>` | 这里放不了 |
| 后台 → 辅助 | `deliver\t<暂存目录>` | 文件到齐，投递到 app（只在 `app` 之后） |
| 后台 → 辅助 | `reveal\t<路径>[\t<路径>…]` | 在资源管理器中选中显示 |
| 后台 → 辅助 | `end` | 结束会话 |
| 辅助 → 后台 | `result\t<accepted/not_accepted/input_changed/moved_away/window_changed/timeout/elevated/error>` | `deliver` 的结果 |
| 辅助 → 后台 | `revealed\t<ok/error>` | `reveal` 的结果 |

```rust
pub(crate) enum HelperTarget { Folder(PathBuf), App { hwnd: isize, pid: u32, elevated: bool },
                               NoDrop(NoDropReason) }
pub(crate) enum NoDropReason { Taskbar, Shell, Virtual, Own, Locked, Unknown }
pub(crate) enum HelperCommand { Deliver(PathBuf), Reveal(Vec<PathBuf>), End }
pub(crate) enum DeliverResult { Accepted, NotAccepted, InputChanged, MovedAway, WindowChanged,
                                Timeout, Elevated, Error }
pub(crate) enum HelperLine { Target(HelperTarget), Result(DeliverResult), Revealed(bool) }
pub(crate) fn encode_target(t: &HelperTarget) -> io::Result<String>;
pub(crate) fn encode_command(c: &HelperCommand) -> io::Result<String>;
pub(crate) fn encode_result(r: DeliverResult) -> String;
pub(crate) fn parse_helper_line(line: &str) -> io::Result<HelperLine>;
pub(crate) fn parse_command(line: &str) -> io::Result<HelperCommand>;
/// DeliverResult → failure::Reason（Accepted 为 None）
pub(crate) fn reason_of(r: DeliverResult) -> Option<Reason>;
/// 投递决策的纯函数（辅助进程调用，单元测试覆盖）。
pub(crate) fn decide_delivery(epoch_changed: bool, foreground_changed: bool,
                              moved_px: f64, same_window: bool) -> Option<DeliverResult>; // None 表示可以投递
pub(crate) const MOVE_TOLERANCE_PX: f64 = 8.0;
```

- 辅助进程只信任来自标准输入的路径**在接收文件夹之下**（`deliver`、`reveal` 都核对前缀，与 macOS `native_drop` 第 429–433 行的检查同义）；`reveal` 另外允许落点文件夹里刚移出的条目，由后台保证。
- 后台对辅助进程 `kill_on_drop(true)`；辅助进程在标准输入关闭、父进程退出或 3750 秒后退出。

### 4.7 Windows 辅助进程（`roamkey/src/file_transfer/win_helper/`，新，`#[cfg(windows)]`）

> 第 2 轮实现后回写（2026-12-21，主 Agent 采纳，用户没有看过）：
>
> - `--preview` 的标准输入关闭表示名称写完，不表示停止；拖影在父进程退出、被父进程结束或 121 秒后消失。
> - 纯函数（会话状态机、窗口分类、路径核对）放在 `helper_proto/rules.rs`，在所有系统上测；`deliver`、`run_preview`、`resolve` 的内部签名以代码为准。
> - 目标权限更高时不装钩子。投放前除 3 次 `S_OK` 外还要悬停至少 200 毫秒；对方暂时不接收时最多等 1.5 秒。
> - 钩子在这些时候卸下：投递有结果（含 4.5 秒强制超时）、收到 `end` 或 `reveal`、标准输入关闭或坏行、父进程退出、会话到期、只装上一个。

| 文件 | 内容 |
| --- | --- |
| `mod.rs` | `pub fn main() -> i32`：第一行 `SetProcessDpiAwarenessContext(PER_MONITOR_AWARE_V2)`；按模式分派；`--session` 的读写循环 |
| `overlay.rs` | 拖影窗口（research R05）；`pub(super) fn run_preview(count: u32, folder: bool, name: &str) -> i32` |
| `target.rs` | `pub(super) fn resolve(point: Option<(i32, i32)>) -> HelperTarget`：`OpenInputDesktop` 名称不是 `Default` → `Locked`；`WindowFromPoint` → 顶层窗口类判定；`ShellWindows` 取资源管理器当前文件夹；桌面 `SHGetKnownFolderPath(FOLDERID_Desktop)`；程序窗口查令牌是否提权。窗口类判定写成纯函数 `fn classify_class(class: &str, own: bool) -> Kind` 并单元测试 |
| `deliver.rs` | 输入计数的低级键盘与鼠标钩子（主 Agent 已确认 C11，托管推导 D14）：只累计鼠标键按下、按键按下、滚轮的次数，一律 `CallNextHookEx` 放行，不记录按了什么、点在哪里，不写日志、不发给后台；在辅助进程回出 `target app` 之后装上，在 `deliver` 有了结果、收到 `end`、标准输入关闭或会话超时时卸下；`folder`、`none` 时不装；`pub(super) fn deliver(dir: &Path, target: &AppTarget, start: &Baseline) -> DeliverResult`：先用 `helper_proto::decide_delivery` 判断，可以投递时构造外壳数据对象、自己的 `IDropSource` 调 `DoDragDrop`（前 3 次 `S_OK`，之后 `DRAGDROP_S_DROP`；4 秒超时 `DRAGDROP_S_CANCEL`），按返回效果给 `Accepted`/`NotAccepted`；`pub(super) fn reveal(paths: &[PathBuf]) -> bool`（`SHOpenFolderAndSelectItems`，同一文件夹的多个条目一次选中） |

### 4.8 通知（`roamkey/src/notify.rs`，改）

```rust
pub(crate) fn notify(message: &str);                 // 签名不变
/// Windows：后台启动时由 service 设置，把文字交给界面（V11）。
#[cfg(windows)]
pub(crate) fn set_frontend_sink(tx: tokio::sync::mpsc::UnboundedSender<String>);
/// L11：设置了 ROAMKEY_TEST_FILE_LOG 时写一条记录（只写类别）。所有系统。
pub(crate) fn test_log(record: &TestRecord);
pub(crate) enum TestRecord { PreviewShown { count: u32 }, PreviewHidden, DropTarget { kind: &'static str },
                             Delivered { count: usize, renamed: u32, skipped_links: u32 },
                             Failed { failure: &'static str, reason: Option<&'static str> },
                             Notice { kind: &'static str, count: Option<u32>, listed: Option<u32>, more: Option<u32> }, PasteReplayed, Receiving }
```

- macOS：不变（`osascript`）。Windows：有 sink 时发过去，否则写 `info` 日志。其他系统：写日志。
- `peer_unsupported_message` 的 `cfg` 放宽到文件传输平台。
- `file_transfer` 里另有一个薄封装 `struct Notices`（在 `mod.rs`），同时调用 `notify` 与 `test_log`，避免两处各写一遍。

### 4.9 粘贴键过滤（`roamkey/src/file_transfer/paste_filter.rs`，改）

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PasteModifier { Meta, Ctrl }
impl PasteModifier { pub(crate) fn local() -> Self; }   // macOS Meta，其余 Ctrl
impl PasteFilter {
    pub(crate) fn classify(&mut self, event: &Event, armed: bool) -> PasteKey;          // 用 local()
    pub(crate) fn classify_with(&mut self, event: &Event, armed: bool, m: PasteModifier) -> PasteKey;
}
```

`Ctrl` 规则：按着左或右 Ctrl、没有 Shift/Alt/Meta 时的 V。`Meta` 规则不变（现有测试原样通过）。

### 4.10 服务层、采集任务、回放任务

本节列出要放开或新增的接线；逐处位置以 T002 对照 003 交付后的代码为准。下面是 2026-12-21 工作区上的大致位置，用 `grep -n 'target_os *= *"macos"'` 查（有几处写成没有空格的 `cfg(target_os="macos")`，只按 `cfg(target_os = "macos")` 搜会漏掉，下面已标出）：

- `roamkey/src/service.rs`：约 503（`IncomingFileSupport::supported`）、527（`ReturningDrag`）、542（`returning_drag_action`）、1380（`client_display_name`，取对端显示名，文件通知要用，**是文件相关的**）、894（`ICaptureEvent::FileDrop` 分派，无空格写法）、1623（`EmulationEvent::FileDrop`）、1844（`push_drag`）、1900–1920（`Staged` 写剪贴板与重放，含 1915 的 `cfg(not(target_os = "macos"))` 日志分支）、2006（`drop_files`）、2073–2141（`FileDrop`、`FileDragUnsupported`、`CaptureBegin` 的 `returning_files`，含 2130 的 `cfg(not(...))`）、测试四处（约 3260、3290、3315 行与 3480–3540 行之间的一处）。002 的修订（允许 / 忽略）正在改 `service.rs`，复核结束时这些位置已经又挪了约 2 行，T002 以那时的代码为准。
  - `Staged`：Windows 用 `input-capture` 在 `lib.rs` 公开出口里的 `write_file_list` 与 `post_paste_shortcut`（第 2.3 节）；L04 时照旧不碰剪贴板（约 1894 行）；L10 时改写 `<目录>/files` 并记 `PasteReplayed`。
  - `receive_drop` 的两处调用（约 1641、2036 行）传入对端显示名。
  - 启动时（Windows）把 `notify::set_frontend_sink` 接到 V11 的发送。
- `roamkey/src/capture.rs`：约 34、48、51、58（`ICaptureEvent` 的变体与字段）、164、173、626（`pending_drop`）、648、962、1107–1135（拖影）、1153、1345（`FileReturn`，无空格写法）、1574（`deliver_drop`）、1624、1722–1761（`FileDrop` 与 `cancel`）、1848、1875、1969、2062、2132、2139、2193、2281–2291、测试 2407–2458。全部放宽到文件传输平台（逐处核对是否文件相关）。003 第 2、3 轮还会在这里加"带着文件换目标"（003 T013，只在 macOS），T036 一并放宽。
- `roamkey/src/emulation.rs`：约 311（`EmulationEvent::FileDrop`）、627–629（拖影）、924（无空格写法）、965（`FileHover`/`FileDrop`/`FilePreview`）、1269（无空格写法）、1427。粘贴键过滤在 `consume_input`（约 498–515 行），本来就不分系统，不需要放开；Windows 上的修饰键由 4.9 节决定。
- `roamkey/src/lib.rs` 约 38–39 行 `pub use file_transfer::drag::native_drop` 与 `roamkey/src/main.rs` 约 50–54 行的分派：放宽到文件传输平台。

## 5. 前后台消息

| 编号 | 名称 | 方向 | 内容 | 何时 |
| --- | --- | --- | --- | --- |
| V11 | `FrontendEvent::DesktopNotice(String)` | 后台 → 界面 | 已填好的通知文字 | Windows 上后台调用 `notify` 时（research R11） |

- 界面：Windows 上交给通知区域图标弹气泡（`windows_tray.rs`：`NIM_MODIFY` + `NIF_INFO`，标题 "RoamKey"，`szInfo` 截到 255 个 UTF-16 单位）；其他系统忽略（macOS 后台已直接显示）。
- 界面进程里逐个列举 `FrontendEvent` 的地方要处理这个变体：`roamkey-gtk/src/lib.rs` 的 `needs_settings_window`（约 666 行）与 `dispatch_event`（约 680 行起）；对照 003 的 V08–V10 处理。编号 V11 复核时核对过，002、003 都没有占用。
- 没有新的前台请求（`FrontendRequest`）。现有的 `LocalFileTransfer(bool)` 在 Windows 上会变成 `true`，界面上的"暂不支持"随之消失（FR-027），界面不需要改判断。

## 6. 配置文件

不新增、不改任何键。`file_send`、`file_receive`、隐私名单（001）与 `entered`（002）照旧。

## 7. 测试用环境变量、dummy 脚本与日志

### 7.1 新增的环境变量（都只在显式设置时起作用，仅供验证）

| 编号 | 名称 | 作用 |
| --- | --- | --- |
| L09 | `ROAMKEY_TEST_DROP_DIR` | 接收拖拽时不做落点判定、不起辅助进程，一律当作在这个文件夹里松手。所有系统 |
| L10 | `ROAMKEY_FAKE_CLIPBOARD` | 剪贴板换成这个目录里的 `text` 与 `files`（每行一个绝对路径）；不读写系统剪贴板；对端的文件通告照常布防；重放粘贴键改为在 L11 记 `paste_replayed`、并把下载好的路径写进 `files`。L04 同时设置时以 L04 为准。在 Windows 打包机上跑的每个实例必须设 L04 或 L10 之一（`dev-instance.sh` 是 bash 脚本，打包机上是手动启动，不会自动加） |
| L11 | `ROAMKEY_TEST_FILE_LOG` | 文件传输的里程碑逐行写成 JSON 追加到这个文件（7.3 节），只写类别与数量 |

`scripts/dev-instance.sh` 原样传 L09–L11；设置了 L10 时不加 `ROAMKEY_NO_CLIPBOARD=1`，改为在实例日志里查 `clipboard replaced by ROAMKEY_FAKE_CLIPBOARD (test isolation)`，找不到就停掉实例。

### 7.2 dummy 采集脚本（L02）新增的指令

```text
dragfiles <path>[|<path>...]   # 之后的 begin 视为"按着这些文件越过边缘"（路径用 | 分隔，可含空格）
dragtext                        # 之后的 begin 视为"按着的不是文件"：不越界，记一条 drag_blocked
drop                            # 松手：带着文件时发 FileDrop；没有时等同于抬起左键
```

- `dragfiles` 与 `dragtext` 只影响下一次 `begin`；Esc 用已有的 `key 1 down` / `key 1 up`，会走 `file_drag::cancel()`。
- 粘贴：被控端收到的粘贴键来自主控端脚本里的 `key 29 down`、`key 47 down`、`key 47 up`、`key 29 up`（Ctrl+V，Linux 键码）；Mac 被控端用 `key 125`（Meta）。

### 7.3 L11 日志的记录

每行一个 JSON 对象，含 `t_ms`（进程内首条记录起的毫秒数）与 `kind`：

| `kind` | 其余字段 | 谁写 |
| --- | --- | --- |
| `preview_shown` | `count` | 接收端显示拖影时（同一次只记第一次） |
| `preview_hidden` | — | 隐藏时 |
| `drop_target` | `target`：`folder` / `app` / `none` / `test_dir` | 落点判定后 |
| `receiving` | — | 50 MB 通知发出时 |
| `delivered` | `count`、`renamed`、`skipped_links`（拖拽恒为 0；粘贴只在 Windows 接收端可能大于 0） | 拖拽或粘贴完成时（接收端） |
| `failed` | `failure`：`connection_lost` / `no_space` / `not_writable` / `cannot_drop_here` / `not_accepted` / `target_elevated` / `path_too_long` / `other`；有显式原因时另有 `reason`（`Reason` 的蛇形名，如 `contains_link`） | 失败时 |
| `notice` | `notice`：`receiving` / `paste_ready` / `renamed` / `links_skipped` / `links_not_sent` / `failed` / `send_failed`；`links_skipped`、`links_not_sent` 时另有 `count`；`renamed` 时另有 `listed`（通知里列出了几个）与 `more`（"另有 N 个"里的 N） | 每次通知 |
| `paste_replayed` | — | 15 秒内完成、重放粘贴键时 |
| `drag_blocked` | — | 按着不是文件的东西碰边、被拦下时。由 `input-capture` 的 dummy 后端（`dragtext`）直接向同一个 L11 文件追加（`input-capture` 不依赖 `roamkey`，不能调 `notify::test_log`；`t_ms` 从 dummy 自己的第一条记录起算，比对时只看有没有，不看时间） |

## 8. 通知文字（中文稿；英文稿由执行者按同样意思写，004 统一翻译）

花括号是变量；`{电脑名}` 取不到时为"另一台电脑"；`{文件名或数量}` 单项时为带引号的名称，多项时为"N 个项目"。

| 场合 | 文字 | 来源 |
| --- | --- | --- |
| 开始接收（粘贴，≥ 50 MB） | 正在接收来自"{电脑名}"的{文件名或数量}（{大小}）… | 交互设计第 8 节 |
| 开始接收（拖拽，收满 50 MB） | 正在接收来自"{电脑名}"的{文件名或数量}… | 同上，去掉大小（D5；时机与 FR-017 有出入，待用户决定，答复前按此实现） |
| 粘贴已准备好 | {文件名或数量}已准备好，再按一次粘贴键即可粘贴 | 同上 |
| 连接中断 | 没有收到{文件名或数量}：与"{电脑名}"的连接中断了 | 同上 |
| 空间不足 | 没有收到{文件名或数量}：这台电脑的空间不够 | 同上 |
| 位置不能写入 | 不能放到这个文件夹：没有写入权限 | 同上 |
| 这里放不了 | 这里放不了文件，已保存到接收文件夹 | 同上 |
| 目标程序权限更高 | 这个窗口以管理员身份运行，不能直接放入。文件已保存到接收文件夹 | 同上 |
| 目标程序没有接收 | 程序没有确认接收，文件已保存到接收文件夹，请检查后再拖入 | 新增（沿用 macOS 现有提示的意思） |
| 有新操作或窗口变了 | 传输期间有新的点击、按键或窗口切换，没有放入程序。文件已保存到接收文件夹 | 新增 |
| 光标已离开（D1） | 光标已离开松手的位置，没有放入程序。文件已保存到接收文件夹 | 新增 |
| 路径过长 | 没有收到{文件名或数量}：目标位置的路径太长 | 新增 |
| 其他 | 没有收到{文件名或数量}，详情请查看 RoamKey 日志 | 新增 |
| 文件被改名 | 有 {N} 个名字在这台电脑上不能用，已自动改名：\n{原名} → {新名}\n……（放不下时末行为"另有 {M} 个，完整清单见 RoamKey 日志"） | 交互设计第 8 节；按 FR-010 加上逐个列出（D16） |
| 拖拽里有链接 | 没有传输{文件名或数量}：里面有符号链接，拖拽不能传链接。可以改用复制粘贴 | 新增（spec 边界情形第 4 条原文"让用户知道原因"；FR-020 的"其他"类，`Reason::ContainsLink`）。现有代码没有可沿用的通知：Mac 现在显示的是兜底的"文件拖放未完成，详情请查看 RoamKey 日志"（`drag.rs` 约 87 行），"跨机拖放不支持符号链接"只写进日志（`archive.rs` 约 294 行） |
| 有链接没有传输（Windows 接收的粘贴） | 有 {N} 个链接没有传输（符号链接不能传到 Windows），其余文件已收到 | 新增（D15；FR-020 的"其他"类） |
| 有链接没有发出（Windows 作来源的粘贴，在来源电脑上） | 有 {N} 个链接没有发出（符号链接和目录联接不能传到别的电脑），其余文件已发出 | 新增（D15；FR-020 的"其他"类） |
| 来源端发送失败 | 没有发出{文件名或数量}：文件读不出来或在发送时被改动 | 新增（D8） |

**改名通知的截断规则**（托管推导 D16；`renamed_text` 是纯函数，单元测试覆盖）：

1. 上限 `limit` 取 `notice_limit()`：Windows 255 个 UTF-16 单位（通知区域气泡 `NOTIFYICONDATAW.szInfo` 是 256 个宽字符、含结尾的 0，超出会被系统截掉）；macOS 200 个 UTF-16 单位（`display notification` 没有公开的长度上限，横幅折叠时只显示前几行，没有核实具体行数，取保守值）。
2. 第一行固定为"有 {N} 个名字在这台电脑上不能用，已自动改名："，N 是改名总数。
3. 之后按收到的顺序每行一项"{原名} → {新名}"，名字只取最后一级（不带目录）；单个名字超过 40 个 UTF-16 单位时取前 19 与后 20 个、中间用"…"连接（不切断代理对）。
4. 逐项加入，直到再加一项会使"已有文字 + 这一项 + 结尾行"超过 `limit` 为止；结尾行"另有 {M} 个，完整清单见 RoamKey 日志"只在还有没列出的项时出现，预留长度按 M 的实际位数算。
5. 全部能放下时不加结尾行。因为第 3 条限定了单项长度，第一项总能放下。
6. 完整清单不论是否截断都写进 `info` 日志，每项一行"原相对路径 → 新相对路径"。

通知里出现的名字与电脑名都来自本机或已授权的对端；Windows 气泡是纯文本，不需要转义；macOS 沿用 `osascript` 的参数传递（不拼进脚本）。

## 9. 修订提案 A：Mac 接收文件改为后台进行

只有 macOS 使用。第 9 节与前面各节不一致时，在 macOS 上以本节为准。

### 9.1 C 接口（`finder.m`、`window.m`，由 `drag/macos.rs` 声明）

```c
// 在松手处向访达投递一个问路用的文件承诺。返回 0 时 *dir 是 strdup 的文件夹路径。
// 访达给出目的地后答复 NSUserCancelledError，访达不留下任何东西。
// 返回码与 mh_native_drop 同义：1 启动失败，2 物理左键按着，3 访达不收，4 窗口变了，5 超时（4 秒）。
// window 为 0 表示桌面。拖动期间的点击、按键、滚动不影响结果。
int mh_finder_drop(double x, double y, int pid, int64_t window, char **dir);

// 现在在访达里粘贴会放到哪里。0 成功；1 最前面的不是访达；2 正在输入文字；
// 3 用户不允许控制访达；4 那里不是磁盘上的文件夹；5 其他错误。
// 尚未决定许可时会弹出系统询问并等待用户回答；在弹出之前先调用 asking()。
// 等待回答期间最前面的访达窗口或文件夹换了，返回 5：目的地以按键时为准。
int mh_finder_paste_folder(void (*asking)(void), char **dir);

// 传输小窗。从标准输入逐行读 9.3 的消息，向标准输出逐行写用户的操作；标准输入关闭时返回。
int mh_transfer_window(void);
```

`mh_drop_target`：落点属于访达（含桌面）而认不出文件夹时，仍返回访达的 pid 与窗口号，桌面的窗口号为 0；其余不变。

磁盘重名：访达用磁盘名表示粘贴位置，外接硬盘可能与系统的隐藏卷同名（如 Data）。`mh_finder_paste_folder` 以最前面窗口的真实路径为准；位置不在该窗口里、磁盘名又不唯一时返回 4，不猜。

小窗盖住落点：投递用的辅助进程发出系统内的分布式通知 `RoamKeyFileDropStarting`（内容是自己的进程号），小窗在该进程结束前不接鼠标。

### 9.2 辅助进程

`<程序> --roamkey-native-drop` 之后的第一个参数：

| 参数 | 标准输出 | 退出码 |
| --- | --- | --- |
| `--finder-drop <x> <y> <pid> <window>` | 成功时是文件夹路径的原始字节，无换行 | 同 `mh_finder_drop` |
| `--finder-paste` | 需要询问用户时先写一个 `0x00` 字节；成功时再写路径原始字节 | 同 `mh_finder_paste_folder` |
| `--transfers` | 9.3 的操作 | 0 |

辅助进程与后台同属一个应用，系统授权记在漫键名下。

### 9.3 小窗的消息（每行一个 JSON 对象，UTF-8）

后台 → 小窗：

```json
{"op":"set","id":1,"state":"running","title":"正在接收…","detail":"已收到 120 MB，共 707 MB","fraction":0.17,"actions":[{"key":"cancel","label":"取消"}],"ttl":null,"rtl":false}
{"op":"remove","id":1}
```

- `state`：`running`、`done`、`info`、`failed`；决定图标。`fraction` 为 `null` 且 `running` 时显示不定进度条，其他状态不显示进度条。
- `ttl`：秒；到时间由小窗移除该行并回报 `close`，鼠标停在上面时暂停计时。`null` 表示一直显示。
- 同一 `id` 再次 `set` 是更新，不闪动、不改变顺序。

小窗 → 后台：`{"id":1,"action":"cancel"}`，`action` 为 `cancel`、`reveal`、`close`。

显示规则：主屏幕（有菜单栏的屏幕）右上角，新的一行在下面，最多同时显示 5 行，其余排队。超过 5 行时先选进行中的（`running`），再选会自己消失的结果（`done`、`info`），最后是一直留着的失败，各按出现顺序；选出的行仍按出现的先后排列。让出位置的行回到排队，排队时 `ttl` 不计时，再次显示后走完剩余时间。不成为键盘焦点，不激活程序，不出现在程序切换器和“程序坞”；所有桌面空间与全屏程序上都可见。支持深浅色、从右到左的文字和旁白朗读。标题最多 2 行、说明最多 6 行（18 种语言里最长的说明需要 5 行），过长时中间省略。标题与按钮不换行；说明里的换行保留，附加说明各占一行。

### 9.4 后台一侧（`transfers.rs`）

- 每次传输登记一行：来源电脑、内容、总大小（拖拽没有）、取消标志。运行满 1 秒才显示；每秒最多更新 4 次。
- 完成：显示过才给出“已放到…”，6 秒后消失，带“在访达中显示”。没有显示过就直接移除，但有改名、跳过链接等需要告知的内容时照样显示。
- 粘贴不走文件夹、由漫键自动重放了 ⌘V：显示过才给出“已收到并粘贴”（`notify-window-pasted`），6 秒后消失，带“在访达中显示”（指向缓存里的文件）。没有显示过的处理同上。不区分目标是哪个程序；“已放入应用”只用于拖拽。
- 失败：一律显示，直到用户关闭；文件被保留时带“在访达中显示”。取消：显示“已取消”，3 秒。
- 需要再按一次 ⌘V：`info`，30 秒。
- 附加说明（改名、跳过链接）写在说明里：失败和“再按一次”时接在正文后面另起一行，其他结果时单独作为说明。文件没能放进文件夹但保留下来时也要说明。
- 第一行出现时启动小窗进程，没有行时关闭它的标准输入。异常退出时重启并重发全部行；10 秒内连续失败 3 次后改用 `notify()`，直到后台重启。
- 点“在访达中显示”执行 `/usr/bin/open -R`。
- 测试实例（L09、dummy 采集、测试输出）不启动小窗，除非设置了 L13。
- 本节只管文件。长文字剪贴板（006）的通知不变。
- 拖拽不再有 1 小时的总时限：用户能看到进度，也能取消；连接没有动静仍按原有的空闲时限断开。Windows 的总时限不变。

### 9.5 放入文件夹（`place.rs`）

`place(roots, dir)`：逐项放入，返回没有放入的项。先 `renamex_np(RENAME_EXCL)`；`EXDEV` 时用 `/bin/cp -Rp`（不带 `-c`：macOS 15 上跨盘克隆会直接失败，不会改用普通复制）复制到目标盘的 `NSItemReplacementDirectory`（其中的 `.roamkey-` 目录登记到待清理清单）再改名；`ENOTSUP` 时在进程内的锁下确认没有同名（`symlink_metadata`）再 `rename`。同名时沿用现有的加序号规则。

- 开始接收之前检查目的地存在且可写（`access(W_OK)`），不可写立即失败，不收数据。
- 收完之后目的地不存在：`Reason::FolderGone`；目标盘空间不足：`Reason::NoRoom`（类别 `no_space`，FR-020）；其他放不进去的情形：`Reason::NotPlaced`。三者都保留文件（`failure::files_kept` 为真）。
- 复制期间可以取消；第一项开始改名后不能。
- 粘贴的文件在放入之前先整个移到接收文件夹的 `.roamkey-` 目录，与拖拽相同：下载缓存在下次启动时会清空，接收文件夹不会。这一步失败（例如系统盘刚好写满）时按“没有收到”处理，下载的内容删掉，来源不受影响。
- 第一项开始改名之前，把所在的 `.roamkey-` 目录从待清理清单移除并把修改时间改为当前，此后程序无论怎样结束，剩下的文件都保留一天。全部放完或已取消时立即删除该目录。放入一旦开始就由后台线程做完，不因等待它的任务结束而中断。
- 清理接收文件夹时跳过本进程正在使用的目录（待清理清单里登记的）；“保留一天”从收完、决定保留时算起。Windows 相同。

### 9.6 粘贴

- `ClipboardTarget::System` 才询问访达；L14 设置时直接用它给的目录。
- 辅助进程在 1.5 秒内答复了文件夹：走 9.5，不写剪贴板、不重放按键，公告保持有效，下次 ⌘V 重新传。
- 1.5 秒内没有答复：先下载到缓存；下载完成后若仍在等用户回答，继续等到有结果或辅助进程退出，期间不重放按键。答复了文件夹走 9.5，否则按下面两条处理。
- 其他答复：原流程（15 秒内自动粘贴，超过则提示）。
- 辅助进程问过用户而没有得到文件夹的，不自动重放按键，写剪贴板并提示再按一次：用户回答之后键盘可能已经在别处。
- 走文件夹时，之后复制了别的内容不影响这一次。走原流程时仍按 `claim` 判断。
- 同一公告正往同一文件夹传时忽略再次请求（A-D5）。原流程：macOS 上按公告分别判断是否正在下载，Windows 仍是同时只有一个。清理旧的暂存目录时跳过正在使用的。

### 9.7 L11 新增的记录与新的测试接缝

- `drop_target` 的 `target` 新增 `finder`；新增 `paste_target`（`target`：`finder`、`not_finder`、`editing`、`denied`、`no_folder`、`error`、`test_dir`）；新增 `cancelled`。`failed` 的 `reason` 新增 `folder_gone`、`not_placed`、`no_room`。
- L13 `ROAMKEY_TEST_TRANSFER_WINDOW`：用这个程序代替小窗进程，收发 9.3 的消息。
- L14 `ROAMKEY_TEST_PASTE_DIR`：把这个目录当作访达答复的文件夹。
- `scripts/dev-instance.sh` 原样传 L13、L14。

### 9.8 新的文字（`notify.ftl`；带 `count` 的沿用现有三种写法）

| 键 | 中文 |
| --- | --- |
| `notify-window-waiting` | 正在等待另一台电脑发送… |
| `notify-window-received` | 已收到 { $done } |
| `notify-window-received-of` | 已收到 { $done }，共 { $total } |
| `notify-window-placing` | 正在放入“{ $folder }”… |
| `notify-window-done-folder`（`count`、`what`、`folder`） | “{ $what }”已放到“{ $folder }” |
| `notify-window-done-app`（`count`、`what`） | “{ $what }”已放入应用 |
| `notify-window-pasted`（`count`、`what`） | “{ $what }”已收到并粘贴 |
| `notify-window-cancelled`（`count`、`what`） | 已取消接收“{ $what }” |
| `notify-window-cancel`、`-reveal`、`-close` | 取消、在访达中显示、关闭 |
| `notify-failed-folder-gone` | 原来的文件夹不在了，没有放进去。文件已保存到接收文件夹 |
| `notify-failed-not-placed` | 没能放进原来的文件夹。文件已保存到接收文件夹 |
| `notify-failed-no-room` | 那个文件夹所在的磁盘空间不足，没能放进去。文件已保存到接收文件夹 |
| `macos-usage-apple-events`（`shell.ftl`） | 漫键要向访达询问当前打开的是哪个文件夹，才能把粘贴的文件放进去；还要知道你正在使用哪个应用。 |

标题沿用 `notify-receiving` 一组。删除 `notify-discarded-` 开头的三个键。
