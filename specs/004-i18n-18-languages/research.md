# 技术研究：界面支持 18 种语言

- 需求：`specs/004-i18n-18-languages/spec.md`（已确认，2026-12-21）
- 日期：2026-12-21
- 前提：交付顺序是 001 → 002 → 003 → 005 → 004，本 feature 排在最后。起草时（2026-12-21）的状态：001、002 的主体已提交；002 的"允许 / 忽略"修订还在工作区里**没有提交**（它新增的界面文字见 `roamkey-gtk/resources/i18n/en.ftl`、`zh-CN.ftl` 的未提交改动，以及 `specs/002-host-home-discovery/contracts/interfaces.md` 第 7 节）；003 只完成了第 1 轮（`tasks.md` 已勾 18 条、未勾 72 条），它的文档已跟进 002 的修订（提交 `575e877`）；005 只有设计文档（提交 `e2abb97`），代码一行未动。下文行号一律按 2026-12-21 的工作区（提交 `e2abb97` 加未提交改动）写成"约 N 行"，开工前由 T002 对照 005 交付后的代码复查。
- 依据的标注：
  - **[代码]**：读过代码核实的，写明文件与大致行号。
  - **[文档]**：查过依赖源码、官方文档或本仓库其他 feature 的文档核实的，写明出处。
  - **[未核实]**：凭经验得出、没有找到权威说法，或必须在真机上看才能确认的。汇总在文末"未核实事项"。
  - **[推测]**：设计上的判断，没有直接证据。
- 标有"托管推导"的会改变用户能感知的行为，汇总在文末，并已追加到 spec 末尾的"设计阶段补充"（D1–D12）。
- 本文没有联网查资料：外部库的行为按锁文件里的版本与以往经验写，凡是没在本仓库里核实过的都标了 [未核实]。

## R01 现有的翻译机制

**问题**：spec 写"现状是界面只有英文，没有任何翻译机制"（US1 的 Why this priority）。实际情况如何？

**查到的事实**（全部 [代码]）：

| 部分 | 位置 | 现状 |
| --- | --- | --- |
| 翻译引擎 | `roamkey-gtk/src/i18n.rs`（565 行） | 用 Fluent（`fluent-bundle`）。002 第 1 轮加入 |
| 语言文件 | `roamkey-gtk/resources/i18n/en.ftl`（81 行）、`zh-CN.ftl`（78 行） | 各 54 条消息（`grep -cE '^[a-z]'`），键集合完全一致；按"首屏 / 主控端画面 / 被控端画面 / 选择与加入 / 设置 / 第 2 轮新增"分节 |
| 打进程序的方式 | `i18n.rs` 约 24–25 行 | `include_str!` 编进二进制，不进 gresource、不随包另放文件 |
| 支持的语言 | `i18n.rs` 约 28–48 行 | 枚举 `Language { En, ZhCn }`，`tag()` 为 `"en"`、`"zh-CN"` |
| 系统语言怎么取 | `i18n.rs` 约 78–88 行 | `sys_locale::get_locales().next()`，**只看系统语言列表的第一项**，结果用 `OnceLock` 缓存一次 |
| 系统语言 → 语言文件 | `i18n.rs` 约 56–75 行 `pick_language` | 去掉 POSIX 的 `.UTF-8`、`@…` 后缀，`_` 换成 `-`，按 BCP 47 解析；只有 `zh` 且不是繁体时选中文；**繁体中文（`Hant`，或无书写系统时地区为 TW/HK/MO）选英文**（约 71–72 行）；其余一律英文 |
| 手动指定 | `i18n.rs` 约 90–107 行 | 只有 `set_language_for_tests(tag)`，给测试和截图工具用；没有面向用户的语言设置 |
| 回退 | `i18n.rs` 约 152–163 行 `translate_in` | 先查当前语言，查不到查英文，英文也没有时**返回键名本身**并记 `warn` 日志 |
| 变量隔离符 | `i18n.rs` 约 113 行 | `bundle.set_use_isolating(false)`：变量两侧不加 U+2068 / U+2069；测试 `no_isolation_marks_in_output`（约 489–509 行）锁定这一点 |
| 线程 | `i18n.rs` 约 128–132 行 | `FluentBundle` 不是 `Sync`，每个线程各建一份，按语言放在 `thread_local` 的 `OnceCell` 数组里（长度写死为 2） |
| `tr!` 宏 | `i18n.rs` 约 171–181 行 | `tr!("key")`、`tr!("key", name = value, n = 3)`，`pub(crate)`，只在 `roamkey-gtk` 内可用 |
| 现有测试 | `i18n.rs` 约 183–565 行 | 两份文件键集合一致；能无错解析；002 contracts 第 7 节的文字逐条比对（`PLAIN` 表约 231–367 行）；每个键都被测试覆盖（约 377–397 行）；英文单复数；中文简体各种写法选中文、其他与繁体选英文 |
| 调用点 | `grep -c 'tr!('` | `main_window.rs` 37 处、`device_tile.rs` 5 处、`lock_recovery_window.rs` 1 处（是方法名里的字样，不是调用，见 R02）；其余文件没有 |
| 依赖 | `roamkey-gtk/Cargo.toml` 约 13、16、21 行 | `fluent-bundle = "0.16"`、`sys-locale = "0.3"`、`unic-langid = "0.9"`；锁文件：`fluent-bundle` 0.16.0、`fluent-syntax` 0.12.0、`fluent-langneg` 0.13.1、`intl_pluralrules` 7.0.2、`intl-memoizer` 0.5.3、`unic-langid` 0.9.6、`sys-locale` 0.3.2 |

**三个系统上的系统语言**：都经 `sys-locale` 取。它在 macOS 上读系统的首选语言列表、在 Windows 上读用户的首选界面语言、在 Linux 上读 `LANGUAGE` / `LC_ALL` / `LC_MESSAGES` / `LANG` 一类环境变量 [未核实：只读了调用处，没有读 `sys-locale` 源码确认每个系统的具体来源与顺序；`.specify/discovery/ux-max/tech/i18n-approach.md` 第 3 节同样标为推断]。各系统返回的写法不同：macOS 常见 `zh-Hans-CN`、`pt-PT`；Windows 常见 `zh-TW`、`pt-BR`（不带书写系统）；Linux 常见 `zh_CN.UTF-8`。现有的 `pick_language` 已能处理这三种写法（测试 `simplified_chinese_spellings_pick_chinese`、`other_languages_pick_english`）。

**与 spec 对不上的地方**（写进文末"spec 与现状的出入"）：

1. spec 说"没有任何翻译机制"，实际已有 Fluent 机制和英文、简体中文两份文件，覆盖 002 的首屏与主窗口（54 条）。
2. 现状把繁体中文映射到英文，spec US1 场景 3 要求繁体中文。
3. 现状只看系统语言列表的第一项。
4. 英文里也缺的键会把键名显示出来（约 161–162 行），与 FR-012"不显示内部代号"冲突；正常情况下英文不会缺键，需要一条测试保证"代码里用到的每个键英文都有"（R10）。

