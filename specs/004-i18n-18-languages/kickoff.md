# 004 开工说明（T002 复查结果）

- 对照对象：提交 `13e8157`（005 第 2 轮）加 2026-12-21 22:19 前后的工作区。005 第 3 轮正在改 `roamkey/src/{service,capture,emulation,connect,main,lib}.rs`、`file_transfer/`、`roamkey-proto`、`clipboard.rs`、两个 `.ui`，这些文件的行号还会动，动手前用函数名重新定位。
- 只读了代码、文档和本机 cargo 缓存里的依赖源码。没有编译、没有运行、没有联网。标"推断"的是读代码得出、没有运行验证的；标"未核实"的是没有找到依据的。
- 没有提到的条目与原文一致。**先看第 1 节。**
- T002 还没做完的部分：`acceptance/text-inventory.tsv`（要写进仓库，且要等 005 提交后文字冻结）、把本文的改动写回 `plan.md`、`contracts/interfaces.md`、`tasks.md`。

## 0. 主 Agent 的决定（2026-12-22，用户没有看过，可以修改）

1. 第 1 节的 N1–N26 全部按"建议"一栏采纳。**本文与 `plan.md`、`contracts/interfaces.md`、`tasks.md` 不一致时以本文为准**，那三份只在各轮结束时回写结果，不逐条改写。
2. N1 的枚举改造没有放进 005，由 T023 做。
3. 小数点一律用 `.`，不加千位分隔（D4 的补充）。
4. 手改配置文件换语言时静默生效，不弹提示。
5. 后台发出的通知由后台翻译（2.5）。
6. 系统缺字体的语言：做不出"灰掉"时改为不列出，并在说明里写明（待用户决定，答复前按此做）。
7. 分轮与并行按第 4 节；第 3 轮先 D、G、I、K，再 E、F、H、J。
8. 005 最终代码里新增的通知原因 `not_sent` 与 `return_lost` 一并翻译。

## 1. 开工前要先定下来的

### 1.1 照原方案做会失败或出错

