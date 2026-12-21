# Quickstart: 验证界面支持 18 种语言

**Feature**: `specs/004-i18n-18-languages/spec.md` | **Date**: 2026-12-21

本文是验证步骤，分四类：自动检查与单元测试（第 2 节）、本机不显示窗口的截图与界面自测（第 3 节）、隔离实例（第 4 节）、真机（第 5 节）。第 6 节把 18 条验收场景逐条对到这几类。

做不到的步骤在 `acceptance.md` 里如实写"未测"和原因，**不以单元测试通过代替验收**。本 feature 的大部分验证不需要停掉 Mousehop、不碰剪贴板、不弹系统窗口。

## 1. 通用约定

- 质量门（与 005 相同）：`cargo fmt --all -- --check` 无差异；`cargo clippy --workspace --all-targets --all-features` 相对 T001 记录的基线不新增告警；`cargo build --workspace`、`cargo test --workspace` 通过。三种 Windows 编译检查：
  - `cargo check --target x86_64-pc-windows-msvc -p roamkey-input-event -p roamkey-proto -p roamkey-ipc -p roamkey-input-capture -p roamkey-input-emulation -p roamkey-i18n`（比 005 多 `-p roamkey-i18n`）
  - `cargo check -p roamkey --no-default-features --target x86_64-pc-windows-gnu`
  - 带界面：`cargo check -p roamkey --target x86_64-pc-windows-gnu`，加一组跳过系统库探测的环境变量（做法见 `specs/001-default-on-sharing/acceptance.md` 第 3 节，10 个库名）
- 测试程序交叉编译（供第 5.3 节在 Windows 上跑）：
  - `cargo test --no-run --target x86_64-pc-windows-gnu -p roamkey-i18n`
  - `cargo test --no-run --target x86_64-pc-windows-gnu -p roamkey --no-default-features`
  - 产物路径从命令输出的 `Executable` 行取。
- 截图与自测都在本机、不显示窗口（`ui_snapshot.rs`、`ui_selftest.rs` 头部的说明）；截图放 `specs/004-i18n-18-languages/acceptance/shots/`，只放主 Agent 抽看过的。
- 记录：不写真实主机名、电脑名、地址、指纹、账号；截图里的假数据用 `sample-*` 与 `192.0.2.x`（两个示例程序本来就这样）。

## 2. 自动检查与单元测试

`cargo test -p roamkey-i18n` 跑 contracts 第 7 节的 K01–K15。收口（T042）之前，带 `# status: pending` 的文件跳过部分规则（contracts 7.2）；收口之后必须无跳过地通过。

| 模块 | 必须覆盖 |
| --- | --- |
| `roamkey-i18n` 的匹配 | contracts 2.3 例子表的每一行；`match_locale` 的 `C`、`POSIX`、空串、乱码；`Language::from_tag` 与 `tag` 往返、大小写 |
| `roamkey-i18n` 的选择 | `Choice::from_config`（`None`、认得的代码、认不出的代码）、`to_config`；`init` 带不可用语言时 `current_language` 退回系统语言再退回英语；`set_choice` 的返回值；`generation` 只在实际语言变化时加一 |
| `roamkey-i18n` 的格式化 | 2.2 的回退顺序（K15）；`ar` 的结果里变量两侧有 U+2068 / U+2069，其余 17 种没有；每种语言对所有按数量分支的消息取 0、1、2、3、5、11、21、22、101 能格式化、数字出现在结果里 |
| `roamkey-i18n` 的检查本身 | 每条 K 规则至少一个反例（在测试里构造一小段 Fluent 文本或临时目录，断言检查报出期望的语言与键） |
| `roamkey-gtk/src/i18n.rs` | `usable_languages`：全部字符都能显示、印地语缺字、阿拉伯语缺字；方向：`ar` 为从右往左，其余从左往右（纯函数部分） |
| `roamkey/src/config.rs` | `ui_language` 缺省为 `None`；写 `Some("ja")` 后读回；写 `None` 后文件里没有这个键；文件里是认不出的值时读出原样字符串、不改写文件 |
| `roamkey-ipc` | Q16、V12 的序列化往返（含 `None`） |
| `roamkey/src/notify.rs`、`file_transfer/failure.rs` | X07 与 005 各通知在 `en`、`zh-Hans`、`de`、`ar` 下的文字取自对应语言；`renamed_text` 的截断规则在这四种语言下都成立（上限 255 与 200） |

