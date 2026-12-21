# Implementation Plan: 界面支持 18 种语言

**Branch**: `004-i18n-18-languages`（仅作 feature 标识；实际在当前分支 `fix/macos-stale-modifiers-double-click` 上开发） | **Date**: 2026-12-21 | **Spec**: `specs/004-i18n-18-languages/spec.md`

**Input**: Feature specification from `specs/004-i18n-18-languages/spec.md`（已由用户确认，2026-12-21「1 现在开发」）

**状态**：设计稿，未经独立复核。行号一律写成"约 N 行"，以 2026-12-21 的工作区为准（提交 `e2abb97` 加未提交改动：002 的"允许 / 忽略"修订尚未提交）。交付顺序 001 → 002 → 003 → 005 → 004：本 feature 在 **005 全部提交、验收记录写完之后**才开工，开工前由 T002 对照那时的代码复查本文、contracts 与 tasks。末尾列出 8 条设计取舍（C1–C8，主 Agent 已于 2026-12-21 全部采纳）与 2 条待用户决定的事项。

## Summary

让界面按系统语言自动显示 18 种语言之一，可以在设置里手动换、立即生效并记住；阿拉伯语整体从右往左但画布不翻转；缺翻译时显示英文；发布前有自动检查。

做法：

- **引擎不换，挪个地方**：沿用 002 引入的 Fluent 与 `include_str!`（research R01），把它从 `roamkey-gtk` 挪进新的小包 `roamkey-i18n`，让不带界面的后台也能翻译通知（R06）。不新增第三方包。
- **语言文件**：`roamkey-i18n/locales/<代码>/` 下按区域分 6 个文件（首屏与主窗口、设置、连接详情、小窗口、托盘与菜单、通知），18 种语言共 108 个文件（contracts 1.2）。分区域是为了第 3 轮各包加文字时互不冲突。
- **匹配与选择**：系统语言列表逐项匹配，中文分简繁、葡萄牙语归巴西、其余看语言子标签（R04）；选择存在后台配置的 `ui_language`，界面启动时直接读、运行中经新请求 Q16 与新事件 V12 与后台同步（R05）。
- **立即切换**：`.ui` 不再写文字，各窗口用 `bind` 把属性绑到键上，语言变化时统一重设；有变量的文字由各窗口整体重画（R07）。
- **从右往左**：阿拉伯语时设 GTK 默认方向，画布显式定为从左往右，计算机名与 IP 由 Fluent 的隔离符保持方向（R08）。
- **翻译与质量**：先定术语表，再按语言分 9 个包并行翻译，之后由没参与翻译的代理回译抽查；15 条自动检查写成 `cargo test`（K01–K15），版面由界面自测逐语言测量是否截断（contracts 第 7 节）。

## Technical Context

**Language/Version**: Rust 1.95.0（`rust-toolchain.toml` 固定）

**Primary Dependencies**: GTK 4（`gtk4` 0.9）、libadwaita 0.7、`fluent-bundle` 0.16.0、`unic-langid` 0.9.6、`sys-locale` 0.3.2；测试另用 `intl_pluralrules` 7.0.2、`fluent-syntax` 0.12.0、`toml` 0.8.23、`serde` 1.0.228。**全部是锁文件里已有的包，不新增第三方包**；新增的是工作区成员 `roamkey-i18n`（research R06、R14）。本机没有装 `cargo-deny`：改依赖的任务（T003、T004、T009、T011）由执行者对照 `Cargo.lock` 的差异与 `deny.toml` 人工核对许可证，写进交接说明。

**Storage**: 配置文件新增顶层键 `ui_language`（data-model E06）。语言文件编进二进制。

**Testing**: `cargo test --workspace`（`roamkey-i18n` 的检查 K01–K15 在其中）；界面自测 `cargo run -p roamkey-gtk --example ui_selftest`（新增 `layout`、`switch` 两组，contracts 7.3）；不显示窗口的截图工具 `cargo run -p roamkey-gtk --example ui_snapshot`（新增 18 种语言与 `--all-langs`）；Windows 打包机只跑 `roamkey-i18n` 与后台的交叉编译测试程序。

**Target Platform**: macOS（主要验证平台）、Windows 10 1809 及以上（只经打包机跑无界面部分）、Linux（只做单元测试与编译）。

**Project Type**: 桌面应用（后台进程加 GTK 界面进程）加命令行。