| # | 问题 | 依据 | 建议 |
| --- | --- | --- | --- |
| N1 | **005 的通知是用英文片段拼出来的，不能逐段换成 `tr!`**。"the files""N items""“名字”"先拼成 `subject` 再嵌进句子；对方名字取不到时是 "another computer"；"The files were saved…"是公用后半句；"Did not put … into the app: {why}"、"1 link was / N links were"、"; the other files were received"都是半句 | `failure.rs` 的 `peer_phrase`（314）、`discarded_text`（335）、`text_for`（349，`SAVED`）、`receiving_text`、`links`（429）、`links_skipped_text`、`links_not_sent_text`；`mod.rs` 的 `offer_subject`（923）、`UNKNOWN_SUBJECT`（1051）；`drag.rs:182`。违反 contracts 3.2 第 1 条。俄、波、阿、德语里"N 个项目"嵌进不同句子要变格 | 005 提交后、T023 里先改结构：`subject` 由 `String` 改为枚举 `Subject { Unknown, Named(String), Count(u32) }`，所有 `*_text` 收枚举；每种情形一条整句消息，句内按 `$count` 选：`[0]` 不知道、`[1]` 一个（用 `$what`）、`*[other]` 多个。"已保存到接收文件夹"写进每条整句。T023 工作量明显大于原估计，仍给 Opus |
| N2 | **`Notices::receiving` 用文字比较判断"还不知道是什么"**（`known != UNKNOWN_SUBJECT`）。文字一翻译，换语言后就判断错 | `mod.rs` 约 1166–1175 | 随 N1 的枚举一起解决 |
| N3 | **改名通知翻译后可能一项都列不出来**。上限 Mac 200、Windows 255 个 UTF-16 单位；一项最长 83，加换行 84，再减结尾行前的换行，首行加结尾行在 Mac 上最多 115。英文（100 个改名时）约 57 + 50 = 107，已接近上限；德、俄语必然更长。`renamed_text` 放不下就 `break`，通知只剩首尾两行。005 contracts 第 8 节第 5 条"第一项总能放下"只对现在的文字成立 | `failure.rs:503` 起、`MACOS_NOTICE_MAX_UTF16` | 首行和结尾行加长度预算，合计不超过 110（例如 `# max-chars: 60` 与 `50`，数字按 3 位计）；阿拉伯语隔离符也算长度；放不下时先缩短结尾行（"另有 N 个"），保证至少列一项。加测试：18 种语言、100 个改名、单项最长时 `listed ≥ 1` |
| N4 | **K03、K04 只扫 `tr!("…")` 字面量，第 1 轮就过不了**。78 个键里有 26 个经变量或表使用：`status_text_key`、`os_text_key`、`MENU_STEPS`、`canvas.*` 菜单的 `item("arrange-identify", …)`、`tr!(title_key)`、`tr!(key)`、`tr!(if … {…})` | `device_tile.rs:24–43、203、234`，`main_window.rs:682、698、714、1097`。contracts 4.2 自己也要求"用 `match` 返回字面量键"，与 K04 矛盾 | K04 改为"键在非测试代码里以完整字符串字面量出现过"（已核对，78 个全部满足）；K03 改为两条：`tr!`、`bind`、`bind_string_list` 的直接字面量必须存在；其余形如已有前缀（contracts 3.1 表）的字面量也必须存在。扫描要能跨行 |
| N5 | **K06 会判现有的两份 `main.ftl` 不合格，而 T006 要求它们通过**。`tile-position-right/left/below/above` 用的是数字分支 `[1]`，不是复数类别；`home-found-some-awaiting` 英文按 `$m` 分支、中文按 `$n` 分支 | `en.ftl`、`zh-CN.ftl` 的"无障碍文字"与首屏两节 | K06 允许数字字面量分支（不计入类别覆盖）；"英文按数量分支"改为按变量集合判断：译文可以按 `$n`、`$m` 任一或嵌套分支，每个被分支的变量单独核对类别 |
| N6 | **K06 直接用语言代码建复数规则会报错**。`intl_pluralrules` 的 `create` 是精确匹配，表里只有 `zh`、`pt`（和 `pt-PT`），没有 `zh-Hans`、`zh-Hant`、`pt-BR` | `intl_pluralrules-7.0.2/src/lib.rs` 的 `create`、`rules.rs` 的 `PRS_CARDINAL` | 检查里只取语言子标签。运行时不受影响：`fluent-bundle` 先做语言协商，会落到 `zh`、`pt` |
| N7 | **有些消息英文不分单复数，别的语言要分，检查发现不了**。`host-connected-count`（"{ $n } connected"）、`tile-position-right-below` 等四条、N1 里的计数句 | 俄语"Подключён 1 / Подключено 3"；spec US2 场景 3 举的正是"已连接 1 台" | 英文消息加一种注释 `# plural: n`（或 `n, m`），K06 对带注释的消息强制核对；数量遍历测试也按它取消息 |
| N8 | **`refresh_all()` 换不掉主窗口的大部分文字**，三处原因：(a) 约 20 处固定文字只在 `setup()` 里设一次（295–318）；(b) `DeviceTile::set_info` 内容没变就提前返回，状态、徽标、提示、无障碍标签不重设；(c) `set_menu` 菜单没变就提前返回，方块菜单仍是旧语言 | `main_window.rs:290、617`，`device_tile.rs:518、596` | `setup()` 拆出 `apply_static_texts()`，语言变化时先调它；`DeviceTile` 加 `retranslate()`（跳过相等判断，重设文字并重建菜单），主窗口遍历画布方块与两个大方块调用。T019 的描述要改 |
| N9 | **画布上已有的方块不会跟着换方向**。画布已固定从左往右（`arrangement_canvas/imp.rs:129`，003 已做），新建方块时用 `set_direction(default_direction())` 写死了当时的方向（405），方块随后一直复用 | `imp.rs:397–408`、`set_items` 的复用分支 | T020 改为：语言变化时对每个方块重设一次方向。T020 里"画布固定方向"已完成，坐标不镜像也已有测试与 `host-rtl` 画面，只剩这一项与核对 |
| N10 | **替换下拉框选项会误发"改位置"请求**。`GtkStringList` 整体替换时选中项可能先变成第一项或无，`selected` 通知接的是 `handle_position_changed`，会真的把那台电脑挪位；跨屏修饰键、连接地址两个下拉同理（选中项的具体变化是推断） | `client_row/imp.rs:134–141、229、238、350`；`client_row.rs:105` 的属性绑定 | `bind_string_list` 只负责换字；三个下拉在换字期间屏蔽各自的处理函数并恢复选中项。自测 `switch` 组加一条：切换语言除 Q16 外不发任何请求（S03 改成这个意思） |
| N11 | **连接地址下拉不能用 `bind_string_list`**。选项是运行时拼的（"Auto""Fastest"、地址、"— locked"、网卡类型），并有 `address_signature` 判断"看上去没变就不重建" | `client_row/imp.rs:545–611` | 改为重建时用 `tr!`，签名里加入 `roamkey_i18n::generation()`，`connect_changed` 里触发一次重建 |
| N12 | **V12 的"与当前选择不同就当作保存失败"会误报**。(a) 连续换两次语言时，第一次的回执晚到，界面会跳回去并弹"没能保存"；(b) 用户手改配置文件后，后台 `handle_config_change` 末尾会整体同步，也会弹这个提示；(c) 后台 `save_config()` 不返回失败，只写日志，按原文写不出"保存失败回旧值" | data-model 3.2、T010；`service.rs:1884–1921`、`1841` 附近的 `save_config` | 界面记住"还没回执的 Q16 数量"：大于 1 时忽略 V12；等于 1 时不同才算失败；等于 0 时是外部改动，静默切换。后台处理 Q16 时直接看 `config.write_back()` 的结果，失败则恢复旧值再回 V12。`handle_config_change` 里也要重新读 `ui_language` 并 `set_choice` |
| N13 | **界面启动时调 `i18n::init` 的位置不能是 `main.rs` 或 `run_with_options` 开头**。设默认方向、查字体都要在 GTK 初始化之后；GTK 初始化时还会按**系统语言**自己设一次默认方向（本机 GTK 4.24.2 用到 `pango_language_get_scripts` 与 `hb_script_get_horizontal_direction`，库里没有 research R08 第 2 条说的 "default:LTR"） | `lib.rs:379` `gtk_main`；`connect_startup` 里现有 `glyph_font::install()`、`setup_menu` | 放在 `connect_startup` 里、`glyph_font::install()` 之后、`setup_menu` 之前。系统是阿拉伯语而用户选了英语时，必须显式设回从左往右，不能省 |
| N14 | **`AdwPreferencesRow` 的标题和说明默认按 Pango 标记解析**，绑定时要转义，否则含 `&` 的译文会显示不出来。`window.ui:118` 的 "Hostname &#38;amp; Port" 就是为此双重转义的，搬进 `.ftl` 后值是 "Hostname & Port"，又违反 K12（不许出现 `&`） | `window.ui:118`；K12；libadwaita 默认值是推断 | `bind` 对 `AdwPreferencesRow` / `AdwPreferencesGroup` 的 `title`、`subtitle`、`description` 与 Toast 统一做 `markup_escape_text`；K12 只禁 `<`、`>`，`&` 在英文同键也有时允许 |
| N15 | **`CFBundleDevelopmentRegion` 会重复**。`cargo-bundle` 自己已写入 `CFBundleDevelopmentRegion = English`，扩展 plist 是整段追加的，加进去就有两个同名键 | `cargo-bundle-0.11.0/src/bundle/osx_bundle.rs:232、336`。用小样例试过：`plutil -lint` 报 OK，后一个生效；系统读取时取哪个未核实 | T013 只加 `CFBundleLocalizations`，区域在 `copy-macos-dylib.sh` 签名前用 `PlistBuddy -c "Set …"` 改成 `en` |
| N16 | **U10 的做法跑不起来**：`ui_snapshot` 遇到未知参数按位置参数处理后报错，而且总是先强制一种语言，不看系统语言；`cargo test` 与主程序同样不收 `-AppleLanguages` | `ui_snapshot.rs:1414–1470、1519` | 加一个只打印 `get_locales()` 和匹配结果、不解析参数的小示例 `roamkey-i18n/examples/locales.rs`，用 `-AppleLanguages '(ja)'` 跑（是否生效仍未核实）；打包机上也用它，代替 T004 的 `#[ignore]` 测试 |
| N17 | **版面测量放进 `ui_selftest` 多半测不准**。它的窗口从不显示，控件没有分配尺寸，`is_ellipsized()` 不可信（推断）；`ui_snapshot` 才会以全透明、不抢焦点的方式真正显示窗口 | `ui_selftest.rs` 没有 `present`；`ui_snapshot.rs` 头部说明 | G01–G05 改做成 `ui_snapshot -- --check-layout [--lang …]`，复用已有的 58 个画面；`ui_selftest` 只加 `switch` 组。T024、T025 同一执行者，不影响分组 |

