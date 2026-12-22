# 接口约定：界面支持 18 种语言

> 2026-12-22：开工前复查见 [kickoff.md](../kickoff.md)，其中 N1–N26 已采纳，与本文不一致处以它为准。

- 依据：`spec.md`、`research.md`、`data-model.md`
- 日期：2026-12-21；设计稿
- 编号：前后台请求 Q16、事件 V12 是本 feature 新增的（R05）；开工前 T002 复查 003、005 交付后是否已被占用，占用则顺延并同步改本目录文档。
- 本文件定下的名字（包名、路径、函数名、键名规则）是各工作包之间的约定，实施时不得各自改名；确实要改，先改本文件。

## 1. 语言代码、文件与打包

### 1.1 语言代码

18 种语言的代码、自称、英文名、方向见 `data-model.md` E01。代码同时用于：

| 用途 | 写法 | 例 |
| --- | --- | --- |
| 语言文件夹 | `roamkey-i18n/locales/<代码>/` | `locales/pt-BR/` |
| 配置值 | `ui_language = "<代码>"` | `ui_language = "zh-Hant"` |
| 前后台消息 | Q16、V12 里的字符串 | `Some("ja")` |
| macOS 本地化目录 | `build-aux/macos/<代码>.lproj/` | `build-aux/macos/zh-Hans.lproj/` |
| 截图工具 | `--lang <代码>` | `--lang ar` |
| Fluent 包的语言标识 | 同代码，交给 `unic-langid` 解析 | `zh-Hant` |

为兼容现有调用，截图工具与 `set_language_for_tests` 仍接受 `zh-CN`、`en-US` 等写法：它们按 2.3 的系统语言规则匹配后再用。

### 1.2 目录与区域文件

```text
roamkey-i18n/
├── Cargo.toml
├── glossary.toml                 # 术语表（第 6 节），只在测试里读
├── locales/
│   ├── en/
│   │   ├── main.ftl              # 首屏、主控端、被控端、画布、方块、选择与加入主控端（002、003 的文字都在这里）
│   │   ├── settings.ftl          # 设置窗口（window.ui、window.rs、window/imp.rs、release_shortcut.rs）与语言选项
│   │   ├── peers.ftl             # 每条连接的详情（client_row、key_row、client_object）
│   │   ├── dialogs.ftl           # 权限引导、锁屏恢复、指纹、授权询问、剪贴板隐私名单
│   │   ├── shell.ftl             # 托盘、菜单栏、macOS 应用菜单、lib.rs 里的提示、两条 macOS 权限说明
│   │   └── notify.ftl            # 后台发出的系统通知（001 的 X07、005 的通知）
│   ├── zh-Hans/                  # 同样 6 个文件
│   └── …                         # 共 18 个文件夹
└── src/
    ├── lib.rs                    # 第 4.1 节
    └── checks.rs                 # 第 7 节（#[cfg(test)]）
```

- 一个区域文件只归一个工作包写英文（plan 实施编排），这样第 3 轮各包加键互不冲突。
- 键在同一语言的 6 个文件里不得重复（K02）。
- 002 现有的 54 条全部进 `main.ftl`（含 `settings-open`、`settings-ask-before-join*` 两条，它们在主窗口里用）。

### 1.3 打进程序

- `roamkey-i18n/src/lib.rs` 用 `include_str!` 把 18 × 6 个文件编进二进制（用一个宏按 `Language::ALL` 与区域名展开，不手写 108 行）。
- 每个线程、每种语言的 `FluentBundle` 按需建一次，把该语言 6 个文件依次 `add_resource`；英文同样。
- `set_use_isolating(language.is_rtl())`：只有阿拉伯语在变量两侧加 U+2068 / U+2069（R08 第 5 条）。
- 语法错误或重复键：运行时记 `warn` 并跳过出错的条目（与现在 `build_bundle` 的做法相同）；测试阶段由 K01、K02 拦下。

## 2. 选择、匹配与回退

### 2.1 选择与实际语言

```rust
pub enum Choice { System, Fixed(Language) }
```

实际语言（`effective`）：`Fixed(x)` 且 `x` 在本进程可用 → `x`；否则跟随系统匹配出的语言，可用则用它；否则英语。界面进程的"可用"由字体检查决定（4.3）；后台进程全部可用。

### 2.2 一条消息的回退顺序

1. 实际语言里的这条消息；
2. 英语里的这条消息（FR-012）；
3. 键名本身，并记 `warn` 日志——只有代码用了英文里没有的键才会走到这里，K03 在测试里禁止这种情况。

格式化出错（例如缺变量）时 Fluent 仍会给出带占位的文字，记 `warn`，不回退。

### 2.3 系统语言 → 支持的语言

输入：`sys_locale::get_locales()` 给出的有序列表。逐项处理，第一个得到结果的就是答案；全部没有结果时为英语。

