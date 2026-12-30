# 验收记录：点一下，所有电脑一起升级

对应 [spec.md](spec.md)、[plan.md](plan.md)、[tasks.md](tasks.md)。日期：2026-12-25。版本号 0.99.1、0.99.2 是测试用的，不是发布版本。

## 1. 结论

- 查新版、核对签名、下载、安装替换、出错换回旧版、整组协调、界面、18 种语言的文字、发版脚本都已实现。
- 本机用两台互相隔离的漫键真实演练了 11 个场景：真的下载、真的替换程序、真的重新打开，11 个场景全部通过，没有遗留进程或挂载。
- 格式检查、全工作区静态检查、全工作区测试在最终代码上通过（第 2 节）。
- **没有验收的**：Windows 真机、两台真实电脑、正式签名的安装包、升级后系统权限是否保留、在真实的 GitHub / roamkey.ai 上发布新版信息、国内直连速度。逐项见第 6 节。
- Gitee 下载点当天稍后已接通并对真实的 Gitee 验收，见第 8 节。第 2、3 节是接通之前的结果。
- 现在的代码里没有正式公钥，所以按它构建的漫键不会查新版；正式打包脚本会拒绝打包，直到用户参与生成密钥。

## 2. 质量检查

都在当前工作区运行，工作区里有别的任务没有提交的改动（`input-emulation/src/macos.rs`、`input-emulation/examples/key_lease_probe.rs`），所以测试数包含它们。提交之后又用只含提交内容的副本复跑，见表后说明。

| 命令 | 退出码 | 结果 |
| --- | --- | --- |
| `cargo fmt --check` | 0 | 没有差异 |
| `cargo clippy --workspace --all-targets --all-features` | 0 | 代码告警 0 条 |
| `cargo test --workspace --no-fail-fast` | 0 | 1843 项通过、0 失败、2 项按原有设定跳过（`roamkey` 1119、`roamkey-gtk` 144、`roamkey-i18n` 51 加文档测试 1、`input-capture` 180、`input-emulation` 118、`input-event` 25、`roamkey-ipc` 134、`roamkey-proto` 71） |
| `cargo check -p roamkey --no-default-features --all-targets --target x86_64-pc-windows-gnu` | 0 | 只说明不含图形界面的部分能通过 Windows 的类型检查 |
| `python3 scripts/test-release-update.py` | 0 | 33 项通过，用真实的签名工具，没有访问 GitHub、Gitee、roamkey.ai |
| 界面自检 `ui_selftest` | 0 | 284 项通过、0 失败 |
| 布局检查 `ui_snapshot --check-layout` | 0 | 18 种语言各 120 个画面，共 2160 个，全部放得下 |
| `makensis … windows-installer.nsi` | 0 | 只说明安装脚本能编译，用的是以前打包留下的程序文件；没有在 Windows 上运行。第一次传了相对路径，没找到文件而失败，改成绝对路径后通过 |
| 新增依赖的许可证 | — | 本机没有 `cargo deny`，改用 `cargo metadata` 对照 `deny.toml` 的允许清单：新增的 43 个都在范围内 |

原始输出在本机 `target/rk015-evidence/final/`（不进 git），包括英文、简体中文各 34 张升级画面截图。`code.sha256` 是当时未提交改动的校验值，跑完后核对没有变过。

提交之后，用 `git archive` 导出提交 `e6d4505` 的内容复跑：`cargo fmt --check`、`cargo clippy --locked …`、`cargo test --locked …` 都以 0 退出，1839 项通过、0 失败、2 项跳过，代码告警 0 条。比上表少 4 项，都在 `input-emulation`，是别的任务没有提交的测试。原始输出在 `target/rk015-evidence/archive/`。

期间出现过、已经查清的失败：