### 1.2 文件清单与任务依赖要补的

| # | 问题 | 建议 |
| --- | --- | --- |
| N18 | **第 2 轮删掉 `Language::ZhCn` 后，测试编译不过**：`main_window.rs:1474–1475`、`device_tile.rs:665、719–733、837` 在用。这两个文件排在第 3 轮的包里 | T012 的清单加上这两个文件，只改测试里的 `ZhCn` → `ZhHans` |
| N19 | **"文件"两个字会显示在拖影上，还会经网络发给别的电脑**：`emulation.rs:1285`（旧版对端只发"经过"消息时）、`input-capture/src/file_drag.rs:146`（没有预览信息时）。都不在 004 的清单里；后者违反 data-model I19"没有译文经网络发送"，而 `input-capture` 又用不了翻译引擎 | `input-event` 加一个判断"没有名字"的约定（例如常量 `UNNAMED = "File"`，旧版对端会显示成英文）；`file_transfer/drag.rs` 的 `Preview::show`（186）显示前换成 `tr!("notify-unnamed-files")`。归 T023，清单加 `emulation.rs`、`file_drag.rs`、`input-event/src/lib.rs` |
| N20 | 漏列的界面文字：`client_row.rs:130`（"no ip addresses…"提示）、`client_row/imp.rs:564`（"Fastest"）与约 591（"— locked"）、`key_row.rs:318`（"(not yet connected)"）、`356`（"Natural"）、`362`（"Clipboard"）、`device_tile.rs:213`（`"{name}, {status}"` 拼接）、`window.ui:129`（"could not determine hostname"）、`service.rs:1849`（取不到名字时的 "client {n}"） | 前五处归 T016；`device_tile` 归 T019（加一条 `tile-label-no-position`）；`service.rs` 归第 2 轮 T009，改为取不到名字时返回空，由通知句处理 |
| N21 | X07 在两处各有一份相同英文：`notify.rs` 的 `peer_unsupported_message` 与 `window.rs:1338`，分属并行的 T023、T014 | 键只由 T023 定义为 `notify-peer-unsupported`（`notify.ftl`），T014 直接用；第 3 轮开始前由主 Agent 先把这一条加进 `en/notify.ftl` |
| N22 | 日志改英文的清单（T026）不全。还有中文的日志或错误文字：`roamkey-proto/src/lib.rs` 163、450–453、1007–1008；`file_transfer/drag.rs` 约 7 处；`drag/macos.rs` 约 11 处；`drag/windows.rs` 约 8 处；`drop.m:62`；`macos.rs:1188`；`capture.rs`（"对端不支持文件拖拽"）；`service.rs` 两处 | `drag*` 归 T023；`service.rs` 归 T009；其余归 T026，清单加 `roamkey-proto/src/lib.rs` 与 `drop.m`。注释里的中文不在 FR-015 范围内 |
| N23 | K11 的允许值（空、纯数字、`…`、`—`）不含 `client_row.ui:36` 的示例 IP 占位 | 允许 IP 地址形式 |
| N24 | contracts 3.1 的键前缀表少了实际在用的 `arrange-`、`tile-`、`follow-`、`device-unreachable`；表里的 `canvas-` 没人用 | 改表，键名不动 |
| N25 | T005 的基数变了：现有 78 条（文档写 54），英文 5097 字节 | 只改数字 |
| N26 | 旧测试会失败：`permissions_window`、`lock_recovery_window.rs:85–97`（对文案内容断言）、`client_object.rs:284`（网卡类型）、`window.rs:1378`（通知转义） | 各包自己改，断言改对 `translate_in(Language::En, …)`；"不劝用户盲打密码"那条要对 18 种语言抽查，放进回译 |

