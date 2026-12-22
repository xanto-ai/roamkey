# 数据模型：界面支持 18 种语言

- Feature 与需求：`specs/004-i18n-18-languages/spec.md`；已确认（2026-12-21）
- 日期与状态：2026-12-21；设计稿，未经独立复核
- 存储与平台：配置文件新增**一个**顶层键 `ui_language`；其余都是编进程序的静态数据（语言文件、语言清单）、只在测试里读的数据（术语表、长度预算）与运行期间的状态（当前语言、绑定登记表、字体可用性）。不改网络协议，不改已有的配置键。
- 设计依据：spec 的 FR-001–FR-015 与 Key Entities；`research.md` R01–R15 与托管推导 D1–D12；接口见 `contracts/interfaces.md`。

## 1. 关系图

这张图回答：用户看到的一句话，是从哪些东西一步步得出来的。

```mermaid
erDiagram
    catalog["E01 语言清单（18 种，编进程序）"] ||--|{ file["E02 语言文件（每种语言 6 个区域文件）"] : "每种语言一组"
    file ||--|{ message["E03 消息（键 → 一句话）"] : "包含"
    message }o--o{ term["E04 术语（术语表一行）"] : "英文里出现时译文必须用固定译法"
    message ||--o| budget["E05 长度预算（英文消息上的注释）"] : "可选"
    pref["E06 语言选择（配置 ui_language）"] ||--|| current["E07 当前语言（运行期间）"] : "跟随系统或指定"
    system["已有：系统语言列表（sys-locale）"] ||--o| current : "跟随系统时逐项匹配"
    fonts["E08 字体可用性（界面进程）"] ||--o| current : "不可用则退回英语"
    current ||--|{ message : "取当前语言的消息，缺则取英文"
    current ||--o{ binding["E09 绑定登记表（界面进程）"] : "语言变化时重设"
    message ||--o| plist["E10 macOS 权限说明（每种语言一份 InfoPlist.strings）"] : "两条消息的副本"
```

## 2. 实体

### E01 语言清单（静态，编进程序；`roamkey-i18n/src/lib.rs` 的 `Language`）

| 字段 | 说明 |
| --- | --- |
| `Language` | 18 个取值，顺序固定为 FR-001 的顺序（列表显示顺序也是它，D3） |
| `tag` | 语言代码，同时是文件夹名与配置值：`en`、`zh-Hans`、`zh-Hant`、`es`、`ar`、`id`、`pt-BR`、`fr`、`ja`、`ru`、`de`、`it`、`nl`、`pl`、`tr`、`vi`、`ko`、`hi` |
| `autonym` | 该语言自己的名字，列表里显示用，**不随界面语言变**（FR-007）：English、简体中文、繁體中文、Español、العربية、Bahasa Indonesia、Português (Brasil)、Français、日本語、Русский、Deutsch、Italiano、Nederlands、Polski、Türkçe、Tiếng Việt、한국어、हिन्दी |
| `english_name` | 英文名，只在"这台电脑缺字体"时代替自称显示（D6）：English、Chinese (Simplified)、Chinese (Traditional)、Spanish、Arabic、Indonesian、Portuguese (Brazil)、French、Japanese、Russian、German、Italian、Dutch、Polish、Turkish、Vietnamese、Korean、Hindi |
| `is_rtl` | 只有 `ar` 为真 |
| `lproj` | macOS 本地化目录名，与 `tag` 相同 |
| `needs_font_check` | `zh-Hans`、`zh-Hant`、`ja`、`ko`、`ru`、`ar`、`hi` 为真（R09） |

不变量：

- **I1** 18 个取值互不相同，`tag` 互不相同；`from_tag(tag(x)) == Some(x)`。
- **I2** 英语是基准与回退语言（spec Assumptions），任何查不到的消息最终落到英语。

### E02 语言文件（静态，编进程序；`roamkey-i18n/locales/<tag>/<区域>.ftl`）

| 字段 | 说明 |
| --- | --- |
| 语言 | E01 的一个取值 |
| 区域 | `main`、`settings`、`peers`、`dialogs`、`shell`、`notify` 六个之一（contracts 1.2 给出每个区域装哪些文字） |
| 内容 | Fluent 语法；每条消息一行或一个选择表达式；英文文件里每条消息上方可以有给译者的说明注释与长度预算注释 |
| 状态 | 第 1–4 轮之间，非英语文件头部可以有一行 `# status: pending`，表示还没翻完（contracts 7.2）；收口任务删除这个机制后不再允许 |

不变量：

