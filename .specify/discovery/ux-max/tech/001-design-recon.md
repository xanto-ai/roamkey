# 001 开箱即用：技术方案调研

> 调研报告原文，2026-12-21 由只读子代理（Opus（Plan））读代码后给出，未改动任何文件。
> 这是技术调研资料，不是需求，也不是已采纳的方案。主 Agent 只抽查了其中一部分；被采纳的决定以各 feature 的 `research.md` 和 `plan.md` 为准。
> 文中的行号是调研当时（提交 `122b5ad`）的位置，会随代码变化。

## 结论

1. **FR-012 不需要配置版本号。** 现有落盘规则是"开关为真才写出这个键，缺了就当关"（`roamkey/src/config.rs:369-370, 407-415`）。所以已有连接的配置里，这些键要么缺省、要么明写为真，读回来的值都不会变。只需把"新建连接"时的默认值改为开，并显式写成真。入站授权条目同样适用，但不能改 `IncomingPeerConfig::default()`，因为旧格式的反序列化要靠它（`roamkey-ipc/src/lib.rs:479-489, 524-527`）。
2. **文件共享拆成两个带方向的新字段** `file_send`/`file_receive`。键缺省时继承同一条目的 `clipboard_send`/`clipboard_receive`，此后一律显式写出。这样升级后文件开关与原来完全一致。
3. **S16 的"吃粘贴键"推断只部分成立**，范围比原文小，见事实第 5 条。
4. **FR-011 基本已有。** 用户打开过的连接会记下 `active`，下次启动自动重建。真正缺的是开机自启（FR-010）。

## 第一部分：现状事实

1. **配置文件结构**
   - TOML 顶层是 `ConfigToml`（`config.rs:65-93`），每台电脑是 `TomlClient`（`config.rs:95-131`），字段全是 `Option`。
   - 默认值在 `From<TomlClient>` 里补（`config.rs:359-389`），剪贴板缺省为关（`config.rs:369-370`）。
   - 写回只写非默认值（`config.rs:392-452`）。全新安装时写入空的 `ConfigToml::default()`（`config.rs:491-495`）。
   - 每次改动都会调用 `save_config` 整文件覆盖：`service.rs:781-807` 调用 `config.rs:747-788`。
   - 配置有文件监视，外部修改会触发 `handle_config_change`（`config.rs:544-558`）。
   - 没有配置版本号。
2. **IPC 结构与"改开关 → 生效 → 落盘"路径**
   - `ClientConfig` 在 `roamkey-ipc/src/lib.rs:346-407`，剪贴板默认关在 `lib.rs:419-420`。
   - `IncomingPeerConfig` 在 `lib.rs:441-477`，默认关在 `lib.rs:487-488`，自定义反序列化在 `lib.rs:493-544`。
   - 完整路径：界面 `roamkey-gtk/src/window.rs:318-338`（发送请求）→ 请求枚举 `SetClientClipboardSend/Receive`（`lib.rs:764-767`）→ `service.rs:534-545` → `client.rs:370-390` → `save_config`。
   - 入站条目：`window.rs:154-177` → `service.rs:608-614, 745-779`。这一步只推送给 emulation，不立即落盘，下一次 `save_config` 才写入。
3. **剪贴板开关的消费点**
   - 文字剪贴板：出站目标 `client.rs:679-685`，反向目标 `emulation.rs:39-55`，入站接收 `emulation.rs:1011-1019`，反向接收 `service.rs:1103`。
   - 文件 offer 与拉取：`service.rs:1062, 1121, 1145`，`file_transfer/mod.rs:745, 765`。
   - 文件拖拽：`service.rs:976, 1314, 1340, 1384`，`connect.rs:398-405`，`emulation.rs:943`。
   - 入站连接的权限存在 `authorized_fingerprints`，新授权条目用的是默认值，也就是全关（`service.rs:1690-1703`）。