### 1.3 已经核对、可以照原方案做的

- **Q16、V12 没有被占用。** 后台现用到 Q15、V11。
- `authorization_window` 仍会出现（U11 结论）：`emulation.rs` 收到 `ListenEvent::Rejected` → `service.rs:1933` → `Window::request_authorization`（`window.rs:1244`）。要翻译。
- `FrontendEvent::Error` 现在没有任何地方发出，不用为它准备文字。
- 系统语言来源（U1，读源码）：macOS 用 `CFLocaleCopyPreferredLanguages`，Windows 用 `GetUserPreferredUILanguages`，Linux 依次读 `LANGUAGE`、`LC_ALL`、`LC_MESSAGES`、`LANG`。返回的具体写法仍要实测。
- 数字（D4，读源码）：`fluent-bundle` 直接 `to_string()`，恒为 0–9，也没有千位分隔。
- 不新增第三方包：所需五个包都在锁文件里。`toml` 有 0.8.23 与 1.1.2 两个版本，写 `"0.8"` 即可。

实际位置（22:19 的工作区）：`roamkey-gtk/src/lib.rs` 的 `RunOptions` 323、`gtk_main` 379、`setup_menu` 约 580、`needs_settings_window` 约 692、`dispatch_event` 约 712、`dev_snapshot::set_language` 104；`main.rs:134`；`config.rs` 的 `ConfigToml` 186、`launch_at_login` 1144–1155；`service.rs` 的 `Service::new` 1042、`handle_frontend_request` 1392、`sync_frontend` 约 2848。

## 2. 用户可见文字清单

数量是位置数。去重后估计共约 **295 条**，与原估算 290 一致，翻译量约 5000 条。

### 2.1 已在 `.ftl` 里：78 条

`en.ftl`、`zh-CN.ftl` 键集合一致。其中 7 条有数量分支：`home-found-count`、`home-found-awaiting`、`home-found-some-awaiting`、`tile-position-right/left/below/above`。使用处：`main_window.rs`、`device_tile.rs`、`window/imp.rs:400–404`。

### 2.2 写死在 `.ui`：130 处，去重 117 条