## 3. 本机：截图与界面自测（不显示窗口）

1. 全部画面、全部语言出图：

   ```sh
   cargo run -p roamkey-gtk --example ui_snapshot -- --all-langs "$TMPDIR/rk-shots"
   ```

   主 Agent 抽看：每种语言的 `home`、`host-approval-two`、`main-window`（设置窗口）三张；阿拉伯语全部画面；德语、俄语全部首屏与被控端画面。抽看过的复制到 `acceptance/shots/`，在 `acceptance.md` 里逐张写结论（"全部是该语言""无截断""方向正确"）。
2. 单张出图（排查用）：

   ```sh
   cargo run -p roamkey-gtk --example ui_snapshot -- home "$TMPDIR/home-de.png" --lang de
   cargo run -p roamkey-gtk --example ui_snapshot -- home "$TMPDIR/home-pt.png" --lang pt-PT   # 应与 pt-BR 相同
   ```

3. 界面自测：

   ```sh
   cargo run -p roamkey-gtk --example ui_selftest
   cargo run -p roamkey-gtk --example ui_selftest -- --only layout
   cargo run -p roamkey-gtk --example ui_selftest -- --only switch
   ```

   期望：最后一行 `SUMMARY pass=N fail=0`；`layout` 组 G01–G05 对 18 种语言全部通过；`switch` 组 S01–S04 通过，S02 的用时写进验收记录。失败行里写着语言、画面与文字，交给对应的翻译包（T039）或界面包处理。
4. 英文回归：改动前（T001）与改动后各出一遍 `--lang en` 的全部画面，逐张对比，英文界面应与改动前一致（第 3 轮只改文字的设置方式，不改文字本身）。有差异的逐张写原因。

## 4. 本机：隔离实例（后台）

用 `scripts/dev-instance.sh`（独立 `HOME`、非 4252 端口、dummy 后端、不碰剪贴板）。

1. 记忆：

   ```sh
   export ROAMKEY_DEV_BASE="$(mktemp -d /tmp/rk.XXXXXX)"
   scripts/dev-instance.sh start a 47001
   scripts/dev-instance.sh ipc a '{"SetUiLanguage":"ja"}' 2      # JSON 形状以 roamkey-ipc 的 serde 表示为准
   grep ui_language "$(scripts/dev-instance.sh path a config)"   # 期望 ui_language = "ja"
   scripts/dev-instance.sh stop a && scripts/dev-instance.sh start a 47001
   scripts/dev-instance.sh ipc a '"Sync"' 2                      # 期望事件里有 UiLanguage("ja")
   scripts/dev-instance.sh ipc a '{"SetUiLanguage":null}' 2
   grep -c ui_language "$(scripts/dev-instance.sh path a config)" # 期望 0
   ```

2. 通知的语言：设了 L11 `ROAMKEY_TEST_FILE_LOG` 的两份实例之间按 005 quickstart 第 3 节触发一次会发通知的文件传输（例如对方不支持文件传输的 X07，或 50 MB 通知），接收方 L11 的 `notice` 记录带 `lang` 字段（T023 新增），先后在 `ui_language` 为 `de`、`ar`、跟随系统时各做一次，`lang` 分别为 `de`、`ar`、本机系统语言匹配出的代码。实例默认不弹 macOS 通知 [以 005 交付后的实际行为为准；若会弹，放到用户同意的时段做]。
3. 阿拉伯语下画布不镜像（US4-2）：沿用 003 quickstart 的三份实例加虚拟桌面的做法，把 B 放到 A 的右格；本条只核对"后台的排列与穿越方向与语言无关"，界面上的位置由第 3 节 G05 核对。

## 5. 真机

### 5.1 本机 macOS（白天可做，不停 Mousehop）

- 生成测试用 `.app` 只为核对结构：在临时目录里按 `release.yml` 的两步（`cd roamkey && cargo bundle --release`、`scripts/copy-macos-dylib.sh …`）生成，核对 `Contents/Resources/` 下 18 个 `.lproj` 各有一份 `InfoPlist.strings`、`plutil -lint` 通过、`Info.plist` 有 `CFBundleLocalizations` 与 `CFBundleDevelopmentRegion`。**不启动这个应用**，核对完删除。release 构建耗时长，若主 Agent 判断不值得，改为只核对脚本改动与源文件，记"应用包结构未实测"。
- U10：用 `-AppleLanguages "(ja)"` 启动参数让截图工具运行一次，看日志里系统语言匹配的结果；不成立就在验收记录里写明，SC-003 只以单元测试与截图代替。