4. **对端能力位**
   - 能力位只在 macOS 上声明（`roamkey-proto/src/lib.rs:76-84`），随 Hello 交换。
   - 出站连接把能力存在 `capture.rs:639`（写入点 `capture.rs:1450-1455`），入站连接存在 `emulation.rs:592, 1098`。
   - `connect.rs:1125-1136` 能拿到能力位，但只存了 commit。`ClientState`（`lib.rs:547-597`）没有能力字段，所以**前端目前无从知道对方支不支持文件传输**。
   - 拖向不支持的电脑时，只在 `capture.rs:1575-1581` 写一条日志。
5. **吃粘贴键链路（判断：部分成立）**
   - `offer_remote` 无条件进入"待粘贴"状态（`file_transfer/mod.rs:306-318`）。
   - 本机键盘按的粘贴键只有 macOS 的事件监听会拦（`input-capture/src/macos.rs:1181, 1387-1412`），Windows/Linux 的采集后端从不检查这个状态。
   - 对方转发过来的按键会经过 `emulation.rs:466-482`，由 `paste_filter.rs:62-75` 判断，**只拦"Meta+V 且没有其他修饰键"**。
   - 由此在 Windows/Linux 上会出现三种情况：
     - Mac 控制且未开 Command→Ctrl：⌘V 到对面变成 Win/Super+V。这一次按键被吞掉，文件被完整下载到临时目录（`mod.rs:510`），随后只写日志（`service.rs:1213-1217`），然后解除待粘贴。
     - 开了 Command→Ctrl：Ctrl+V 照常放行，但粘出来的是旧剪贴板内容，没有任何提示。
     - 本机直接操作：不受影响。
6. **自动连接、隐藏启动、开机自启**
   - `activate_on_startup` 缺省为假（`config.rs:361`），但 `save_config` 会把当前打开状态写回（`service.rs:790`, `config.rs:405`）。启动时在 `service.rs:382-393` 重新打开这些连接。
   - 隐藏启动：只有 macOS 认环境变量 `ROAMKEY_HIDDEN`（`roamkey-gtk/src/lib.rs:645-655`）；非 macOS 无条件弹出主窗口（`lib.rs:642-643`）。
   - 菜单栏/托盘：Linux 托盘 `lib.rs:481`，Windows 托盘 `lib.rs:498`（建立失败时返回空），macOS 状态栏 `lib.rs:527`。`build-aux/macos-lsui-element.plist:1-2` 设置了 `LSUIElement`。
   - 命令行参数会原样传给 daemon（`main.rs:176-182`），而 clap 不认识的参数会报错（`config.rs:140-166`）。
   - 没有任何开机自启代码。README 第 120 行让用户手动放进 `shell:startup`。
7. **防火墙**
   - `roamkey/src/firewall.rs` 只供命令行 `roamkey firewall` 调用（`main.rs:110-113`），Windows 分支执行 `netsh` 只放行 **UDP**（`firewall.rs:208-241`），需要管理员命令行。
   - 但文件传输还需要同一端口的 TCP（`README.md:343`）。
8. **macOS 首次授权**
   - 检查的只有 `AXIsProcessTrusted`（`macos_privacy.rs:68-72`），没有输入监控的预检查。
   - 第一次只弹辅助功能提示；授权并重启之后，才去登记输入监控和 Post Event（`macos_privacy.rs:322-364`）。
   - 每秒轮询授权状态（`macos_privacy.rs:96-115`）；授权后弹出"需要重启"对话框（`roamkey-gtk/src/lib.rs:542-549`, `window.rs:943-956`），横幅文案在 `window.rs:902-918`。
   - 直达系统设置只有辅助功能一项（`macos_privacy.rs:117-119`）。自动重启的现成函数 `relaunch_bundle` 在 `macos_privacy.rs:127-145`，依赖 .app 包结构。