| 文件 | 处数 | 行 |
| --- | --- | --- |
| `window.ui` | 49 | 8–435；另有不译的 `4252`、`…`、三处 `—` |
| `client_row.ui` | 34 | 4–192；另有不译的示例 IP（36）与端口（52） |
| `key_row.ui` | 16 | 25–147 |
| `permissions_window.ui` | 9 | 8–111 |
| `clipboard_privacy_window.ui` | 7 | 10–74 |
| `fingerprint_window.ui` | 6 | 10–99 |
| `authorization_window.ui` | 5 | 10–81 |
| `lock_recovery_window.ui` | 4 | 39–94 |
| `main_window.ui` | 0 | — |

- 其中 26 处没有 `translatable="yes"`（例如 `client_row.ui:66–69` 的左右上下、`fingerprint_window.ui` 的说明），**不能靠这个标记找文字**。
- 有几处只是初始占位，运行后被 Rust 覆盖（`window.ui` 的 "0 apps""Disabled"、锁屏恢复窗口的两条）：删掉即可，不必建键。
- 005 T042 的"实验性"说明已在工作区：`client_row.ui:180`、`key_row.ui:126`，两处相同。

### 2.3 写死在 Rust，界面侧：约 81 处，约 65 条

| 文件 | 处数 | 位置与内容 |
| --- | --- | --- |
| `permissions_window.rs` | 18 | 75–127；手工单复数 77–79 |
| `lock_recovery_window.rs`、`imp.rs` | 13 | 28–45；`imp.rs:67` |
| `window.rs` | 13 | 865–867（手工单复数）、1131–1133、1184–1191、1301、1338、1342 |
| `window/imp.rs` | 3 | 239、268（复制到剪贴板的版本信息，建议不译）、332 |
| `client_row.rs` | 5 | 12、130、389–395 |
| `client_row/imp.rs` | 3 | 564 两处、约 591 |
| `client_object.rs` | 5 | 52–54、208–210 |
| `key_row.rs` | 3 | 318、356、362 |
| `release_shortcut.rs` | 2 | 93、122。419–422 的 Home、End、PgUp、PgDn 是键帽，建议不译 |
| `clipboard_privacy_window/imp.rs` | 3 | 106、108、248 |
| `lib.rs` | 6 | 584–586 应用菜单；752、759 与其后一条 Toast。759 的 `{pos}` 直接用了英文 left / right，要换成方位键 |
| 三个托盘 | 6 | `linux_tray.rs:144、153`，`windows_tray.rs:371、373`，`macos_status_item.rs:54、56` |
| `device_tile.rs` | 1 | 213 |

端口提示（`window.rs:620` `update_port`）现在把后台错误原文直接弹出来，外面没有说明句：要新增一条"端口没有改成：{ $detail }"。识别窗口只显示计算机名，没有要翻的文字。

### 2.4 写死在 Rust，后台侧：约 30 处

| 位置 | 内容 | 条数 |
| --- | --- | --- |
| `failure.rs` `text_for` | 各类失败，含 005 第 3 轮新加的 `ReturnLost` | 12 |
| `failure.rs` `discarded_text` | Mac 上没放进程序、文件已删 | 3 |
| `receiving_text`、`paste_ready_text`、`send_failed_text` | 开始接收（有无大小）、已准备好、来源端失败 | 4 |
| `links_skipped_text`、`links_not_sent_text` | 链接没传；各有"其余已传到"与"没有其余"两种 | 2（各带选择） |
| `renamed_text`、`more_line` | 改名首行、结尾行；另需一条"原名 → 新名"（阿拉伯语箭头方向） | 3 |
| `offer_subject`、`UNKNOWN_SUBJECT`、`peer_phrase`、`drag.rs:182` | 片段，按 N1 并进整句 | — |
| `notify.rs` `peer_unsupported_message` | X07 | 1 |
| `emulation.rs:1285`、`file_drag.rs:146` | 拖影占位名 | 1 |
| `service.rs:1849` | 取不到名字 | 并进整句 |

`service.rs:3113` 的识别通知只发计算机名，不用翻。大小单位 KB / MB / GB 不译。

### 2.5 后台通知由谁翻：建议由后台翻

采纳 plan 的 C1、C3，不改成"后台发键、界面翻"：

- macOS 的通知由后台直接发，界面没开也要能发；Windows 的 V11 传的是已填好的文字，不用改协议。
- 后台自己不判断用户偏好，只读配置里的 `ui_language`；没有就按系统语言匹配。后台由界面启动，在同一登录会话里，两边取到的系统语言应一致（推断）。
- 界面换语言时经 Q16 告诉后台，之后发出的通知用新语言。已经在传的文件，通知按**发出时**的语言，不按开始时的。
- `FileTransferNotice`（X07、X08 的界面提示）传的是结构化数据，继续由界面翻。
- 不带界面的后台没处改语言：手改 `config.toml` 的 `ui_language`，由 `handle_config_change` 生效（N12）。