**Performance Goals**: 切换语言 1 秒内全部可见界面更新完毕（SC-004）；启动时多一次 Pango 字体查询，[推测] 在毫秒级。

**Constraints**:

- 只翻界面，不翻命令行与日志（FR-015），并把现有的中文日志改成英文。
- 不翻 GTK 自带的少量文字（D5，待用户决定）。
- 交付约定：验收通过后提交到当前分支，不推送、不打安装包。核对 macOS 权限说明时生成的测试用 `.app` 只在本机临时目录，不分发、核对后删除。
- 文档与验收记录里不写真实主机名、电脑名、地址、指纹、账号；示例用 `192.0.2.x`、`sample-*`。
- 白天不停、不干扰用户正在使用的 Mousehop；需要停掉它的实测（本 feature 只有托盘 / 菜单栏真机外观与 macOS 通知两项可能需要）放在夜里 3:00 之后或用户另行同意的时段。
- **依赖 003、005 的代码形态**：003 新建的画布 `roamkey-gtk/src/arrangement_canvas.rs`（与 `identify_overlay.rs`）、005 新建的 `roamkey/src/file_transfer/failure.rs`、`drag/macos.rs`、`drag/windows.rs`，以及两者都改过的 `roamkey-gtk/src/lib.rs`、`main_window.rs`、`device_tile.rs`、`client_row.ui`、`key_row.ui`、`roamkey/src/service.rs`、`notify.rs`、`file_transfer/mod.rs`、`roamkey-ipc/src/lib.rs`。本文、contracts、tasks 里这些文件的位置按 2026-12-21 写，**005 全部提交之后、第 1 轮开工之前，由 T002 逐处复查并改好开工说明**。

**Scale/Scope**: 约 290 条界面文字（research R02.6，估算）× 17 种待翻语言 ≈ 4900 条译文；作者文件约 55 个（新增：`roamkey-i18n` 包的 4 个源文件与 108 个语言文件、18 份 `InfoPlist.strings`、18 份审校清单；修改约 40 个）；18 条验收场景；70 条任务。

## Constitution Check

*依据 `.specify/memory/constitution.md` v1.0.0（由 `AGENTS.md` 整理）。*

| 原则 | 设计前 | 设计后 | 说明 |
| --- | --- | --- | --- |
| 一、只做被要求的事 | 通过 | 通过 | 不翻命令行、日志、文档、安装界面、Linux 启动器信息（spec、D10）；不借机改写英文文字（contracts 第 8 节末段）；不重排设置窗口（交互设计第 6 节的"高级 / 隐私"分页不在本 feature）。把中文日志改成英文是 FR-015 的要求，不是额外工作 |
| 二、不同系统分别对待 | 通过 | 通过 | 系统语言来源、托盘与菜单栏的刷新方式、权限说明（只有 macOS）、字体可用性、从右往左时菜单的对齐都按系统分别写清（R01、R07–R09、R11、contracts 4.5）；Windows 需要桌面的部分记未测 |
| 三、数据通路不绕行 | 通过 | 通过 | 键鼠与文件通路不动；不改网络协议；前后台各加一条消息（Q16、V12），用字符串传语言代码，旧版本界面与新版本后台之间多出的变体按现有的前后台版本规则处理（T002 核对）|
| 四、条件编译收紧 | 通过 | 通过 | 新包与系统无关，不加 `cfg`；托盘、菜单栏的改动都在已有的系统专属文件里；没有新后端，不加功能开关 |
| 五、异步不阻塞 | 通过 | 通过 | 翻译是同步的内存查表；字体查询在启动时一次；切换在主线程同步完成，不涉及 IO（发 Q16 用现有的异步通道） |
| 六、Rust 惯用写法 | 通过 | 通过 | 选择与匹配是纯函数，单元测试齐全；配置值认不出时按默认处理并记 `warn`，不 `panic` |
| 七、文档与代码同步 | 通过 | 通过 | `README.md`（支持的语言、怎么换、已知限制）、`DOC.md`（引擎、文件布局、加文字的流程、检查规则）各一条任务（T065、T066） |
| 质量门：意外断开时释放按键 | 不涉及 | 不涉及 | 不改采集与回放 |

没有需要说明理由的违反项。

## Project Structure

### Documentation (this feature)