9. **系统通知**：只有 `file_transfer/mod.rs:486-505` 这一处，macOS 用 osascript，其他平台只写日志。Windows 托盘已经用到 `Shell_NotifyIconW`（`windows_tray.rs:423`），但没有做气泡通知。
10. **相关测试**：`config.rs:790-946`（`defaults_stay_implicit_in_toml` 在 872 行，旧配置在 887 行），`roamkey-ipc/src/lib.rs:950-1015`（断言默认关），`emulation.rs:1998`，`file_transfer/mod.rs:910, 1108`。

## 第二部分：方案建议

- **FR-001/002（新连接默认开）**
  - 出站：在 `Service::add_client`（`service.rs:1719`）或 `ClientConfig::default` 里把剪贴板和文件四个开关设为开。注意要同步修改 `lib.rs:1011` 那条断言默认关的测试。
  - 入站：`add_authorized_key`（`service.rs:1694`）改用新的构造函数 `IncomingPeerConfig::new_authorized(desc)`，四项全开。
- **FR-012（升级不改写）**
  - 剪贴板：保留"键缺省即关"的规则不动。
  - 文件：`TomlClient` 新增 `file_send`/`file_receive`，在 `IncomingPeerConfig` 的反序列化中间结构里新增 `Option<bool>`，缺省时继承同条目的 clipboard 值；写回时总是显式写出。
  - 入站与出站用同一套规则。
  - 不引入版本号的理由：现有约定已经能区分"新"和"旧"，零迁移、不会二次改写。
  - 风险：手写的配置里漏写开关会被当作关，需要写进 `README`。
- **FR-003（隐私名单）**：名单在本机采集侧生效，与开关无关，不用改。
- **FR-004（剪贴板与文件分开关）**：把第 3 条列出的文件相关判断全部改成 `file_*`。另外有三处要按内容类型分流：
  - `client.rs:679` 的出站目标和 `emulation.rs:50` 的反向目标改成"按内容类型挑选目标"；
  - `emulation.rs:1014` 和 `service.rs:1103` 的接收判断改成按内容类型（文字看 clipboard，文件看 file）。
- **FR-005（明确告知不支持）**
  - 让对方的能力位能被界面看到：
    - 出站：`ClientState` 新增 `peer_capabilities: Option<u32>`（`#[serde(default)]`），在 `connect.rs:1136` 写入；
    - 入站：给 `EmulationEvent::PeerHello` 加上能力位，再新增一个 `FrontendEvent`。
  - 本机不支持时用编译期判断（`cfg!`）直接显示静态说明。
  - 界面提示放在每台电脑那一行的文件开关的副标题上（002 会把它原样搬进"详情"）。
  - 拖放失败时：`capture.rs:1580` 改为发事件，由 service 调用通知。把 `notify` 提到新文件 `roamkey/src/notify.rs` 并改为 `pub(crate)`。
  - **吃粘贴键的最小修法**：在 `offer_remote` 里，非 macOS 只登记 relayed（保住经由本机中转的粘贴），不进入待粘贴状态，并告诉界面"收到文件但本机暂不支持"。
- **FR-006（Windows 防火墙，无法实测）**
  - 在 Windows 上、`main.rs:138` 启动 daemon **之前**做：
    1. 用 `netsh advfirewall firewall show rule name=RoamKey verbose`（不需要管理员）检查规则在不在、程序路径对不对；
    2. 缺了就用 `ShellExecuteExW` 以 `runas` 方式运行 `roamkey.exe firewall`，并等它结束。这是唯一一次 UAC 提示。
  - `firewall.rs` 改成按程序路径放行，同时覆盖 TCP 和 UDP。
  - 新增配置键 `firewall_prompted`，用户拒绝过就不再弹。
  - `roamkey/Cargo.toml` 的 `windows` 依赖要加上 `Win32_UI_Shell` 和 `Win32_System_Threading` 两个 feature。
  - 先放行再绑定端口，目的是避开 Windows Defender 自己的"允许访问"框（推断，需实测）。