### 5.2 需要用户安排的时段

- macOS 菜单栏菜单与应用菜单（US2-1）：在本机以日语、阿拉伯语各打开一次界面（隔离的 `HOME`，dummy 后端），看菜单栏图标的菜单与应用菜单的文字；运行界面会出现菜单栏图标与窗口，所以放在用户同意的时段。
- macOS 通知（U5）：同一时段里触发一次 X07，看通知中心的阿拉伯语横幅与计算机名方向。
- 三台 Mac 上的 US4-2：阿拉伯语界面下用真实鼠标从右边缘进入右边那台，与 003 的夜间验收一起做。
- macOS 真实权限弹窗（US2-4）：**待用户决定**（plan 末尾第 2 项）；答复前记"未测"。

### 5.3 Windows 打包机（只经 SSH，不带界面）

前提、测试目录、收尾核对四项与 005 quickstart 第 4 节相同。

1. 把第 1 节交叉编译的 `roamkey-i18n` 测试程序拷到测试目录运行，全部通过；另运行一次只打印 `sys_locale::get_locales()` 结果的测试（T004 写一个 `#[ignore]` 的打印测试，用 `--ignored --exact` 单独跑），把结果写进验收记录（U1）。
2. 后台测试程序（`-p roamkey --no-default-features`）里 `notify`、`failure` 的测试通过。
3. 托盘菜单、通知气泡、字体、从右往左：记"未测：打包机只能经 SSH 跑不带界面的程序"。

## 6. 逐条对应验收场景

| 场景 | 第 2 节 | 第 3 节 | 第 4 节 | 第 5 节 |
| --- | --- | --- | --- | --- |
| US1-1 日语 | 匹配例子表 | `--lang ja` 截图 | — | U10；系统语言实况未测 |
| US1-2 瑞典语 | 同上 | `--lang sv` | — | 未测（不改系统语言） |
| US1-3 繁体 | 同上 | `--lang zh-TW`、`zh-HK` | — | 5.3 第 1 步打印 |
| US1-4 地区变体 | 同上 | `--lang pt-PT`、`es-MX` | — | — |
| US2-1 全部是该语言 | K02、K07–K09、K03、K04 | 全部截图抽看 | — | 5.2 菜单；Windows、Linux 托盘未测 |
| US2-2 不截断 | K10 | `layout` 组 | — | — |
| US2-3 单复数 | K05、K06、数量遍历 | 截图 | — | — |
| US2-4 权限说明 | K13 | — | — | 5.1 结构；5.2 弹窗待决定 |
| US3-1 列表 | 自称测试 | 设置窗口截图 | — | — |
| US3-2 1 秒内 | — | `switch` S01、S02 | — | — |
| US3-3 记住 | 配置测试 | `switch` S03、S04 | 第 1 步 | — |
| US3-4 跟随系统 | 匹配、`Choice::System` | — | 第 1 步（删键） | 未测（不改系统语言） |
| US4-1 镜像 | 方向纯函数 | G05、阿拉伯语截图全看 | — | 5.2 菜单的方向 |
| US4-2 画布不镜像 | 003 坐标测试加方向参数 | G05 | 第 3 步 | 5.2 三台 Mac |
| US4-3 名字与 IP 方向 | 隔离符测试 | 阿拉伯语含名字的截图 | — | 5.2 通知 |
| US5-1 检查失败 | K02 反例 | — | — | — |
| US5-2 显示英文 | K15 | — | — | —（界面上的显示与 K15 走同一个 `translate`，不另做界面验证） |
| US5-3 术语一致 | K08 | — | — | — |

## 7. 本轮做不到的

- 改用户电脑的系统语言来验证"首次打开就是系统语言"（SC-003 的实况）。
- Windows 与 Linux 上的托盘菜单、通知气泡、字体与从右往左的实际显示。
- 真实缺字体的电脑（spec 边界情形第 2 条）。
- 母语者审校。
