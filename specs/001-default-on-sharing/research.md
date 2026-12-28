# 技术研究：开箱即用——共享能力默认全开

- 需求：`specs/001-default-on-sharing/spec.md`（已确认，2026-12-21）
- 日期：2026-12-21
- 依据：`.specify/discovery/ux-max/tech/001-design-recon.md`（只读调研报告原文，含 `路径:行号`）、`.specify/discovery/ux-max/tech/gtk-frontend-map.md`、`.specify/discovery/ux-max/tech/i18n-approach.md`。主 Agent 另行核对了：落盘规则（`roamkey/src/config.rs:400-416`）、配置目录的确定方式（`config.rs:52-59`）、`README.md` 的 Limitations 一节、现有的请求与事件枚举名称。
- 下面的"决定"是工程选择；标有"托管推导"的涉及用户可感知的行为，已写入 spec 的"托管推导与待定事项"。

## R01 怎样区分"已有连接"和"新连接"（FR-012）

- 决定：不引入配置版本号，也不做数据迁移。
- 理由：现有落盘规则是"开关为真才写出这个键，缺了就当关"。已有连接的键要么缺省、要么明写为真，升级后读回来的值不变。只要让**新建**连接把四个开关显式写成真即可。
- 放弃的做法：加 `config_version` 并一次性把旧默认值写实。多一次写盘、多一个状态，且现有规则已经足够。
- 代价：手写配置时漏写开关会被当作关，需要写进 `README.md`。

## R02 剪贴板共享与文件共享分开（FR-004）

- 决定：每条连接新增 `file_send`、`file_receive` 两个带方向的开关，出站连接与入站授权条目各一对。
- 读取规则：键缺省时继承同一条目的 `clipboard_send` / `clipboard_receive`。这样升级后文件传输的开关状态与原来完全一致（原先文件传输跟随剪贴板开关）。
- 写回规则：此后每次保存都显式写出这两个键（真和假都写），不再依赖继承。
- 影响面：所有"文件 offer、文件拉取、文件拖拽"的权限判断从 `clipboard_*` 改为 `file_*`；发送与接收剪贴板帧的地方按内容类型分流（文字看 `clipboard_*`，文件看 `file_*`）。

## R03 新连接的默认值放在哪里（FR-001、FR-002）

- 决定：新增构造函数 `ClientConfig::new_connection()` 与 `IncomingPeerConfig::new_authorized(description)`，四个开关全开；新建连接和新授权入站条目都改用它们。
- `Default` 实现保持"全关"不动，因为旧格式的反序列化依赖它。
- 对已经授权过的电脑再授权一次：只更新名称，其余设置（含四个共享开关）保持原值（2026-12-21 实施时定）。原先的代码会把这一条整个重置为默认值，这与"已有授权的设置不被改写"（FR-012）相抵触。

## R04 界面怎样知道对方支不支持文件传输（FR-005）

- 决定：后台把结论直接算成布尔值交给界面，界面不接触能力位。
  - 出站连接：`ClientState` 新增 `file_transfer_supported: Option<bool>`（未连接或未知为空）。
  - 入站连接：新增事件，按指纹告知是否支持。
  - 本机是否支持：后台按自己的能力位算出，随同步事件发给界面。`specs/005-windows-file-transfer` 交付时只需打开能力位，界面不用改。

## R05 不支持时的提示，以及被吃掉的粘贴键（FR-005、User Story 2 场景 3）

- 决定一：每台电脑那一行的文件开关下，显示"这台电脑暂不支持文件传输"；本机不支持时显示"本机暂不支持文件传输"。
- 决定二：把文件拖向不支持的电脑时，原先只写一条日志，改为发出系统通知并告知界面。
- 决定三：修掉调研确认的一个现状问题。不支持文件粘贴的系统（现在是所有非 macOS）收到"对方复制了文件"时，不再进入"待粘贴"状态，只登记来源（保住经本机中转给别的 Mac 的粘贴），并告知界面"收到了文件但本机暂不支持"。
  - 调研结论（事实链见报告第 5 条）：原推断只部分成立。实际受影响的是"Mac 做主控、对方是 Windows/Linux、没有开 Command→Ctrl"这一种情形：这次 ⌘V 被吞掉，文件被下载到临时目录后丢弃。本机键盘直接按粘贴不受影响。这条结论来自读代码，没有在 Windows 上实测。
- 通知的实现：把现有的 `notify` 提成独立模块 `roamkey/src/notify.rs`。macOS 用现有的 osascript 做法；其他系统暂时只写日志，Windows 的系统通知由 005 补上。

## R06 Windows 首次打开自动放行防火墙（FR-006）

