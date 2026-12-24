# 验收记录：新电脑拖进排列面板即接入

对应 [spec.md](spec.md)、[plan.md](plan.md)、[tasks.md](tasks.md)。日期：2026-12-24。

文中的电脑名、地址都是示例值（`sample-*`、`192.0.2.x`）；实测时出现的本机局域网地址与证书指纹已经抹掉。

## 1. 结论

- 规则、后台、界面、18 种语言的文字都已按 spec 的 FR-001–FR-021 实现；使用说明与开发文档已同步。教程动图和官网文案仍是旧的“点允许”流程，留作发新版时的后续工作（第 8 节）。
- 格式检查、全工作区静态检查、全工作区测试在“当前提交加本次改动”的隔离副本里实际运行，在最终代码上全部通过（第 3 节）。期间有一项与本功能无关的旧测试偶发失败过一次，经过写在第 3 节。
- 只读复核发现一处会让窗口程序崩溃的缺陷和两处小问题，都已修复并补了用例（第 10 节）。
- 22 条验收场景都有自动测试、界面自测或隔离实例实测的证据；其中 US4-2、US5-1、US5-3 三条标为“通过（部分）”，另有若干条在“没有测到的”一栏写明了缺口，逐条见第 5 节。
- 主控端已装上由提交 `6086633` 构建的测试版 0.19.2-rc.1，用户在它的真实窗口里亲手把测试电脑拖进了面板：同一秒内连上，插在两台电脑之间，测完移除后排列恢复原样（T065，第 11 节）。
- **没有确认的**：真实窗口里卡片的样子和引导动画，用户没有说明看到的情况；Windows、Linux 上带界面程序的实际运行；引导动画在真实屏幕上的观感。集中列在第 8 节。

## 2. 检查用的环境

- 同一个工作区里有别的任务的未提交改动，所以质量门没有直接在工作区里跑，而是：`git archive HEAD`（提交 `58f9fae`）导出到临时目录，再把本功能改动的文件放进去。6 个与别的任务共用的文件（`README.md`、`docs/GUIDE.md`、`docs/readme/README.zh-CN.md`、`roamkey-gtk/src/lib.rs`、`roamkey-ipc/src/lib.rs`、`roamkey/CHANGELOG.md`）只带上本功能的那部分改动。
- 本机环境变量 `CARGO_TARGET_DIR` 固定指向工作区的 `target`。第一次运行时没有注意到，产物落在了共用目录；之后改为显式指定副本自己的 `target` 重跑。下面的结果都是重跑的结果。
- 系统：macOS（Apple 芯片）。没有 Windows、Linux 的运行环境。
- 提交：本功能的代码与文档是提交 `b81a60b`。质量门运行时的基础是 `58f9fae`；提交时分支上多了一个别的任务的提交 `853fb68`，它只改了 `website/` 目录和 `specs/010-content-publishing/` 下的三份文档，没有程序代码（已核对），不影响这里的结果。暂存的 72 个文件与通过质量门的隔离副本逐文件比对一致。

## 3. 质量门

下面是**最终代码**（含只读复核之后的修复）上的结果。

| 命令（在隔离副本里，`CARGO_TARGET_DIR` 指向副本自己的目录） | 退出码 | 结果 |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 0 | 没有需要格式化的文件 |
| `cargo clippy --workspace --all-targets --all-features` | 0 | 代码告警 0 条、错误 0 条（只有原本就有的 `default-features is ignored` 提示和构建脚本里 `ar` 的提示） |
| `cargo test --workspace --no-fail-fast` | 0 | 全部通过，见下表 |

| 包 | 通过 | 失败 | 忽略 |
| --- | --- | --- | --- |
| `roamkey` | 943 | 0 | 0 |
| `roamkey-gtk` | 121 | 0 | 0 |
| `roamkey-i18n` | 51，另有文档测试 1 | 0 | 0 |
| `roamkey-input-capture` | 165 | 0 | 1 |
| `roamkey-input-emulation` | 114 | 0 | 0 |
| `roamkey-input-event` | 25 | 0 | 0 |
| `roamkey-ipc` | 133 | 0 | 0 |
| `roamkey-proto` | 65 | 0 | 0 |

**需要说明的一处：两项与本功能无关的旧测试不稳定。** 它们是 `roamkey` 包里的 `capture::reliable_tests::an_enter_request_that_is_never_confirmed_reports_its_keys` 与 `capture::reliable_tests::crossing_to_the_next_computer_splits_the_keys_between_both`，属于“按键可靠送达”功能，在 `roamkey/src/capture.rs`；本功能没有改这个文件。实际经过：