005 第 3 轮的执行者现在不必为翻译做任何事。N1 的改结构如果能由 H 组顺手做掉（把 `subject` 改成枚举），004 会省一轮改动，由主 Agent 决定。

## 3. 分项现状与缺口

### 3.1 复数

- 现状：Fluent 选择表达式可用；另有四处手工分单复数（`permissions_window.rs:77`、`window.rs:865`、`failure.rs` 的 `links` 与 `renamed_text`）。
- U2 已有结论：`intl_pluralrules` 7.0.2 带的是 CLDR 37，`es`、`it`、`pt`、`fr` **没有** `many`。整数实际用到的类别：

| 语言 | 类别 |
| --- | --- |
| 简中、繁中、日、韩、印尼、越南 | other |
| 英、德、荷、意、西、土 | one、other |
| 法、葡（巴西）、印地 | one（含 0）、other |
| 俄、波 | one、few、many。波兰语 one 只有 1；俄语 one 含 21、31… |
| 阿拉伯 | zero、one、two、few、many、other。这一版 few 只有 3–10、many 只有 11–99，**103 会落到 other**，与正式规则按末两位判断不同 |

- 俄语的 one 分支必须写出 `{ $n }`，不能写成"одна"，否则 21 会显示成 1。译者说明里要写明。阿拉伯语超过 100 的数量在本应用里几乎不出现，不处理。

### 3.2 从右到左

- 已有：画布固定从左往右、坐标不镜像的测试、`host-rtl` 画面（003）；界面代码没有写死左右对齐，`halign` 用的是 start / end，`style.css` 只有一处 `margin-left`（200 行，负 1 像素，阿拉伯语截图时看一眼）。
- 缺口：默认方向（N13）、旧方块换方向（N9）、Windows 托盘菜单对齐标志、字体检查。
- `CanvasItem` 菜单的"左移 / 右移"与方向键已按实际方位。
- 隔离符开关按语言设，现有测试 `no_isolation_marks_in_output` 要改成只对其余 17 种断言。计算机名没有经过 `tr!` 的地方（`{} · {addr}`、`"{hostname} ({addr})"`、提示文字里的换行拼接）没有隔离符，**阿拉伯语下可能乱序**：T016、T019 要么改成消息，要么手动包 FSI / PDI。
- U3（已有窗口能否立即镜像）、U4（隔离符是否显示成方框）仍未核实，第 2 轮结束时先用截图确认，不要拖到第 4 轮。

### 3.3 字体、换行与省略

- 应用只自带快捷键用的两套字体，其余靠系统字体。
- 设了省略的标签：方块的名字、副标题、状态（单行）；不可达提示（3 行）；画布外"已连接 n 台"（`main_window.ui:320`）；首屏与被控端的计算机名；等待允许与主控端列表的名字；剪贴板隐私列表的应用名。**会放译文的是状态、不可达提示、已连接台数三处**，其余是名字，进白名单。
- 首屏与被控端固定 400×500、不可调整，是主要风险。
- Toast 在 400 宽的首屏上是否省略未核实；X07 英文已有约 100 个字符，版面检查要包含 Toast。
- 语言列表里"不可选"的项：`AdwComboRow` 没有现成的禁用单项功能（推断），要自定义列表项工厂并在选中时拦回。允许退一步：不可用的语言不放进列表，在说明里列出。这是 D6 的变化，见 5.2。

### 3.4 数字、大小与日期

- 数量恒为 0–9，无分组。大小（`1.5 GB`）和延迟（`0.8 ms`）用小数点，德、法、俄等语言习惯用逗号；D4 没说到这一点，建议保持小数点并写进 README。
- "Built"显示的构建时间是固定格式（`2026-05-22 15:33:42 +00:00`），属于技术内容，不译。界面里没有别的日期。

### 3.5 GTK 自带文字

- 发布包都没有带 GTK 的翻译文件：macOS 脚本只拷 schemas、`gtk-4.0`、图标；Windows 压缩包只有 DLL 和程序。
- 但 **D5 说的"保持英文"只在 macOS、Windows 包上成立**。Linux 用系统的 GTK，会按**系统语言**显示，与应用里选的语言无关；Flatpak 用运行时自带的翻译，情况应相同（推断）。装了 Homebrew GTK 的 Mac 也可能出现翻译（库里写死了 Homebrew 的路径）。README 的已知限制要按这个写。
- 如果以后要翻：Homebrew 的 libadwaita 没有阿拉伯语翻译；GTK 的语言目录 9.5 MB，要只挑 18 种。

### 3.6 打包资源

