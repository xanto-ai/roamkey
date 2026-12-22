---

description: "界面支持 18 种语言 的任务清单"
---

# Tasks: 界面支持 18 种语言

**Input**: `specs/004-i18n-18-languages/` 下的 `plan.md`、`spec.md`、`research.md`、`data-model.md`、`contracts/interfaces.md`、`quickstart.md`

**Tests**: 单元测试随各实现任务一起写（项目惯例是写在源文件内；`roamkey-i18n` 的检查写在 `src/checks.rs`），要覆盖的规则见 `quickstart.md` 第 2 节。每条验收场景另有一条验证任务。

**Organization**: 实现任务按 `plan.md` 的"实施编排"分轮（Phase 2–5），每条任务标出它主要服务的用户故事；验证任务按用户故事分阶段（Phase 6–10）。一条任务原则上只动一个工作包里的文件，例外在描述里逐个列出文件。

## 状态记录

- 生成日期：2026-12-21（共 70 条）。`plan.md` 末尾的 8 条设计取舍（C1–C8）主 Agent 已于 2026-12-21 全部采纳，2 条事项待用户决定（D5 的 GTK 自带文字、US2-4 的真实权限弹窗），答复前按"现方案"实现。
- 本 feature 在 **005 全部提交、验收记录写完之后**开始（交付顺序 001 → 002 → 003 → 005 → 004）。本文件的行号写成"约 N 行"，以 2026-12-21 的工作区（提交 `e2abb97` 加未提交改动）为准，开工前由 T002 对照 005 交付后的代码复查，复查没做完不开第 1 轮。
- 未单列的生成文件：`Cargo.lock`（随 T003、T004、T009、T011 的依赖变化，不新增第三方包）；`specs/004-i18n-18-languages/acceptance/` 下的截图、审校清单与记录（由各任务产出）。
- 执行者：实现与翻译任务由子代理完成（见 `plan.md` 的"实施编排"），本文件只由主 Agent 修改。
- 只对会在 macOS 上被编译检查到的代码负责：Windows 代码用三种 Windows 编译检查与交叉编译的测试程序把关；Linux 代码（`linux_tray.rs`）只保证 `cargo check` 能过（本机编不到的部分在交接说明里写明）。
- 中间轮次暂时没人调用的新代码加 `#[allow(dead_code)] // 004-R3`；`roamkey-i18n` 的"待翻译文件跳过检查"也带 `// 004-R3`；T042 统一删除。
- 英文文字从旧界面搬进 `.ftl` 时一字不改（contracts 第 8 节末段）；发现英文本身的问题只记进交接说明，由主 Agent 决定。

## Format: `[ID] [P?] [Story] Description`

- **[P]**: 文件不同、没有先后依赖，可以并行
- **[Story]**: 主要服务的用户故事

---

## Phase 1: 准备（主 Agent）

**Purpose**: 基线、复查、骨架

- [x] T001 在 005 提交之后，把开始本 feature 时的基线写入 `specs/004-i18n-18-languages/acceptance.md`：所在提交；`cargo fmt --all -- --check`；`cargo clippy --workspace --all-targets --all-features --message-format=short` 的代码告警数；`cargo build --workspace`；`cargo test --workspace` 的通过、失败、忽略数；三种 Windows 编译检查的结果与告警（命令见 `quickstart.md` 第 1 节，此时还没有 `roamkey-i18n`，msvc 检查不带它）；`cargo run -p roamkey-gtk --example ui_selftest` 的 `SUMMARY`；用 `cargo run -p roamkey-gtk --example ui_snapshot -- <画面> <png> --lang en` 把 `list` 列出的全部画面各出一张英文图，存在本机临时目录（供 `quickstart.md` 第 3 节第 4 步对比；不提交这些图，只在验收记录里写目录与张数）；`roamkey-gtk/resources/i18n/` 下两个文件的消息数与字节数
  - 完成（2026-12-22）：见 `acceptance.md` 第 1 节。
- [x] T002 在 005 全部提交之后、第 1 轮开始之前：（a）按 `research.md` R02 的方法重扫全部用户可见文字（`.ui` 文字属性、非测试 Rust 代码里的界面字符串、后台通知、macOS 权限说明），写成 `specs/004-i18n-18-languages/acceptance/text-inventory.tsv`，列为：建议键名（按 contracts 3.1）、区域文件、出处（文件与行号）、英文、中文稿出处（001–003、005 contracts 的哪一节，或"无"）；这是本 feature 的文字冻结点，此后别的改动要加文字先问主 Agent。（b）核对 Q16、V12 没被 003、005 占用（`grep -n 'Q16\|V12' specs/00[1235]*/contracts/interfaces.md roamkey-ipc/src/lib.rs`），占用则顺延并改 `contracts/interfaces.md` 4.8 与本文件。（c）把以下实际位置写进 `plan.md` 编排说明第 6 条：`roamkey-gtk/src/lib.rs` 的 `needs_settings_window`、`dispatch_event`、`setup_menu`；`roamkey/src/service.rs` 的 `handle_frontend_request` 与建服务处；003 画布文件的路径、它处理方向键与坐标换算的函数；005 的 `roamkey/src/file_transfer/failure.rs` 各文字函数、`renamed_text`、`notice_limit`，`roamkey/src/notify.rs` 的 `TestRecord::Notice`；`drag.rs` 拆分后各文件里剩下的通知与中文日志。（d）确认 `authorization_window` 在 002 之后是否仍会出现（research U11），写进 `research.md`。（e）重算 research R02.6 的条数。有出入就更新 `plan.md`、`contracts/interfaces.md`、`data-model.md` 与本文件
  - 完成（2026-12-22）：（a）`acceptance/text-inventory.tsv` 共 303 条，对方电脑名统一用 `$name`；（b）及开工前的决定见 `kickoff.md`。