每一项的处理：

1. 去掉 `.` 或 `@` 之后的部分，`_` 换成 `-`，去掉首尾空白；按 BCP 47 解析，解析失败、空串、`C`、`POSIX` → 没有结果，看下一项。
2. 语言子标签为 `zh`：书写系统 `Hant` → `zh-Hant`；`Hans` → `zh-Hans`；没有书写系统时地区为 `TW`、`HK`、`MO` → `zh-Hant`，其余 → `zh-Hans`。
3. `pt` → `pt-BR`（不论地区）。
4. `in` → `id`。
5. 其余：语言子标签等于 18 种之一的代码的语言部分 → 该语言（`es-MX` → `es`，`de-CH` → `de`，`ar-EG` → `ar`）。
6. 都不是 → 没有结果。

必须有单元测试的例子（全部写进 `roamkey-i18n` 的测试）：

| 输入列表 | 结果 |
| --- | --- |
| `["ja-JP"]` | `ja` |
| `["sv-SE"]` | `en` |
| `["sv-SE", "de-DE"]` | `de`（D1） |
| `["zh-TW"]`、`["zh-Hant"]`、`["zh-Hant-HK"]`、`["zh_HK.UTF-8"]`、`["zh-MO"]` | `zh-Hant` |
| `["zh-CN"]`、`["zh-Hans"]`、`["zh-Hans-CN"]`、`["zh_CN.UTF-8"]`、`["zh"]`、`["zh-SG"]`、`["zh-hans-hk"]` | `zh-Hans` |
| `["pt-PT"]`、`["pt"]`、`["pt_BR.UTF-8"]` | `pt-BR` |
| `["es-MX"]`、`["es-419"]` | `es` |
| `["in-ID"]`、`["id"]` | `id` |
| `["C", "fr_FR.UTF-8"]` | `fr` |
| `[]`、`[""]`、`["!!!"]` | `en` |
| `["en-GB", "ja"]` | `en` |

## 3. 键与文字的写法

### 3.1 键名

- 只用小写字母、数字、连字符；以字母开头；全工作区唯一。
- 形如 `<画面或用途>-<含义>`。前缀约定：

| 前缀 | 用在 | 区域文件 |
| --- | --- | --- |
| `home-`、`host-`、`controlled-`、`choose-`、`stranger-`、`reconnect-`、`device-`、`tile-`、`arrange-`、`follow-`、`takeover-`、`os-`、`app-title` | 主窗口与画布（沿用 002 的键名，不改名） | `main.ftl` |
| `settings-`（除 `main.ftl` 里已有的三条）、`shortcut-`、`language-` | 设置窗口、释放快捷键、语言选项 | `settings.ftl` |
| `peer-` | 连接详情 | `peers.ftl` |
| `perm-`、`lock-`、`fingerprint-`、`authorize-`、`privacy-` | 各个小窗口 | `dialogs.ftl` |
| `tray-`、`menu-`、`toast-`、`macos-usage-` | 托盘、菜单栏、应用菜单、`lib.rs` 的提示、权限说明 | `shell.ftl` |
| `notify-` | 后台通知 | `notify.ftl` |

- 同一句英文出现在两处、含义也相同时共用一个键（例如 "Send files" 在 `client_row.ui` 与 `key_row.ui`），放在第一个用到它的区域文件里。
- 键名一经冻结（T002 之后）不得随意改；改名等于删一条加一条，18 种语言都要跟着改。

### 3.2 消息的写法（英文作者与译者都要遵守）

1. **整句一条**：不用 `format!` 拼接翻译出来的片段，不把一句话拆成几个键再拼。可以拼的只有"整句 + 计算机名等变量"。003 的无障碍标签"{name}，在主控端{position}，{status}"例外地由三个整句片段组成：`position`、`status` 各自是完整的短语键，组合本身也是一条带三个变量的消息。
2. **数量**：统一用变量 `$n`（第二个数量用 `$m`），按数量分支写在一条消息里：

   ```ftl
   home-found-count =
       { $n ->
           [one] Found { $n } computer
          *[other] Found { $n } computers
       }
   ```

   默认分支一律是 `*[other]`。
3. **变量名**：计算机名 `$name`，地址后缀 `$suffix`，地址 `$addr`，文件名或数量 `$what`，大小 `$size`，原名 / 新名 `$from` / `$to`，权限缺几项 `$n`。英文注释里写明每个变量是什么。
4. **引号**：包住计算机名的引号按各语言习惯：英文与中文用弯引号 “ ”，德语 „ “，法语 « »（引号内侧加不换行空格），日语「 」，其余由译者按该语言的通常写法，同一语言内一致（术语表里有一条 `quote` 规定）。
5. **标记**：值里不写 Pango 标记；需要斜体、颜色的地方由代码在 `tr!` 的结果外面包标记，并对结果做 `glib::markup_escape_text`（K12）。
6. **品牌名**：英文写 "RoamKey"；简体中文写"漫键"、繁体中文写"漫鍵"；其余语言原样 "RoamKey"（FR-011、K09）。
7. **按键名**：Control、Shift、Option、Command、Alt、Super、Esc、Return 按术语表（第 6 节，D11）。
8. **方向词**：画布与排列相关的"左、右、上、下"一律指实际方位，阿拉伯语里也不镜像（D8）。
9. **不翻译的内容**见第 5 节。