- **FR-007/008/009（macOS 权限引导）**
  - 新建独立窗口 `permissions_window`，不放进主页，这样 002 改版不受影响。
  - 逐项显示辅助功能（`AXIsProcessTrusted`）和输入监控（新增 extern `CGPreflightListenEventAccess`）的状态。
  - 直达链接新增 `Privacy_ListenEvent`。
  - 每秒刷新；辅助功能一旦授予，就在同一进程里调用 `ensure_listed_in_input_monitoring`。
  - 两项都授予后调用 `relaunch_bundle`，取代 `window.rs:943` 的手动对话框。
  - 状态不做持久化，每次启动重新检查，自然就是"从未完成的那一项继续"。
- **FR-010/011（开机自启，后台启动）**
  - 建议手写，新文件 `roamkey/src/autostart.rs`：
    - macOS：在 `~/Library/LaunchAgents` 写 LaunchAgent plist，带上环境变量 `ROAMKEY_HIDDEN=1`；
    - Windows：写注册表 `HKCU\...\Run`，命令带 `--hidden`；
    - Linux：写 `~/.config/autostart/*.desktop`，参照 `desktop_install.rs`。
  - `--hidden` 要做成 clap 的全局参数，再经 `roamkey_gtk::run` 传给界面。Windows 托盘建立失败时仍要弹出窗口。
  - 新增配置键 `launch_at_login`：缺省视为开，并做一次登记。daemon 每次启动按当前程序路径重新核对一遍，便携 zip 挪了位置也能修正。
  - 新增请求 `SetLaunchAtLogin` 和事件 `LaunchAtLogin`。
  - **开发版必须跳过**：程序路径含 `/target/`、或 macOS 上不在 .app 包里时不登记，否则会把开发版注册成开机启动。
  - 许可证：`auto-launch` crate 是 MIT，`deny.toml` 允许，但手写量不大，又能自己掌握参数和环境变量，所以不建议引入。
- **FR-013（每项默认开启的能力都有开关）**：每行加文件开关（出站行与入站行各两个，与现有剪贴板开关对称）；`window.ui` 的 General 组（第 103 行）加"开机自动启动"。

## 第三部分：交付信息

**文件清单**

- 修改 `roamkey/src/config.rs`：新增 `file_*`、`launch_at_login`、`firewall_prompted` 和 `--hidden` 参数，补测试。
- 修改 `roamkey-ipc/src/lib.rs`：`file_*` 字段、`peer_capabilities`、新的请求和事件、新构造函数、测试。
- 修改 `roamkey/src/client.rs`：文件开关的读写与按内容类型挑选目标。
- 修改 `roamkey/src/service.rs`：新连接默认值、各处判断分流、能力位和通知事件。
- 修改 `roamkey/src/emulation.rs`：入站接收与反向目标按内容类型判断，`PeerHello` 带能力位。
- 修改 `roamkey/src/connect.rs`：保存能力位，`may_*` 改看文件开关。
- 修改 `roamkey/src/capture.rs`：拖放失败时发事件。
- 修改 `roamkey/src/file_transfer/mod.rs`：非 macOS 不进入待粘贴状态，`file_send` 判断。
- 新增 `roamkey/src/notify.rs`：系统通知。
- 新增 `roamkey/src/autostart.rs`：三个系统的开机自启。
- 修改 `roamkey/src/firewall.rs`：按程序放行 TCP 和 UDP。
- 修改 `roamkey/src/main.rs`：Windows 先放行再启动 daemon，传递 `--hidden`。
- 修改 `roamkey/Cargo.toml`：`windows` 依赖加 feature。
- 修改 `roamkey-gtk/src/lib.rs`：隐藏启动、接入引导页。
- 修改 `roamkey-gtk/src/window.rs`：自启开关、能力提示。
- 修改 `roamkey-gtk/resources/window.ui`：自启开关。
- 修改 `roamkey-gtk/resources/client_row.ui`、`key_row.ui` 及对应的 `client_row.rs`、`key_row.rs`、`key_object.rs`、`client_object.rs`：文件开关。
- 修改 `roamkey-gtk/src/macos_privacy.rs`：输入监控预检查、直达链接。
- 新增 `roamkey-gtk/src/permissions_window.rs` 和 `roamkey-gtk/resources/permissions_window.ui`：引导页（同时修改 `resources.gresource.xml`）。
- 修改 `README.md`、`DOC.md`。