```text
specs/004-i18n-18-languages/
├── spec.md
├── research.md
├── plan.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── interfaces.md
├── checklists/
│   └── requirements.md
├── tasks.md
├── acceptance.md               # 验收记录（实施后写）
└── acceptance/                 # 实施后生成
    ├── text-inventory.tsv      # T002：冻结时的全部界面文字清单
    ├── translations/<代码>.tsv # 第 4 轮：每种语言的审校清单（键、英文、中文、译文、出现位置）
    ├── translation-review.md   # T040：回译抽查记录
    └── shots/                  # 截图（只放抽看过的）
```

### Source Code (repository root)

"新"为新增，"改"为修改，"删"为删除。

```text
Cargo.toml                                   改  成员加 roamkey-i18n；[workspace.dependencies] 加 roamkey-i18n
release-plz.toml                             改  changelog_include 加 roamkey-i18n

roamkey-i18n/                                新包
├── Cargo.toml                               新
├── glossary.toml                            新  术语表（contracts 第 6 节）
├── locales/<18 种>/{main,settings,peers,dialogs,shell,notify}.ftl   新  108 个文件；en/main.ftl 与 zh-Hans/main.ftl 由现有两个文件复制而来
└── src/
    ├── lib.rs                               新  Language、Choice、匹配、包、translate、tr!（contracts 4.1、4.2）
    └── checks.rs                            新  K01–K15（#[cfg(test)]）

roamkey-gtk/
├── Cargo.toml                               改  去掉 fluent-bundle、sys-locale、unic-langid，加 roamkey-i18n
├── resources/i18n/                          删  两个旧文件
├── resources/window.ui                      改  去掉文字、补 id；语言选项一行
├── resources/client_row.ui                  改  去掉文字、补 id
├── resources/key_row.ui                     改  同上
├── resources/permissions_window.ui          改  同上
├── resources/lock_recovery_window.ui        改  同上
├── resources/fingerprint_window.ui          改  同上
├── resources/authorization_window.ui        改  同上
├── resources/clipboard_privacy_window.ui    改  同上
├── src/i18n.rs                              改  薄封装：init、switch、usable、bind、bind_string_list、connect_changed、方向、字体检查（contracts 4.3）
├── src/lib.rs                               改  RunOptions.ui_language；启动时 init；V12；dev_snapshot；应用菜单与提示的文字
├── src/window.rs、window/imp.rs             改  绑定文字；动态文字重设；语言选项
├── src/release_shortcut.rs                  改  两处文字
├── src/client_row.rs、client_row/imp.rs     改  绑定；版本行重设
├── src/key_row.rs、key_row/imp.rs           改  绑定
├── src/client_object.rs                     改  X03、X04、网卡类型、延迟单位
├── src/permissions_window.rs、permissions_window/imp.rs   改  阶段文字改键、单复数
├── src/lock_recovery_window.rs、lock_recovery_window/imp.rs 改  三种状态改键
├── src/fingerprint_window.rs、fingerprint_window/imp.rs   改  绑定
├── src/authorization_window.rs、authorization_window/imp.rs 改  绑定（T002 确认仍会出现时）
├── src/clipboard_privacy_window.rs、clipboard_privacy_window/imp.rs 改  绑定
├── src/main_window.rs、main_window/imp.rs   改  connect_changed → refresh_all；遗漏的字面量
├── src/device_tile.rs                       改  遗漏的字面量（如有）
├── src/arrangement_canvas.rs（003 新建）     改  方向固定为从左往右
├── src/identify_overlay.rs（003 新建）       改  文字（如有）
├── src/linux_tray.rs、windows_tray.rs、macos_status_item.rs  改  菜单文字与刷新
├── examples/ui_snapshot.rs                  改  18 种语言、--all-langs
└── examples/ui_selftest.rs                  改  layout、switch 两组

roamkey-ipc/src/lib.rs                       改  Q16、V12
roamkey/
├── Cargo.toml                               改  依赖 roamkey-i18n
└── src/
    ├── main.rs                              改  RunOptions.ui_language
    ├── config.rs                            改  ui_language 读写
    ├── service.rs                           改  Q16、V12、启动时 init；中文日志改英文
    ├── notify.rs                            改  X07 改键
    ├── connect.rs、capture.rs               改  中文日志改英文
    └── file_transfer/
        ├── failure.rs（005 新建）            改  通知文字改键；改名截断按译后长度
        ├── mod.rs                           改  遗留通知改键
        ├── drag.rs、drag/macos.rs、drag/windows.rs（005 拆分后）  改  遗留通知改键；中文日志改英文

input-capture/src/lib.rs、macos.rs           改  中文日志与 Display 改英文

build-aux/macos-lsui-element.plist           改  CFBundleDevelopmentRegion、CFBundleLocalizations
build-aux/macos/<18 种>.lproj/InfoPlist.strings  新  两条权限说明
scripts/copy-macos-dylib.sh                  改  签名前拷入 .lproj

README.md、DOC.md                            改
```