**结论**：沿用 Fluent 与 `include_str!` 的做法，不换方案（gettext 的对比见 `.specify/discovery/ux-max/tech/i18n-approach.md` 第 2 节：gettext 要在三个系统的包里放 locale 目录、要在 GTK 初始化前设环境变量、不能在运行中切换语言，与 FR-008 冲突）。要改的是：语言从 2 种扩到 18 种；匹配规则（R04）；回退（R10）；手动选择与记忆（R05）；引擎从 `roamkey-gtk` 挪出来，让后台也能用（R06）。

## R02 还有哪些用户可见文字没有走翻译机制

**问题**：FR-004 要求"所有用户可见的界面文字"都有 18 种语言。现在有多少文字在翻译机制之外？

**做法**：`.ui` 文件用 `grep` 列出 `label`、`title`、`subtitle`、`tooltip-text`、`placeholder-text`、`description` 属性与 `<item>`；Rust 源码用一个只读的扫描脚本列出非测试代码里像界面文字的字符串字面量（排除日志宏、`expect`、`panic!`、注释），再人工补上脚本漏掉的单个词（`"Allowed"`、`"Disabled"`、`"Wired"` 等）。数量是 2026-12-21 工作区的数，**含少量重复**（同一句英文出现在两个文件里各算一次），开工前 T002 用同样的方法复扫。

### R02.1 `.ui` 文件里的字面量（约 130 处，全部属于本 feature）

| 文件 | 处数 | 内容 | 在哪里出现 |
| --- | --- | --- | --- |
| `roamkey-gtk/resources/window.ui` | 约 54（其中 `4252`、`…`、三处 `—` 不用翻译） | 设置窗口的全部分组标题、开关标题与说明、空列表提示、"关于"一组；其中"Hostname & Port"下的占位是一段 Pango 标记 | 设置窗口（`Window`，`lib.rs` 约 801 行创建，只隐藏不销毁） |
| `client_row.ui` | 约 36（其中两处占位——一个示例 IP 地址与端口号 `4252`——不用翻译） | 每条外连连接展开后的各项；"位置"下拉的 Left/Right/Top/Bottom；跨屏修饰键下拉的 Control、Alt / Option、Shift、Super / Command / Windows；连接地址下拉的 Auto | 设置窗口、主窗口的"详情…" |
| `key_row.ui` | 约 16 | 每条入站授权展开后的各项 | 同上 |
| `permissions_window.ui` | 约 9 | macOS 权限引导的标题、两项权限的名称与用途、按钮 | macOS 首次启动 |
| `clipboard_privacy_window.ui` | 约 7 | 剪贴板隐私名单窗口 | 设置 › 剪贴板隐私 |
| `fingerprint_window.ui` | 约 6 | 手动添加证书指纹 | 设置 › 入站连接 |
| `authorization_window.ui` | 约 5 | "未授权的设备想连接"询问 | 旧的入站授权流程 [未核实：002 的自动加入之后这个窗口是否仍会出现，T002 核对；仍可能出现就要翻译] |
| `lock_recovery_window.ui` | 约 4 | Mac 锁屏恢复提示的初始文字 | 被控的 Mac 锁屏时 |
| `main_window.ui` | 0 | 002 的主窗口不在 `.ui` 里写文字，全部由 Rust 经 `tr!` 设置 | — |

`translatable="yes"` 标记有 104 处，但项目不用 gettext，这些标记目前不起作用（[代码]：没有 `bindtextdomain`，`.specify/discovery/ux-max/tech/i18n-approach.md` 第 1 节也核对过）。

### R02.2 Rust 里直接写的界面文字（约 75 处，全部属于本 feature）

| 文件 | 处数 | 内容 |
| --- | --- | --- |
| `roamkey-gtk/src/permissions_window.rs` | 约 19（约 75–127 行） | 权限引导的标题、说明、页脚随阶段变化的文字；"Allowed""Not allowed"；"RoamKey needs {missing} more permissions"用 `if missing == 1` 手工分单复数 |
| `roamkey-gtk/src/lock_recovery_window.rs`、`lock_recovery_window/imp.rs` | 约 13（约 28–45 行、`imp.rs` 约 67 行） | Mac 锁屏恢复窗口三种状态的标题、说明、安全承诺、状态 |
| `roamkey-gtk/src/window.rs` | 约 13 | 剪贴板隐私名单数量"0 apps / 1 app / {n} apps"（约 865–867 行，手工单复数）；"Disabled / {n} px"（约 1131–1133 行）；辅助功能权限行"Relaunch Required""Input Capture Disabled"与按钮"Relaunch""Grant"（约 1184–1191 行）；锁屏恢复后的提示（约 1300 行）；001 的 X07、X08 两条文件提示（约 1334–1346 行，拼接计算机名） |
| `roamkey-gtk/src/window/imp.rs` | 约 4 | 端口改动提示"Quit RoamKey and open it again."（约 239 行）；"roamkey (version info unavailable)"（约 268 行）；"Disabled / {n} px"（约 332–334 行） |
| `roamkey-gtk/src/client_object.rs` | 约 6 | 001 的 X03、X04（约 52–54 行）；网卡类型"Wired / Wi-Fi / Other"（约 208–210 行）；延迟"{ms} ms"（约 224–226 行） |
| `roamkey-gtk/src/client_row.rs` | 4（约 12、389–395 行） | "No Hostname"、对端版本"Peer version: …"，都包在 Pango 标记里 |
| `roamkey-gtk/src/release_shortcut.rs` | 2（约 93、122 行） | "Click to set""Press a shortcut…" |
| `roamkey-gtk/src/clipboard_privacy_window/imp.rs` | 3（约 106、108、248 行） | "App"、"Pick a running app to suppress."、"Remove from suppression list" |
| `roamkey-gtk/src/lib.rs` | 6 | macOS 应用菜单"_File""Close Window""Quit"（约 575–577 行）；Toast"device connected: {addr}""device entered: {addr} ({pos})""{addr} disconnected"（约 707、714、717 行） |
| 托盘 / 菜单栏 | 6 | `linux_tray.rs` 约 144、153 行，`windows_tray.rs` 约 370、372 行，`macos_status_item.rs` 约 54、56 行：三个系统各两条"Open RoamKey""Quit RoamKey"。提示文字"RoamKey"是品牌名，不翻译 |

### R02.3 后台进程发出的系统通知（属于本 feature，FR-004 明确点名）

通知不是界面进程发的，是**后台进程**（`roamkey daemon`）发的：

| 位置 | 现状 |
| --- | --- |
| `roamkey/src/notify.rs` 约 8–40 行 | macOS 经 `osascript` 发通知中心横幅，标题固定为 "RoamKey"；其他系统只写日志 |
| `roamkey/src/notify.rs` 约 45–50 行 | 001 的 X07（对方不支持文件传输），英文 |
| `roamkey/src/file_transfer/drag.rs` 约 82–88、319 行 | 拖拽失败的 5 条与"应用未确认接收"1 条，**写死的简体中文** |
| `roamkey/src/file_transfer/mod.rs` 约 547–551、564、574 行 | 粘贴的"Receiving …""… ready — press ⌘V to paste""Failed to receive …: {e}"，英文，最后一条把系统错误原文拼进去 |
| `roamkey/src/service.rs` 约 2101、2164 行 | 调用 X07 |