**测试**

- 单元测试：
  - 旧 TOML（没有 clipboard/file 键、只有 `clipboard_send=true`）读回来的值不变；
  - 旧的入站格式（纯字符串、旧的完整结构）读回来文件开关等于剪贴板开关；
  - 新连接和新授权条目四项全开，并且能原样读写；
  - 按内容类型挑选目标；
  - `PasteFilter` 在未进入待粘贴状态时一律放行；
  - 开机自启的路径/命令拼装与开发版跳过判断（纯函数）。
- 集成测试：沿用 `file_transfer/mod.rs:910` 那套本地 TLS 节点，验证 `file_send=false` 时拒绝、`clipboard_send=false` 但 `file_send=true` 时仍能取文件。
- 这台 Mac 上无法实测：
  - FR-006 和所有 Windows 场景（需要用户提供 Windows）；
  - 开机自启（要重启并登录）；
  - macOS 首次授权全流程（要重置 TCC，会影响正在运行的旧版应用，按约定放到 3:00 做）；
  - 三台 Mac 之间的默认开启实测（要停掉旧版应用）。

**工作包**（文件互不重叠）

| 包 | 内容 | 难度 | 依赖 |
| --- | --- | --- | --- |
| A | config + ipc + client：数据模型与迁移 | 一般 | 先做 |
| B | service、emulation、connect、capture、file_transfer、notify：判断分流与粘贴键修复 | 难 | 依赖 A |
| C | GTK 行开关与能力提示 | 一般 | 依赖 A |
| D | autostart、main、`--hidden`、自启开关 | 一般 | 依赖 A 的配置键。D 要动 `window.ui`/`window.rs`/`roamkey-gtk/src/lib.rs`，与 C、F 撞文件，需排在它们之后 |
| E | Windows 防火墙 | 一般，无法实测 | 依赖 A。E 也要改 `main.rs`，与 D 重叠，需排在 D 之后或交给同一个人 |
| F | macOS 引导页 | 难 | 独立 |

## 风险与未确认事项

- 规格说"复制文字或图片"，但 README 第 585 行写的是不支持图片，与 spec 中"现有同步范围不变"的假设矛盾，需要主 Agent 和用户确认。
- 开机自启对老用户是否也默认打开（FR-012 只管共享设置），这是待定的决定。
- 未确认的系统行为：
  - `CGPreflightListenEventAccess` 在运行中的进程里是否会返回过时的值；
  - 授予输入监控后，系统会不会自己弹出"退出并重新打开"；
  - Windows Defender 的提示框能否被预先写好的规则抑制；
  - LaunchAgent 直接启动包内可执行文件时，TCC 的身份能否保持。
- FR-011 依赖"已打开的连接会自动重新拨号"，这是推断，未逐行核对拨号逻辑。

### Critical Files for Implementation
- /Volumes/Data/workspace/tool/mousehop/roamkey/src/config.rs
- /Volumes/Data/workspace/tool/mousehop/roamkey-ipc/src/lib.rs
- /Volumes/Data/workspace/tool/mousehop/roamkey/src/service.rs
- /Volumes/Data/workspace/tool/mousehop/roamkey/src/emulation.rs
- /Volumes/Data/workspace/tool/mousehop/roamkey-gtk/src/macos_privacy.rs