| 在哪跑 | 代码 | 结果 |
| --- | --- | --- |
| 工作区共用的 `target` 目录，全工作区测试 | 当前提交加本功能（复核修复之前） | 2 项失败（941 通过） |
| 工作区共用的 `target` 目录，只跑这一组 | **不含本功能改动**的提交 `58f9fae` | 同样这 2 项失败（21 通过） |
| 副本自己的目录，全工作区测试 | 当前提交加本功能（复核修复之前） | 全部通过（943） |
| 副本自己的目录，全工作区测试 | 最终代码，第一次 | 其中 1 项失败（942 通过） |
| 副本自己的目录，只跑这一组，连续 5 次 | 最终代码 | 5 次都是 23 项全过 |
| 副本自己的目录，全工作区测试 | 最终代码，第二次 | 全部通过（943），即上表的结果 |

结论：这两项测试时好时坏，不含本功能改动时同样会失败，与本功能无关。原因没有查明（它们在本机回环地址上收发 UDP 包并有时间限制；在共用目录下每次都失败、在副本目录下偶尔失败）。建议另开任务查。

## 4. Windows 编译检查

在同一份隔离副本里运行。只说明代码能通过 Windows 目标的类型检查，不说明行为正确。前两条是在复核修复之前跑的；修复只动了界面包，这两条不含界面包，没有重跑。

| 命令 | 退出码 | 结果 |
| --- | --- | --- |
| `cargo check --target x86_64-pc-windows-msvc -p roamkey-input-event -p roamkey-proto -p roamkey-ipc -p roamkey-input-capture -p roamkey-input-emulation` | 0 | 代码告警 0 条 |
| `cargo check -p roamkey --no-default-features --target x86_64-pc-windows-gnu` | 0 | 代码告警 1 条：`roamkey/src/main.rs:187:4` 的 `start_service` 未使用（以前就有，见 `specs/001-default-on-sharing/acceptance.md`） |
| 带界面：`cargo check -p roamkey --target x86_64-pc-windows-gnu`，加一组跳过系统库探测的环境变量（做法见 `specs/001-default-on-sharing/acceptance.md` 第 3 节） | 0 | 代码告警 0 条；`roamkey-gtk` 与 `roamkey` 都被检查到。复核修复之后在最终代码上重做了这一条，结果相同 |

## 5. 逐条验收场景

“界面自测”指 `roamkey-gtk/examples/ui_selftest.rs`（真实的界面部件，不带后台；用例名前缀 `pending:` 或 `guide:`）。“组状态测试”在 `roamkey/src/group.rs`，“规则测试”在 `roamkey-ipc/src/arrangement.rs`。“实测”指第 6 节的隔离实例实测，括号里是组号。

### User Story 1