| 项 | 现状 | 缺口 |
| --- | --- | --- |
| 界面语言文件 | `include_str!` 编进程序 | 三个系统的包都不用另带文件；Nix、AUR、Flatpak 从整个源码目录构建，不受影响 |
| 新包 | — | `release-plz` 清单加一项；`roamkey-i18n` 首次发布到 crates.io 需要发布权限（未核实现有令牌是否允许建新包） |
| Info.plist | 两条英文权限说明，没有 `CFBundleLocalizations`，没有 `.lproj` | T013，按 N15 调整。拷贝点在脚本签名之前，正式签名脚本在其后，顺序正确 |
| `.lproj` 的生成方式 | — | `cargo-bundle` 0.11 自带 `osx_localizations`，但 0.12 改名为 `osx.localizations`，跨版本不稳，仍用脚本拷贝 |
| 副作用 | — | 声明 18 种语言后，macOS "语言与地区"里可以给本应用单独选语言，`CFLocaleCopyPreferredLanguages` 会把它排在前面，"跟随系统"随之生效（推断）。是好事，写进 README |
| Windows 资源 | 程序没有版本资源、清单或安装脚本（仓库里没有 `.rc`、`.iss`） | 没有要本地化的内容 |
| Linux 启动器 | 已有英、德、简中 | D10：不动 |

**与 004 无关但会挡住打包**：`release.yml` 用 `cargo install cargo-bundle`，没有锁版本。本机是 0.11.0；0.12.0 对配置项是严格校验，已不认 `osx_info_plist_exts`，会直接报错。建议锁定 0.11.0，另开任务。

## 4. 分轮与并行分组

保留原来的 4 轮。改动：第 2 轮末加一次早期核实；第 3 轮的后台通知包加大；版面检查挪进截图工具。

### 4.1 第 1 轮（串行，一个 Opus）

T004 → T005 → T006。检查规则按 N4–N7、N14、N23 改好再写。

### 4.2 第 2 轮（三组并行）

| 组 | 执行者 | 任务 | 文件 |
| --- | --- | --- | --- |
| A | Opus | T007 → T008 → T009 → T010 | `roamkey-ipc/src/lib.rs`、`config.rs`、`roamkey/Cargo.toml`、`service.rs`、`main.rs`、`roamkey-gtk/src/lib.rs`、`en/settings.ftl` |
| B | Opus | T011 → T012 | `roamkey-gtk/Cargo.toml`、`roamkey-gtk/src/i18n.rs`、旧 `.ftl`；`main_window.rs`、`device_tile.rs` 的测试（N18） |
| C | Sonnet | T013（按 N15） | `build-aux/`、`copy-macos-dylib.sh`、`en/shell.ftl` |

A、B 互相调用：B 先交出 `init`、`switch` 的空实现。轮末由主 Agent 用截图确认 U3、U4；不成立时，第 3 轮各包的做法要变。

### 4.3 第 3 轮（八组并行，文件不重叠）

| 组 | 执行者 | 难点 | 任务 | 文件 |
| --- | --- | --- | --- | --- |
| D | Opus | 语言选项、转义、动态文字 | T014 → T015 | `window.ui`、`window.rs`、`window/imp.rs`、`release_shortcut.rs`、`en/settings.ftl` |
| E | **Opus**（原 Sonnet） | N10 会误改用户的排列，N11 | T016 | `client_row*`、`key_row*`、`client_object.rs`、`en/peers.ftl` |
| F | Sonnet | 机械 | T017 → T018 | 五个小窗口、`en/dialogs.ftl` |
| G | Opus | N8、N9 | T019 → T020 | `main_window*`、`device_tile.rs`、`arrangement_canvas*`、`en/main.ftl` |
| H | Opus | Objective-C 指针、菜单重建 | T021 → T022 | 三个托盘文件、`roamkey-gtk/src/lib.rs`、`en/shell.ftl` |
| I | Opus | N1–N3、N19 | T023 | `notify.rs`、`file_transfer/{failure,mod,drag}.rs`、`drag/*.rs`、`drop.m`、`emulation.rs`、`input-capture/src/file_drag.rs`、`input-event/src/lib.rs`、`en/notify.ftl` |
| J | Opus | N17 | T024 → T025 | `examples/ui_snapshot.rs`、`examples/ui_selftest.rs` |
| K | Sonnet | 机械 | T026 | `connect.rs`、`capture.rs`、`roamkey-proto/src/lib.rs`、`input-capture/src/{lib,macos}.rs` |

- D–H、J 都在 `roamkey-gtk` 一个包里，写到一半会让别人编译不过。同时开工不宜超过三四组：建议先 D、G、I、K，再 E、F、H、J。
- 收口 T027 不变。

### 4.4 第 4 轮：翻译分工与校验

T028（术语表，Opus）先做完，再并行：

| 执行者 | 语言 |
| --- | --- |
| Opus，每种一个包 | 阿拉伯语；印地语 |
| Opus，合一个包 | 俄语、波兰语 |
| Sonnet，各一个包 | 简中 + 繁中；日 + 韩；西 + 葡；法 + 意；德 + 荷；印尼 + 土 + 越 |