005 交付后，这些文字会被 005 的 `roamkey/src/file_transfer/failure.rs` 与 contracts 第 8 节的约 19 条通知取代（005 contracts 第 8 节标题原文："中文稿；英文稿由执行者按同样意思写，004 统一翻译"）；Windows 上的通知由后台经新的 V11 `FrontendEvent::DesktopNotice(String)` 把**已填好的文字**交给界面进程弹气泡（005 contracts 第 5 节）。所以本 feature 必须让后台进程也能翻译，并且知道用户选的语言（R05、R06）。

### R02.4 macOS 系统权限说明（属于本 feature，US2 场景 4）

- `build-aux/macos-lsui-element.plist` 约 5–8 行：`NSInputMonitoringUsageDescription`、`NSAppleEventsUsageDescription` 两条英文说明，经 `roamkey/Cargo.toml` 约 128 行 `osx_info_plist_exts` 并入 `Info.plist` [代码]。
- "辅助功能"权限的系统弹窗没有应用提供的说明文字（macOS 不提供对应的 plist 键）[未核实：凭经验]，所以要翻译的只有这两条。
- 应用包里现在没有任何 `.lproj` 目录（`grep -rn lproj` 只在调研资料里出现）[代码]。
- 做法见 R11。

### R02.5 不属于本 feature 的

| 类别 | 位置 | 依据 |
| --- | --- | --- |
| 命令行输出 | `roamkey-cli`、`roamkey/src/main.rs`、`firewall.rs` 的 `println!` | FR-015、spec 边界情形最后一条、Assumptions"不在翻译范围内" |
| 日志 | 全工作区的 `log::*!` | 同上。**但现有日志里有中文**：`roamkey/src/file_transfer/drag.rs` 约 50、81、318、343 行，`roamkey/src/connect.rs` 约 574、671 行，`roamkey/src/service.rs` 约 2074、2088 行，`roamkey/src/capture.rs` 约 1588 行，`input-capture/src/macos.rs` 约 1191、1325 行，以及 `input-capture/src/lib.rs` 约 121 行 `CaptureEvent::FileDrop` 的 `Display`（"文件落下"，用于日志）。FR-015 要求日志保持英文，所以把这些改成英文**属于本 feature**（`service.rs` 由 T009、`drag*.rs` 由 T023、其余由 T026），但只改文字、不改含义 |
| Windows 安装界面、README 与其他文档 | — | spec Assumptions |
| Linux 启动器的名称与说明 | `roamkey/com.roamkey.RoamKey.desktop` 约 3–11 行（已有英文、德文、简体中文）、`build-aux/com.roamkey.RoamKey.metainfo.xml` | spec 没有点名；这是打包元数据，不是应用界面。托管推导 D10：保持现状 |
| GTK 与 libadwaita 自带的文字 | 输入框右键菜单（剪切、复制、粘贴、全选、插入表情）、窗口按钮给读屏软件的名称 | 要打包 GTK 自己的翻译文件、在 GTK 初始化前设语言，且不能在运行中切换（`.specify/discovery/ux-max/tech/i18n-approach.md` 第 1、6 节）。托管推导 D5，**待用户决定**（plan 末尾） |
| 系统自己生成的文字 | macOS 应用菜单里系统加的"服务""隐藏 RoamKey"等、系统权限弹窗的按钮、UAC 提示 | 由系统按系统语言显示，应用控制不了 |
| 测试里的文字、开发工具的输出 | `#[cfg(test)]`、`roamkey-gtk/examples/` | 不是产品界面 |

### R02.6 合计（估算）

| 来源 | 条数（估算） |
| --- | --- |
| 现有 `.ftl`（002 含修订） | 54 |
| 003 contracts 第 10 节：新增约 27 条、删除 7 条 | +20 |
| `.ui` 字面量（去掉不用翻译的） | 约 125 |
| Rust 字面量 | 约 75 |
| 005：通知约 19 条，`client_row.ui` 与 `key_row.ui` 各加一句"实验性"（005 T042） | 约 +20 |
| 本 feature 自己新增（语言设置、字体缺失提示、两条 macOS 权限说明等） | 约 +8 |
| 去重（同一句英文出现在两个文件，例如 "Send files"） | 约 −10 |
| **合计** | **约 290 条消息** |

17 种要翻的语言 × 约 290 条 ≈ 4900 条译文。这是估算，以 T002 复扫后的数字为准。

## R03 18 种语言：代码、复数、方向、字体

**语言名单**以 spec FR-001 为准（托管推导 Q07，用户已确认）。语言代码同时用作文件名、配置值与 `Language::tag()`：

| # | 自称（列表里显示） | 代码 | macOS `.lproj` | CLDR 整数复数类别（Fluent 用） | 方向 | 字体与换行要点 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | English | `en` | `en` | one、other | 左→右 | 基准语言 |
| 2 | 简体中文 | `zh-Hans` | `zh-Hans` | other | 左→右 | 中文句子之间没有空格，GTK 按字断行；按钮文字短 |
| 3 | 繁體中文 | `zh-Hant` | `zh-Hant` | other | 左→右 | 同上；品牌名写"漫鍵"（FR-011） |
| 4 | Español | `es` | `es` | one、many、other（`many` 只出现在百万级） | 左→右 | 比英文长约 20–30% [推测] |
| 5 | العربية | `ar` | `ar` | zero、one、two、few、many、other | **右→左** | 连写字形；需要 GTK 整体镜像（R08） |
| 6 | Bahasa Indonesia | `id` | `id` | other | 左→右 | 较长 |
| 7 | Português (Brasil) | `pt-BR` | `pt-BR` | one（含 0 和 1）、many、other | 左→右 | 较长 |
| 8 | Français | `fr` | `fr` | one（含 0 和 1）、many、other | 左→右 | 较长；冒号、问号前有窄空格的排版习惯 |
| 9 | 日本語 | `ja` | `ja` | other | 左→右 | 不分词，GTK 按字断行 |
| 10 | Русский | `ru` | `ru` | one、few、many（`other` 只用于小数） | 左→右 | 普遍比英文长 |
| 11 | Deutsch | `de` | `de` | one、other | 左→右 | 长复合词，是截断的主要风险 |
| 12 | Italiano | `it` | `it` | one、many、other | 左→右 | 较长 |
| 13 | Nederlands | `nl` | `nl` | one、other | 左→右 | 长复合词 |
| 14 | Polski | `pl` | `pl` | one、few、many（`other` 只用于小数） | 左→右 | 较长 |
| 15 | Türkçe | `tr` | `tr` | one、other | 左→右 | 带后缀的长词；`i`/`İ` 大小写特殊（只影响大小写转换，界面不做转换） |
| 16 | Tiếng Việt | `vi` | `vi` | other | 左→右 | 多层附加符号，行高略高 |
| 17 | 한국어 | `ko` | `ko` | other | 左→右 | 按词断行 |
| 18 | हिन्दी | `hi` | `hi` | one（含 0 和 1）、other | 左→右 | 天城文连写，需要系统有天城文字体（R09） |

复数类别的说明：表里是凭 CLDR 规则写的 [未核实：没有逐一对照锁文件里 `intl_pluralrules` 7.0.2 所带的 CLDR 版本；`es`、`it`、`pt`、`fr` 的 `many` 是较新的 CLDR 才有的]。所以检查不写死这张表，而是**运行时用 `intl_pluralrules` 对 0–1000 的整数逐个求类别**，得到"这种语言对整数实际会用到的类别"，再拿它检查译文（R10 第 3 条）。Fluent 的选择表达式必须有一个默认分支（`*[…]`），缺分支时落到默认分支，不会出错，但语法可能不对。