- [x] T003 建骨架（不写逻辑）：根 `Cargo.toml` 的 `members` 加 `"roamkey-i18n"`、`[workspace.dependencies]` 加 `roamkey-i18n = { path = "roamkey-i18n", version = "<与工作区相同>" }`；新建 `roamkey-i18n/Cargo.toml`（`version.workspace = true`、`edition = "2021"`、`license = "GPL-3.0-or-later"`、`description`、`repository` 与 `roamkey-gtk/Cargo.toml` 写法一致；暂不加依赖）与空的 `roamkey-i18n/src/lib.rs`；`release-plz.toml` 的 `changelog_include` 加 `"roamkey-i18n"`。`cargo build --workspace` 通过
  - 完成（2026-12-22）。

---

## Phase 2: 第 1 轮——引擎包（Opus，同一执行者依次做）

**Purpose**: 与系统无关、可在本机充分测试的引擎、语言文件骨架与检查

- [x] T004 [US1] Opus：实现 `roamkey-i18n/src/lib.rs`（contracts 4.1、4.2）：`Language`（18 个取值、`ALL`、`tag`、`from_tag`、`autonym`、`english_name`、`is_rtl`、`needs_font_check`，取值见 `data-model.md` E01）、`Choice`（`from_config`、`to_config`）、`match_locale`、`pick_language`（contracts 2.3）、`system_language`（`sys_locale::get_locales()` 全部项交给 `pick_language`，缓存一次，`debug` 日志写出匹配结果）、进程级状态 `init`、`set_choice`、`choice`、`current_language`、`generation`、`set_language_for_tests`；包：每线程每语言按需建，`add_resource` 该语言 6 个区域文件（用宏按 `Language::ALL` 与区域名展开 `include_str!`），`set_use_isolating(lang.is_rtl())`；`translate_in`、`translate` 的回退顺序按 contracts 2.2；`#[macro_export] macro_rules! tr`；`pub use fluent_bundle::FluentArgs`。在 `roamkey-i18n/Cargo.toml` 加 `fluent-bundle = "0.16"`、`unic-langid = "0.9"`、`sys-locale = "0.3"`，核对 `Cargo.lock` 不新增包。单元测试：contracts 2.3 的例子表逐行；`Choice` 往返与认不出的值；不可用语言的退回；`generation` 只在实际语言变化时加一；`ar` 输出含 U+2068 / U+2069、其余 17 种不含（沿用 `roamkey-gtk/src/i18n.rs` 约 489–509 行 `no_isolation_marks_in_output` 的写法）；一个 `#[ignore]` 的测试只打印 `sys_locale::get_locales()`（quickstart 5.3 用）
  - 完成（2026-12-22）：依赖比原计划多 `log`（锁文件里已有）。
- [x] T005 [US1] Opus（接 T004）：建语言文件：把 `roamkey-gtk/resources/i18n/en.ftl` **复制**为 `roamkey-i18n/locales/en/main.ftl`、`zh-CN.ftl` **复制**为 `roamkey-i18n/locales/zh-Hans/main.ftl`（旧文件留到 T012 删除，第 2 轮之前 `roamkey-gtk` 仍在用它们）；给 `en/main.ftl` 的每条消息补说明注释（contracts 3.3，说清在哪个画面、变量是什么）；为 18 种语言建齐 6 个区域文件（contracts 1.2），文件头一行说明区域；英文的另外 5 个区域文件只有文件头；非英语的文件（含 `zh-Hans` 除 `main.ftl` 外的 5 个）在文件头下加一行 `# status: pending`；`zh-Hans/main.ftl` 已经完整，不加状态行
  - 完成（2026-12-22）：现有文字是 78 条，不是 54 条；18 × 6 = 108 个文件。
- [x] T006 [US5] Opus（接 T005）：实现 `roamkey-i18n/src/checks.rs`（`#[cfg(test)] mod checks;`），逐条实现 contracts 7.1 的 K01–K15 与 7.2 的跳过规则（跳过处带 `// 004-R3`）：K03、K04 扫描 `env!("CARGO_MANIFEST_DIR")/../roamkey-gtk/src` 与 `../roamkey/src` 下的 `.rs`（跳过 `#[cfg(test)]` 模块之后的内容与 `examples/`），K11 扫描 `../roamkey-gtk/resources/*.ui` 且在第 3 收口之前只检查带 `<!-- i18n: bound -->` 标记的文件（plan 编排说明第 4 条，带 `// 004-R3`），K13 读 `../build-aux/macos/*.lproj/InfoPlist.strings` 且对 `# status: pending` 的语言跳过；K06 用 `intl_pluralrules` 对 0–1000 的整数求类别；K08 读 `roamkey-i18n/glossary.toml`。另写数量遍历测试：每种非待翻译的语言、每条按数量分支的消息取 0、1、2、3、5、11、21、22、101 能格式化且数字出现在结果里。每条规则至少一个反例测试（在测试里构造小段文本或临时目录）。新建 `roamkey-i18n/glossary.toml`，先放 contracts 6.2 的 8 个核心术语（18 种语言的 `forms` 按 6.2 表；有词形变化的语言先只放基本形），格式按 contracts 6.1。`Cargo.toml` 的 `[dev-dependencies]` 加 `intl_pluralrules`、`fluent-syntax`、`toml = "0.8"`、`serde`（版本取锁文件里已有的），核对 `Cargo.lock` 不新增包。此时 `cargo test -p roamkey-i18n` 必须通过（en 与 zh-Hans 的 `main.ftl` 受全部检查）
  - 完成（2026-12-22）：K01–K15 共 42 项单元测试与 1 项文档测试通过。比 contracts 7.1 多两条要求：英文里的数字分支（如 `[0]`）译文必须保留；数字分支要写在复数分支前面。非中英文的规则目前只用小例子验证过。