- `without_confirmation_the_old_installation_runs_again` 等两项在负载很高（约 90 至 120）时失败过。现象与“刚签名的程序第一次启动要等系统检查”相符，测试给的时间太短；这是推断，没有抓到失败当时的过程。只放宽了测试时限，正式的 40 秒没有改。
- “替换到一半断电”那一项失败是真的缺陷：替换步骤的文件锁会被正在启动的子进程短暂占住。已改为明确解锁，并加了必现的回归测试 `the_lock_ends_although_a_starting_process_has_a_copy_of_it`。
- 界面自检“host, notice: number of texts”原来就不稳定：导出 HEAD 对照跑 3 次，3 次都失败（对照的输出没有保留）。原因是提示条几秒后自动消失，自检已改为每次重新打开。

## 3. 真实演练

脚本：`scripts/test-update-macos.py`（用法见文件开头）。两台漫键各有自己的用户文件夹、端口（48110、48111）、配置和一份应用；安装包是临时签名的真实磁盘映像，从本机网页服务下载；键鼠是模拟后端。最终一次运行：2026-12-25 14:19 至 14:30，脚本 sha256 `abc39df9…3a88d`，最终代码，`11 of 11 scenarios passed, 0 problems around them`，退出码 0。

| 场景 | 证明了什么 | 实测 |
| --- | --- | --- |
| `update` | 点一次，两台一起升；准备期间持续向被控端发键鼠；倒数约 10 秒；设置、证书、排列不变；不留残余；请求里没有电脑名、指纹、用户名和已装版本 | 倒数结束到升级后的被控端收到键鼠 13.4 秒；准备的 12.2 秒里键鼠最长停顿 34 毫秒，平时 33 毫秒。更早一次出现过 365 毫秒，见表后说明 |
| `broken` | 新版一启动就退出：两台都换回旧版并重新连接，主控端写明 | 安装到旧版重新连上 51.1 秒 |
| `tampered` | 安装包校验值不符、新版信息被改：都拒绝，仍是旧版 | — |
| `cancel` | 倒数中取消：两台都留在旧版；没有窗口显示新版时，15 秒内每台只发一次系统通知（用假的通知程序记录） | — |
| `one_fails` | 一台准备失败：停下不装；重试只让失败的那台重新下载；先升其他；以后再点一次补升 | — |
| `one_rolls_back` | 一台升好、另一台换回旧版：主控端写明；版本不同仍能连接并收到键鼠；再点一次只升那一台 | — |
| `member_missing` | 被控端不在线：点击前就标明；回来后不会自己升，点一下补升 | — |
| `cut_before`、`cut_after` | 主控端即将交换、刚交换完时强制结束所有进程：程序都完整，重新启动后能连接，没有悬着的安装 | — |
| `app_update` | 带界面的完整应用：界面和后台都退出再打开；被控端隐藏着打开，主控端按用户打开的方式 | 倒数结束到重新连上 16.3 秒 |
| `app_broken` | 带界面的完整应用换回旧版并打开 | 安装到旧版重新连上 51.1 秒 |

**出现过一次 365 毫秒的停顿**：在最终运行之前的一次完整演练里，准备升级时键鼠最长停了 365 毫秒（平时 41 毫秒）。没有超过脚本的 0.5 秒上限，但人能感觉到，所以单独查过。

- 位置：在主控端的发送侧，时间是两台刚下载完、开始挂载并复制安装包的那一秒。依据是主控端日志那次交接 `resent=1 max_ack=351ms stalls=1`：没收到确认时每 20 至 100 毫秒就该重发一次，351 毫秒里只重发 1 次，说明它的主循环当时没有在运行。
- 影响：停顿后的按键一口气补上，被控端 `repeated=0 gaps=0`，没有丢，也没有乱序。
- 频率：连同它一共跑了 9 次，只出现这一次。其余 8 次最长停顿依次是 42、55、45、43、35、46、49、34 毫秒。这 9 次里倒数结束到收到键鼠是 13.4 至 21.0 秒。
- 根本原因**没有查实**。升级的准备步骤都在后台线程。主循环会同步写日志（正式版默认也写），磁盘忙时可能被卡住；也可能是进程当时没有轮到运行。两者都没有证据区分，真实电脑上可能同样出现，真机验收时要留意。