| 场景 | 实际做了什么 | 结果 | 没有测到的 |
| --- | --- | --- | --- |
| US1-1 卡片出现、没有“允许”按钮、面板上没有它 | 界面自测 `one card per computer waiting to be added`、`waiting computers have no tile on the canvas`、`no Allow or Ignore buttons any more`；实测（1）：两台新电脑在主控端的设备列表里是 `WaitingApproval`、没有格子、没有连接 | 通过 | — |
| US1-2 拖到主控端左边即接入 | 界面自测 `letting go on a free cell sends AllowDeviceAt for that cell`、`the daemon's list puts the computer where it was dropped`；组状态测试 `card_dropped_left_of_the_host_is_allowed_and_placed_there`；实测（2）（3）：发 `AllowDeviceAt`、格子 `(-1,0)`，同一秒内已连接；主控端光标从左边缘出去，这台电脑收到移动和按键 | 通过 | 真人用鼠标只拖过一次，落点是两台之间而不是主控端左边（第 11 节）。界面自测验的是“松手后发出什么请求”，实测验的是“后台收到这个请求后做什么”，两段分别验证 |
| US1-3 虚线框标出落点，松手就在那一格 | 界面自测 `a dragged card says where to let go`、`the dragged picture is as big as a canvas tile over the canvas`、`the daemon's list puts the computer where it was dropped`；规则测试 `random_entries_land_where_pick_entry_said`（4 个种子共 8500 步，落点与预告一致） | 通过 | — |
| US1-4 拖到两台之间即排进去 | 界面自测 `dropping between two computers sends the side that makes room`；规则测试 `apply_entry_makes_room_in_a_row`、`apply_entry_makes_room_in_a_column`；组状态测试 `card_dropped_between_the_host_and_a_computer_makes_that_one_move_over`；实测（5）：第三台插到主控端与已连上的那台之间，那台向左让一格、全程保持已连接 | 通过 | 实测（含第 11 节用户亲手拖的那次）只试了向左让位，向右、上、下只有规则测试 |
| US1-5 松在已有方块正中落到最近空位 | 界面自测 `dropping on a computer lands on the nearest free cell, nobody moves`；规则测试 `entry_on_the_middle_of_a_computer_neither_swaps_nor_pushes`、`entry_ties_follow_blocked_insert_empty` | 通过 | 没有用隔离实例实测这一条 |
| US1-6 两张卡片先后拖入互不影响 | 组状态测试 `two_cards_dropped_one_after_another_do_not_affect_each_other`；界面自测断言拖一张时另一张不变；实测（2）（5）（6）：三台先后接入，各自落在请求的位置 | 通过 | — |
| US1-7 拖入过的电脑再出现直接回原位 | 组状态测试 `dropped_cells_survive_the_computer_leaving_and_a_host_restart`；实测（9）：主控端重启后四台的格子与重启前逐行相同、不经过 `WaitingApproval`；被控端重启后约 3 秒连回原格子 | 通过 | “换地址”只在组状态测试里验证 |
| US1-8 卡片与面板方块一致、带壁纸 | 界面自测 `a card is a tile like those on the canvas, with the wallpaper`；截图 [host-pending-two-zh-Hans.png](acceptance/host-pending-two-zh-Hans.png)、[host-pending-two-dark-en.png](acceptance/host-pending-two-dark-en.png) | 通过 | “拖入后 1 分钟内换成清晰壁纸”没有验证：清晰壁纸的传送是 `specs/003-screen-arrangement` 已有的功能，本功能没有改，实测实例也关掉了壁纸 |
| US1-9 还没同意加入的电脑不显示 | 界面自测 `a computer that has not accepted yet is shown nowhere`、`a computer gets its card once it has accepted`；截图 [host-waiting-confirm-zh-Hans.png](acceptance/host-waiting-confirm-zh-Hans.png)（设备列表里有一台 `WaitingConfirm` 的电脑，窗口里没有它） | 通过 | 没有用打开了“加入前需要我确认”的真实实例来验证 |

### User Story 2

| 场景 | 实际做了什么 | 结果 | 没有测到的 |
| --- | --- | --- | --- |
| US2-1 没拖入前什么都拿不到 | 组状态测试 `computer_that_was_not_dragged_in_gets_nothing_when_another_one_is`；实测（4）：没拖入的那台自己的事件记录一直是 0 字节，主控端日志里没有向它建连接的记录，期间主控端做过三次边缘穿越、接入了另外两台 | 通过 | 剪贴板、文件通告两项保护这次没有单独实测（实测实例的剪贴板是隔离的）；这部分代码本功能没有改，原有测试仍然通过 |
| US2-2 面板外松手不算允许 | 界面自测 `letting go outside the canvas sends nothing`；截图 [host-pending-dragging-outside-zh-Hans.png](acceptance/host-pending-dragging-outside-zh-Hans.png) | 通过 | — |
| US2-3 Esc 取消 | 界面自测 `Esc while dragging sends nothing and takes the preview back` | 通过 | — |
| US2-4 10 分钟不处理卡片仍在 | 组状态测试 `computer_that_was_not_dragged_in_gets_nothing_when_another_one_is`（模拟 12 分钟后仍在等待、无格子、无连接） | 通过 | 没有真的等 10 分钟；界面里没有任何自动收起或自动接入的计时器（代码审查），没有单独的用例 |

### User Story 3

| 场景 | 实际做了什么 | 结果 | 没有测到的 |
| --- | --- | --- | --- |
| US3-1 关闭卡片后消失、不连接 | 界面自测 `the round button sends IgnoreDevice`、`Don't Add in the menu sends IgnoreDevice`、`a list without a computer removes its card`；组状态测试 `ignored_computer_stays_hidden_until_discover_or_become_host`；实测（8）：发 `IgnoreDevice` 后这台电脑从列表消失，8 秒后仍不在，没有连接 | 通过 | — |
| US3-2 点“发现”后卡片回来 | 实测（8）：发“发现”后这台电脑重新以 `WaitingApproval` 出现，随后可以接入；界面自测 `a computer that comes back gets a usable card` | 通过 | — |
| US3-3 关掉后重启仍不出现 | 组状态测试 `ignore_is_saved_sends_nothing_and_survives_a_restart`（原有测试，这段代码本功能没有改） | 通过 | 没有用隔离实例实测“不接入后重启主控端” |