**Structure Decision**: 新增一个与系统无关的纯 Rust 包放引擎、语言文件与检查；界面包只保留与 GTK 有关的部分（绑定、方向、字体）。语言文件按区域拆开，换来第 3 轮的并行与第 4 轮按语言的并行。检查放在新包的测试里，`cargo test --workspace` 自动覆盖（FR-013）。

## 实施编排

写代码按难度交给子代理（用户 2026-12-21 要求：难的给 Opus，简单的给 Sonnet）。主 Agent 负责文档、审查、集成、验收和提交，不修改业务代码（T003 的空包骨架除外，与 005 的 T003 同样做法）。翻译也交给子代理：结构复杂（复数类别多、词形变化多、从右往左）的语言给 Opus，其余给 Sonnet。

| 轮次 | 工作包 | 文件 | 执行者 | 任务 |
| --- | --- | --- | --- | --- |
| 0 | 基线、复查、骨架 | 本目录文档；根 `Cargo.toml`、`release-plz.toml`、`roamkey-i18n/Cargo.toml` 与空的 `src/lib.rs` | 主 Agent | T001–T003 |
| 1 | 引擎包 | `roamkey-i18n/src/lib.rs`、`src/checks.rs`、`Cargo.toml`、`glossary.toml`、`locales/**`（建目录与文件头，复制两份现有文件） | Opus | T004–T006 |
| 2 | 前后台与配置、界面启动 | `roamkey-ipc/src/lib.rs`、`roamkey/src/config.rs`、`roamkey/Cargo.toml`、`roamkey/src/service.rs`、`roamkey/src/main.rs`、`roamkey-gtk/src/lib.rs`；`roamkey-i18n/locales/en/settings.ftl`（只加 `language-save-failed`） | Opus | T007–T010 |
| 2 | 界面引擎封装 | `roamkey-gtk/Cargo.toml`、`roamkey-gtk/src/i18n.rs`；删除 `roamkey-gtk/resources/i18n/` | Opus | T011、T012 |
| 2 | macOS 权限说明打包 | `build-aux/macos-lsui-element.plist`、`build-aux/macos/en.lproj/InfoPlist.strings`、`build-aux/macos/zh-Hans.lproj/InfoPlist.strings`、`scripts/copy-macos-dylib.sh`、`roamkey-i18n/locales/en/shell.ftl`（只加两条 `macos-usage-*`） | Sonnet | T013 |
| 3 | 设置窗口与语言选项 | `roamkey-gtk/resources/window.ui`、`src/window.rs`、`src/window/imp.rs`、`src/release_shortcut.rs`、`roamkey-i18n/locales/en/settings.ftl` | Opus | T014、T015 |
| 3 | 连接详情 | `roamkey-gtk/resources/client_row.ui`、`key_row.ui`、`src/client_row.rs`、`src/client_row/imp.rs`、`src/key_row.rs`、`src/key_row/imp.rs`、`src/client_object.rs`、`roamkey-i18n/locales/en/peers.ftl` | Sonnet | T016 |
| 3 | 小窗口 | `permissions_window`、`lock_recovery_window`、`fingerprint_window`、`authorization_window`、`clipboard_privacy_window` 各自的 `.ui`、`.rs`、`imp.rs`；`roamkey-i18n/locales/en/dialogs.ftl` | Sonnet | T017、T018 |
| 3 | 主窗口、方块、画布 | `roamkey-gtk/src/main_window.rs`、`main_window/imp.rs`、`resources/main_window.ui`、`src/device_tile.rs`、`src/arrangement_canvas.rs`（及其 `imp.rs`）、`src/identify_overlay.rs`；`roamkey-i18n/locales/en/main.ftl` | Opus | T019、T020 |
| 3 | 托盘、菜单栏、应用菜单 | `roamkey-gtk/src/linux_tray.rs`、`windows_tray.rs`、`macos_status_item.rs`、`roamkey-gtk/src/lib.rs`；`roamkey-i18n/locales/en/shell.ftl` | Opus | T021、T022 |
| 3 | 后台通知 | `roamkey/src/notify.rs`、`roamkey/src/file_transfer/failure.rs`、`file_transfer/mod.rs`、`file_transfer/drag.rs`、`drag/macos.rs`、`drag/windows.rs`；`roamkey-i18n/locales/en/notify.ftl` | Opus | T023 |
| 3 | 开发工具 | `roamkey-gtk/examples/ui_snapshot.rs`、`roamkey-gtk/examples/ui_selftest.rs` | Opus | T024、T025 |
| 3 | 日志改英文 | `roamkey/src/connect.rs`、`roamkey/src/capture.rs`、`input-capture/src/lib.rs`、`input-capture/src/macos.rs` | Sonnet | T026 |
| 3 收口（串行） | 第 3 轮合并后核对 | 第 3 轮各包的交接结果；只在缺漏时改对应文件 | Sonnet | T027 |
| 4 | 术语表定稿 | `roamkey-i18n/glossary.toml` | Opus | T028 |
| 4 | 简体、繁体中文 | `roamkey-i18n/locales/zh-Hans/`、`zh-Hant/`；`build-aux/macos/zh-Hant.lproj/`；`specs/004-i18n-18-languages/acceptance/translations/zh-Hans.tsv`、`zh-Hant.tsv` | Sonnet | T029 |
| 4 | 阿拉伯语 | `locales/ar/`；`build-aux/macos/ar.lproj/`；`acceptance/translations/ar.tsv` | Opus | T030 |
| 4 | 印地语 | `locales/hi/`；`hi.lproj`；`hi.tsv` | Opus | T031 |
| 4 | 俄语、波兰语 | `locales/ru/`、`pl/`；两个 `.lproj`；两份 `.tsv` | Opus | T032 |
| 4 | 日语、韩语 | `locales/ja/`、`ko/`；同上 | Sonnet | T033 |
| 4 | 西班牙语、巴西葡萄牙语 | `locales/es/`、`pt-BR/`；同上 | Sonnet | T034 |
| 4 | 法语、意大利语 | `locales/fr/`、`it/`；同上 | Sonnet | T035 |
| 4 | 德语、荷兰语 | `locales/de/`、`nl/`；同上 | Sonnet | T036 |
| 4 | 印尼语、土耳其语、越南语 | `locales/id/`、`tr/`、`vi/`；同上 | Sonnet | T037 |
| 4 | 版面测量与缩短 | 主 Agent 跑测量（T038），各翻译包改自己的文件（T039） | 主 Agent；原翻译包 | T038、T039 |
| 4 | 回译抽查与修改 | `specs/004-i18n-18-languages/acceptance/translation-review.md`（T040）；各翻译包改自己的文件（T041） | Opus（未参与翻译）；原翻译包 | T040、T041 |
| 4 收口（串行） | 删除 `004-R3` | `roamkey-i18n/src/checks.rs` | Sonnet | T042 |
| 5 | 文档 | `README.md`、`DOC.md` | Sonnet | T065、T066 |
| 5 | 只读复核 | 全部改动与验收记录 | Opus（未参与实施） | T068 |