**Checkpoint**: 主 Agent 合并后运行质量门（与 T001 相同的命令；msvc 检查从本轮起加 `-p roamkey-i18n`），记入 `acceptance.md`

---

## Phase 3: 第 2 轮——前后台与配置、界面引擎封装、macOS 权限说明打包

- [x] T007 [US3] Opus：改 `roamkey-ipc/src/lib.rs`——新增 `FrontendRequest::SetUiLanguage(Option<String>)`（Q16）与 `FrontendEvent::UiLanguage(Option<String>)`（V12），文档注释写明编号与含义（contracts 4.8）；序列化往返测试（含 `None`）。本任务与 T008–T010 由同一执行者连做（加变体后 `roamkey/src/service.rs` 与 `roamkey-gtk/src/lib.rs` 的逐个列举要等 T009、T010 才编译得过）
  - 完成（2026-12-22）。
- [x] T008 [US3] Opus（接 T007）：改 `roamkey/src/config.rs`——`ConfigToml`（约 183 行起）加 `ui_language: Option<String>`，`Config::ui_language()`、`set_ui_language(Option<&str>)`（`None` 时删键，contracts 4.9）；测试见 `quickstart.md` 第 2 节 `config.rs` 一行
  - 完成（2026-12-22）：另加 `save_ui_language`，写盘失败时恢复旧值。
- [x] T009 [US3] Opus（接 T008）：改 `roamkey/Cargo.toml`（加 `roamkey-i18n = { workspace = true }`）与 `roamkey/src/service.rs`——建服务时 `roamkey_i18n::init(Choice::from_config(config.ui_language().as_deref()), None)`，认不出的值记 `warn`；`handle_frontend_request` 处理 Q16：`set_choice`、写配置、回发 V12；同步（`Sync`）时发 V12；顺带把本文件里的中文日志（约 2074、2088 行，以 T002 复查后的位置为准）改成意思相同的英文（FR-015）。逐个列举 `FrontendRequest` 的地方补上 Q16
  - 完成（2026-12-22）：先写盘再切换，V12 回最终存下的值；手改配置静默生效。
- [x] T010 [US1] Opus（接 T009）：改 `roamkey-gtk/src/lib.rs` 与 `roamkey/src/main.rs`——`RunOptions` 加 `ui_language: Option<String>`、去掉 `Copy` 派生（contracts 4.10）；`main.rs` 约 131–133 行构造处补 `ui_language: config.ui_language()`；界面启动时、建任何窗口之前调用 `i18n::init(Choice::from_config(…))`（T011 的函数，先用它的空实现编译）；`needs_settings_window` 与 `dispatch_event` 处理 V12：与 `i18n::choice()` 不同则 `i18n::switch` 并弹提示 `tr!("language-save-failed")`；`dev_snapshot::set_language`（约 96 行）改为调 `roamkey_i18n::set_language_for_tests` 后再设方向（经 T011 的公开函数）；在 `roamkey-i18n/locales/en/settings.ftl` 加 `language-save-failed`（contracts 第 8 节，带说明注释与 `# max-chars: 60`）
  - 完成（2026-12-22）：按还没回执的 Q16 数量判断 V12（N12）。换语言只能经 `request_ui_language`。已知：回执未到时恰好来一次带旧值的同步，会多弹一次“没能保存”，随后自动纠正。
- [x] T011 [P] [US1] Opus：改 `roamkey-gtk/Cargo.toml`（去掉 `fluent-bundle`、`sys-locale`、`unic-langid`，加 `roamkey-i18n = { workspace = true }`）与 `roamkey-gtk/src/i18n.rs`——改为 contracts 4.3 的薄封装：**开工后先提交 `pub(crate) fn init(choice: Choice) {}` 的空实现**供 T010 编译；然后实现 `init`、`switch`、`usable`、`bind`、`bind_string_list`、`connect_changed`（返回句柄、丢弃即注销）、`apply_direction`（`gtk::Widget::set_default_direction`）、字体检查（Pango 查自称的每个字符能否被覆盖，结果经纯函数 `usable_languages` 得出）；登记表是 `thread_local`、弱引用（data-model E09）；纯函数部分的单元测试见 `quickstart.md` 第 2 节
  - 完成（2026-12-22）：转义按控件的 `use-markup` 决定（`AdwComboRow` 默认不解析标记，N14 只对了一部分）；替换下拉选项不会误发“改位置”（N10 不成立）；U3、U4 实测成立。发现印地语在 macOS 上用默认界面字体显示成方框，归 T022 一并处理。
- [x] T012 [US5] Opus（接 T011）：删除 `roamkey-gtk/resources/i18n/en.ftl`、`zh-CN.ftl` 与该目录；把 `roamkey-gtk/src/i18n.rs` 原有测试里仍有意义的迁到 `roamkey-i18n`（002 contracts 第 7 节文字逐条比对的 `PLAIN` 表改为读 `roamkey-i18n` 的 `translate_in(Language::En / ZhHans, …)`；繁体中文的那几条预期改为 `zh-Hant`），放在 `roamkey-i18n/src/lib.rs` 的测试模块里——**只追加测试，不改 T004 的实现**；`grep -rn 'resources/i18n' roamkey-gtk` 无结果
  - 完成（2026-12-22）。