- **I3** 同一语言的 6 个文件合起来，键不重复；不同语言的同名文件，键集合相同（收口之后，K02）。
- **I4** 每个文件 UTF-8、无 BOM、能被 `fluent-syntax` 无错解析（K01）。
- **I5** 英文文件之外的文件不带长度预算与说明注释（这些只写一处，免得各语言不一致）。

### E03 消息

| 字段 | 说明 |
| --- | --- |
| 键 | 小写字母、数字、连字符，`<画面或用途>-<含义>`（contracts 3.1） |
| 值 | 一句话；可以含变量 `{ $name }`；可以按数量分支 |
| 变量 | 名字与类型在英文注释里写明；数量统一叫 `$n`、`$m`，计算机名叫 `$name` |
| 出处 | 由哪个源文件用到（K03、K04 用源码扫描建立对应） |

不变量：

- **I6** 每条消息在 18 种语言里都有（收口之后，K02）；变量集合与英文相同（K05）。
- **I7** 按数量分支的消息，分支类别是该语言对整数会用到的类别的子集，且（除默认分支所代表的那一个外）覆盖全部这些类别（K06）。
- **I8** 值里不含 Pango 标记字符 `<`、`>`、`&`（K12）。
- **I9** 计算机名、IP、地址后缀、端口、版本号、指纹只能作为变量传入，不写进值（FR-011、D9）。
- **I10** 品牌名：英文含 "RoamKey" 的，简体中文写"漫键"、繁体中文写"漫鍵"、其他语言原样写 "RoamKey"（FR-011、K09）。

### E04 术语（静态，只在测试里读；`roamkey-i18n/glossary.toml`）

| 字段 | 说明 |
| --- | --- |
| `id` | 术语标识，例如 `host` |
| `note` | 中文说明：指什么、不指什么 |
| `en` | 英文里用来认出这个术语的写法（不分大小写，按整词匹配），例如 `["host"]` |
| 每种语言的 `forms` | 允许出现的写法列表；第一个是基本形；以 `*` 结尾的表示前缀匹配（用于有词形变化的语言） |
| `skip` | 可选：不检查这个术语的键列表（例如英文 "host" 出现在"hostname"这种复合词里但不是术语本义时） |

不变量：

- **I11** 每个术语在 18 种语言里都有 `forms`（K08 的前提）。
- **I12** 英文消息里出现某术语、且键不在 `skip` 里，则同一键在每种语言的译文里至少出现该语言的一个 `forms`（FR-014、K08）。

### E05 长度预算（静态，英文文件里的注释）

| 字段 | 说明 |
| --- | --- |
| 预算 | 英文消息上方一行 `# max-chars: N`：任何语言的译文（变量按 6 个字符计）不得超过 N 个字符（Unicode 标量值） |
| 适用 | 只给空间固定、自动测量覆盖不到的地方：托盘与菜单栏菜单项、方块里的状态、按钮、Windows 通知气泡里的固定部分 |

不变量：**I13** 有预算的消息，18 种语言都不超预算（K10）。真正是否截断以界面自测的测量为准（contracts 7.3）。

### E06 语言选择（持久，后台的 `config.toml`）

| 字段 | 说明 |
| --- | --- |
| `ui_language` | 顶层可选字符串。缺省 = 跟随系统；有值 = E01 的某个 `tag` |

不变量：

- **I14** 只在用户选了具体语言时写；选"跟随系统"时删除这个键（与 `launch_at_login` 只写非默认值的做法一致）。
- **I15** 值认不出（未来版本写入、手改写错）时按"跟随系统"处理，记一条 `warn` 日志，**不改写文件**（用户再选一次时才覆盖）。
- **I16** 后台是唯一写入者；界面进程启动时只读一次（`main.rs`），之后经 Q16 / V12 与后台同步。

### E07 当前语言（运行期间；界面进程与后台进程各一份）

| 字段 | 说明 |
| --- | --- |
| `choice` | `System` 或 `Fixed(Language)`，来自 E06 |
| `system` | 跟随系统时匹配出的语言（启动时算一次，运行中系统语言改了不跟，spec 边界情形第 1 条） |
| `usable` | 界面进程：E08 判为可用的语言集合；后台进程：全部可用 |
| `effective` | 实际使用的语言 = `choice` 为 `Fixed(x)` 且 `x` 可用 → `x`；否则 `system` 可用 → `system`；否则英语 |
| `generation` | 每次 `effective` 变化加一，供绑定登记表与测试判断是否已刷新 |

不变量：