**编排说明**：

1. **同一轮内文件互不重叠**（起草时逐轮核对过）。跨轮会再次改到的文件：`roamkey-gtk/src/lib.rs`（第 2 轮 T010 改启动与 V12；第 3 轮 T022 改应用菜单与提示文字）；`roamkey-i18n/locales/en/settings.ftl`（第 2 轮 T010 只加一条；第 3 轮 T014、T015）；`roamkey-i18n/locales/en/shell.ftl`（第 2 轮 T013 只加两条；第 3 轮 T021、T022）；`roamkey-i18n/src/checks.rs`（第 1 轮 T006；第 4 收口 T042）；`roamkey/src/service.rs` 只在第 2 轮；`build-aux/macos/` 下各语言的 `.lproj` 每个只由一个包建。
2. **第 2 轮的接口依赖**：T010 在 `roamkey-gtk/src/lib.rs` 里调用 `i18n::init`（T011 的文件）。签名在 contracts 4.3 定死；T011 开工后**先提交一个空的 `init`**，T010 才能编译——这是本轮唯一的跨包依赖。T007 给 `FrontendEvent`、`FrontendRequest` 加变体后，`roamkey-gtk/src/lib.rs` 与 `roamkey/src/service.rs` 的逐个列举会编译不过，这两个文件都在同一个包里（T009、T010），由同一执行者连做。
3. **第 3 轮为什么能并行**：每个包只往自己的那一个英文区域文件里加键（contracts 1.2、3.1），只改自己那几个窗口的文件；绑定用的 `bind`、`connect_changed` 在第 2 轮已经有了。第 3 轮期间非英语的文件都是"待翻译"状态（contracts 7.2），新键不会让检查失败。
4. **`.ui` 改完的标记**：每个改完的 `.ui` 在 `<interface>` 下第一行加注释 `<!-- i18n: bound -->`；K11 在第 3 轮只检查带这个标记的文件，第 3 收口（T027）核对全部 `.ui` 都带了标记，第 4 收口（T042）把 K11 改为检查全部 `.ui` 并删除对标记的依赖（标记本身保留无害，也可以删，由 T042 执行者一并删掉）。
5. **第 4 轮的先后**：T028（术语表）先做完，再同时开 T029–T037；各包只写自己语言的文件，互不重叠。T038 的测量在 T029–T037 都合并之后；T039 由各原翻译包改自己的文件；T040 由一名**没有参与任何翻译**的 Opus 只读完成；T041 由各原翻译包改。T042 在 T041 全部合并之后。
6. **003、005 的影响**：T002 把 005 交付后以下几处的实际位置写进本文与 tasks：`roamkey-gtk/src/lib.rs` 的 `needs_settings_window` 与 `dispatch_event`（V11 已加入）、`roamkey/src/service.rs` 的 `handle_frontend_request`、003 画布文件的路径与它处理方向键的位置、005 的 `failure.rs` 各文字函数与 `renamed_text`、`notify.rs` 的 `TestRecord`（T023 要给 `Notice` 加 `lang` 字段）。复查没做完不开第 1 轮。
7. **每轮的规则**：每轮合并后（含收口）由主 Agent 自己运行质量门（与 T001 相同的命令，含三种 Windows 编译检查），不采信执行者自报的结果。中间轮次暂时没人调用的新代码加 `#[allow(dead_code)] // 004-R3`，与 7.2 的跳过逻辑一起在 T042 删除。