数字：Fluent 0.16 把数字参数格式化成普通的阿拉伯数字 0–9，不按语言换成本地数字 [未核实：没有读 `fluent-bundle` 的数字格式化源码，按以往经验]。阿拉伯语、印地语界面也显示 0–9，这在两种语言的软件界面里都常见。托管推导 D4。

**从右往左**：18 种里只有阿拉伯语。GTK 上要做的见 R08。

**文字变长后的版面风险**（[代码]）：

| 位置 | 约束 | 风险 |
| --- | --- | --- |
| 首屏、被控端画面 | `main_window.rs` 约 60–65 行 `Page::geometry`：400×500、**不可调整大小**；`main_window.ui` 约 11–12 行默认 400×500 | 德语、俄语的提示语与按钮变长后，要么换行变多、要么撑出窗口。spec US2 场景 2 要求"首屏仍然保持紧凑" |
| 主控端画面 | 900×580，可调整 | 风险小 |
| 方块 | `device_tile.rs` 约 226–234 行：Hero 196×122、Grid 184×104、Compact 184×56；约 324–336 行：名字、副标题、状态都是单行、末尾省略号，名字与副标题 `max_width_chars(1)` 不让方块变宽 | **状态文字被截断**（例如"Waiting for you to allow it"译成德语）。名字被截断是 spec 允许的（边界情形第 3 条），状态文字被截断违反 FR-005 |
| `main_window.ui` 的标签 | 约 73–77、414–418 行：最多 2 行、末尾省略号；约 297 行 `max-width-chars` 60 | 2 行放不下时被截断 |
| 发现按钮 | `style.css` 约 211 行 `min-width: 64px` | 只是下限，不会截断 |
| 设置窗口 | `AdwPreferences` 风格的行，标题与说明会换行 | 风险小，但窗口很长 |
| 托盘菜单 | 系统菜单 | 系统自己处理 |
| 通知 | Windows 气泡 `szInfo` 255 个 UTF-16 单位；macOS 横幅折叠时只显示前几行（005 contracts 第 8 节"改名通知的截断规则"） | 005 的 `renamed_text` 按长度截断，译文长短不同，截断要按译后的文字算（contracts 4.4） |

结论：不靠人工目测，在不显示窗口的界面自测里**逐语言测量**：省略号是否真的出现、固定大小页面的内容自然高度是否超出（R12、contracts 第 7 节规则 K10）。

## R04 系统语言怎么匹配

**问题**：US1 的四条场景（日语、瑞典语退英语、繁体、地区变体）怎样落到规则上？

**规则**（contracts 2.3 给出完整规则与例子）：

1. 取系统语言**列表**（不只第一项），逐项匹配，第一个匹配上的就是结果；全部匹配不上用英语。托管推导 D1：系统设成"瑞典语、德语"时显示德语，而不是英语。理由：macOS 与 Windows 都让用户排一个首选语言列表，系统自带的应用就是这样逐项找的；只看第一项会让第二语言是德语的瑞典用户看英语 [推测：这是系统应用的通常做法，没有查官方文档]。spec US1 场景 2"系统语言不在支持范围内 → 英语"在列表只有瑞典语时成立。
2. 中文：书写系统是 `Hant` → 繁体；是 `Hans` → 简体；没有书写系统时地区是 TW、HK、MO → 繁体，其余（含 CN、SG、无地区）→ 简体。
3. 葡萄牙语：任何地区 → `pt-BR`（spec US1 场景 4 原文"葡萄牙的葡萄牙语 → 葡萄牙语"）。
4. 其余：只比语言子标签（`es-MX` → `es`，`fr-CA` → `fr`，`de-AT` → `de`）。
5. 旧代码 `in`（印尼语的旧写法，部分系统仍会给）→ `id`。
6. `C`、`POSIX`、空串、解析不了的串跳过，看下一项。

地区变体只有一份译文：西班牙语不分西班牙与拉美、葡萄牙语只有巴西、繁体中文按台湾用词、阿拉伯语用现代标准阿拉伯语。托管推导 D2。

## R05 手动选择、记忆与"跟随系统"

**问题**：US3 要求设置里能选语言、1 秒内生效、重启后仍是这个语言。选择存在哪里？

**查到的事实**（[代码]）：

- 所有持久设置都在后台的 `config.toml` 里，界面进程经前后台请求改它。现成的样子是"开机自启"：`roamkey/src/config.rs` 约 211–213 行 `launch_at_login: Option<bool>`（缺省为开，只写 `false`），约 854–866 行读写；`roamkey-ipc/src/lib.rs` 约 804 行 `FrontendEvent::LaunchAtLogin(bool)`、约 996 行 `FrontendRequest::SetLaunchAtLogin(bool)`。
- 界面进程启动时**自己也读一次配置**：`roamkey/src/main.rs` 约 96 行 `Config::new()`，约 131–133 行把 `hidden` 装进 `roamkey_gtk::RunOptions` 传给界面（`roamkey-gtk/src/lib.rs` 约 313–322 行）。

**设计**：

1. 配置文件新增顶层键 `ui_language`（值是 R03 表里的代码，例如 `"ja"`）。缺省（没有这个键）就是"跟随系统"；选"跟随系统"时删掉这个键。认不出的值按"跟随系统"处理并记 `warn` 日志（例如以后的版本写了一个这一版不认识的语言）。
2. 界面进程启动时由 `main.rs` 从配置读出，装进 `RunOptions.ui_language`，在建任何窗口之前设好——第一帧就是对的语言，不会先闪一下系统语言。
3. 用户在设置里选语言：界面进程先在本进程内切换（R07），再发新请求 Q16 `SetUiLanguage(Option<String>)` 给后台；后台写配置、改用新语言发通知，并回发新事件 V12 `UiLanguage(Option<String>)`（同步时也发，与 `LaunchAtLogin` 一样）。
4. 后台启动时从配置读 `ui_language` 决定通知语言；没有就跟随系统（后台与界面在同一个登录会话里，取到的系统语言一致 [推测]）。

编号：002 用了 Q01–Q08、Q14、Q15，003 用了 Q09–Q13 并写明"003 下一个新请求从 Q16 起"（003 contracts 约 126 行）；V01–V11 已被 002、003、005 占用。本 feature 取 Q16、V12，**T002 开工前复查 003、005 交付后有没有占用**，占用了就顺延并改本目录的文档。

只开后台、没有界面的电脑（例如命令行模式）没有地方改语言，按"跟随系统"。

## R06 引擎放在哪里：新建一个小包 `roamkey-i18n`

**问题**：后台要发翻译过的通知（R02.3），但后台包 `roamkey` 在不带界面编译时（`--no-default-features`，Windows 打包机上跑的就是这种）不依赖 `roamkey-gtk`（`roamkey/Cargo.toml` 约 27 行 `roamkey-gtk` 是 optional）。引擎在 `roamkey-gtk` 里，后台用不到。

**候选**：