### User Story 4

| 场景 | 实际做了什么 | 结果 | 没有测到的 |
| --- | --- | --- | --- |
| US4-1 菜单“接入”落在自动位置 | 界面自测 `the menu offers Add and Don't Add`、`Add in the menu sends AllowDevice`；实测（8）：发 `AllowDevice`，右、左已有电脑，落在下方 `(0,1)` 并连上；截图 [host-pending-menu-zh-Hans.png](acceptance/host-pending-menu-zh-Hans.png) | 通过 | — |
| US4-2 只用键盘接入 | 界面自测 `with the keyboard alone, Enter opens the menu and Add adds` | 通过（部分） | 用 Tab 把焦点走到卡片上这一步没有验证，自测是直接把焦点设到卡片上；回车打开菜单是用按键验的，但“选中‘接入’”这一步自测是直接触发菜单项的动作，不是按键 |

### User Story 5

| 场景 | 实际做了什么 | 结果 | 没有测到的 |
| --- | --- | --- | --- |
| US5-1 没有说明文字，用动画引导 | 界面自测 `the cards follow the title, with no text in between` 与 13 条 `guide:` 用例（有卡片时会播、播 3 轮、开始拖就停、播放期间设备列表与排列不变、成功拖入后不再播、关闭界面动画时不播等）；单元测试覆盖判定函数 `guide_plan` 与画面函数 `guide_frame`；截图 [host-pending-guide-zh-Hans.png](acceptance/host-pending-guide-zh-Hans.png) | 通过（部分） | 见第 8 节：没有人眼看过连续播放；真实鼠标悬停触发的重播没有测；系统“减少动态效果”是否真的关掉界面动画没有测 |
| US5-2 发现结果是拖入的说法 | `roamkey-i18n/src/lib.rs` 的 `plain_texts_match_the_contract` 等（中英文原文与契约一致）；全仓库搜索“等待你允许”“Waiting for you to allow”在 18 个语言文件里 0 处 | 通过 | 没有专门的窗口用例看这行字显示出来的样子 |
| US5-3 被控端提示在主控端上拖进排列 | `roamkey-i18n/src/lib.rs` 断言 `controlled-approve-hint` 的中英文；代码用的仍是这个键 | 通过（部分） | 没有专门的窗口用例 |
| US5-4 18 种语言都有 | `roamkey-i18n` 的检查 K03（代码里用到的键都存在）、K04（每个键都被用到）、K07、K08、K10 通过；18 个语言文件各有 6 个新增键、没有已删除的键（脚本核对）；排版检查见第 7 节 | 通过 | 翻译质量没有请母语者看过；6 种语言里“回车键”用的是当地写法 |

## 6. 隔离实例实测（T064）

- 做法：导出同一份代码，在导出副本里把局域网服务名换成测试专用的名字后构建不带界面的程序；用 `scripts/dev-instance.sh` 起 5 份互相隔离的实例（一台主控端、四台被控端，端口 47611–47615，键鼠后端是假的，剪贴板隔离，不带壁纸），经界面与后台之间的连接直接发请求、读设备列表和日志。用户正在使用的应用没有停，也没有连到它。
- 由没有参与实现的子代理执行。9 组全部通过。

