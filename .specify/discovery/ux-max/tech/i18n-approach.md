# 004 多语言：技术选型调研

> 调研报告原文，2026-12-21 由只读子代理（Opus（general-purpose））读代码后给出，未改动任何文件。
> 这是技术调研资料，不是需求，也不是已采纳的方案。主 Agent 只抽查了其中一部分；被采纳的决定以各 feature 的 `research.md` 和 `plan.md` 为准。
> 文中的行号是调研当时（提交 `122b5ad`）的位置，会随代码变化。

## 推荐结论

推荐**方案 B：Fluent（`fluent-bundle`），18 份 `.ftl` 用 `include_str!` 编进程序**。界面文字一律在 Rust 里经同一个 `tr!` 宏设置，.ui 不写用户可见文字。现在重做界面时先做一个只读英文表的 `tr!`，等 004 交付时只需补 `.ftl` 文件，调用点不用改。

## 1. gettext 现状（事实）

- .ui 里的 `translatable="yes"` 由 GtkBuilder 在**构建控件时**调用 `g_dpgettext` 翻译，用哪个域由 `<interface domain=…>` 或 `Builder::set_translation_domain` 决定（`gtk4-0.9.7/src/auto/builder.rs:286`）。gtk4-rs 0.9 和 glib 0.20 都**没有封装 `bindtextdomain`/`textdomain`**（在依赖源码里搜不到），只有 `glib::dgettext`/`dngettext`（`glib-0.20.12/src/auto/functions.rs:142,152`）。走 gettext 的话，要么引入 `gettext-rs`，要么自己写 FFI。
- macOS 上，Homebrew 的 libglib 依赖 `/opt/homebrew/opt/gettext/lib/libintl.8.dylib`（本机 `otool -L` 结果），`copy-macos-dylib.sh` 会递归把它拷进包。旧的发布产物 `target/distribution/3ee6f5b/frameworks-homebrew/libintl.8.dylib` 证实已经带上了。
- Windows：gvsbuild 的 glib-base 依赖 gettext，会产出 `intl.dll`（[gvsbuild gettext.py](https://raw.githubusercontent.com/wingtk/gvsbuild/main/gvsbuild/projects/gettext.py)）。`release.yml:139` 会拷走 bin 下所有 dll，所以也带上了。
- 但两个平台都**没有拷 `share/locale`**（`copy-macos-dylib.sh:136-171` 只拷 schemas、gtk-4.0、icons 三项；`release.yml:139` 只拷 dll）。所以 GTK 和 libadwaita 自带的文字（输入框右键菜单等）现在都只能是英文。

## 2. 三种方案对比

| 维度 | A gettext | B Fluent 内嵌 | C 混合 |
|---|---|---|---|
| 打包负担 | 三个系统的包和 flatpak、nix、aur 都要放 locale 目录，还要按程序所在位置 `bindtextdomain`；构建需要 msgfmt | 零，全在二进制里 | 同 A |
| 不重启切换 | 构建时已翻译的控件要重建；切语言要在运行时改 `LANGUAGE` 环境变量，而在多线程的 tokio 进程里 `setenv` 不安全，GNU libintl 还要使缓存失效（推断） | 发"语言已变"信号，各控件重新设置文字即可 | 两套机制都要做 |
| 单复数 | .po 的 Plural-Forms 能处理 | 用 CLDR 规则（intl_pluralrules），阿拉伯语 6 类、俄语和波兰语 few/many 都支持 | 两套 |
| 带变量句子 | 要配合 format，容易拼接出错 | 原生 `{ $name }`，变量两侧默认自动加 Unicode 隔离符，正好满足 FR-011 和 US4-3 | — |
| 缺译回退 | msgid 本身就是英文 | 代码里先查当前语言，查不到再查英文 | — |
| 发布前检查 | 用 msgfmt --statistics | 写一个 cargo test，比对各语言的消息 id 集合和变量名 | 两套 |
| .ui 改动 | 最小 | 87 处 `translatable` 都要移到 Rust；不过主窗口反正要因 002、003 重写 | 小 |
| 托盘和菜单栏 | 都是原生菜单，文字本来就在 Rust 里，gettext 覆盖不到 | 统一处理 | — |

许可证：`fluent-bundle`、`sys-locale` 是 MIT/Apache-2.0（[sys-locale](https://docs.rs/sys-locale)），`gettext-rs` 是 MIT，但它附带的 GNU gettext 是 LGPL。这些都与 GPL-3.0-or-later 兼容。

需要注意：`tinystr` 是 Unicode-3.0 许可，而 `deny.toml:104-111` 的白名单里没有它。这一点**现在就已经不合规**，因为 Cargo.lock:3847 已经通过 icu 引入了 tinystr。另外 CI 里没找到运行 cargo-deny 的步骤。

阿拉伯语从右往左（RTL）：启动时和切换语言时调用 `gtk::Widget::set_default_direction(TextDirection::Rtl)`，再对画布控件显式调用 `set_direction(TextDirection::Ltr)`。按绝对坐标绘制的画布本来就不会被镜像（推断）。这部分与选哪种翻译方案无关。

## 3. 系统语言探测

推荐 `sys-locale::get_locales()`，它在 macOS 上读 CFLocale 首选语言，在 Windows 上读 GetUserPreferredUILanguages，在 Linux 上读 LANGUAGE/LC_*/LANG（推断）。取回的列表按顺序逐项匹配：

- 带 `Hant` 的，或地区是 TW、HK、MO 的，归繁体中文；其余 `zh` 归简体。Windows 通常只返回 `zh-TW` 这类不带书写系统的值。
- `pt-*` 一律归 pt-BR；其他语言去掉地区后缀后按主语言匹配。
- 都匹配不上就用英语。

## 4. macOS 权限说明多语言

应用包里需要 `Contents/Resources/<lang>.lproj/InfoPlist.strings`，内容形如 `NSInputMonitoringUsageDescription = "…";`。lproj 目录名用 zh-Hans、zh-Hant、pt-BR、ar 等，同时在 plist 里补 `CFBundleLocalizations`。

cargo-bundle 的 README 里没有 macOS 本地化选项（[cargo-bundle](https://github.com/burtonageo/cargo-bundle)）。它放资源时会保留源路径，`..` 会被改成 `_up_`（`roamkey/Cargo.toml:122-125`）。建议沿用拷菜单栏图标的做法：在 `copy-macos-dylib.sh` 里签名（:182）之前把 lproj 目录拷进去。

## 5. 现在重做界面时的写法约定

1. 在 `roamkey-gtk/src/i18n.rs` 提供 `tr!("id")` 和 `tr!("id", count = n, name = s)`，英文写在 `roamkey-gtk/i18n/en.ftl`。现在只加载英文，004 再补 17 种语言。
2. **.ui 里不写用户可见文字**：不写 label、title、tooltip、placeholder，也不再用 `translatable`。.ui 只描述结构和 id。
3. 每个自定义控件实现 `fn retranslate(&self)`，所有文字都在这里设置。它在 `constructed()` 里调用一次，以后订阅全局的"语言变了"信号再调用。没有固定控件的动态文字（提示、通知）在生成时调 `tr!`，不要缓存成 String。
4. id 用"画面-用途"的 kebab-case 写法，例如 `home-status-connected`。不准拼接句子，不准用 `format!` 组装翻译出来的片段。带数量的句子写成一整条：
   `home-connected = { $count -> [one] Connected to { $count } computer *[other] Connected to { $count } computers }`
5. 核心术语用 Fluent 的 term 写法（`-host = Host`），引用时写 `{ -host }`，这就是 FR-014 要的术语表。
6. 计算机名、IP 一律作为变量传入，不放进 id 也不放进译文。品牌名 RoamKey 直接写在译文里。
7. 命令行输出和日志不使用 `tr!`（FR-015）。

## 6. 风险与未确认事项

- GTK 和 libadwaita 内置文字的翻译需要额外打包它们的 .mo 文件，并在 GTK 初始化前设置语言，而且不能在运行中切换。这部分没有验证，可能需要在验收时豁免。
- Fluent 插入的隔离符在 Windows 托盘提示里会不会显示成方框，未确认。可以对这类字符串关闭隔离。
- 我没有真机核对过 `sys-locale` 在 Windows 繁体中文系统上的实际返回值，也没核对它是否反映 macOS 里按应用单独设置的语言。
- `InfoPlist.strings` 用 UTF-8 编码能否被接受，以及加了它之后需不需要重新签名才生效，未验证。
- `deny.toml` 缺 Unicode-3.0 的问题与本项选型无关，但一旦开启 cargo-deny 检查就会报错。