- **I17** 两个进程各自算 `effective`，但 `choice` 同源（E06），所以界面与通知的语言一致；唯一的例外是界面进程因缺字体退回英语时，后台仍用所选语言发通知（系统通知自己做字体回退）。
- **I18** 切换时先更新 `effective`，再通知各登记项与回调，整个过程在界面主线程上同步完成（SC-004）。
- **I19** 两台电脑的语言互不影响：没有任何翻译后的文字经网络发给别的电脑（[代码] 已核对：网络上发的是计算机名、状态码、文件名，不是界面文字；spec 边界情形第 5 条）。

### E08 字体可用性（运行期间，仅界面进程）

| 字段 | 说明 |
| --- | --- |
| 结果 | 每种 `needs_font_check` 的语言一个布尔值；其余恒为可用 |
| 何时算 | 界面进程启动、建第一个窗口之前，用 Pango 查一次；运行中不再查 |

不变量：**I20** 判为不可用的语言在列表里以英文名显示、不可选（D6），并且不会成为 `effective`。

### E09 绑定登记表（运行期间，仅界面进程主线程）

| 字段 | 说明 |
| --- | --- |
| 项 | （控件或对象的弱引用、属性名、键）或（字符串列表的弱引用、键列表） |
| 回调 | `connect_changed` 注册的闭包，用于有变量、需要整体重画的地方 |

不变量：

- **I21** 弱引用：控件销毁后对应项在下一次刷新时丢弃，不延长控件寿命。
- **I22** 登记表只在主线程用（`thread_local`），GTK 对象本来就只能在主线程碰。

### E10 macOS 权限说明（静态文件；`build-aux/macos/<tag>.lproj/InfoPlist.strings`）

| 字段 | 说明 |
| --- | --- |
| 三行 | `"NSInputMonitoringUsageDescription" = "…";`、`"NSAppleEventsUsageDescription" = "…";`、`"NSLocalNetworkUsageDescription" = "…";` |

不变量：**I23** 18 份都存在，内容与该语言 `shell.ftl` 里 `macos-usage-input-monitoring`、`macos-usage-apple-events`、`macos-usage-local-network` 三条完全一致（K13）。

## 3. 状态变化

### 3.1 界面进程启动

```text
main.rs 读配置 → RunOptions.ui_language
  → i18n::init(choice)：算 system（逐项匹配系统语言列表）→ 查字体（E08）→ 算 effective
  → set_default_direction（阿拉伯语为从右往左）
  → 建主窗口、设置窗口、托盘 / 菜单栏（各自 bind / connect_changed）
```

### 3.2 用户在设置里换语言

```text
选中列表项 → i18n::set_choice(新 choice)
  → effective 变了？否：只发 Q16，结束
  → 是：generation + 1 → 方向 → 绑定登记表逐项重设 → 回调逐个调用（主窗口 refresh_all、托盘与菜单栏改标题、应用菜单重建、设置窗口的动态文字）
  → 发 Q16 SetUiLanguage(choice 的 tag 或 None)
后台收到 Q16 → 改内存里的 choice → 写配置（I14）→ 回 V12 UiLanguage
界面收到 V12 → 若与本进程的 choice 不同（例如后台写配置失败后回了旧值）→ 以 V12 为准再切一次，并弹一条"没能保存语言设置"的提示
```

### 3.3 后台进程

```text
启动 → 读配置 ui_language → i18n::init(choice)（不查字体）
收到 Q16 → set_choice → 之后的通知用新语言
同步（Sync）时 → 发 V12
```

### 3.4 查一条消息

```text
translate(key, args)
  → 当前线程里 effective 语言的包（按需建）→ 有这个键？是：格式化，返回
  → 否：英文包 → 有：返回英文（FR-012）
  → 否：返回键名并记 warn（只会在代码用了英文里没有的键时发生；K03 在测试阶段就拦下）
```

## 4. 与旧数据、旧版本的关系

- 旧配置没有 `ui_language`：等同"跟随系统"，与升级前的行为一致（升级前只有英文与简体中文；升级后系统是日语的用户会看到日语——这正是 US1 要的）。
- 新配置被旧版本读到：旧版本不认识 `ui_language`。`roamkey/src/config.rs` 约 183–184 行的 `ConfigToml` 只派生了 `Deserialize`，没有 `deny_unknown_fields`（[代码]），所以旧版本会忽略这个键、照常启动；旧版本若改写配置文件，这个键可能被丢掉 [未核实：没有读旧版本写配置的路径]，丢掉后等同"跟随系统"，不会出错。
- 繁体中文用户升级后从英文变成繁体中文；简体中文用户不变。
- 语言文件路径从 `roamkey-gtk/resources/i18n/` 变为 `roamkey-i18n/locales/`，`zh-CN.ftl` 拆进 `zh-Hans/` 下的区域文件；只是源码位置变化，用户感知不到。