术语表要补：旧设置界面用 peer、device、client、host 指"另一台电脑"，新界面用 computer。英文按约定不改，但**译文应统一成一个词**；`window.ui:343` 的 "multi-homed hosts" 指网络主机，不是主控端，要进 `skip`。K08 按整词匹配，`en` 里要同时列出 `host` 与 `hosts`。

校验顺序：

| 查什么 | 怎么查 | 什么时候 |
| --- | --- | --- |
| 键齐全、能解析 | K01、K02 | 每包交付时 |
| 占位符一致 | K05（含各分支） | 每包交付时 |
| 复数类别 | K06（按 N5–N7）、数量遍历 | 每包交付时 |
| 长度 | K10 预算；`ui_snapshot --check-layout`；通知截断测试（N3） | 每包交付时、T038 复跑 |
| 术语、品牌名、残留英文 | K07、K08、K09 | 每包交付时 |
| 意思对不对 | 另一名 Opus 回译抽查（T040） | T039 之后 |

回译抽查除原定范围外，加上锁屏恢复的安全提示（"不要输入密码"）与"允许新电脑"的说明：这两处译错有安全后果，18 种语言都要全查。

## 5. 对需求含义的影响

**没有阻塞第 1 轮的事项。** 唯一的硬前提是 005 全部提交并写完验收记录。

### 5.1 主 Agent 决定（第 1 轮前定，影响检查规则与分工）

1. 采纳 N1–N26；其中 N1 是否请 005 的 H 组顺手改成枚举。
2. 小数点一律用 `.`（3.4），作为 D4 的补充。
3. 手改配置文件换语言时静默生效，不弹提示（N12）。

### 5.2 用户决定（不阻塞，答复前按现方案做）

1. **GTK 自带文字（原有，D5）**：说法要更正。右键菜单的"剪切 / 复制 / 粘贴"等，在 Mac 和 Windows 上是英文，在 Linux 上跟随系统语言，都不跟随应用里选的语言。
2. **macOS 权限弹窗的实测（原有，US2 场景 4）**：现方案记"未测"。
3. **缺字体的语言（D6 的变化，做不出"灰掉"时才需要）**：改为不列出，在说明里写明少了哪几种。
4. **通知标题**：中文界面里仍是 "RoamKey"，不是"漫键"。contracts 这样写，与 FR-011 不冲突，但同一界面里两种写法并存。建议保持。

## 6. 怎么验证

### 6.1 本机可做，不停 Mousehop

| 内容 | 工具 |
| --- | --- |
| 匹配、复数、键、占位符、术语、品牌名 | `cargo test -p roamkey-i18n` |
| 18 种语言的画面 | `ui_snapshot`，现有 58 个画面；窗口全透明、不抢焦点 |
| 截断、重叠、阿拉伯语镜像、画布坐标 | `ui_snapshot -- --check-layout`（新增，N17） |
| 切换语言：文字、方块菜单、用时、只发 Q16 | `ui_selftest` 的 `switch` 组（新增） |
| 记住选择、跟随系统、后台通知的语言 | `scripts/dev-instance.sh` 隔离实例加 L11 日志 |
| 权限说明文件 | `plutil -lint`；在临时目录生成 `.app` 看结构，不启动 |

`ui_snapshot` 缺的画面要在 T024 补：锁屏恢复三种状态、指纹、授权询问、剪贴板隐私、语言列表展开、首屏带 Toast。现在的画面里没有这些，按现状跑 SC-002 会漏掉。截图里看不到托盘、应用菜单和系统通知。

隔离实例默认会弹真实的 macOS 通知吗：`Output::Desktop` 直接调 `osascript`，L09–L11 都不拦它，所以**会弹**。通知语言的核对要么放在用户同意的时段，要么另加一个只记日志的开关。

### 6.2 要真机或用户安排

- 菜单栏菜单、应用菜单、通知横幅里的阿拉伯语（要出现真实图标与通知）。
- 阿拉伯语界面下用真实鼠标从右边缘进入右边那台（与 003 的实测一起）。
- 系统语言真的是日语等时的首次打开（不改用户电脑的系统语言，记未测）。
- 真实权限弹窗（5.2 第 2 项）。
- Windows 打包机：只能跑不带界面的测试程序和 `locales` 示例；托盘、气泡、字体、镜像记未测。
- Linux：托盘与字体记未测，`linux_tray.rs` 本机编译不到。

### 6.3 要母语者

- 是否自然、敬语是否得当（日、韩、德的称呼方式）、地区用词（西、葡、阿）。
- 阿拉伯语、印地语优先请人看，AI 译文在这两种语言里最难靠回译发现问题。
- 交付物是 `acceptance/translations/<代码>.tsv`；没有审校就在 README 里写明"AI 翻译，未经母语者审校"。