这些数字的限定：

- 最终运行之后没有再改代码。在它之前的一次完整演练（13:10 至 13:22）也是 11 个全过；之后只改了一处显示：还没回报版本的电脑由“已是新版”改为“离线，这次不升级”。
- 都在同一台 Mac 上，被控端是模拟键鼠，安装包是开发构建，不能当作两台真实电脑、真实网络的数字。
- “按住的键松开了”证明的是：被控端退出时没有键还按着，而且退出前不久那个键仍在用。
- `cut_*` 是强制结束进程，不是真的断电。
- 新旧两版来自同一份源码，只有版本号不同，不证明与将来某个版本的真实兼容。
- 带界面的场景也是隐藏启动，没有看窗口画出来的样子；画面由截图和自检另行核对。

演练脚本的经过，照实记录：

- 参与开发的子代理在复核之前就跑过 4 次脚本，违反了“首次执行前先复核”的约定。第 1 次因代码编译不过没有开始，第 2 次 6 个场景全部失败（脚本连的是 127.0.0.1，漫键不监听它），第 3 次 5/6，第 4 次只跑 `update`，通过。
- 事后查日志，那几次里有两处影响到用户的桌面：弹出过两条真实的系统通知（08:32）；系统防火墙把正式版那条规则的运行时路径改成了测试应用。演练后核对，正式版仍是“允许接入”，规则列表没有变化；运行时路径何时恢复未知。
- 之后脚本交给没有参与开发的子代理复核了六轮，改掉的问题包括：真实通知、会向真实桌面发鼠标事件、中断时漏掉进程、几条说得过宽的断言。通过后才由主会话运行。最后一处改动（所有场景收尾时都从系统的应用登记里注销测试应用）是复核者提出的，他们说明只改这一处不必再复核。
- 演练期间正式版的漫键一直在运行，没有被停过，设置文件前后一致。

## 4. 逐条验收

“演练”指第 3 节的场景。单元测试的位置：`feed`、`fetch`、`store`、`install`、`local`、`updater`、`group_run` 都在 `roamkey/src/update/`；`model` 是 `roamkey-gtk/src/update_card/model.rs`；`release` 是 `scripts/test-release-update.py`。