### 3.3 英文文件里的注释

```ftl
## 区域内的小节标题（两个 #，可选）

# 在哪里出现、什么时候出现；变量说明。（一个 #，紧贴消息，给译者看）
# max-chars: 24
tray-open = Open RoamKey
```

- 说明注释：一个 `#` 开头、紧贴消息，Fluent 把它当作这条消息的注释。每条英文消息都要有（K14 只检查是否存在，不检查内容）。
- 长度预算：`# max-chars: N`，见 `data-model.md` E05；只加在第 7.3 节测量覆盖不到的地方。
- 非英文文件不写说明与预算（I5）；只允许文件头的说明与 7.2 的状态行。

### 3.4 中文稿的来源

- 001–003、005 contracts 里已有中文稿的，`zh-Hans` 直接用中文稿（002 的 54 条与现在 `zh-CN.ftl` 一致）。
- 没有中文稿的（R02.1、R02.2 的旧界面文字），由 `zh-Hans` 的翻译包按术语表翻译。

## 4. 新增与改动的接口

### 4.1 `roamkey-i18n`（新包，`roamkey-i18n/src/lib.rs`）

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Language { En, ZhHans, ZhHant, Es, Ar, Id, PtBr, Fr, Ja, Ru, De, It, Nl, Pl, Tr, Vi, Ko, Hi }