| 组 | 做了什么 | 看到的结果 |
| --- | --- | --- |
| 1 | 主控端加两台新电脑 | 两台都是 `WaitingApproval`，没有格子，没有连接；主控端没有向它们建连接的日志 |
| 2 | 对第一台发 `AllowDeviceAt`，格子 `(-1,0)` | 它的格子变成 `(-1,0)`，状态依次为连接中、已连接（同一秒内）；第二台仍在等待、没有格子 |
| 3 | 主控端光标从左、右边缘出去 | 左：第一台收到移动与按键事件；右：没有电脑接收 |
| 4 | 观察没拖入的第二台 | 它的事件记录为 0 字节；主控端日志里与它有关的只有发现记录，没有连接记录 |
| 5 | 对第三台发 `AllowDeviceAt`，格子 `(-1,0)`、向左让位 | 第三台落在 `(-1,0)`，第一台挪到 `(-2,0)` 且全程已连接；之后左边缘穿越进的是第三台 |
| 6 | 对第二台发一个不合法的格子 `(7,7)` | 仍被允许，落在合法的空位 `(1,0)`；四台连成一排 |
| 7 | 对不存在的、格式不对的、已经允许过的指纹发 `AllowDeviceAt`（共 5 次） | 设备列表和保存的排列都没有变化；日志里 5 条“不在等待名单，忽略” |
| 8 | 第四台：不接入、发现、再用不带格子的“接入” | 不接入后从列表消失、无连接；发现后重新出现；接入后落在自动位置 `(0,1)` 并连上 |
| 9 | 重启主控端；重启第一台 | 重启后四台的格子与之前逐行相同，不需要再允许；第一台约 3 秒连回原格子，没有经过等待状态 |

没有测到的：防火墙拦住连接时的表现（这次每台都在几秒内连上）；向右、上、下让位；松在已有电脑正中；允许台数的上限；新主控端配旧版被控端。

## 7. 界面自测、截图与原型

- 界面自测（`cargo run -q -p roamkey-gtk --example ui_selftest`，在隔离副本的最终代码上）：退出码 0，`SUMMARY pass=202 fail=0`，其中 `pending:` 36 项、`guide:` 14 项；日志里没有 critical 或 panic。复核修复之前是 198 项全过，修复时新增 4 项。
- 18 种语言的排版检查（`ui_snapshot -- --check-layout --lang all`，在隔离副本里）：退出码 0，18 种语言各 86 个画面全部通过，`SUMMARY pass=1548 fail=0`。这是在复核修复**之前**的代码上跑的（约 25 分钟）；修复只改了拖动与引导的逻辑，没有改版面，修复后由界面实施者对 6 个与拖动有关的中文画面重跑通过，全量没有重跑。
- 截图在 [acceptance/](acceptance/)，由 `ui_snapshot` 用示例数据生成（界面实施者在工作区的最终代码上重拍）。
- 原型 [design/prototype.html](design/prototype.html)：用无头浏览器真实的鼠标、键盘事件操作（[design/prototype-check.mjs](design/prototype-check.mjs)），41 项检查全部通过，包括：没有说明文字、没有“等待对方确认”、卡片与面板方块同样大小带壁纸、引导动画自动播 3 轮后停、按下即停、成功拖入后不再播、系统减少动态效果时不播。原型先于界面代码交付，用户看过三版。

## 8. 没有测到的部分

- **真实窗口里用鼠标拖卡片（T065）**：已由用户亲手做过一次（第 11 节），方式是插到两台之间。没有试的：拖到空位、拖到主控端紧邻的一侧、在面板外松手、按 Esc。窗口里卡片的壁纸、没有说明文字、引导动画三项没有得到用户的说明，也没有截图。
- **界面与后台在一次操作里连起来**：第 11 节那次拖动补上了“在窗口里拖一下，真实后台随即连上”的记录；只有一次。
- **引导动画**：没有人眼看过连续播放的流畅度；由真实鼠标悬停触发的重播没有测（自测是直接发信号）；系统打开“减少动态效果”后 GTK 是否把界面动画关掉没有测（自测是直接改 GTK 的设置项）；真实计时器加真实动画的整条链路只做过一次临时实验，没有留成自动化用例。
- **Windows、Linux**：只有编译检查，没有运行过带界面的程序。
- **清晰壁纸在接入后替换虚化壁纸**：没有验证（已有功能，本次未改）。
- **用 Tab 把焦点走到卡片上**：没有验证。
- **翻译**：17 种非中文语言没有请母语者看过。
- **教程动图与官网**：`README.md`、`docs/readme/README.zh-CN.md` 里的入门动图（`docs/assets/tour/setup.*`）仍是点“允许”的旧画面，图片的替换文字、`docs/tour/` 下的字幕脚本也还是旧说法；官网 `website/src/i18n/strings/` 里的文案同样没有改（官网描述的是已发布的版本）。教程脚本 `roamkey-gtk/examples/ui_tour.rs` 已改成拖入，但动图没有重新生成。这些留到发新版时一起更新，已写进交接说明。
- **界面实施者报告的两处外观细节**：印尼语下，指针移到卡片上时，较长的“待接入”标签有一部分在关闭按钮下面；面板上电脑很多、很挤时，引导动画指向的空位可能有一部分被裁掉。都没有处理。