- [x] T013 [P] [US2] Sonnet：macOS 权限说明打包（research R11）——`build-aux/macos-lsui-element.plist` 加 `CFBundleDevelopmentRegion`（`en`）与 `CFBundleLocalizations`（18 个代码，顺序同 `Language::ALL`）；新建 `build-aux/macos/en.lproj/InfoPlist.strings`（现有两条英文）与 `build-aux/macos/zh-Hans.lproj/InfoPlist.strings`（contracts 第 8 节的中文）；`roamkey-i18n/locales/en/shell.ftl` 加 `macos-usage-input-monitoring`、`macos-usage-apple-events`（带说明注释；`zh-Hans/shell.ftl` 此时仍是待翻译，不动，T029 翻译时必须与这份 `zh-Hans.lproj` 的文字一致）；`scripts/copy-macos-dylib.sh` 在约 182 行 `codesign` 之前把 `build-aux/macos/*.lproj` 拷进 `$resources_path`（脚本里已有的变量，约 47 行），已存在则覆盖；用 `plutil -lint` 检查两份 `.strings`；`cargo test -p roamkey-i18n` 的 K13 对 `en` 通过（`zh-Hans` 在 T029 之后受检）
  - 完成（2026-12-22）：按 kickoff N15，扩展 plist 只加 `CFBundleLocalizations`，开发区域由 `copy-macos-dylib.sh` 在签名前改成 `en`；在假的 `.app` 目录上验证过新加的步骤，真正打包与系统弹窗未验证。

**Checkpoint**: 主 Agent 合并后运行质量门；`cargo run -p roamkey-gtk --example ui_selftest` 与改动前相同；`--lang en`、`--lang zh-CN` 的截图与 T001 的一致

---

## Phase 4: 第 3 轮——把界面文字搬进语言文件（各包只写自己的英文区域文件）

各包共同的要求：`.ui` 里去掉文字、需要时补 `id` 与 `TemplateChild`，在 `constructed()` 里用 `i18n::bind` / `bind_string_list` 绑定；有变量的文字用 `tr!` 并在 `i18n::connect_changed` 里重设；改完的 `.ui` 在 `<interface>` 下第一行加 `<!-- i18n: bound -->`；新键只加进本包的英文区域文件，每条带说明注释，需要时带 `# max-chars`；带 Pango 标记的地方由代码包标记、对 `tr!` 的结果做 `glib::markup_escape_text`；英文一字不改；交接说明列出每个新键与出处。完成后该包涉及的英文界面截图与 T001 的一致。