| 编号 | 依据 | 结果 | 没有测到的 |
| --- | --- | --- | --- |
| US1-1 | `updater::a_single_computer_is_offered_the_version_and_updated_on_a_click`；自检 `update, Standby: one computer`；截图 `update-home`、`update-home-notes` | 通过（部分） | 真实后台加真实窗口一起出现提示的画面 |
| US1-2 | 演练 `app_update`；自检的下载进度画面 | 通过（部分） | 同上；从正式版升级 |
| US1-3 | 演练 `update`、`app_update` 整体比较配置与证书 | 通过（部分） | 真实的旧版本；开机启动（演练里关着，没有验证升级后仍然有效） |
| US1-4 | 演练 `update`：出现提示后 5 秒内没有请求安装包；`updater` 同 US1-1 | 通过 | — |
| US1-5 | `updater::a_failed_automatic_check_is_not_shown_and_repeated_later`；`model::nothing_is_shown_without_a_new_version` | 通过 | — |
| US2-1 | 演练 `update`、`app_update`；`updater::host_and_controlled_computer_update_together`（含丢包、重复） | 通过（部分） | 两台真实电脑、Windows 被控端 |
| US2-2 | 演练 `update`：准备期间键鼠最长停顿见第 3 节 | 通过（部分） | 剪贴板和文件传输没有在升级时实测 |
| US2-3 | 演练 `update`、`cancel`；`group_run::cancelling_the_countdown_releases_everybody` | 通过 | — |
| US2-4 | `group_run::transfers_are_waited_for`、`updater::files_on_the_other_computer_are_waited_for`、`file_transfer::a_stream_counts_as_a_transfer_unless_it_is_brief`；截图 `update-host-files` | 通过（部分） | 真实文件传输中升级。极短的传输若正好碰上倒数归零会被打断 |
| US2-5 | 演练 `one_fails`；`group_run::blocked_then_retry`、`blocked_then_without_the_failed_one`、`blocked_then_cancel` | 通过 | — |
| US2-6 | 演练 `member_missing`；`updater::one_that_was_away_can_be_updated_later` | 通过 | — |
| US2-7 | `updater::every_computer_is_listed_with_what_will_happen_to_it`；`model::linux_never_offers_to_update`；截图 `update-host-many` | 通过（部分） | 真实的 Linux 电脑、真实的 0.19.2 |
| US2-8 | `updater::a_controlled_computer_points_to_its_host_while_that_can_lead`；`model::a_member_is_led_to_its_host` | 通过 | — |
| US2-9 | 同上；自检 `update, Member: …` | 通过（部分） | 没有单独演练 |
| US2-10 | `service` 的 `member_takes_group_frames_only_from_its_host`、`host_takes_control_frames_only_from_verified_members` | 通过 | — |
| US3-1 | 演练 `tampered`；`feed::anything_not_signed_with_a_trusted_key_is_refused`；`fetch::a_replaced_file_is_refused`；`install` 的签名与内容改动测试 | 通过（部分） | Windows 上的签名核对没有运行过。正式签名之间的核对：只对已安装的正式版做过只读核对（团队对则通过，换成别的团队被拒绝） |
| US3-2 | `feed::older_information_is_refused`；`local::only_newer_versions_that_are_still_offered_are_installed` | 通过 | — |
| US3-3 | `install::preflight_checks_system_and_space`、`where_an_installation_can_be_replaced`；`model::blocked_names_the_computer_and_offers_the_others`（含“下载页面”按钮） | 通过（部分） | 真的占满磁盘再升级 |
| US3-4 | 演练 `broken`、`app_broken`；`install` 的恢复测试 | 通过（部分） | Windows 上没有运行过；新版卡住不退出、运行一会儿才崩溃 |
| US3-5 | 演练 `one_rolls_back`；`updater::a_rolled_back_computer_is_named_and_updated_again` | 通过 | — |
| US4-1、SC-005 | `updater::turned_off_nothing_is_asked_by_itself`（48 小时虚拟时间） | 通过 | — |
| US4-2 | `updater::a_manual_check_has_one_of_three_results`；自检 `settings: …` | 通过 | — |
| US4-3 | `updater::each_version_is_notified_of_once_unless_seen_or_skipped`；`model::a_skipped_version_shows_only_when_asked_for`；`config::the_skipped_version_is_kept_and_removed_again` | 通过 | — |
| US4-4 | 同上；演练 `cancel` 每台各一次 | 通过（部分） | 真实的系统通知、长时间运行 |
| US5-1 | `release`：`test_first_release`、`test_a_cache_that_keeps_the_old_file`；第 8 节的真实上传与核对 | 通过（部分） | 在真实的 GitHub、roamkey.ai 上发布新版信息 |
| US5-2 | `release`：`test_different_content_at_one_point_stops`、`test_failed_upload`、`test_a_missing_download_is_named` | 通过（部分） | 同上 |
| US5-3 | `release`：`test_withdraw`；`fetch::a_source_that_lags_behind_does_not_bring_a_withdrawn_version_back`；`local` 同 US3-2 | 通过（部分） | 同上 |
| US5-4 | `release`：`test_first_release`、`test_one_release_without_gitee` | 通过（部分） | 真实的 GitHub、roamkey.ai |
| US6-1 | `fetch::the_fastest_address_is_used`、`slow_addresses_are_ordered_by_what_they_sent`；第 8 节的真实下载 | 通过（部分） | 国内直连；真实下载没有记录选了哪一个 |
| US6-2 | `fetch::a_broken_download_goes_on_where_it_stopped`、`a_stalled_address_is_replaced`；第 8 节的真实下载 | 通过（部分） | 真实地址只试过一开始就不可用，没有试过下载中途断开 |
| US6-3 | `fetch::the_first_genuine_information_counts`、`a_slow_source_does_not_hold_up_a_fast_one`、`one_reachable_site_is_enough`；第 9 节 | 通过（部分） | 真实屏蔽 GitHub |
| US6-4（2026-12-30 修订后） | `fetch::one_reachable_site_is_enough`；`release` 的 `test_configuration_matches_the_app` 核对查询地址与发布地址一致；第 9 节 | 通过（部分） | 真实屏蔽 GitHub |