## 验证安排

做不到的场景在验收记录里如实写"未测"和原因，不以单元测试通过代替。"本机"指开发用的 Mac；"三台 Mac"需停掉 Mousehop，按用户安排的时段；"Windows"指用户的打包机，只经 SSH 跑交叉编译出来的不带界面的程序（005 plan 的约束原样适用）。

| 验收场景 | 本机：单元测试与检查 | 本机：截图工具与界面自测（不显示窗口） | 真机 |
| --- | --- | --- | --- |
| US1-1 日语首次打开 | `pick_language` 的例子表（contracts 2.3）；`main.rs` 未设 `ui_language` 时 `Choice::System` | `--lang ja` 出首屏、主控端、设置三张；U10 成立时用 `-AppleLanguages` 让界面进程按日语"首次启动"一次（隔离的 `HOME`） | 不改用户电脑的系统语言：记"未测：不改系统语言" |
| US1-2 瑞典语 → 英语 | 例子表 `["sv-SE"]` | `--lang sv`（截图工具按系统语言规则匹配后出英文图） | 同上 |
| US1-3 繁体中文 | 例子表的 TW、HK、MO、`Hant` | `--lang zh-TW`、`--lang zh-HK` | Windows 打包机：交叉编译的测试程序打印 `sys_locale` 的返回值（只读，U1） |
| US1-4 地区变体 | 例子表 `pt-PT`、`es-MX` | `--lang pt-PT`、`--lang es-MX` | — |
| US2-1 全部是该语言 | K02、K07、K08、K09；K03、K04 | `--all-langs` 出全部画面，主 Agent 抽看每种语言首屏、主控端、设置三张 | 托盘 / 菜单栏菜单：本机 macOS 菜单栏在用户同意的时段看一次（日语、阿拉伯语）；Windows、Linux 托盘未测 |
| US2-2 不截断、不重叠 | K10 | `ui_selftest` 的 `layout` 组（G01–G04），18 种语言 | — |
| US2-3 单复数 | K05、K06；T006 写一个按语言遍历的测试：每种语言对所有按数量分支的消息取 0、1、2、3、5、11、21、22、101，断言格式化不报错、数字出现在结果里；语法是否地道靠回译抽查（T040 对每种语言专门抽查这几条） | `host-found-awaiting` 等画面出图 | — |
| US2-4 macOS 权限说明 | K13；`plutil -lint` 18 份 | 生成测试用 `.app` 核对 `Contents/Resources/*.lproj` 与 `Info.plist` 的 `CFBundleLocalizations` | 真实权限弹窗：**待用户决定**（末尾第 2 项），答复前记未测 |
| US3-1 列表用自称、有"跟随系统" | `Language::autonym` 测试 | 设置窗口截图（英文、阿拉伯语、日语） | — |
| US3-2 1 秒内切换 | — | `switch` 组 S01、S02 | — |
| US3-3 重启后仍是所选 | `config.rs` 的读写测试；`Choice::from_config` | 隔离实例：发 Q16 后读配置文件、重启实例后收 V12 | — |
| US3-4 跟随系统随系统变 | 例子表；`Choice::System` 不写配置 | 隔离实例：发 Q16(`None`) 后配置里没有 `ui_language` | 不改系统语言：真机记未测 |
| US4-1 整体镜像 | — | `layout` 组 G05；阿拉伯语全部画面截图由主 Agent 全看 | — |
| US4-2 画布不镜像、穿越方向一致 | 画布的坐标换算单元测试在 `ar` 下重跑（003 已有的测试加一个方向参数） | G05：方块横坐标与英语相同；隔离实例：阿拉伯语下发 003 的 Q09 把 B 放到右格，虚拟桌面从右边缘进入 B | 三台 Mac 实测（夜里）：阿拉伯语界面下从右边缘进入右边那台，与 003 的验收一起做 |
| US4-3 计算机名与 IP 方向 | `ar` 的输出含 U+2068 / U+2069；其余语言不含 | 阿拉伯语下 `host-same-name`、`home-stranger-host` 等含名字的画面截图 | — |
| US5-1 缺翻译时检查失败 | K02 的反例测试：临时删掉一条，检查报出语言与键 | — | — |
| US5-2 缺翻译时显示英文 | K15 | —（界面经同一个 `translate` 取文字，K15 即覆盖；不为此给产品代码加测试接口） | — |
| US5-3 术语一致 | K08 | — | — |