- [x] T014 [P] [US2] Opus：设置窗口——`roamkey-gtk/resources/window.ui`（约 54 处）、`roamkey-gtk/src/window.rs`（剪贴板隐私数量改为 `$n` 复数消息，约 865–867 行；"Disabled / {n} px"约 1131–1133 行；辅助功能行约 1184–1191 行；锁屏恢复提示约 1300 行；X07、X08 两条文件提示约 1334–1346 行，计算机名作为 `$name` 传入后再整体转义）、`roamkey-gtk/src/window/imp.rs`（约 239、268、332–334 行）、`roamkey-gtk/src/release_shortcut.rs`（约 93、122 行）；端口提示里来自系统的错误原文放进 `$detail`（D9）；`roamkey-i18n/locales/en/settings.ftl`
- [x] T015 [US3] Opus（接 T014，同一执行者）：设置窗口的语言选项（contracts 4.7）——在 `roamkey-gtk/resources/window.ui` 的"General"组第一行加 `AdwComboRow`；`roamkey-gtk/src/window.rs` / `window/imp.rs` 填选项（"跟随系统" + `Language::ALL` 的自称；不可用的显示英文名、不可选、带 `language-font-missing`），选中时 `i18n::switch` 后发 Q16（经设置窗口现有的请求发送方法），收到 `connect_changed` 时同步选中项且不再发送；`en/settings.ftl` 加 `language-title`、`language-follow-system`、`language-font-missing`
- [x] T016 [P] [US2] Sonnet：连接详情——`roamkey-gtk/resources/client_row.ui`（约 36 处，"位置"、跨屏修饰键、连接地址三个下拉用 `bind_string_list`；数字占位不动）、`roamkey-gtk/resources/key_row.ui`（约 16 处）、`roamkey-gtk/src/client_row.rs`（约 12、389–395 行的 Pango 标记文字）、`roamkey-gtk/src/client_row/imp.rs`、`roamkey-gtk/src/key_row.rs`、`roamkey-gtk/src/key_row/imp.rs`、`roamkey-gtk/src/client_object.rs`（X03、X04 约 52–54 行；网卡类型约 208–210 行；"ms"保持不译）；两个 `.ui` 里相同的英文共用一个键（contracts 3.1）；005 T042 加的"实验性"那句一并处理；`roamkey-i18n/locales/en/peers.ftl`
- [x] T017 [P] [US2] Sonnet：权限引导与锁屏恢复——`roamkey-gtk/resources/permissions_window.ui`、`roamkey-gtk/src/permissions_window.rs`（约 75–127 行；"needs 1 more permission / {missing} more permissions"改为一条 `$n` 复数消息，去掉 `if missing == 1`）、`roamkey-gtk/src/permissions_window/imp.rs`、`roamkey-gtk/resources/lock_recovery_window.ui`、`roamkey-gtk/src/lock_recovery_window.rs`（约 28–45 行三种状态）、`roamkey-gtk/src/lock_recovery_window/imp.rs`（约 67 行，地址作为 `$addr`）；`roamkey-i18n/locales/en/dialogs.ftl`
- [x] T018 [US2] Sonnet（接 T017，同一执行者）：其余小窗口——`fingerprint_window.ui`、`fingerprint_window.rs`、`fingerprint_window/imp.rs`；`authorization_window.ui`、`.rs`、`imp.rs`（T002 确认不再出现时只去掉文字并绑定，不删窗口）；`clipboard_privacy_window.ui`、`clipboard_privacy_window.rs`、`clipboard_privacy_window/imp.rs`（约 106、108、248 行）；`roamkey-i18n/locales/en/dialogs.ftl`
- [x] T019 [P] [US3] Opus：主窗口——`roamkey-gtk/src/main_window.rs` 在构造时 `i18n::connect_changed(… refresh_all …)`（约 525–531 行的 `refresh_all`），并重设窗口标题；扫出遗漏的界面字面量改为键；`roamkey-gtk/src/main_window/imp.rs`、`roamkey-gtk/resources/main_window.ui`（应当已无文字，加 `<!-- i18n: bound -->`）、`roamkey-gtk/src/device_tile.rs`（遗漏的字面量；系统名经 `os-*` 键）；给 `roamkey-i18n/locales/en/main.ftl` 里方块状态等空间固定的消息加 `# max-chars`（按 Grid 方块 184 宽、11px 字号估算，交接说明写出算法）
- [x] T020 [US4] Opus（接 T019，同一执行者）：画布与识别窗口——003 的 `roamkey-gtk/src/arrangement_canvas.rs`（及其 `imp.rs`）构造时 `set_direction(gtk::TextDirection::Ltr)`，方向键与菜单动作按实际方位（contracts 4.6、D8）；003 的坐标换算、命中判断单元测试加一组"默认方向为从右往左"时结果不变的断言；`roamkey-gtk/src/identify_overlay.rs` 的文字（如有）改键；003 的无障碍标签按 contracts 3.2 第 1 条；`roamkey-i18n/locales/en/main.ftl`
- [x] T021 [P] [US2] Opus：托盘——`roamkey-gtk/src/windows_tray.rs`（约 370–372 行改为 `tr!("tray-open")`、`tr!("tray-quit")` 转 UTF-16；阿拉伯语时 `MFT_RIGHTORDER | MFT_RIGHTJUSTIFY`）、`roamkey-gtk/src/linux_tray.rs`（约 144、153 行；`connect_changed` 里让 `ksni` 刷新菜单）；`roamkey-i18n/locales/en/shell.ftl` 加 `tray-open`、`tray-quit`（`# max-chars: 32`）；三种 Windows 编译检查通过
- [x] T022 [US2] Opus（接 T021，同一执行者）：菜单栏与应用菜单——`roamkey-gtk/src/macos_status_item.rs`（约 53–57 行用 `tr!` 的结果建 `NSString`，保留两个菜单项，在 `connect_changed` 里 `setTitle:`）；`roamkey-gtk/src/lib.rs` 的 `setup_menu`（约 570–580 行：`menu-file`、`menu-close-window`、`menu-quit`，`connect_changed` 里重新 `set_menubar`）与提示（约 707、714、717 行：`toast-device-connected`、`toast-device-entered`、`toast-device-disconnected`，地址与方位作为变量；方位用已有的方位键或新增键，不拼英文）；`roamkey-i18n/locales/en/shell.ftl`
- [x] T023 [P] [US2] Opus：后台通知（contracts 4.4）——`roamkey/src/notify.rs`（X07 改为 `notify-peer-unsupported`；005 的 `TestRecord::Notice` 加 `lang` 字段，值为发通知时的 `roamkey_i18n::current_language().tag()`）、`roamkey/src/file_transfer/failure.rs`（各文字函数改为 `tr!`；`renamed_text` 的首行与结尾行用译文，长度按译文计；截断测试在 `en`、`zh-Hans`、`de`、`ar` 下各跑一遍——此时非英语尚未翻译，测试先用英文回退的结果，T042 之后复跑）、`roamkey/src/file_transfer/mod.rs`、`drag.rs`、`drag/macos.rs`、`drag/windows.rs`（以 T002 复查后的位置为准：剩下的通知改键，系统错误原文放 `$detail`；中文日志改英文）；`roamkey-i18n/locales/en/notify.ftl`（005 contracts 第 8 节的约 19 条，英文以 005 实际代码为准；变量名按 contracts 3.2 第 3 条）；三种 Windows 编译检查通过
- [x] T024 [P] [US2] Opus：截图工具 `roamkey-gtk/examples/ui_snapshot.rs`——`--lang` 接受 18 个代码与旧写法（约 925–930 行）；新增 `--all-langs <目录> [画面…]`（contracts 4.11）；头部用法说明同步
- [x] T025 [US2] Opus（接 T024，同一执行者）：界面自测 `roamkey-gtk/examples/ui_selftest.rs`——新增 `layout` 组 G01–G05 与 `switch` 组 S01–S04（contracts 7.3），`--only <组>`；省略检查的白名单只含计算机名标签（按控件的 CSS 类或名字认出，交接说明写明）；失败行写出语言、画面、控件文字；现有检查全部保留并通过
- [x] T026 [P] [US5] Sonnet：日志改英文（FR-015）——`roamkey/src/connect.rs`（约 574、671 行）、`roamkey/src/capture.rs`（约 1588 行）、`input-capture/src/lib.rs`（约 121 行 `CaptureEvent::FileDrop` 的 `Display`）、`input-capture/src/macos.rs`（约 1191、1325 行），以 T002 复查后的位置为准；只改文字、意思不变；`grep -rnP '(log::|warn!|info!|error!|debug!).*[\x{4e00}-\x{9fff}]'` 在这四个文件里无结果；msvc 检查通过
- [x] T027 Sonnet（第 3 轮各包合并之后，串行）：第 3 收口——确认 `roamkey-gtk/resources/` 下每个 `.ui` 都带 `<!-- i18n: bound -->`；`cargo test -p roamkey-i18n`（K03、K04、K11、K14 对英文）通过；`grep -rnP '[\x{4e00}-\x{9fff}]'` 在非测试的 Rust 代码里只剩测试数据与注释；R02 列出的每一处在 `text-inventory.tsv` 里都能对上一个键（缺的补进对应包的英文区域文件与代码，逐个列出改到的文件）；把最终的英文消息数写进 `acceptance.md`