## 5. 成功标准

| 编号 | 结果 |
| --- | --- |
| SC-001 | 演练里两台只发出一次“开始升级”的请求，被控端没有任何操作。真实窗口上的点击由界面自检单独验证 |
| SC-002 | 本机演练见第 3 节 `update`、`app_update`，都在 60 秒内。两台真实电脑、Windows 未测；**新版打不开、换回旧版时约 51 秒**，接近上限 |
| SC-003 | 三类都有测试，安装次数为 0 |
| SC-004 | 做过的失败测试之后都仍能运行、仍能连接。一个例外：macOS 上替换后 40 秒内断电，而新版又恰好打不开，没有程序再来换回旧版，需要重新安装 |
| SC-005 | 见 US4-1 |
| SC-006 | 下载这一步：两个真实地址中任意一个返回“找不到”时，都能从另一个下完。没有真的屏蔽网站，也没有跑完整升级 |
| SC-007 | 18 种语言各 82 条，自动检查没有缺失和残留英文；没有请母语者看过 |

### 逐条需求

“见”后面是第 4 节的编号；只写还需要说明的。

| 需求 | 在哪里验收 |
| --- | --- |
| FR-001、FR-002、FR-003 | US4-1、US4-2、US1-5 |
| FR-004 | US6-3、US6-4 |
| FR-005 | 演练 `update` 检查了每个请求的内容 |
| FR-006、FR-007 | US1-1、US4-3、US4-4。提示放在主窗口里，不弹窗 |
| FR-008、FR-009 | US2-1、US1-4 |
| FR-010 | US2-6、US2-7。刚连上、还没回报版本的电脑，显示为“离线，这次不升级”，回报后变为实际情况 |
| FR-011、FR-013、FR-014 | US2-3、US2-5 |
| FR-012 | US2-2、US2-4。剪贴板和文件在升级时没有实测 |
| FR-015 | 自检 `update, Member: …`。被控端的“正在升级”只在漫键窗口开着时看得到 |
| FR-016、FR-017、FR-018 | US2-10、US2-8、US2-9、US2-6 |
| FR-019、FR-020、FR-021、FR-022 | US3-1、US3-2、US3-3。Windows 没有运行过 |
| FR-023、FR-024、FR-025 | US3-4、US1-3，演练 `update`。Windows 和开机启动没有验证 |
| FR-026 | `release` 用临时密钥测了主密钥、备用密钥和换钥；正式密钥还没有生成 |
| FR-027、FR-028、FR-029、FR-031 | US5-1 至 US5-4、US6-1、US6-2。安装包部分对真实的 GitHub 和 Gitee 做过（第 8 节），新版信息只对假服务器 |
| FR-030 | `feed::` 的测试拒绝非 https 地址 |
| FR-032 | `RELEASING.md` 的 Gitee 一节；`release` 的清理测试；第 8 节的真实清理 |
| FR-033 | macOS 通过演练；**Windows 没有验收**；Linux 只有自动测试 |
| FR-034 | 界面文字和仓库内文档已完成；**官网没有改**，见第 6 节 |

## 6. 没有验收的