- 决定：界面进程在启动后台之前检查防火墙规则；缺失时以管理员身份运行一次 `roamkey firewall`，这是唯一一次系统提示。
  - 检查：`netsh advfirewall firewall show rule name=RoamKey verbose`，不需要管理员。规则存在且程序路径等于当前程序才算已放行。
  - 提权：通过 PowerShell 的 `Start-Process -Verb RunAs -Wait` 运行，不新增系统接口调用。
  - 规则内容：按程序路径放行，同时覆盖 UDP 和 TCP。现有规则只放行 UDP，而文件传输要用同端口的 TCP。
  - 用户拒绝后不再反复弹：配置里记 `firewall_prompted`。命令行 `roamkey firewall` 保留，作为手动补救。
- 为什么只用标准库调用外部命令：本机没有 Windows，做这个决定时主程序包还无法在这台 Mac 上做 Windows 编译检查（后来可以了，见 R13；这个决定仍然成立，因为运行仍然验证不了）。把逻辑写成各系统都能编译和单元测试的纯函数（拼命令、解析 `netsh` 输出），只留一小段 Windows 专属的调用，能把"写出来却编不过"的风险压到最低。
- 没有实测的假设：先写好规则再绑定端口，可以避免 Windows 自己再弹一次"允许访问"。需要在 Windows 上确认。

## R07 macOS 权限引导页（FR-007、FR-008、FR-009）

- 决定：新建独立窗口，不放进主窗口，这样 002 重做主窗口时不受影响。
  - 逐项显示：辅助功能（`AXIsProcessTrusted`）、输入监控（`CGPreflightListenEventAccess`）。
  - 每项一个按钮，直达系统设置里对应的面板。
  - 每秒刷新状态；辅助功能一旦授予，就在同一进程里登记输入监控。
  - 两项都授予后调用现有的 `relaunch_bundle` 自行重启，取代现在"请手动重启"的对话框。
  - 不保存进度，每次启动重新检查，自然就是"从未完成的那一项继续"。
- 可测试性：窗口的显示内容由"各项状态"这个输入决定，与真实的系统调用分开，便于用假状态渲染截图。
- 没有实测的假设：`CGPreflightListenEventAccess` 在运行中的进程里是否会返回过时的值；授予输入监控后系统是否会自己弹"退出并重新打开"。

## R08 开机自动启动（FR-010，托管推导 Q11）

- 决定：手写，不引入第三方库（`auto-launch` 的许可证可用，但手写量小，且能自己掌握启动参数）。新模块 `roamkey/src/autostart.rs`。
  - macOS：在 `~/Library/LaunchAgents/` 写一个 LaunchAgent，内容是用 `/usr/bin/open -g -a <应用包> --args --hidden` 启动。经由 `open` 启动，系统认到的应用身份与用户手动打开时一致，已有的系统授权照常有效。
  - Windows：在注册表 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 下写一项，命令带 `--hidden`，通过 `reg.exe` 完成。
  - Linux：写 `~/.config/autostart/com.roamkey.RoamKey.desktop`。
- 配置键 `launch_at_login`：缺省视为开。后台每次启动时按当前程序路径核对登记是否正确，不对就改。
- 开发版不登记：程序路径在 `target/` 目录下，或 macOS 上不在应用包里时跳过，避免把开发版注册成开机启动。
- 对老用户：同样默认开启（spec 的"托管推导与待定事项"已写明）。

## R09 启动但不弹出主窗口

- 决定：新增全局参数 `--hidden`，三个系统通用，界面进程读到后不显示主窗口，只留菜单栏或托盘图标。macOS 现有的环境变量 `ROAMKEY_HIDDEN` 继续有效。
- 例外：Windows 上托盘图标创建失败时仍然显示主窗口，否则用户找不到应用。
- 注意：界面进程会把命令行参数原样传给后台进程，后台的参数解析也要认识 `--hidden`。

## R10 启动后自动恢复连接（FR-011）

- 结论：现有行为已经满足。连接的启用状态会写入配置（`activate_on_startup`），启动时重新启用。
- 对应的开关（FR-013）：每台电脑那一行的启用开关。关掉的连接不会在启动时恢复。
- 本 feature 不改这部分代码，只做验证。未逐行核对的一点：启用之后的重新拨号逻辑（调研报告标为推断）。

## R11 从上一版 Mousehop 升级（User Story 5，托管推导）