另外：

- SC-001：K02 在收口后无跳过地通过，记录各语言消息数。
- SC-002：`layout` 组 18 种语言全部通过的输出，加主 Agent 抽看截图的清单。
- SC-003：只能以单元测试（18 种语言在三个系统上的典型系统语言写法）加截图工具代替"新用户第一次打开"，如实写明。
- SC-004：`switch` 组 S02 的用时。
- SC-005：US4-2 的隔离实例与三台 Mac 的结果。
- 研究记录未核实事项 U1–U11 逐条写结论。

## 风险

| 风险 | 影响 | 应对 |
| --- | --- | --- |
| AI 译文有含义错误，没有母语者审校 | 用户看到错误或可笑的说法 | 术语表先行；回译抽查（T040）；每种语言出审校清单，便于用户以后安排人工审校（spec Assumptions） |
| 德语、俄语等在首屏 400×500 内放不下 | 截断或首屏变高（违反 US2-2） | 版面测量先失败；先缩短译文（T039），缩短后仍放不下的列给主 Agent 决定是否改版面（例如提示语允许 3 行），不擅自放大窗口 |
| `.ui` 文字搬到 Rust 时漏掉或绑错控件 | 某处仍是英文，或文字出现在错误的位置 | K11 锁住 `.ui`；K03、K04 锁住键与代码的对应；截图逐语言抽看；`switch` 组 S01 遍历全部绑定 |
| GTK 对已存在窗口改默认方向不生效（U3） | 切到阿拉伯语后要重开窗口才镜像 | 改为对每个顶层窗口逐个 `set_direction`；仍不行时在切换后提示"部分界面需要重新打开窗口"并列为已知限制（需主 Agent 确认） |
| 隔离符显示成方框（U4、U5） | 阿拉伯语里计算机名两边有方框 | 截图核对；方框时改为在代码里只对计算机名与 IP 包一层 LRI…PDI，或在通知里关掉隔离 |
| 003 的画布或 005 的通知在交付时与文档出入大 | 第 3 轮的包要重写开工说明 | T002 复查；003 / 005 未交付完不开工 |
| 第 3 轮把设置窗口的上百处文字改为绑定，工作量与回归风险大 | 设置窗口某些行行为变化 | 只改文字的设置方式，不改结构与信号；`ui_selftest` 的现有检查全部保留并通过；截图前后对比（英文下应与改动前一致） |
| 字体检查误判（U6） | 某语言在能显示的电脑上被灰掉，或反之出现方框 | 判断经纯函数，单元测试；真机记未测；README 写明退回规则 |
| 包体增加估算偏差 | — | T069 记实数 |
| 翻译工作量（约 4900 条）超出单个子代理的上下文 | 翻译不完整或前后不一致 | 按语言分包、每包最多 3 种语言；每包按区域文件逐个翻；术语表与英文说明注释是唯一依据；K02 保证不漏 |