| 事项 | 为什么没做 | 做的条件 |
| --- | --- | --- |
| Windows 上的解包、签名核对、替换、恢复、开始菜单与卸载信息 | 没有接触 Windows 真机；代码只通过了编译检查，安装脚本能编译 | 一台 Windows 电脑和两个测试安装包 |
| 正式签名的两个版本之间升级；升级后“辅助功能”等权限是否保留；系统的“App 管理”保护会不会拦 | 不能用正式证书签测试包，也没有正式密钥 | 首次发版前，用正式流程打两个测试版 |
| 两台真实电脑一起升级，包括 Mac 主控加 Windows 被控 | 同上 | 同上 |
| 在真实的 GitHub、roamkey.ai 上发布新版信息；公司代理 | 本次不发布 | 首次发布时按 `RELEASING.md` 核对 |
| 国内直连 Gitee 和 GitHub 的速度 | 本机走代理，测不准 | 一台不走代理的国内电脑 |
| 锁屏时升级、睡眠唤醒、真实断电 | 会影响用户正在用的电脑 | 测试机 |
| 官网文案（FR-034）：“不会自动更新”“只在局域网里工作”、隐私说明 | 按需求随新版一起上线，本次不改官网；要改的位置列在交接说明的“上线步骤” | 发布第一个带升级功能的版本时 |
| 系统读屏软件、Windows 与 Linux 上的界面 | 没有环境 | 对应系统的电脑 |

另外发现、没有在本次处理：漫键的界面进程启动时，GTK 会把自己设成前台程序，升级后重新打开或开机隐藏启动都可能让正在打字的窗口短暂失去焦点。这是只读分析得出的，没有实测，原来就有。

## 7. 只读复核

由一名没有参与开发的子代理进行，只读，没有自己跑测试或演练，结论来自读代码、日志、截图和文档。

- **第一轮：修改后通过。** 没有发现绕过签名、降级或非主控端下令的路子。指出 4 处必须改：三条因 Windows 没运行过而不能写“通过”；官网文案没有改却没有记为未完成；365 毫秒停顿的推断与日志不够贴合；几项结果没有留下原始输出。另有 11 条建议。都已处理，其中改了一处代码（还没回报版本的电脑不再显示“已是新版”），之后全部检查和 11 个场景重跑。
- **第二轮：剩一处。** US2-7 引用的截图应为 `update-host-many`，已改；两条关于交接说明的建议也已处理。确认数字与日志一致、代码改动正确。
- **第三轮：确认。** 提交后的复跑结果与日志一致，提交里没有别的任务的改动，没有必须改的。
- **范围**：可以按“代码完成、尚未发布、部分没有验收”交付，不能称为整个功能验收完成。Windows 的安装代码、`install.rs` 和发版脚本，复核时只读了主要部分。

## 8. 接通 Gitee

用户提供账号和访问令牌之后做的，2026-12-25。原始输出在本机 `target/rk015-evidence/gitee/`（不进 git），不含任何凭据。

| 事项 | 实测结果 | 输出 |
| --- | --- | --- |
| 公开仓库 `https://gitee.com/xanto-ai/roamkey` | 建立后直接是公开状态，没有看到审核或实名的要求（没有保留输出）；不登录能打开网页、读接口、取源码。`main`、`v0.19.0`、`v0.19.2` 的提交号与 GitHub 公开版一致，只推送了 GitHub 上已公开的内容。议题、百科、评论、合并请求已关闭。Gitee 识别出的许可证是 GPL-3.0。发布页用浏览器不登录能打开，列出两个安装包 | `repository.log`、`behaviour.log`、`source-push-dry-run.log` |
| 上传 0.19.2 | 用发版脚本的完整流程：GitHub 只允许读，新版信息放在本机的替身地址，用临时密钥。两个安装包上传后从公开地址重新下载核对一致；再跑一次不重复上传。上传时脚本还没有下面两项新检查；加上之后用最终的脚本又跑了一次，已有的文件照样核对通过 | `publish*.log`、`final-script.log` |
| 与 GitHub 逐个比较 | 不登录、不经过脚本，从两边各下载一次，逐字节相同，也与 GitHub 公布的大小和 SHA-256 一致（见下表） | `compare.log` |
| 容量统计、分页、出错提示 | 容量与实际一致（38622345 字节）；标签、发布页、附件每页一条都能逐页读完；令牌不对、没有该仓库、没有该标签都会停下并说明，输出里没有令牌 | `scratch-repository.log`、`behaviour.log`、`final-script.log` |
| 清理 | 临时私有仓库里 3 个版本：删掉两个旧版的安装包，留下仍在提供的 0.19.2 和不是安装包的附件；有一处新版信息读不到时一个也不删。临时仓库已删除 | `prune.log` |
| 正式仓库的清理保护 | 现在两处都还没有新版信息，脚本停下，什么也没删 | `prune-real-configuration.log`、`final-script.log` |
| 漫键的下载代码 | 验签后下载。每个安装包各 4 种情况都成功：只用 Gitee、两个都用、GitHub 找不到、Gitee 找不到。另把应有的校验值改掉，结果是拒绝并且不留文件。耗时 9 至 13 秒，有一次从 GitHub 用了 57 秒 | `app-download.log` |
| 发版脚本的测试 | 34 项通过（增加 1 项，扩充 1 项） | `release-update-tests.log` |