## 9. 实现与文档的出入

- 界面预览（`preview_entry`）在落位之后平移回去，使被拖的电脑正好画在虚线框的格子上；卡片多了 `hover`、`engaged` 两个信号；面板多了取缩放比例的接口和一个信号。已补记在 [contracts/interfaces.md](contracts/interfaces.md) 第 4 节“实现后的补充”。
- 契约第 2 节里 `push` 的 JSON 写法原先误写成首字母大写，实际与已有的 Q09 一样是小写，已更正。
- 负责文字的子代理当时没有读 spec 与 plan，只读了契约；它的产出由主会话按契约逐键核对（18 个文件、6 个新增键、4 个删除键），并由 `roamkey-i18n` 的检查通过来兜底。
- 面板上方块的状态行间距改小了 5 像素（为了让较长的状态文字不被截断），这会让面板上已有的方块也跟着变化。

## 10. 只读复核

由没有参与实现的子代理只读检查了需求、代码改动、验收记录和质量门日志。总评：**修正后可以交付**。发现与处理：

| 发现 | 严重程度 | 处理 |
| --- | --- | --- |
| 卡片在面板上松手之后、后台答复之前（正常只有一瞬间；后台没有执行时是 2 秒），在面板上按下鼠标，窗口程序会崩溃（`roamkey-gtk/src/arrangement_canvas/imp.rs` 的 `press` 里同一个状态被重复借用）。原有 198 项自测没有走到这一步 | 高 | 已修复。新用例 `pending: a press on the canvas before the daemon answers takes the preview back` 在修复前实际跑出崩溃、修复后通过。实施者另把新增界面代码里同类写法共 22 处逐个看过，没有第二处 |
| `DOC.md` 有一段仍写旧的发现结果文字和“两个按钮” | 中 | 已改 |
| 本验收记录有几处与事实对不上（自测结果没填、“21 条有证据”说不清、US4-2 少写一处没验到的、没提教程动图仍是旧流程） | 中 | 已改（第 1、5、7、8 节） |
| 第一张卡片松手后后台 2 秒没答复、用户已经在拖第二张时，兜底计时会把第二张的预览清掉 | 低 | 已修复。新用例 `pending: a drop without an answer leaves the next card's preview alone`（修复前失败）；连带新增 `pending: a card picked up after an unanswered drop on the canvas sees the last arrangement` |
| 面板上正在拖方块时来了新卡片，这张卡片的引导动画被跳过且不会补播 | 低 | 已修复。新用例 `guide: a tile held on the canvas keeps it waiting; it plays once the tile is let go`（修复前失败） |
| “已经学会”是在松手发出请求时记下的，不等后台确认；后台没有执行（例如已满 32 台）也算 | 低 | **没有改**。影响只是引导动画少播，按复核建议保留 |
| `plan.md` 里写了本机的仓库路径 | 低 | 已删 |
| 使用说明比 spec 少写了几句（新卡片出现时重播、关闭动画时的静态虚线框、卡片 5 秒后恢复）；两处代码注释还写“点 Allow” | 低 | 已补、已改 |

复核没有发现问题的：后台对 `AllowDeviceAt` 的检查与 `AllowDevice` 完全相同，绕不过等待名单、台数上限和“本机是主控端”；不合法的格子与方向不会崩溃、溢出或让排列断开；FR-001–FR-021 逐条在代码里找到了实现；闭包都是弱引用；面板上已有方块的拖动规则没有被改到；新增内容里没有真实的电脑名、地址、指纹或用户名；18 种语言没有残留已删除的键。

复核没有核实到的：真实鼠标手势下的行为（只读了代码，建议在交给用户前做 T065）；没有重跑任何测试，通过数来自日志；隔离实例实测只抽查了第 7 组；翻译质量；Windows、Linux 上的行为。

复核之后的修复没有再交给第二轮独立复核；修复后的代码由第 3、7 节的质量门和 202 项界面自测覆盖。

## 11. 主控端装测试版与真实窗口实测（T065）

用户要求「直接主控端安装最新版本 来实测」。以下是 2026-12-24 的实际情况。

### 安装包