- 事实：改名时配置目录、证书文件名、协议标识都换了。漫键读的是 `…/roamkey/`，上一版写的是 `…/mousehop/`。
- 决定：启动时，如果漫键还没有自己的配置而上一版的配置目录存在，就把 `config.toml` 和证书复制过来（证书文件改名为 `roamkey.pem`）。只复制，不删除、不修改原目录。
  - "还没有自己的配置"的判断：漫键的配置目录里没有 `roamkey.pem`，并且 `config.toml` 不存在或是空的。已有证书、或已有非空配置的，一律不导入、不覆盖。
  - 为什么不用"配置目录不存在"来判断（2026-12-21 审查第 1 轮实现后修订）：配置目录会被任何一次命令行调用提前建出来，里面只有一个空的 `config.toml`（这台开发用的 Mac 上就出现了）；那样导入就永远不会发生，用户原有的连接带不过来。
  - 导入中途失败：撤掉本次已复制的文件，回到"还没有自己的配置"的状态，照常启动；下次启动会再试。
  - 用户用 `--config` 指定了自己的配置文件时不导入。
- 之后的升级规则见 R01、R02。
- 不解决的问题：漫键与 Mousehop 的协议标识不同，互相不能连接，几台电脑需要一起更换。

## R12 界面文字的写法

- 决定：本 feature 沿用现有写法（.ui 里的 `translatable` 文字和 Rust 里的英文字符串）。
- 理由：新增的文字只有二十条左右；统一的可翻译写法在 `specs/002-host-home-discovery` 重做界面时引入，`specs/004-i18n-18-languages` 再把遗留文字一并迁过去。选型见 `.specify/discovery/ux-max/tech/i18n-approach.md`。

## R13 验证手段

- 界面：新增开发用的离屏渲染小工具 `roamkey-gtk/examples/ui_snapshot.rs`，不显示窗口就把指定界面连同假数据渲染成 PNG。依赖里相应的接口都存在（调研第 9 条），但没有实际跑过，所以放在最前面做。
- 本机多实例：给每个实例一个独立的 `HOME`（界面与后台的通信套接字路径写死在 `HOME` 下）和一个不是 4252 的端口，键鼠后端用 dummy。这样不会碰到用户正在使用的 Mousehop。脚本 `scripts/dev-instance.sh`。
- Windows：这台 Mac 已装 `x86_64-pc-windows-msvc` 目标，`roamkey-input-event`、`roamkey-proto`、`roamkey-ipc`、`roamkey-input-capture`、`roamkey-input-emulation` 五个包的 Windows 编译检查已实际通过（2026-12-21）。主程序包和界面包当时做不了。2026-12-21 稍后装了 mingw-w64 并加了 `x86_64-pc-windows-gnu` 目标，主程序包（不含界面）可以用 `cargo check -p roamkey --no-default-features --target x86_64-pc-windows-gnu` 检查了；界面包仍然做不了。
- 这台 Mac 上无法实测的：所有需要 Windows 的场景；真实的"重启并登录"；macOS 从未授权状态走完整个授权流程（要重置系统授权，会影响正在运行的旧版应用）；两台真实电脑之间的粘贴与拖拽（要停掉旧版应用，夜里 3:00 之后做）。

## 未确认事项汇总

| 编号 | 事项 | 影响 | 怎样关闭 |
| --- | --- | --- | --- |
| U1 | Windows 上先写规则能否避免系统再弹"允许访问" | FR-006 的"至多一次提示" | Windows 实机 |
| U2 | Windows 上被吞粘贴键的现象 | User Story 2 场景 3 | Windows 实机 |
| U3 | `CGPreflightListenEventAccess` 的返回值是否实时 | FR-007 的状态自动更新 | 一台未授权的 Mac |
| U4 | 授予输入监控后系统是否自己提示重启 | FR-008 | 同上 |
| U5 | LaunchAgent 经 `open` 启动后的实际表现 | FR-010 | 真实的重新登录 |
| U6 | 启用后的自动重新拨号 | FR-011 | 两台电脑实测 |

## R14 · Windows 托盘依赖（B01，2026-12-26）

- `scripts/packaging/windows_layout.py` 收集导入表引用的 DLL。现有打包目录的 `files.nsh` 未带 SVG 加载器或其缓存。依赖根目录中有独立的 `pixbufloader_svg.dll`，随包的 GdkPixbuf 2.44.8 则直接包含 PNG 读取代码。参考 [GdkPixbuf 模块安装说明](https://docs.gtk.org/gdk-pixbuf/struct.PixbufModule.html)。
- 旧版渲染失败返回空句柄，添加时跳过 [NIF_ICON](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ns-shellapi-notifyicondataw)，仍发送回调和提示。将原形状的透明度嵌入程序，避免依赖运行时 SVG 插件和安装路径。保留 R09 的失败保护。