**Checkpoint**: 主 Agent 运行质量门；`ui_selftest` 全部通过；`--lang en` 全部画面与 T001 的逐张对比一致（差异逐张写原因）

---

## Phase 5: 第 4 轮——术语表与翻译

各翻译包共同的要求：输入是冻结后的 `roamkey-i18n/locales/en/*.ftl`（含说明注释与长度预算）、`roamkey-i18n/glossary.toml`、`specs/004-i18n-18-languages/acceptance/text-inventory.tsv`（中文稿出处）与 contracts 第 3、5、6 节；只写自己语言的 `roamkey-i18n/locales/<代码>/` 6 个文件、`build-aux/macos/<代码>.lproj/InfoPlist.strings` 与审校清单 `specs/004-i18n-18-languages/acceptance/translations/<代码>.tsv`（列：键、英文、中文、译文、出现位置）；按区域逐个文件翻译，翻完删除该文件的 `# status: pending`；数量消息按该语言的复数类别写齐（K06）；`cargo test -p roamkey-i18n` 对本语言全部通过；`cargo run -p roamkey-gtk --example ui_selftest -- --only layout` 对本语言的结果写进交接说明；`plutil -lint` 本语言的 `.strings`。

- [x] T028 [US5] Opus：术语表定稿 `roamkey-i18n/glossary.toml`——补齐 contracts 6.1 列出的其余术语；18 种语言的 `forms` 齐全，有词形变化的语言补变形或前缀写法；`skip` 写明原因；`note` 用中文；`cargo test -p roamkey-i18n` 的 K08 对英文与 `zh-Hans/main.ftl` 通过。交接时附 18 种语言的核心术语对照表，由主 Agent 更新 contracts 6.2
  - 完成（2026-12-22）：36 条术语；日语、韩语的主控端/被控端改为“メインPC / サブPC”“메인 PC / 서브 PC”；`contracts/interfaces.md` 6.2 已按定稿重写。
- [x] T029 [P] [US2] Sonnet（接 T028）：简体中文与繁体中文——`roamkey-i18n/locales/zh-Hans/`（`main.ftl` 已有，补其余 5 个区域；有中文稿的照用中文稿）、`roamkey-i18n/locales/zh-Hant/`（台湾用词，D2；品牌名"漫鍵"）、`build-aux/macos/zh-Hant.lproj/InfoPlist.strings`、`acceptance/translations/zh-Hans.tsv`、`zh-Hant.tsv`
- [x] T030 [P] [US4] Opus（接 T028）：阿拉伯语——`roamkey-i18n/locales/ar/`、`build-aux/macos/ar.lproj/InfoPlist.strings`、`acceptance/translations/ar.tsv`；现代标准阿拉伯语（D2）；六个复数类别；方位词按实际方位（D8）；数字 0–9（D4）
- [x] T031 [P] [US2] Opus（接 T028）：印地语——`roamkey-i18n/locales/hi/`、`build-aux/macos/hi.lproj/InfoPlist.strings`、`acceptance/translations/hi.tsv`
- [x] T032 [P] [US2] Opus（接 T028）：俄语、波兰语——`roamkey-i18n/locales/ru/`、`pl/`，两个 `.lproj`，两份 `.tsv`
- [x] T033 [P] [US2] Sonnet（接 T028）：日语、韩语——`roamkey-i18n/locales/ja/`、`ko/`，两个 `.lproj`，两份 `.tsv`
- [x] T034 [P] [US2] Sonnet（接 T028）：西班牙语、巴西葡萄牙语——`roamkey-i18n/locales/es/`（不分地区，D2）、`pt-BR/`，两个 `.lproj`，两份 `.tsv`
- [x] T035 [P] [US2] Sonnet（接 T028）：法语、意大利语——`roamkey-i18n/locales/fr/`、`it/`，两个 `.lproj`，两份 `.tsv`
- [x] T036 [P] [US2] Sonnet（接 T028）：德语、荷兰语——`roamkey-i18n/locales/de/`、`nl/`，两个 `.lproj`，两份 `.tsv`
- [x] T037 [P] [US2] Sonnet（接 T028）：印尼语、土耳其语、越南语——`roamkey-i18n/locales/id/`、`tr/`、`vi/`，三个 `.lproj`，三份 `.tsv`
  - T029–T037 合并结果（2026-12-22）：17 种语言各 307 条、无 pending 标记；17 份对照表由同一脚本从 `.ftl` 重新生成；`cargo test -p roamkey-i18n` 46 + 1 项通过。版面是否放得下见 T038，含义复核见 T040；没有母语者审读。