- 源码：`git archive` 导出提交 `6086633`，不含工作区里别的任务未提交的改动。
- 与提交的唯一差别是版本号：为了与现装的 0.19.1 区分，导出副本里 `Cargo.toml` 的 9 处与 `Cargo.lock` 的 9 个本项目包从 0.19.1 改成 0.19.2-rc.1。打包后把副本与提交逐文件比对，只有这两个文件不同。**这个版本号没有提交到仓库**，仓库里仍是 0.19.1。
- 第一次打包失败：替换版本号时误改了 `Cargo.lock` 里同为 0.19.1 的第三方包 `mdns-sd`，`--locked` 检查拦了下来；还原后只改本项目的包，重新打包成功。
- `scripts/package-macos.sh` 退出码 0，签名、公证、装订验证都通过；签名的团队标识与应用标识和现装的 0.19.1 相同。
- 产物 `RoamKey-0.19.2-rc.1-macos-arm64.dmg`，sha256 `10ab798b2292e18fd7b86cdfcfc89c334f00813768929fc6da704de5b80c9c8c`。

### 升级与核对（只有主控端一台）

| 核对项 | 结果 |
| --- | --- |
| 升级前备份 | 设置、身份证书、0.19.1 应用都已备份，应用备份签名有效 |
| 升级 | 从停旧版到新版界面与后台都在运行，共约 24 秒 |
| 运行的是新构建 | 是：安装的应用与命令行都报 0.19.2-rc.1，界面与后台两个进程都是升级时新起的 |
| 系统权限 | 不用重新给：键鼠采集与回放启动后都是已启用 |
| 原来的三台电脑 | 新后台启动后一秒内全部连上 |
| 排列与设置 | 与升级前相同；设置文件只有一段条目的先后顺序变了，内容没有变 |
| 约两小时后 | 同两个进程仍在运行，没有新的崩溃记录，三台仍连着 |

### 待接入的测试电脑

- 用 `scripts/dev-instance.sh` 在另一台电脑上起一份隔离实例 `sample-new`（键鼠后端是假的、剪贴板隔离、单独的端口、自带一张测试壁纸）。
- 主控端后台把它列为 `WaitingApproval`：带壁纸、没有格子、没有连接。约两小时没有人处理，状态不变，没有被自动接入（补上了 US2-4 原来“没有真的等”的一部分）。

### 用户亲手拖入

用户在主控端的窗口里拖了卡片，答复原话是「拖了」。下面是从主控端后台的设备列表、设置文件和两边日志里读到的结果：

| 核对项 | 结果 |
| --- | --- |
| 接入 | 主控端日志：允许、放进排列、连接成功都在同一秒（22:45:49 UTC） |
| 落点 | 在左边两台电脑之间，格子 `(-2,0)`；原来在那里的一台向左让到 `(-3,0)`，另外两台没动 |
| 其他电脑 | 三台全程保持连接 |
| 清晰壁纸 | 接入的同一秒主控端收到了测试电脑的壁纸图片（只核对了日志，没有看画面） |
| 稳定性 | 界面与后台仍是升级时的两个进程，没有新的崩溃记录 |

落点是否就是用户松手的位置，用户没有另外说明；这里只能确认它是一次“插到两台之间”的结果。

### 测完移除

- 对测试电脑发 `RemoveDevice`：它的连接被删除，向左让开的那台自动回到 `(-2,0)`。设置文件里的排列与升级前的备份逐行比对，只有版本计数 `seq` 从 30 变成 32。
- 停掉测试实例，进程已退出；再查主控端设备列表，只有原来的三台，都是已连接。
- 主控端设置里的“移除过的电脑”名单（`dismissed`）留有测试电脑的指纹，下次点“发现”时会清空，不影响使用。

### 还没有测到的

- 卡片的壁纸、标题下没有说明文字、引导动画：用户没有说明，也没有截图。原因：只读查询显示远程登录在主控端上没有截屏与模拟鼠标的权限，没有去改这项系统授权。
- 鼠标移进测试电脑：没有做（它没有真实屏幕）。这一段在第 6 节用隔离实例验证过。
- 拖到空位、在面板外松手、按 Esc：没有在真实窗口里试。

### 顺带看到的

测试电脑接入后，它的日志每 5 秒左右有一条 `file transfer … failed: tls handshake eof`。`roamkey/src/latency.rs` 测延迟时只建立 TCP 连接、不做握手，很可能就是它触发的，没有进一步查证。仍在用 0.19.1 的电脑上也有大量同样的日志，所以不是这次新版引入的；本次没有改。