impl Language {
    pub const ALL: [Language; 18];                 // FR-001 的顺序
    pub fn tag(self) -> &'static str;              // "en"、"zh-Hans"、"pt-BR" …
    pub fn from_tag(tag: &str) -> Option<Language>; // 只认 ALL 里的代码，大小写不敏感
    pub fn autonym(self) -> &'static str;
    pub fn english_name(self) -> &'static str;
    pub fn is_rtl(self) -> bool;
    pub fn needs_font_check(self) -> bool;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Choice { #[default] System, Fixed(Language) }

impl Choice {
    /// 配置值 → 选择：None → System；认得的代码 → Fixed；认不出 → System（调用方记 warn）。
    pub fn from_config(value: Option<&str>) -> Choice;
    /// 选择 → 配置值：System → None。
    pub fn to_config(self) -> Option<&'static str>;
}

/// 2.3 节的单项匹配；纯函数。
pub fn match_locale(locale: &str) -> Option<Language>;
/// 2.3 节的列表匹配；纯函数。
pub fn pick_language<I, S>(locales: I) -> Language where I: IntoIterator<Item = S>, S: AsRef<str>;
/// 系统语言（第一次调用时取 sys_locale::get_locales() 并缓存）。
pub fn system_language() -> Language;

/// 进程级状态（RwLock）。`usable` 为 None 表示全部可用。
pub fn init(choice: Choice, usable: Option<&[Language]>);
pub fn set_choice(choice: Choice) -> bool;      // 返回实际语言是否变了
pub fn choice() -> Choice;
pub fn current_language() -> Language;          // 2.1 的 effective
pub fn generation() -> u64;

/// 回退顺序见 2.2。
pub fn translate_in(lang: Language, key: &str, args: Option<&fluent_bundle::FluentArgs>) -> String;
pub fn translate(key: &str, args: Option<&fluent_bundle::FluentArgs>) -> String;

/// 只给测试与开发工具用：按 2.3 的规则把 tag 当系统语言匹配后设为 Fixed。
pub fn set_language_for_tests(tag: &str);

pub use fluent_bundle::FluentArgs;            // 宏里用
```

- 现有 `roamkey-gtk/src/i18n.rs` 里的 `pick_language(&str) -> Language` 改名为 `match_locale` 并返回 `Option`，旧的测试随之改写（繁体中文的那几条预期从"英语"改为 `zh-Hant`）。
- `Language::En` 之外的旧名 `ZhCn` 改为 `ZhHans`。

### 4.2 `tr!` 宏

```rust
#[macro_export]
macro_rules! tr {
    ($key:expr) => { $crate::translate($key, None) };
    ($key:expr, $($name:ident = $value:expr),+ $(,)?) => {{
        let mut args = $crate::FluentArgs::new();
        $( args.set(stringify!($name), $value); )+
        $crate::translate($key, Some(&args))
    }};
}
```

- 键必须是字符串字面量（K03、K04 靠扫描字面量建立对应）。需要按枚举选键时，用 `match` 返回字面量键，例如 `match os { DeviceOs::MacOs => "os-macos", … }`。
- `roamkey-gtk` 里 `use crate::i18n::tr;` 的写法不变：`roamkey-gtk/src/i18n.rs` 里 `pub(crate) use roamkey_i18n::tr;`。
- 后台里写 `roamkey_i18n::tr!("notify-…", name = peer)`。

### 4.3 `roamkey-gtk/src/i18n.rs`（改为薄封装）

```rust
pub(crate) use roamkey_i18n::{tr, Choice, Language, current_language};

/// 启动时调用一次，在建任何窗口之前：查字体（E08）→ roamkey_i18n::init → 设方向。
pub(crate) fn init(choice: Choice);
/// 设置里换语言时调用：set_choice → 方向 → 登记表逐项重设 → 回调。返回实际语言是否变了。
pub(crate) fn switch(choice: Choice) -> bool;
/// 这台电脑能不能显示这种语言（E08）。
pub(crate) fn usable(lang: Language) -> bool;
/// 立即设一次 `property`，并在语言变化时重设。`obj` 用弱引用登记。
pub(crate) fn bind(obj: &impl IsA<glib::Object>, property: &'static str, key: &'static str);
/// 下拉框的选项：立即替换 `list` 的全部项，并在语言变化时重设；保持选中位置。
pub(crate) fn bind_string_list(list: &gtk::StringList, keys: &'static [&'static str]);
/// 语言变化后调用 `f`（在 `bind` 的项都重设之后）。返回的句柄丢弃时注销。
pub(crate) fn connect_changed(f: impl Fn() + 'static) -> ChangedHandle;
/// 按当前语言设 GTK 默认方向。
fn apply_direction();
/// 字体检查的纯函数部分：给定"能显示的字符"判定，返回可用语言。单元测试用。
fn usable_languages(covers: impl Fn(&str) -> bool) -> Vec<Language>;
```

- `dev_snapshot::set_language(tag)`（`roamkey-gtk/src/lib.rs` 约 96 行）改为调用 `roamkey_i18n::set_language_for_tests` 之后再 `apply_direction()`。
- 字体检查：对需要检查的语言，用默认字体描述加该语言的 `pango::Language`，从字体映射取字体集，逐字检查自称里的每个字符能否被覆盖；任一字符覆盖不到即判不可用。具体 Pango 调用由执行者定，但必须经 `usable_languages` 这个纯函数出结果。

### 4.4 后台的通知文字

- `roamkey/src/notify.rs`：`peer_unsupported_message(peer)` 改为 `tr!("notify-peer-unsupported", name = peer)`。`notify(message)` 签名不变；macOS 通知标题仍为 "RoamKey"。
- 005 的 `roamkey/src/file_transfer/failure.rs` 里各通知文字函数（005 contracts 4.3、第 8 节）改为经 `tr!` 取文字；`renamed_text` 的截断规则（005 contracts 第 8 节第 1–6 条）不变，但第一行与结尾行改为翻译后的文字，长度按翻译后的 UTF-16 单位计算。截断的单元测试至少对 `en`、`de`、`ar` 三种语言各跑一遍。
- 现有的 `drag.rs` 中文通知、`file_transfer/mod.rs` 英文通知若在 005 之后仍存在，一并改为键。`Failed to receive …: {e}` 这类拼系统错误原文的，改为"翻译的整句 + 原文放在变量 `$detail` 里"（D9）。
- 后台启动时（`roamkey/src/service.rs` 建服务处）调用 `roamkey_i18n::init(Choice::from_config(config.ui_language()), None)`。

### 4.5 托盘、菜单栏、应用菜单

| 位置 | 做法 |
| --- | --- |
| Windows（`windows_tray.rs` 约 370–372 行） | 菜单每次弹出时现建，`AppendMenuW` 的文字改为 `tr!("tray-open")`、`tr!("tray-quit")` 转成以 0 结尾的 UTF-16；阿拉伯语时菜单项加 `MFT_RIGHTORDER \| MFT_RIGHTJUSTIFY` |
| Linux（`linux_tray.rs` 约 144、153 行） | `menu()` 里用 `tr!`；在 `connect_changed` 里调 `ksni` 句柄的 `update` 让托盘宿主重新取菜单 |
| macOS 菜单栏（`macos_status_item.rs` 约 53–57 行） | 建菜单时用 `tr!` 的结果做 `NSString`（不能再用 `c"…"` 字面量）；保留两个菜单项的指针，在 `connect_changed` 里对它们 `setTitle:` |
| macOS 应用菜单（`lib.rs` 约 570–580 行 `setup_menu`） | 文字改为 `menu-file`、`menu-close-window`、`menu-quit`；在 `connect_changed` 里重新 `set_menubar` |

托盘提示文字 "RoamKey" 是品牌名，不翻译。

### 4.6 画布与从右往左

- 003 的画布控件（`roamkey-gtk/src/arrangement_canvas.rs`，以 003 交付后的实际文件为准）在构造时 `set_direction(gtk::TextDirection::Ltr)`；画布的坐标换算、命中判断、方向键处理不看文字方向。
- 方块（`device_tile.rs`）内部的标签不显式设方向，随默认方向对齐。
- 画布外面的按钮、提示、菜单随默认方向镜像。
- 003 的"左移一格 / 右移一格"等菜单项与方向键：动作按实际方位，文字按 3.2 第 8 条翻译（D8）。

### 4.7 设置里的语言选项

- 位置：设置窗口（`window.ui`）"General"一组的**第一行**，一个 `AdwComboRow`（D3）。
- 标题键 `language-title`（English: "Language"）；无说明文字。
- 选项：第一项 `language-follow-system`（English: "Same as System"），其后按 `Language::ALL` 的顺序，每项显示 `autonym()`，不随界面语言变；这台电脑不可用的语言显示 `english_name()`，并在该项下方（或作为该项的副标题）显示 `language-font-missing`（English: "This computer has no font for this language"），不可选。
- 选中后：`i18n::switch(choice)`，然后发 Q16。
- 收到 V12 时，下拉框选中项同步为 V12 的值（不触发再次发送）。

### 4.8 前后台消息（`roamkey-ipc/src/lib.rs`）

| 编号 | 名称 | 方向 | 内容 | 何时 |
| --- | --- | --- | --- | --- |
| Q16 | `FrontendRequest::SetUiLanguage(Option<String>)` | 界面 → 后台 | 代码；`None` 表示跟随系统 | 用户在设置里换语言 |
| V12 | `FrontendEvent::UiLanguage { language: Option<String>, answer: bool }` | 后台 → 界面 | 配置里保存的值；`answer` 为真表示这是对 Q16 的回答 | 同步时（`answer: false`）；处理完 Q16 后（`answer: true`） |

- 用字符串而不是枚举：`roamkey-ipc` 不依赖 `roamkey-i18n`，新旧版本之间多出的代码也能原样传。
- 界面进程里逐个列举 `FrontendEvent` 的地方（`roamkey-gtk/src/lib.rs` 的 `needs_settings_window`、`dispatch_event`，以 005 交付后的位置为准）都要处理 V12；后台逐个列举 `FrontendRequest` 的地方（`roamkey/src/service.rs` 的 `handle_frontend_request`）要处理 Q16。
- 不改网络协议。

### 4.9 配置文件

```toml
ui_language = "ja"   # 可选；缺省为跟随系统
```

`roamkey/src/config.rs`：

```rust
pub fn ui_language(&self) -> Option<String>;          // 原样返回字符串，解释交给 Choice::from_config
pub fn set_ui_language(&mut self, value: Option<&str>); // None 时删掉这个键
```

### 4.10 界面进程的启动参数

```rust
pub struct RunOptions {
    pub hidden: bool,
    /// 配置里的 ui_language，原样传入；None 表示跟随系统。
    pub ui_language: Option<String>,
}
```

`RunOptions` 因此不再是 `Copy`（去掉 `Copy` 派生，保留 `Clone`、`Default`）。`roamkey/src/main.rs` 约 131–133 行构造它的地方补上 `ui_language: config.ui_language()`。

### 4.11 开发工具

- `cargo run -p roamkey-gtk --example ui_snapshot -- <画面> <out.png> [--lang <代码>]`：`--lang` 接受 18 个代码（以及 1.1 末尾说的旧写法）。
- `cargo run -p roamkey-gtk --example ui_snapshot -- --all-langs <目录> [<画面>…]`：对给定画面（不给就是全部）各出 18 张，文件名 `<画面>-<代码>.png`。
- `cargo run -p roamkey-gtk --example ui_selftest`：在现有检查之后加两组，输出行的前缀分别是 `layout` 与 `switch`（7.3）；`SUMMARY` 一行照旧。可以用 `--only layout`、`--only switch` 只跑一组。

## 5. 不翻译的内容（D9）

| 内容 | 例 |
| --- | --- |
| 品牌名 | RoamKey（中文界面里写"漫键 / 漫鍵"） |
| 计算机名、IP 地址、地址后缀、端口号、版本号、提交号、证书指纹 | `sample-office-pc`、`192.0.2.23`、`.23`、`4252`、`0.17.1` |
| 系统名 | macOS、Windows、Linux（键 `os-*` 的值在 18 种语言里都与英文相同，加入 K07 白名单） |
| 协议与服务名 | mDNS、Bonjour、`_roamkey._udp.local.`、SHA-256、IP、DNS、TLS、Wi-Fi |
| 单位 | ms、px |
| 系统给出的原始错误信息 | 端口被占用时操作系统返回的错误文字，放在变量 `$detail` 里，外面的说明句翻译 |
| 命令行输出、日志 | FR-015 |

## 6. 术语表

### 6.1 文件格式（`roamkey-i18n/glossary.toml`）

```toml
[[term]]
id = "host"
note = "连接键盘鼠标、控制其他电脑的那一台（主控端）。不指网络里的'主机名'。"
en = ["host"]
skip = []                      # 不检查的键，写明原因的注释放在上一行
[term.forms]
en = ["host"]
zh-Hans = ["主控端"]
zh-Hant = ["主控端"]
de = ["Hauptcomputer*"]        # * 结尾：前缀匹配，覆盖 Hauptcomputers 等变形
ru = ["основн* компьютер*"]    # 空格两侧各自前缀匹配，按顺序出现即可
# … 18 种语言都要有
```

- `forms` 的第一项是基本形，译者优先用它；其余是允许的变形。
- 匹配不区分大小写；中文、日文、韩文按子串匹配，其余语言按词边界匹配。
- 除下表的核心术语外，T028 还要把以下概念补进术语表：computer（电脑）、arrange（排列）、canvas（画布）、connect / connected（连接 / 已连接）、settings（设置）、permission（权限）、Accessibility（辅助功能，macOS 系统里的名称，按各语言 macOS 的官方叫法）、Input Monitoring（输入监控，同上）、fingerprint（指纹）、release（释放）、shortcut（快捷键）、files（文件）、Control / Shift / Option / Command / Alt / Super / Esc / Return（按键名，D11）、quote（引号写法，`forms` 填该语言的一对引号）。

### 6.2 核心术语（固定译法）

T028 定稿（2026-12-22），以 `roamkey-i18n/glossary.toml` 每条 `forms` 的第一项为准（共 36 条，下面只列最常用的 8 条）；译法由 AI 完成，没有母语者审读（FR-014）。

| 概念（中文） | English | 繁體中文 | Español | العربية | Bahasa Indonesia | Português (Brasil) | Français | 日本語 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 主控端 | host | 主控端 | equipo principal | الكمبيوتر الرئيسي | komputer utama | computador principal | ordinateur principal | メインPC |
| 被控端 | controlled computer | 被控端 | equipo controlado | الكمبيوتر المتحكَّم به | komputer yang dikendalikan | computador controlado | ordinateur contrôlé | サブPC |
| 允许 | Allow | 允許 | Permitir | السماح | Izinkan | Permitir | Autoriser | 許可 |
| 忽略 | Ignore | 忽略 | Ignorar | تجاهل | Abaikan | Ignorar | Ignorer | 無視 |
| 发现 | Discover | 搜尋 | Buscar | بحث | Temukan | Procurar | Rechercher | 検出 |
| 剪贴板 | clipboard | 剪貼簿 | portapapeles | الحافظة | papan klip | área de transferência | presse-papiers | クリップボード |
| 断开 | Disconnect | 中斷連線 | Desconectar | قطع الاتصال | Putuskan | Desconectar | Déconnecter | 切断 |
| 设置 | Settings | 設定 | Configuración | الإعدادات | Pengaturan | Configurações | Réglages | 設定 |

| 概念（中文） | Русский | Deutsch | Italiano | Nederlands | Polski | Türkçe | Tiếng Việt | 한국어 | हिन्दी |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 主控端 | основной компьютер | Hauptcomputer | computer principale | hoofdcomputer | komputer główny | ana bilgisayar | máy tính chính | 메인 PC | मुख्य कंप्यूटर |
| 被控端 | управляемый компьютер | gesteuerter Computer | computer controllato | bestuurde computer | komputer sterowany | kontrol edilen bilgisayar | máy tính được điều khiển | 서브 PC | नियंत्रित कंप्यूटर |
| 允许 | Разрешить | Erlauben | Consenti | Toestaan | Zezwól | İzin ver | Cho phép | 허용 | अनुमति दें |
| 忽略 | Игнорировать | Ignorieren | Ignora | Negeren | Ignoruj | Yoksay | Bỏ qua | 무시 | अनदेखा करें |
| 发现 | Найти | Suchen | Cerca | Zoeken | Wyszukaj | Bul | Tìm | 찾기 | खोजें |
| 剪贴板 | буфер обмена | Zwischenablage | appunti | klembord | schowek | pano | bảng nhớ tạm | 클립보드 | क्लिपबोर्ड |
| 断开 | Отключиться | Trennen | Disconnetti | Verbreken | Rozłącz | Bağlantıyı kes | Ngắt kết nối | 연결 해제 | डिस्कनेक्ट करें |
| 设置 | Настройки | Einstellungen | Impostazioni | Instellingen | Ustawienia | Ayarlar | Cài đặt | 설정 | सेटिंग्स |

说明：

- 英文里"被控端"在现有文字中没有单独出现（例如 `controlled-status` 是 "Connected to the host"）；术语表照样收录，供以后的文字与其他语言使用。
- 日语、韩语定稿时由"ホスト / クライアント""호스트 / 클라이언트"改为"メインPC / サブPC""메인 PC / 서브 PC"，两种语言一起改。
- "电脑"在每种语言里只用一个词（例如阿拉伯语统一为 كمبيوتر）；"主控端"不用本语言里表示"服务器"的词。
- 有词形变化的语言在 `forms` 后面列出可接受的变形；它们只用来放过正确的句子，不是可以任选的别的译法。

### 6.3 术语表定稿的产出格式

T028 交付 `roamkey-i18n/glossary.toml` 一个文件：每个术语一个 `[[term]]`，18 种语言的 `forms` 齐全，`note` 用中文写清含义与易混淆处；文件能被 K08 读入。另把核心术语的 18 种语言对照表追加到本节 6.2（只改中英文以外的列）。

## 7. 自动检查

### 7.1 规则（`roamkey-i18n/src/checks.rs`，`cargo test -p roamkey-i18n`）

每条失败时的输出都写明"语言代码、区域文件、键"，必要时加上原文与译文。

| 编号 | 规则 |
| --- | --- |
| K01 | 18 × 6 个文件都能被 `fluent-syntax` 无错解析；UTF-8、无 BOM |
| K02 | 每种语言的键集合等于英文的键集合（列出多的与少的）；同一语言里键不重复 |
| K03 | 扫描 `roamkey-gtk/src`、`roamkey/src` 下非测试代码里 `tr!("…"`、`bind(…, "…")`、`bind_string_list` 键数组里的字面量键：每个都在英文里 |
| K04 | 英文里的每个键都被 K03 扫到至少一次；例外：`macos-usage-*`（由 K13 使用） |
| K05 | 每条消息、每种语言用到的变量名集合与英文相同（含各分支里用到的） |
| K06 | 按数量分支的选择表达式：分支键只能是该语言对 0–1000 的整数会产生的类别（用 `intl_pluralrules` 逐个求出）；英文按 `$n` 或 `$m` 分支的消息，译文要么不分支（该语言整数只有一类时），要么覆盖这些类别中除默认分支以外的全部；默认分支是 `*[other]` 或该语言整数会产生的某一类 |
| K07 | 非英语里整条与英文完全相同的，判失败，白名单：`os-*`、`app-title`（除中文外）以及第 5 节的纯技术内容；`zh-Hans`、`zh-Hant`、`ja`、`ko`、`ru`、`ar`、`hi` 的译文里出现由 4 个及以上 ASCII 字母组成、且不在白名单（第 5 节的词、术语表里该语言 `forms` 含 ASCII 的词）里的单词，判失败 |
| K08 | 术语：英文消息里出现某术语（按整词，不分大小写）且键不在该术语的 `skip` 里，则同一键的译文里至少出现该语言的一个 `forms` |
| K09 | 品牌名：英文含 "RoamKey" → `zh-Hans` 含"漫键"、`zh-Hant` 含"漫鍵"、其余含 "RoamKey"；非中文的语言不含"漫键""漫鍵" |
| K10 | 有 `# max-chars: N` 的消息，每种语言、每个分支，变量按 6 个字符计，字符数不超过 N |
| K11 | `roamkey-gtk/resources/*.ui` 里 `label`、`title`、`subtitle`、`tooltip-text`、`tooltip-markup`、`placeholder-text`、`description`、`text` 属性与 `<item>` 的内容只能是空、纯数字、`…`、`—`；不得再出现 `translatable="yes"` |
| K12 | 译文里不含 `<`、`>`、`&` |
| K13 | `build-aux/macos/<代码>.lproj/InfoPlist.strings` 18 份都在，每份恰好三行，值与该语言 `shell.ftl` 里 `macos-usage-input-monitoring`、`macos-usage-apple-events`、`macos-usage-local-network` 完全一致（按 `.strings` 的转义规则比对 `"` 与 `\`） |
| K14 | 英文文件里每条消息都有说明注释 |
| K15 | 运行时回退：随便取一个键，把它从某种语言的包里拿掉（测试里构造），`translate_in` 返回英文；英文也没有时返回键名（只在这个测试里允许） |

### 7.2 翻完之前怎么跑测试（`004-R3`）

第 1 轮建好 18 个语言文件夹，非英语的文件只有文件头与一行 `# status: pending`。在第 4 轮收口任务之前：

- K02、K05–K10、K12、K13 跳过带 `# status: pending` 的文件（只检查已经有的条目不出错），跳过逻辑旁边写注释 `// 004-R3`。
- 每个翻译包翻完自己的语言后删掉自己文件里的状态行，自己的语言立刻受全部检查约束。
- 收口任务（T042）删除跳过逻辑与全部 `004-R3` 标记；之后 `grep -rn "004-R3"` 与 `grep -rn "status: pending" roamkey-i18n/locales` 都必须没有结果。

### 7.3 版面测量（`roamkey-gtk/examples/ui_selftest.rs` 的 `layout` 组与 `switch` 组）

`layout` 组，对 18 种语言逐一：

| 编号 | 画面 | 规则 |
| --- | --- | --- |
| G01 | 首屏、首屏（没有网络）、首屏（多台主控端）、首屏（陌生主控端）、首屏（重新连接） | 所有设了省略的标签 `layout().is_ellipsized()` 为假；400 宽时内容自然高度不超过 500 |
| G02 | 被控端（已连接、主控端离线、等待主控端连接与"允许"提示） | 同 G01 |
| G03 | 主控端（发现中、找到 n 台、"发现了新电脑"一栏一台与两台、画布 4 台、方块菜单） | 设了省略的标签不省略；白名单：方块与列表里的计算机名标签 |
| G04 | 设置窗口（展开一条外连、一条入站）、剪贴板隐私、指纹、权限引导（四种状态）、锁屏恢复（三种状态） | 设了省略的标签不省略 |
| G05 | 阿拉伯语 | 主窗口与设置窗口的方向为从右往左；画布控件的方向为从左往右；方块在画布上的横坐标与英语时相同 |

`switch` 组：

| 编号 | 规则 |
| --- | --- |
| S01 | 从英文依次切到 `ar`、`ja`、`de`、跟随系统：每次切换后，设置窗口与主窗口里所有经 `bind` 绑定的属性都等于新语言的 `tr!` 结果；主窗口当前页的标签文字都来自新语言 |
| S02 | 每次切换从调用 `i18n::switch` 到返回、再跑完一轮主循环的用时，不超过 1 秒（SC-004） |
| S03 | 切换发出且只发出一条 Q16，内容是新语言的代码（跟随系统时为 `None`） |
| S04 | 收到 V12 后下拉框选中项同步，且不再发 Q16 |

## 8. 本 feature 新增的界面文字

| 键 | 区域 | English | 简体中文 |
| --- | --- | --- | --- |
| `language-title` | settings | Language | 语言 |
| `language-follow-system` | settings | Same as System | 跟随系统 |
| `language-save-failed` | settings | Couldn't save the language setting | 没能保存语言设置 |
| `macos-usage-input-monitoring` | shell | （沿用 `build-aux/macos-lsui-element.plist` 现有英文） RoamKey needs Input Monitoring access to capture keyboard and mouse input and forward it to remote machines on your network. | 漫键需要“输入监控”权限，才能读取键盘和鼠标操作并转发给局域网里的其他电脑。 |
| `macos-usage-apple-events` | shell | （沿用现有英文） RoamKey uses Apple Events to deliver synthesized keyboard and mouse events to the system. | 漫键通过 Apple 事件把模拟的键盘和鼠标操作交给系统。 |
| `macos-usage-local-network` | shell | RoamKey finds and connects to your other computers on the local network. Without this access it can't find any of them. | 漫键要在局域网里寻找并连接你的其他电脑。不允许的话，一台电脑也找不到。 |

旧界面（R02.1、R02.2）搬进 `.ftl` 时**英文原样照搬**，不借机改写；发现英文本身有问题（例如 "Hostname &amp; Port" 的转义），只修转义，不改措辞，并在交接说明里列出。

## 10. 实现后回写（2026-12-22，托管推导，用户没有看过）

以本节为准，前文与此不同的地方已被取代。

- **4.7 缺字体的语言**：不列进语言列表，而不是灰掉并注明原因；`language-font-missing` 这个键不存在。配置里已经存着这种语言时才列出，用英文名显示。原因：`AdwComboRow` 的单项不能单独置灰，做一个假的灰项反而可以被选中。
- **V12 带 `answer`**：同步也会广播旧值，若恰好在 Q16 之后、回答之前到达，会被误判为"没能保存"。只有 `answer: true` 才减少待答数、才能判定保存失败；有待答时忽略 `answer: false` 的值。
- **第 8 节"英文原样照搬"的例外**：`fingerprint-explain`（原文让人以为要填本机的指纹）；`toast-device-connected`、`toast-device-entered`、`settings-hostname-unknown`（首字母大写）；`peer-no-ip-tooltip`（写明是对方电脑）；`settings-port-failed`（加上"端口没有改动"）；名字为空时各通知改用单独的整句；`notify-failed-not-accepted`、`notify-failed-not-sent`、`notify-failed-read`、`notify-discarded-*` 的措辞理顺，意思不变。
- **提示条**：文字放不下时换行（原来末尾省略，英文也这样）。