- [x] T038 [US2] 主 Agent（T029–T037 都合并之后）：运行 `cargo test -p roamkey-i18n`、`ui_selftest -- --only layout`、`ui_snapshot -- --all-langs`，把失败项（语言、画面、键、现状长度）按语言整理成清单写进 `acceptance.md`，并抽看截图（`quickstart.md` 第 3 节第 1 步）
- [x] T039 [US2] 原翻译包（接 T038）：按 T038 的清单改自己语言的文件——先换更短的说法；缩短后仍放不下的列出来交主 Agent 决定（不得擅自改界面代码或放大窗口）
- [x] T040 [US5] Opus（未参与任何翻译，只读）：回译抽查——每种语言抽查：全部带数量的消息、全部带计算机名的消息、首屏与主控端画面的全部消息、设置窗口随机 20 条、全部通知；把译文译回中文，与中文稿或英文对照含义与术语；问题写进 `specs/004-i18n-18-languages/acceptance/translation-review.md`（语言、键、问题、建议），不改任何文件
  - 完成（2026-12-22）：三名未参与翻译的 AI 复核员把 17 种语言各 307 条全部读完（先于 T038 进行，因版面检查工具未交付），共 210 条意见，见 `acceptance/translation-review.md`。T039 若再改短文字，改到的条目需补看。
- [x] T041 [US5] 原翻译包（接 T040）：按 `translation-review.md` 改自己语言的文件，在该文件里逐条注明"已改 / 不改及理由"
  - 完成（2026-12-22）：210 条全部采纳并写回，4 条因规定术语改写；由主 Agent 按报告统一写入，没有退回原翻译包；`cargo test -p roamkey-i18n` 46 + 1 项通过。
- [x] T042 Sonnet（T041 全部合并之后，串行）：第 4 收口——删除 `roamkey-i18n/src/checks.rs` 里全部 `// 004-R3` 的跳过逻辑（含 K11 对 `<!-- i18n: bound -->` 标记的依赖，标记本身从各 `.ui` 删除）与全工作区的 `#[allow(dead_code)] // 004-R3`，处理由此暴露的告警；`grep -rn "004-R3"`、`grep -rn "status: pending" roamkey-i18n/locales`、`grep -rn "i18n: bound" roamkey-gtk/resources` 都无结果；`cargo test -p roamkey-i18n` 无跳过地通过；T023 的通知截断测试复跑通过；逐个列出改到的文件

**Checkpoint**: 主 Agent 运行质量门（含 `ui_selftest` 全部组与三种 Windows 编译检查）

---

## Phase 6: US1 验收——打开就是我的语言

每条验收任务按 `quickstart.md` 第 6 节的对应行做，结果写进 `acceptance.md`；做不到的写"未测"与原因，不能因为单元测试通过就勾成完成。

- [x] T043 [US1] 场景 1（日语系统首次打开是日语）：匹配例子表；`--lang ja` 截图；U10 的结果；系统语言实况记"未测：不改用户电脑的系统语言"
- [x] T044 [US1] 场景 2（瑞典语 → 英语）
- [x] T045 [US1] 场景 3（繁体中文；含打包机上打印的 `sys_locale` 结果）
- [x] T046 [US1] 场景 4（`pt-PT` → 葡萄牙语、`es-MX` → 西班牙语）

## Phase 7: US2 验收——18 种语言都完整

- [ ] T047 [US2] 场景 1（全部画面、托盘 / 菜单栏、提示都是该语言）：K02、K07–K09 无跳过通过；截图抽看记录；macOS 菜单栏与应用菜单按 `quickstart.md` 5.2 在用户同意的时段看；Windows、Linux 托盘记未测
- [x] T048 [US2] 场景 2（德语、俄语等不截断、首屏紧凑）：`layout` 组 18 种语言全部通过的输出
- [x] T049 [US2] 场景 3（单复数）：K06 与数量遍历测试；回译抽查里数量消息一项的结论
- [x] T050 [US2] 场景 4（macOS 权限说明）：K13、`plutil -lint`、应用包结构（`quickstart.md` 5.1）；真实弹窗按用户决定做或记未测
  - 状态（2026-12-22）：K13、`plutil -lint`、应用包结构通过（`acceptance.md` 第 11、12 节）；真实权限弹窗记未测，要有人第一次打开安装包时看

## Phase 8: US3 验收——想换语言随时换

- [x] T051 [US3] 场景 1（列表用自称、有"跟随系统"）：设置窗口英文、阿拉伯语、日语截图
- [x] T052 [US3] 场景 2（1 秒内切换）：`switch` 组 S01、S02 的输出与用时
- [x] T053 [US3] 场景 3（重启后仍是所选）：`quickstart.md` 第 4 节第 1 步；`switch` S03、S04
- [x] T054 [US3] 场景 4（跟随系统随系统变）：删键核对；系统语言实况记未测
  - 状态（2026-12-22）：删键核对通过；切换系统语言会影响用户正在用的电脑，实况记未测

## Phase 9: US4 验收——从右往左

- [x] T055 [US4] 场景 1（整体镜像）：G05；阿拉伯语全部截图逐张结论；U3 的结论
- [x] T056 [US4] 场景 2（画布不镜像、穿越方向一致）：G05 的横坐标比对；隔离实例（`quickstart.md` 第 4 节第 3 步）；三台 Mac 实测按用户安排与 003 一起做
  - 状态（2026-12-22）：通过：画布横坐标与英文一致、隔离实例 38 项、三台 Mac 真机 22 项，见 acceptance.md 第 3、10 节