| 文件 | 字节 | SHA-256 |
| --- | --- | --- |
| `RoamKey-0.19.2-macos-arm64.dmg` | 18672905 | `f304ff60d31a9b247cf70f27966a3ef1f875cc8adda936d3ef6d25e92eeffb56` |
| `RoamKey-0.19.2-windows-x64-setup.exe` | 19949440 | `de987427ab69376ddbc234da9627055ff50d53ee01403aee328b5b3df13f0aef` |

与假服务器不同的地方：

- **没有标签时**，Gitee 会按请求里写的分支自己建标签。这是从报错推断的：临时仓库里没有那个分支，它报“创建标签失败”；没有试过真的建出来。如果源码还没同步，标签就可能指向旧代码。已改成上传前检查，没有标签就停下，并补了测试。
- **没有该仓库时**，读取得到的是空结果，原来会误报成“没有标签”，清理则什么也不做就正常结束。已改成先确认仓库存在，并补了测试。
- **同名附件可以重复上传**。脚本只传缺少的，不受影响。
- **不支持断点续传**：要求从中间开始时仍返回整个文件。输出见 `behaviour.log`。漫键已有对应处理和测试（`fetch::servers_without_ranges_send_everything_again`），程序没有改。

过程中的一次失误：第一次建临时仓库时弄反了公开与私有的参数，它公开了几分钟（没有保留准确时间），里面只有 Gitee 自动生成的说明文件，发现后立即删除，重建为私有。

只读复核（与第 7 节是同一名子代理，没有参与开发，也没有自己跑测试）：

- **第一轮：修改后通过。** 指出 4 处：V26、V27 的状态说过头；“仓库不存在会停下”与日志不符、分页依据不足；发版说明的同步命令在这台 Mac 上会经过第三方代理；交接说明的步骤对不上。都已改，其中一处改了脚本并补了测试。
- **第二轮：确认**，没有必须改的。它不登录核对了 Gitee 的公开状态和提交号；凭据比对和钥匙串检查由主 Agent 完成，它没有独立验证。

## 9. 检查新版也按网络选 GitHub 或 Gitee

2026-12-30，在一台 Mac 上做，经过系统代理。命令：`cargo test -p roamkey --lib -- --ignored --nocapture the_real_sites`，用漫键自己的代码和正式公钥，每次只给一个网站的地址，相当于另一个打不开。

| 网站 | 查到新版信息（第 3 号，0.19.5） | 下载 Mac 安装包并核对 |
| --- | --- | --- |
| github.com | 7.8 秒 | 41.5 秒 |
| gitee.com | 0.7 秒 | 9.4 秒 |

- Gitee 上的新版信息由 `scripts/release-update.py publish` 放上去并从公开地址读回，与 GitHub 上的逐字节相同。
- 没有做的：在真的屏蔽了 GitHub 的网络里，从旧版一路升级到新版。0.19.5 及更早的版本不问 Gitee，要等包含本改动的版本发布后才能试。