| 做法 | 好处 | 坏处 |
| --- | --- | --- |
| A 新建工作区成员 `roamkey-i18n`（纯 Rust：`fluent-bundle`、`unic-langid`、`sys-locale`、`intl_pluralrules`），界面与后台都依赖它 | 职责清楚；不带界面的后台也能用；检查（R10）集中在一个包的测试里 | 要改根 `Cargo.toml` 的成员与工作区依赖、`release-plz.toml` 的 `changelog_include`；发布到 crates.io 时多一个包 |
| B 放进 `roamkey-ipc` | 不新增包，界面、后台、命令行都已依赖它 | `roamkey-ipc` 是前后台协议，混进翻译不合适；命令行也被迫带上 Fluent |
| C 后台只发"键 + 参数"给界面，由界面翻译 | 后台不碰翻译 | macOS 的通知是后台直接经 `osascript` 发的（`notify.rs`），界面没开时也要发；要改 005 的设计 |

**采用 A**（主 Agent 2026-12-21 已确认，plan C1）。依赖全部是锁文件里已有的包，**不新增第三方包**：`fluent-bundle`、`unic-langid`、`sys-locale` 从 `roamkey-gtk` 挪过来；`intl_pluralrules` 现在是间接依赖，改成直接依赖（只为检查用，放在 dev-dependencies）；检查还要解析术语表与 Fluent 注释，用锁文件里已有的 `toml` 0.8.23、`serde` 1.0.228、`fluent-syntax` 0.12.0（都放 dev-dependencies）。许可证：`deny.toml` 约 104–111 行的允许名单里已经有 `Unicode-3.0`（调研资料 `i18n-approach.md` 第 2 节说缺，那是旧情况，现在已补上）[代码]；执行者仍要对照 `Cargo.lock` 的差异逐个核对许可证。

语言文件随之从 `roamkey-gtk/resources/i18n/` 挪到 `roamkey-i18n/locales/`：跨包 `include_str!("../../roamkey-gtk/…")` 在 `cargo package` 时会找不到文件。

## R07 不重启切换语言

**问题**：FR-008 要求切换立即生效。现在的文字分两种：`.ui` 里的（构建控件时一次性设好）与 Rust 里 `tr!` 的（每次渲染时取）。

**查到的事实**（[代码]）：

- 主窗口的文字全部由 `main_window.rs` 在渲染时调 `tr!`；`refresh_all()`（约 525–531 行）会把当前角色的整页重画一遍。所以主窗口只要在语言变化时调一次 `refresh_all()`。
- 设置窗口与其他窗口的文字在 `.ui` 里，由 GtkBuilder 在构建模板时设好，之后不会变。GtkBuilder 的翻译只走 gettext（`.specify/discovery/ux-max/tech/i18n-approach.md` 第 1 节），没有可插入 Fluent 的钩子。
- 托盘与菜单栏：Windows 的右键菜单在每次弹出时现建（`windows_tray.rs` 约 361–372 行），自然取到新语言；Linux 的 `ksni` 菜单由 `Tray::menu()` 给出（`linux_tray.rs` 约 140–160 行），要通知它刷新；macOS 的菜单栏菜单在启动时建一次（`macos_status_item.rs` 约 53–57 行），要给已有的两项改标题；macOS 应用菜单由 `setup_menu`（`lib.rs` 约 570–580 行）建一次，要重建。

**设计**：

1. **`.ui` 里不再写用户可见文字**：把 R02.1 的文字逐个改成键，在各窗口与行的 `constructed()` 里用 `i18n::bind(控件, "属性", "键")` 绑上。`bind` 立即设一次，并把（弱引用、属性名、键）记在当前线程的登记表里；语言变化时逐个重设，控件已销毁的自动丢弃。`.ui` 里需要绑的控件如果没有 `id`，补上 `id` 并在 `imp.rs` 加 `TemplateChild`。下拉框（`AdwComboRow` 的 `GtkStringList`）用 `i18n::bind_string_list(列表, &[键…])`。
2. **有变量、随状态变化的文字**（数量、名字）不进登记表，由所在窗口在语言变化时整体重画：`i18n::connect_changed(回调)`。主窗口接到 `refresh_all()`；设置窗口里有动态文字的几处（剪贴板隐私数量、释放阈值、辅助功能行、各连接行的版本行）各自重设。
3. 已经弹出的 Toast 不重译（它们几秒后就消失）；托管推导 D12。
4. 托盘与菜单栏按上一段的事实分别处理（contracts 4.5）。
5. 切换是同步的：设置语言 → 依次调用回调 → 返回。界面自测里计时，要求 1 秒内（SC-004）。
6. 用一条检查锁住"`.ui` 里不写用户可见文字"（contracts 第 7 节 K11），避免以后又写回去。

## R08 从右往左（阿拉伯语）

**问题**：US4 要求整体镜像但画布不镜像，计算机名与 IP 保持原有方向。

**设计**：