- [x] T057 [US4] 场景 3（计算机名与 IP 方向）：隔离符测试；阿拉伯语含名字的截图；U4、U5 的结论

## Phase 10: US5 验收——以后改了文字也不会缺

- [x] T058 [US5] 场景 1（缺翻译时检查失败并指出语言与键）：K02 反例测试的输出；另在临时副本里删一条译文跑一次 `cargo test -p roamkey-i18n`，记录输出（不提交这个改动）
- [x] T059 [US5] 场景 2（缺翻译时显示英文）：K15
- [x] T060 [US5] 场景 3（术语一致）：K08 无跳过通过；术语表条数

---

## Phase 11: 收尾

- [x] T061 边界情况（`spec.md` Edge Cases 六条）与 FR-001–FR-015 逐条核对，写进 `acceptance.md`：做到的、未测的、不成立的分别列出（缺字体一条：`usable_languages` 单元测试，真机未测；长计算机名：G03 白名单内的名字标签用中间省略，`host-same-name` 截图；两台电脑语言不同：data-model I19 的核对）
- [x] T062 成功标准 SC-001–SC-005 逐条记录（缺失项数、截断画面数、匹配例子数、切换用时、方向比例）；SC-003 写明只能以单元测试与截图代替
- [x] T063 `research.md` 未核实事项 U1–U11 逐条写结论：已确认、已否定（采用了哪条退路）、未测
- [x] T064 Windows 打包机：按 `quickstart.md` 5.3 在本机交叉编译测试程序后拷到打包机的单独测试目录运行，结果与收尾四项核对写进 `acceptance.md`
- [x] T065 [P] Sonnet：改 `README.md`——支持的 18 种语言；怎么换语言（设置 › General › Language）、跟随系统的规则（D1、D2）；已知限制（D5 的 GTK 自带文字、D6 缺字体、D7 权限说明跟随系统语言、D10、译文由 AI 翻译未经母语者审校）
- [x] T066 [P] Sonnet：改 `DOC.md`——`roamkey-i18n` 的结构与文件布局、`tr!` / `bind` 的用法、加一句新文字的流程（英文加键与说明注释 → 18 种语言 → 检查）、K01–K15 的含义、配置键 `ui_language`、Q16 / V12、截图工具与界面自测的新参数
- [x] T067 主 Agent 最终质量门（`quickstart.md` 第 1 节全部命令，含测试程序交叉编译与 `ui_selftest` 全部组），与 T001 的基线对比，写进 `acceptance.md`
- [x] T068 Opus（未参与实施）：只读复核全部改动与 `acceptance.md`，重点是：`.ui` 搬家后有没有绑错控件或漏掉文字（对照 `text-inventory.tsv`）、英文是否一字未改、从右往左时画布与方向键、后台通知的语言、配置的读写与旧配置兼容、`cfg` 与告警；发现的问题列表交主 Agent
- [x] T069 主 Agent：包体与清单——`wc -c roamkey-i18n/locales/*/*.ftl` 与 `build-aux/macos/*.lproj/InfoPlist.strings` 的合计写进 `acceptance.md`，与 research R14 的估算对比；核对 18 份 `acceptance/translations/*.tsv` 齐全、行数等于消息数
- [x] T070 主 Agent 提交：提交前扫描本次改动与 `specs/004-i18n-18-languages/` 有无真实主机名、电脑名、地址、指纹、账号（截图里只应有 `sample-*` 与 `192.0.2.x`）；只提交到当前分支，不推送、不打安装包（Q14）

---

## Dependencies & Execution Order

- **Phase 1** 在 005 提交之后：T001 → T002 → T003。
- **Phase 2（第 1 轮）** 依赖 T003：T004 → T005 → T006（同一执行者）。
- **Phase 3（第 2 轮）** 依赖 Phase 2 合并。包内顺序：T007 → T008 → T009 → T010（同一执行者）；T011 → T012（同一执行者；T011 先提交空的 `init`，T010 才能编译——本轮唯一的跨包依赖）；T013 独立。
- **Phase 4（第 3 轮）** 依赖 Phase 3 合并。包内顺序：T014 → T015；T017 → T018；T019 → T020；T021 → T022；T024 → T025。T016、T023、T026 各自独立。T027 在本轮其余任务合并之后串行。T020 依赖 003 的画布文件已存在（003 已交付）。
- **Phase 5（第 4 轮）** 依赖 T027：T028 → T029–T037（并行）→ T038 → T039 → T040 → T041 → T042。
- **Phase 6–10（验收）** 依赖 T042。本机部分白天可做；`quickstart.md` 5.2 的项目按用户安排；US2-4 的真实弹窗等用户决定。
- **Phase 11**：T061–T064 依赖验收；T065、T066 可与验收并行（依赖 T042）；T067 在 T065、T066 之后；T068 在 T067 之后；T069 可在 T042 之后任意时间；T070 在 T068 的问题处理完之后。
- 起草时（2026-12-21）检查过：任务之间的依赖没有环；每条实现任务提到的文件都在 `plan.md` 的文件清单里；同一轮内不同工作包的文件不重叠（跨轮重叠见 `plan.md` 编排说明第 1 条）。

### 并行示例

```text
第 2 轮同时开始：T007（Opus）、T011（Opus）、T013（Sonnet）
第 3 轮同时开始：T014（Opus）、T016（Sonnet）、T017（Sonnet）、T019（Opus）、T021（Opus）、T023（Opus）、T024（Opus）、T026（Sonnet）
第 4 轮：T028（Opus）完成后同时开始 T029（Sonnet）、T030–T032（Opus）、T033–T037（Sonnet）
```