## Complexity Tracking

| 项目 | 为什么需要 | 更简单的做法为什么不行 |
| --- | --- | --- |
| 新增工作区成员 `roamkey-i18n` | 后台不带界面时也要翻译通知 | 放进 `roamkey-ipc` 会把翻译混进协议包；由界面翻译则 macOS 后台的通知与只开后台的情形都做不到（research R06） |
| 每种语言 6 个区域文件 | 第 3 轮 6 个包并行加文字不冲突；翻译时一次处理一个区域，便于子代理分段 | 单文件会让第 3 轮所有包都改同一个英文文件，只能串行 |
| 绑定登记表 | `.ui` 的文字由 GtkBuilder 一次性设好，切换语言后要重设 | 关掉重建窗口会丢掉窗口状态（设置窗口只隐藏不销毁，存着与后台的连接，`lib.rs` 约 798–805 行） |
| 前后台新增 Q16、V12 | 后台要知道通知用什么语言，选择要存在后台的配置里 | 界面自己存文件：后台读不到；只靠启动时读配置：运行中换语言后通知仍是旧语言 |

## 待主 Agent 确认的设计取舍

起草者的建议都已按"建议"写进各文档；主 Agent 不同意的，改对应文档后再开工。

**主 Agent 2026-12-21 审阅：C1–C8 全部采纳，按起草者的建议实施。** 审阅时核对了：`spec.md` 只增不删（新增的"设计阶段补充"每条都标了"用户没有看过"）、任务 70 条编号连续且都未勾、全部文档没有真实设备信息。设计稿没有另请独立复核；开工前由 T002 对照 005 交付后的代码复查。

| 编号 | 问题 | 起草者的建议与理由 | 对应托管推导 |
| --- | --- | --- | --- |
| C1 | 引擎放哪里 | 新包 `roamkey-i18n`（R06） | — |
| C2 | 语言文件按区域拆成 6 个 | 采纳（见 Complexity Tracking） | — |
| C3 | 选择存在后台配置，前后台加 Q16、V12 | 采纳（R05） | D7 |
| C4 | 系统语言列表逐项匹配 | 采纳（R04） | D1 |
| C5 | 术语表用 TOML 加允许变形，检查按"英文出现术语则译文必须出现固定译法" | 采纳；Fluent 的 term（`-host = …`）在有格变化的语言里不好用 | — |
| C6 | 阿拉伯语打开 Fluent 隔离符，其余语言关闭 | 采纳（R08）；保持现有测试对 17 种语言的断言 | — |
| C7 | 缺字体时灰掉并用英文名显示 | 采纳（R09） | D6 |
| C8 | 翻译分 9 个包，复杂语言给 Opus | 采纳（实施编排表） | — |

## 待用户决定

答复前按"现方案"实现；主 Agent 可以直接转问。

1. **GTK 自带的文字要不要翻（D5）**：输入框里点右键出现的"剪切 / 复制 / 粘贴 / 全选 / 插入表情"，以及给读屏软件用的窗口按钮名称，是 GTK 自带的英文。要翻就得把 GTK 和 libadwaita 的翻译文件随应用一起打包（三个系统的包都要改），并且这部分**只能在重新打开应用后才换语言**。现方案：不翻，作为已知限制写进 README。
2. **macOS 权限弹窗的实测方式（US2 场景 4）**：要看到真实的系统弹窗，得在一台 Mac 上让一个新应用标识的测试版第一次申请"输入监控"，那台 Mac 的"隐私与安全性"里会多出一项（测完可以手动删）。现方案：只核对文件与应用包结构，真实弹窗记"未测"。

## 后续事项（不在本 feature 内）

- 母语者审校（spec Assumptions：由用户安排审校人，本 feature 已提供审校清单）。
- Linux 启动器的名称与说明的多语言（D10）。
- 设置窗口按交互设计第 6 节拆成"高级 / 隐私 / 关于"几页。
- 数字按语言换成本地数字（D4）。