1. 界面整体方向：语言是阿拉伯语时 `gtk::Widget::set_default_direction(gtk::TextDirection::Rtl)`，否则 `Ltr`。启动时与每次切换语言时都调。GTK 会对方向为"未设置"的控件跟随默认方向，左右顺序与文字对齐随之镜像，`xalign` 等按"起点 / 终点"理解 [未核实：GTK 4 里对**已经存在**的窗口调用 `set_default_direction` 是否立即重新布局，要用截图工具在切换后出图确认；不行就在切换时对每个顶层窗口逐个 `set_direction`]。
2. GTK 自己不会因为我们的 Fluent 语言切换而变方向：它的默认方向来自它自己的 gettext 翻译（"default:LTR"），而我们不带 GTK 的翻译文件，所以必须显式设置 [文档：`i18n-approach.md` 第 2 节"阿拉伯语从右往左"一段]。
3. 画布不镜像：003 的画布控件（`roamkey-gtk/src/arrangement_canvas.rs`，003 新建）显式 `set_direction(gtk::TextDirection::Ltr)`。画布按绝对坐标绘制，本来就不受方向影响 [推测]；但它里面的子控件（方块里的文字、菜单）若继承方向，方块内文字会右对齐——方块内文字跟随界面语言对齐即可，所以只给画布本身和它的坐标系定 `Ltr`，方块内部的标签单独保持 `None`（跟随默认）。具体在 contracts 4.6 写死。
4. 画布上按方向命名的操作（003 的"左移一格""右移一格"菜单、方向键）始终按**实际方向**：阿拉伯语里"左移一格"仍把电脑往实际的左边移，方向键 ← 仍是往左。托管推导 D8。
5. 计算机名与 IP：阿拉伯语的 Fluent 包打开变量隔离（`set_use_isolating(true)`），变量两侧自动加 U+2068 FSI / U+2069 PDI。FSI 按变量内容自己的第一个强方向字符定方向；IP 地址里没有强方向字符，按 Unicode 双向算法当作从左往右 [文档：Unicode 双向算法 UAX #9 对 FSI 的规定，凭记忆，未重新查阅]。其他 17 种语言保持关闭（现有测试 `no_isolation_marks_in_output` 只对这 17 种断言）。
6. 隔离符在三个系统的显示：GTK（Pango）把它们当作不可见的格式字符 [未核实：要在截图里确认不出现方框]；macOS 通知中心与 Windows 气泡用系统的文字引擎，支持这两个字符 [未核实]。截图检查里包括阿拉伯语下带计算机名的几张图。
7. 不在画布里的方位文字（例如 003 的无障碍标签"{name}，在主控端{position}"）中，"右侧 / 左侧"是实际方位，翻译时按实际方位译，不镜像。
8. Windows 托盘右键菜单在从右往左时加 `MFT_RIGHTORDER | MFT_RIGHTJUSTIFY`；macOS 菜单栏菜单的方向由系统按应用包的本地化与系统语言决定，应用内选了阿拉伯语而系统是英语时仍从左往右 [未核实]；Linux 的 `ksni` 不处理方向 [未核实]。这三处只影响托盘菜单的对齐，记入验收记录。

## R09 字体

**问题**：spec 边界情形第 2 条：缺字体时不出方框，实在无法显示时这种语言在这台电脑上退回英语。

**事实与判断**：

- 应用只自带两套字体（`roamkey-gtk/assets/AdwaitaSans-Regular.ttf`、`omarchy.ttf`），只在 Linux 上注册、只给快捷键按钮用（`glyph_font.rs` 约 1–22 行）[代码]。`style.css` 只设字号，不指定全局字体（约 59–147 行）[代码]。所以各语言的字形都靠系统字体与 Pango 的字体回退。
- macOS：系统自带中日韩、阿拉伯文、天城文、西里尔文、越南文所需的字体 [未核实：凭经验]。
- Windows 10 1809 及以上：默认装有雅黑、正黑、Yu Gothic、Malgun Gothic、Nirmala UI（天城文）、Segoe UI（含阿拉伯文、西里尔文、越南文）[未核实：凭经验；"旧版 Windows 上的印地语"在 spec 里被点名，说明 spec 作者也不确定]。
- Linux：取决于发行版装了哪些字体，最可能缺的是天城文与中日韩。

**设计**（托管推导 D6）：

1. 界面进程启动时对 7 种非拉丁文字的语言（`zh-Hans`、`zh-Hant`、`ja`、`ko`、`ru`、`ar`、`hi`）各取一小段样字（就用该语言的自称，例如"हिन्दी"），用 Pango 查默认字体加回退后能否覆盖全部字符；拉丁字母的 11 种视为一定能显示。
2. 查不到的语言记为"这台电脑上不可用"：跟随系统时退回英语；在语言列表里改用英文名（例如 "Hindi"）显示、灰掉不可选，说明"这台电脑缺少显示这种语言的字体"。
3. 后台通知不查字体（后台没有 Pango），由系统通知自己处理回退。
4. 验证：判断函数写成可注入"可用字符集"的纯函数做单元测试；真实缺字体的电脑手头没有，真机记"未测"。

## R10 翻译怎么来、质量怎么保证

**事实**：本项目没有人工译者，译文由 AI 完成，不经母语者审校（spec Q08，用户已确认）。

**怎么来**：

1. 英文是基准（spec Assumptions）。每条英文消息上方写一行给译者的说明注释（在哪里出现、变量是什么、长度预算），这是 Fluent 的消息注释（`# …` 紧贴消息）。
2. 先定术语表（`roamkey-i18n/glossary.toml`），每种语言每个核心术语一个固定译法加允许的变形（contracts 第 6 节）。
3. 再按语言分包并行翻译，每包只写自己语言的文件（plan 第 4 轮）。
4. 译完由**另一个没有参与翻译的代理**做回译抽查：把译文译回中文，与中文稿对照含义，列出问题交原译者改（plan 第 4 轮 T040、T041）。
5. 每种语言输出一份便于人工审校的对照清单（键、英文、中文、译文、出现位置），放在 `specs/004-i18n-18-languages/acceptance/translations/<代码>.tsv`，满足 spec Assumptions"本 feature 提供便于审校的译文清单"。

**自动检查**（全部写成 `cargo test -p roamkey-i18n` 里的测试，规则编号见 contracts 第 7 节）：

| 规则 | 能否自动 | 说明 |
| --- | --- | --- |
| 每种语言都能无错解析 | 能 | K01 |
| 键齐全（不多不少） | 能 | K02，FR-013 的核心；报出"哪种语言的哪一条" |
| 代码里用到的键英文都有；英文里的键都有代码在用 | 能 | K03、K04：扫描各包源码里的 `tr!("…")` 与 `bind(…, "…")` 字面量 |
| 变量一致 | 能 | K05：每条译文用到的变量集合与英文相同 |
| 复数分支合法 | 能 | K06：只用该语言整数会用到的类别；英文按数量分支的，译文要覆盖该语言整数会用到的全部类别（默认分支可以代替其中一个） |
| 不含未翻译的英文残留 | 部分能 | K07：整条与英文相同（白名单除外）判失败；非拉丁文字的语言里出现不在白名单里的 4 个字母以上的英文单词判失败。拉丁字母的语言里夹着的英文单词无法可靠判断，靠回译抽查 |
| 术语一致 | 能 | K08：英文里出现某术语的，译文里必须出现术语表给的某个允许形式 |
| 品牌名 | 能 | K09：英文含 "RoamKey" 的，简体中文必须含"漫键"、繁体中文必须含"漫鍵"、其余语言必须原样含 "RoamKey"；非中文的语言里不得出现"漫键 / 漫鍵" |
| 长度不超限 | 部分能 | K10：带长度预算注释的消息，译文字数不超；真正是否截断靠界面自测里的测量（R12） |
| 不含标记 | 能 | K12：译文里不得有 `<`、`>`、`&`（Pango 标记由代码包） |
| `.ui` 不写文字 | 能 | K11 |
| macOS 权限说明与 `.ftl` 一致 | 能 | K13 |
| 读起来是否自然 | 不能 | spec Assumptions 已说明，以术语一致和无截断为验收标准；回译抽查只找含义错误 |

这些测试是 FR-013 说的"发布前的自动检查"：`cargo test --workspace` 会跑（CI 的 `ci.yml` 约 108–109 行就是 `cargo test --workspace --all-features`）[代码]。

## R11 macOS 权限说明怎么打进应用包

**事实**（[代码]）：

- `roamkey/Cargo.toml` 约 114–129 行：`cargo bundle` 的配置，`osx_info_plist_exts` 并入 `build-aux/macos-lsui-element.plist`，`resources` 只放菜单栏图标。
- `.github/workflows/release.yml` 约 185–186 行：`cd roamkey && cargo bundle --release`，然后 `scripts/copy-macos-dylib.sh`。
- `scripts/copy-macos-dylib.sh` 约 164–172 行把 `cargo bundle` 放错位置的图标挪到 `Resources` 根下，约 182 行重新签名。

**设计**：

1. 源文件放 `build-aux/macos/<lproj>.lproj/InfoPlist.strings`，18 份，内容只有两行：`"NSInputMonitoringUsageDescription" = "…";`、`"NSAppleEventsUsageDescription" = "…";`。编码用 UTF-8 [未核实：Apple 文档允许 UTF-8 的 `.strings`，但权限弹窗读到 UTF-8 文件能否正常显示没有实测]。
2. 文字的唯一来源仍是 `.ftl`：键 `macos-usage-input-monitoring`、`macos-usage-apple-events`；检查 K13 保证 18 份 `.strings` 与 `.ftl` 一字不差（不在构建时生成，避免给 `cargo bundle` 加步骤）。
3. `build-aux/macos-lsui-element.plist` 加 `CFBundleDevelopmentRegion = en` 与 `CFBundleLocalizations`（18 项）。
4. `scripts/copy-macos-dylib.sh` 在约 182 行签名之前把 `build-aux/macos/*.lproj` 拷进 `Contents/Resources/`。
5. 系统按**系统语言**选 `.lproj`，与应用里选的语言无关（托管推导 D7 的后半句）[未核实：凭经验]。
6. 验证：`plutil -lint` 检查 18 份文件；生成一个测试用的 `.app` 后核对目录结构；真实的权限弹窗要在一台 Mac 上让一个**新应用标识**的测试版第一次请求权限才看得到，会在那台 Mac 上留下新的授权项——**待用户决定**（plan 末尾第 2 项），答复前记"未测"。按交付约定不打安装包：生成 `.app` 只为核对，不分发、不保留。

## R12 怎样验证不截断、不重叠

**事实**（[代码]）：

- 截图工具 `roamkey-gtk/examples/ui_snapshot.rs`：不显示窗口地渲染某一画面到 PNG，已有 35 个画面（`list` 可列出）；`--lang` 只接受 `en` 与 `zh-CN`（约 925–930 行），经 `dev_snapshot::set_language` 设语言（约 1024 行、`lib.rs` 约 96 行）。
- 界面自测 `roamkey-gtk/examples/ui_selftest.rs`：在不显示的窗口里驱动真实控件，核对发出的请求；只在 Unix 上跑（约 14–22 行）；目前固定英文（约 362 行）。

**设计**：

1. 截图工具的 `--lang` 接受 18 个代码；新增 `--all-langs <目录>`：把选定的画面按 18 种语言各出一张，文件名 `<画面>-<代码>.png`。
2. 界面自测新增"版面"一组检查，对 18 种语言逐一：建首屏、被控端、主控端（含"发现了新电脑"一栏、003 的画布与菜单）、设置窗口、权限引导、锁屏恢复窗口，然后遍历所有 `gtk::Label`：设了省略的，`layout().is_ellipsized()` 必须为假（白名单：方块与列表里的**计算机名**）；对不可调整大小的首屏与被控端，内容的自然高度不得超过 500（宽 400 时）。失败时报出语言、画面、控件的文字。
3. 界面自测新增"切换"一组：从英文切到阿拉伯语再切到日语，核对设置窗口、主窗口所有绑定的文字都变了、方向对了，并计时（SC-004 要求 1 秒内）。
4. 截图由主 Agent 抽看：每种语言至少首屏、主控端、设置窗口三张；阿拉伯语全看（SC-002 要求逐语言截图检查，自动测量是主证据，抽看是补充）。

## R13 与其他四个 feature 的先后：怎样不返工

**事实**（[文档]）：

| feature | 界面文字表 | 状态（2026-12-21） |
| --- | --- | --- |
| 001 | `specs/001-default-on-sharing/contracts/interfaces.md` 第 5 节：X01–X08，英文原文，"翻译由 004 交付" | 已提交；文字在 `.ui` 与 Rust 字面量里（R02），没有进 `.ftl` |
| 002 | `specs/002-host-home-discovery/contracts/interfaces.md` 第 7 节：中英文稿，含 2026-12-21 修订新增的"允许 / 忽略"等 9 条 | 主体已提交；修订在工作区未提交，已写进两份 `.ftl`（`git diff` 可见新增 6 条、改写 1 条） |
| 003 | `specs/003-screen-arrangement/contracts/interfaces.md` 第 10 节：新增约 27 条、删除 7 条（`host-waiting-arrange` 等） | 只完成第 1 轮；界面文字在第 3 轮（003 T045–T056）才写进 `.ftl` |
| 005 | `specs/005-windows-file-transfer/contracts/interfaces.md` 第 8 节：约 19 条通知的中文稿，英文由执行者写 | 只有设计文档；通知文字将写在 `roamkey/src/file_transfer/failure.rs`，`client_row.ui` / `key_row.ui` 各加一句"实验性"（005 T042） |

**安排**：

1. 本 feature 在 **005 全部提交、验收记录写完之后**才开工（T001 记基线）。在此之前不动任何代码，也不先翻译——003、005 还会增删文字。
2. 开工第一步（T002）重新扫描全部用户可见文字，生成"文字清单"（每条的出处、英文、中文稿来源），作为本 feature 的冻结点；本 feature 进行期间如有别的改动要加文字，先停下来问主 Agent。
3. 引擎与搬家（第 1–3 轮）先做，翻译（第 4 轮）最后做：翻译只依赖冻结后的英文文件，各语言并行。
4. 003 的画布从右往左的处理（R08 第 3 条）落在 003 新建的 `arrangement_canvas.rs`；005 的通知文字落在 005 新建的 `failure.rs`。这两处的位置与签名以 T002 复查结果为准。
5. 如果 003 或 005 没有做完就要开始 004：不建议。若主 Agent 坚持，只能先做第 1 轮（引擎包），第 2 轮以后都要等。

## R14 依赖与构建

- 新增工作区成员 `roamkey-i18n`；不新增第三方包（R06）。
- `roamkey-gtk` 去掉对 `fluent-bundle`、`sys-locale`、`unic-langid` 的直接依赖，改依赖 `roamkey-i18n`（界面还要用 Pango 查字体，Pango 已经随 `gtk4` 进来）。
- `roamkey` 依赖 `roamkey-i18n`（后台通知用），不论带不带界面。
- 语言文件用 `include_str!` 编进二进制：18 种语言 × 每种按区域分 6 个文件（contracts 1.2）。
- **包体增加（估算）**：现有 `en.ftl` 3274 字节、54 条消息、消息行平均约 45 字节（[代码]：`wc -c`）。按约 290 条、英文平均约 55 字节（设置窗口的说明较长）估，英文约 17 KB；其余语言里非拉丁文字的 UTF-8 每字 2–3 字节、拉丁文字的普遍比英文长，平均按英文的 1.3 倍算约 22 KB；18 种合计约 **0.4 MB**（未压缩，进二进制；发布版开了 `lto`、`strip`，文字本身不会被裁掉）。另有 18 份 `InfoPlist.strings` 合计不到 20 KB，只在 macOS 应用包里。**这是估算**，第 4 轮结束后用 `wc -c roamkey-i18n/locales/*/*.ftl` 得实数，写进验收记录。代码本身的增加可以忽略（复数规则表已经随 `fluent-bundle` 链接进来了）。
- 运行时内存：每个线程按需建当前语言与英文两份包，其余语言不加载。

## R15 Windows 打包机上能验证什么

沿用 005 的约定（005 plan"验证安排"、研究记录 Q16）：打包机只经 SSH 跑本机交叉编译好的、不带界面的程序。本 feature 能在上面验证的只有：

- `roamkey-i18n` 的全部测试（纯 Rust，交叉编译后在打包机上跑）——确认 Windows 上同样通过，包括 `sys-locale` 在那台电脑上取到的系统语言列表（只读，打一行日志）。
- 后台在 Windows 上按配置里的 `ui_language` 生成通知文字（L11 风格的日志记录，见 quickstart 第 4 节），不弹气泡。

托盘菜单、通知气泡、字体、从右往左的界面都需要能看到桌面的 Windows，记"未测：打包机只能经 SSH 跑不带界面的程序"。

## spec 与现状的出入

| # | spec 原文或要求 | 现状 | 处理 |
| --- | --- | --- | --- |
| 1 | US1 Why："现状是界面只有英文，没有任何翻译机制" | 已有 Fluent 机制与英文、简体中文两份文件（R01） | 不改 spec 条文；本文与 plan 按实际现状设计 |
| 2 | US1 场景 3：繁体中文 | 现在繁体选英文 | 本 feature 改为繁体中文（R04） |
| 3 | FR-012：缺翻译显示英文，不显示内部代号 | 英文也缺时显示键名 | 加检查 K03 保证代码用到的键英文都有；运行时回退顺序不变 |
| 4 | FR-015：日志保持英文 | 现有约 11 处日志是中文 | 改成英文（T009、T023、T026） |
| 5 | FR-004：通知 | 通知由后台发，后台用不到界面的翻译引擎；现有通知中英混杂 | 新包 `roamkey-i18n`（R06）；后台读配置知道语言（R05） |
| 6 | FR-004：所有用户可见文字 | GTK 自带的少量文字（输入框右键菜单等）不打包翻译就无法翻 | 托管推导 D5，**待用户决定** |
| 7 | FR-002：首次打开采用系统语言 | 系统语言是一个列表 | 逐项匹配（托管推导 D1） |
| 8 | US2 场景 4：macOS 权限说明是该语言 | 系统按系统语言选，应用内选的语言管不到；真实弹窗验证需要新的应用标识 | 托管推导 D7；验证方式待用户决定 |

## 未核实事项

| 编号 | 事项 | 何时确认 |
| --- | --- | --- |
| U1 | `sys-locale` 在三个系统上的具体来源与返回写法（尤其 Windows 繁体中文、macOS 按应用单独设置的语言） | 本机：打一行日志看；Windows 打包机：交叉编译的测试程序打印；Linux 未测 |
| U2 | `intl_pluralrules` 7.0.2 带的 CLDR 版本里 `es`、`it`、`pt`、`fr` 有没有 `many` | T004 写检查时用代码求出，不依赖本表 |
| U3 | GTK 4 对已存在的窗口 `set_default_direction` 是否立即镜像 | 截图工具切换语言后出图 |
| U4 | Pango 是否把 U+2068 / U+2069 显示为不可见 | 阿拉伯语截图 |
| U5 | macOS 与 Windows 系统通知能否正确显示隔离符与阿拉伯文 | macOS：本机实例发通知时看（需要用户同意弹通知的时段）；Windows：未测 |
| U6 | Windows 10 1809 默认字体能否覆盖 18 种语言 | 未测（打包机没有桌面） |
| U7 | UTF-8 的 `InfoPlist.strings` 能否被权限弹窗读到；加了 `.lproj` 后是否要重新签名 | `plutil -lint`；真实弹窗待用户决定 |
| U8 | 应用内选阿拉伯语、系统是英语时，macOS 菜单栏菜单的方向 | 本机夜里或用户同意的时段 |
| U9 | `ksni` 能否让 Linux 托盘菜单从右往左 | 未测（Linux 不在本次真机范围） |
| U10 | 用 `-AppleLanguages` 启动参数能否让 `sys-locale` 在 macOS 上取到指定语言（用于不改系统设置就验证 SC-003） | 本机试一次；不行就只做单元测试与 Linux 环境变量 |
| U11 | `authorization_window` 在 002 之后是否仍会出现 | T002 读代码 |

## 托管推导（会改变用户能感知的行为，已写入 spec 末尾"设计阶段补充"）

| 编号 | 内容 | 依据 |
| --- | --- | --- |
| D1 | 系统语言按列表逐项匹配 | R04 |
| D2 | 地区变体合并为一份：西班牙语、巴西葡萄牙语、繁体中文（台湾用词）、现代标准阿拉伯语 | R04 |
| D3 | 语言选项的位置与顺序 | contracts 4.7 |
| D4 | 数字一律 0–9 | R03 |
| D5 | GTK 自带的少量文字保持英文（待用户决定） | R02.5 |
| D6 | 缺字体时的表现 | R09 |
| D7 | 后台通知跟随应用里选的语言；macOS 权限说明跟随系统语言 | R05、R11 |
| D8 | 阿拉伯语下画布上按方向命名的操作仍按实际方向 | R08 |
| D9 | 技术性内容不翻译 | contracts 第 5 节 |
| D10 | Linux 启动器的名称与说明不在本 feature 内 | R02.5 |
| D11 | 键盘按键名按各语言的常见叫法 | contracts 第 6 节 |
| D12 | 切换语言时已经弹出的提示不重译 | R07 |

## 读过的文件

- 需求与设计：`specs/004-i18n-18-languages/spec.md`；`specs/001-default-on-sharing/contracts/interfaces.md` 第 5 节；`specs/002-host-home-discovery/contracts/interfaces.md` 第 0、2、3、7 节；`specs/003-screen-arrangement/contracts/interfaces.md` 第 2、3、10 节，`plan.md` 实施编排；`specs/005-windows-file-transfer/` 的 `research.md`（R01、目录）、`data-model.md`（开头）、`contracts/interfaces.md` 第 4.8、5、8 节、`plan.md`、`quickstart.md`（第 1、2 节）、`tasks.md`；`.specify/discovery/ux-max/tech/i18n-approach.md`；`.specify/discovery/ux-max/design/interaction-design.md` 第 6、7 节；`.specify/memory/constitution.md`（标题）；`specs/001-default-on-sharing/acceptance.md`（Windows 编译检查一段）。
- 代码：`roamkey-gtk/src/i18n.rs`（全文）、`roamkey-gtk/resources/i18n/en.ftl`、`zh-CN.ftl`（全文与未提交差异）、`roamkey-gtk/Cargo.toml`、`roamkey-gtk/src/lib.rs`（约 300–330、560–600、780–1020 行）、`main_window.rs`（约 50–80、520–550 行）、`device_tile.rs`（约 205–240、315–340、455–470 行）、`permissions_window.rs`（约 60–135 行）、`window.rs`（约 600–630、1320–1350 行与扫描结果）、`windows_tray.rs`（约 360–375 行）、`linux_tray.rs`（约 140–160 行）、`macos_status_item.rs`（约 40–80、150–175、300–315 行）、`glyph_font.rs`（头部）、`resources/*.ui`（文字属性）、`resources/style.css`（宽度与字体）、`examples/ui_snapshot.rs`（头部与参数解析）、`examples/ui_selftest.rs`（头部）；`roamkey/src/notify.rs`、`file_transfer/drag.rs`（约 75–92 行）、`file_transfer/mod.rs`（约 540–580 行）、`main.rs`（约 49–200、325–360 行）、`config.rs`（字段与 `launch_at_login` 相关）、`roamkey/Cargo.toml`；`roamkey-ipc/src/lib.rs`（`FrontendEvent`、`FrontendRequest` 变体）；`build-aux/macos-lsui-element.plist`；`scripts/copy-macos-dylib.sh`（约 160–185 行）；`.github/workflows/ci.yml`、`release.yml`（相关行）；根 `Cargo.toml`、`Cargo.lock`（相关包）、`deny.toml`（许可证名单）、`release-plz.toml`；`roamkey/com.roamkey.RoamKey.desktop`。
