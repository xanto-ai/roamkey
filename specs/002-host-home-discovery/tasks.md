---

description: "极简首屏与主控端自动发现 的任务清单"
---

# Tasks: 极简首屏与主控端自动发现

**Input**: `specs/002-host-home-discovery/` 下的 `plan.md`、`spec.md`、`research.md`、`data-model.md`、`contracts/interfaces.md`、`quickstart.md`

**Tests**: 单元测试随各实现任务一起写（项目惯例是写在源文件内），内容见 `quickstart.md` 第 2 节。每条验收场景另有一条验证任务。

**Organization**: 按用户故事分阶段。一个作者文件只出现在一条实现任务里，放在最先需要它的阶段，描述里写明它为各故事承担的全部改动。

## 状态记录

- 2026-12-27 D03 自检。3 个作者文件各 1 条实现任务，2 条回归条件各 1 条验证任务，T116–T120 连续，无重复或遗漏，无需单列生成文件。

- 生成日期：2026-12-21（在 `specs/001-default-on-sharing` 的实现进行期间预先写好；开始实施前要对照 001 提交后的代码再核一遍文件清单）。
- 未单列的生成文件：`Cargo.lock`（随 T005 的新依赖变化）；`specs/002-host-home-discovery/acceptance/` 下的截图与样本（由验证任务产出）。
- 执行者：实现任务由子代理完成（见 `plan.md` 的"实施编排"），本文件只由主 Agent 修改。

## Format: `[ID] [P?] [Story] Description`

- **[P]**: 文件不同、没有先后依赖，可以并行
- **[Story]**: 所属用户故事

---

## Phase 1: 准备

**Purpose**: 基线

- [x] T001 把开始本 feature 时的基线（clippy 告警数、测试通过数、Windows 编译检查结果、所在提交）写入 `specs/002-host-home-discovery/acceptance.md`

---

## Phase 2: 基础

**Purpose**: 前后台之间的类型、不接触系统的规则、可翻译文字的基础、验证工具。后面所有故事都依赖它们。

- [x] T002 新建 `roamkey-ipc/src/group.rs`：共用类型 G01–G08（`contracts/interfaces.md` 第 1 节）；位置规则 G09、G10 及单元测试
- [x] T003 修改 `roamkey-ipc/src/lib.rs`：声明 `group` 模块；请求 Q01–Q08、事件 V01–V07；出站连接新增 `fingerprint`、`managed`（data-model E02）；新类型的序列化测试
- [x] T004 修改 `roamkey/src/lib.rs`：声明 `roles`、`group`、`identity` 三个模块
  - 状态（2026-12-21）：`roles`、`group` 已声明；`identity` 等第 2 轮新建该文件时一并声明，届时勾选。
- [x] T005 [P] 修改 `roamkey-gtk/Cargo.toml`：新增 `fluent-bundle`、`unic-langid`、`sys-locale`
- [x] T006 [P] 修改 `deny.toml`：许可证白名单补上 `Unicode-3.0`
- [x] T007 [P] 新建 `roamkey-gtk/src/i18n.rs`：`tr!`、语言选择（系统语言不认识时用英文）、两种语言键集合一致的测试（research R12）
- [x] T008 [P] 新建 `roamkey-gtk/resources/i18n/en.ftl`：`contracts/interfaces.md` 第 7 节的全部英文文字
- [x] T009 [P] 新建 `roamkey-gtk/resources/i18n/zh-CN.ftl`：同一批文字的简体中文
- [x] T010 [P] 修改 `input-capture/src/dummy.rs`：设置了 `ROAMKEY_DUMMY_SCRIPT` 时按脚本触边、移动、按键、离开；没有设置时行为与现在相同；脚本的每条指令带等待时间，触边不依赖"启动后第一次轮询"（L02）
- [x] T011 [P] 修改 `input-emulation/src/dummy.rs`：设置了 `ROAMKEY_DUMMY_LOG` 时把收到的事件逐行写进文件（L03）
- [x] T012 [P] 修改 `scripts/dev-instance.sh`：把 `ROAMKEY_DEVICE_NAME`、`ROAMKEY_DUMMY_SCRIPT`、`ROAMKEY_DUMMY_LOG` 传给实例；默认给实例设置 `ROAMKEY_NO_CLIPBOARD=1`，只有设了 `ROAMKEY_DEV_REAL_CLIPBOARD=1` 才不隔离（L04）
- [x] T061 [P] 修改 `input-capture/src/clipboard.rs`：设置了 `ROAMKEY_NO_CLIPBOARD` 时不创建剪贴板监视（L04）
- [x] T062 [P] 修改 `input-emulation/src/clipboard.rs`：设置了 `ROAMKEY_NO_CLIPBOARD` 时不创建剪贴板写入；确认此时收到文件通告也不会向系统剪贴板发布（L04）

**Checkpoint**: 全工作区可以编译，原有测试全部通过

---

## Phase 3: User Story 1 - 打开就知道这是哪台电脑、下一步点哪里 (Priority: P1) 🎯 MVP

**Goal**: 每台电脑打开后是同一个紧凑的首屏：计算机名、局域网地址、"设为主控端"、提示语

**Independent Test**: 首屏截图符合约定；后台给出的名称与地址和系统实际值一致

- [x] T013 [P] [US1] 新建 `roamkey/src/identity.rs`：计算机名（按系统分别取，支持 `ROAMKEY_DEVICE_NAME` 覆盖）、局域网主地址（有线优先、忽略隧道与虚拟网卡）、系统类型；单元测试（research R03）
- [x] T014 [P] [US1] 新建 `roamkey-gtk/resources/style.css`：电脑方块、发现光圈、卡片、状态点的样式
- [x] T015 [US1] 新建 `roamkey-gtk/resources/main_window.ui`：主窗口的三个页面——待命首屏、主控端、被控端（交互设计 3.1、3.2、3.4；research R11）
- [x] T016 [US1] 新建 `roamkey-gtk/src/main_window/imp.rs`：主窗口的模板子控件与信号
- [x] T017 [US1] 新建 `roamkey-gtk/src/main_window.rs`：按 V01–V07 更新三个页面（含首屏上的三种卡片、发现结果与排查提示、计算机名相同时补地址尾号）；发出 Q01–Q06、Q08；窗口尺寸随页面切换
- [x] T018 [US1] 修改 `roamkey-gtk/resources/resources.gresource.xml`：登记 `main_window.ui`、`style.css` 与两份文字文件
- [x] T019 [US1] 修改 `roamkey-gtk/src/lib.rs`：启动时创建主窗口，现有窗口改由"设置"入口打开；分发 V01–V07；托盘与菜单的"打开"指向主窗口；加载样式表
- [x] T020 [US1] 修改 `roamkey-gtk/examples/ui_snapshot.rs`：新增 `quickstart.md` 第 4 节列出的全部画面
- [x] T021 [US1] 验证 US1 场景 1：首屏显示计算机名、局域网地址、"设为主控端"与提示语，没有需要填写的内容；记录到 `specs/002-host-home-discovery/acceptance.md`
- [x] T022 [US1] 验证 US1 场景 2：有多个网络地址时显示用于局域网连接的主地址；记录到 `specs/002-host-home-discovery/acceptance.md`
- [ ] T023 [US1] 验证 US1 场景 3：没有网络时显示"未连接网络"，连上后自动更新；记录到 `specs/002-host-home-discovery/acceptance.md` **部分：画面与单元测试有，真的断网再恢复没有测，见 `acceptance.md` 第 9、11 节**

**Checkpoint**: 首屏可以独立展示

---

## Phase 4: User Story 2 - 点一下成为主控端，其他电脑自己出现 (Priority: P1)

**Goal**: 一次点击完成发现、加入、连接和落位

**Independent Test**: 两份都停在首屏的实例，只向其中一份发一条"设为主控端"，另一份在 10 秒内出现并可用

- [x] T024 [P] [US2] 修改 `roamkey/src/config.rs`：`role`、`owner`、`owner_name`、`require_join_confirm`、`suspended` 的读写；出站连接的 `fingerprint`、`managed`；旧配置的角色推断；单元测试（data-model E01、E02；research R01、R02）
- [x] T025 [P] [US2] 修改 `roamkey/src/client.rs`：按指纹查找出站连接；自动连接的地址与端口随广播更新；旧连接的认领（research R02）
- [x] T026 [P] [US2] 修改 `roamkey/src/discovery.rs`：广播新增的内容与新的实例名；向上层带出端口、角色、归属与下线；内容有变化才重新注册且不先注销；重新发起查询；单元测试（data-model E04；research R04、R10）
- [x] T027 [P] [US2] 新建 `roamkey/src/roles.rs`：是否加入某台主控端的判断，纯函数；单元测试覆盖 research R06 表里的每一行
- [x] T028 [US2] 新建 `roamkey/src/group.rs`：主控端与被控端的状态逻辑，不接触网络与系统——电脑列表、自动落位与移到另一侧、第五台起"等待排列"、一轮发现的开始与结束、加入与断开、主控端退出或离线时被控端的反应；单元测试（research R05、R07–R10）
- [x] T029 [P] [US2] 修改 `roamkey/src/connect.rs`：拨号握手时核对对方指纹（没有期望指纹时不核对）；连接使用广播带来的端口；单元测试（research R07；S03）
- [x] T030 [US2] 修改 `roamkey/src/service.rs`：把广播、连接事件、Q01–Q08 与时钟交给状态逻辑并执行它给出的动作（改授权名单、建立与启停连接、更新广播、通知界面）；同步时发 V01–V07；每 5 秒检查名称与地址
- [x] T063 [US2] 修改 `roamkey/src/service.rs`（并把 `input-emulation/src/clipboard.rs` 里判断开关的函数改为公开）：设置了 `ROAMKEY_NO_CLIPBOARD` 时忽略对端的文件通告——不登记待粘贴、不下载、不写系统剪贴板、不发粘贴键（L04）
- [x] T064 [US4] 修改 `roamkey/src/file_transfer/mod.rs`（由 `roamkey/src/service.rs` 调用）：按指纹中止这台电脑正在进行的文件传输，执行"关闭入站连接"的动作时与键鼠会话一起关掉（S04）；单元测试只中止匹配的那些。来由：第 2 轮查明移除授权只拦得住新的文件请求，已经在传的会传完（research R15）
- [x] T031 [P] [US2] 新建 `roamkey-gtk/src/device_tile.rs`：电脑方块——按指纹得出的颜色、计算机名、系统与地址、状态点、"移到另一侧"与"详情"菜单
- [x] T032 [P] [US2] 新建 `roamkey-gtk/src/radar.rs`：发现动画（以主控端方块为中心向外扩散的光圈）
- [x] T033 [US2] 验证 US2 场景 1、3：一份设为主控端后，其余待命的实例在 10 秒内自动出现并显示计算机名，全程只发一条请求；之后新启动的实例同样自动出现；记录到 `specs/002-host-home-discovery/acceptance.md`
- [ ] T034 [US2] 验证 US2 场景 2：鼠标移过主控端右边缘后可以操作被控端，被控端显示"已连接到主控端"与主控端名称；记录到 `specs/002-host-home-discovery/acceptance.md`
  - 状态（2026-12-22）：部分：被控端真实光标通过（acceptance.md 第 13 节）；只差用实体鼠标推过主控端边缘
- [x] T035 [US2] 验证 US2 场景 4：没有其他电脑时发现在 15 秒内结束并显示排查提示；记录到 `specs/002-host-home-discovery/acceptance.md`
- [x] T036 [US2] 验证 US2 场景 5：退出主控端后本机与原先连着的电脑都回到首屏的待命状态；记录到 `specs/002-host-home-discovery/acceptance.md`

**Checkpoint**: 一次点击即可用

---

## Phase 5: User Story 3 - 新装了一台，点一下"发现"就加进来 (Priority: P1)

**Goal**: "发现"按钮重新找一遍，已有电脑不受影响

**Independent Test**: 已有一台被控端时新增一台并点"发现"

本故事的实现在 T017、T028、T030 里，这一阶段只有验证。

- [x] T037 [US3] 验证 US3 场景 1：点"发现"后新电脑出现并自动连接，原有电脑的位置和连接不变；记录到 `specs/002-host-home-discovery/acceptance.md`
- [x] T038 [US3] 验证 US3 场景 2：没有新电脑时提示"附近没有新的电脑了"，已有连接不受影响；记录到 `specs/002-host-home-discovery/acceptance.md`

---

## Phase 6: User Story 4 - 被控的那台电脑：看得见是谁在控制，随时能断开 (Priority: P2)

**Goal**: 自动加入有明确的信任边界

**Independent Test**: 三份实例分别扮演自己的主控端、被控端、别人的主控端

- [x] T039 [US4] 修改 `roamkey/src/listen.rs`：按指纹关闭已经建立的连接；单元测试（research R09；S04）
- [x] T040 [US4] 验证 US4 场景 1：从未加入过、只有一台主控端时自动加入，并醒目显示主控端名称与"断开"；记录到 `specs/002-host-home-discovery/acceptance.md`
- [x] T041 [US4] 验证 US4 场景 2：已加入过的电脑遇到陌生主控端时不被控制，在本机询问；记录到 `specs/002-host-home-discovery/acceptance.md`
- [x] T042 [US4] 验证 US4 场景 3：从未加入过、同时有两台主控端时列出来让用户选，不自动加入；记录到 `specs/002-host-home-discovery/acceptance.md`
- [x] T043 [US4] 验证 US4 场景 4：点"断开"后主控端立刻无法控制，主控端显示已断开，被控端回到首屏且不自动恢复；记录到 `specs/002-host-home-discovery/acceptance.md`
- [x] T044 [US4] 验证 US4 场景 5：开启"加入前需要我确认"后先询问、同意后才加入；记录到 `specs/002-host-home-discovery/acceptance.md`
- [x] T045 [US4] 验证 US4 场景 6：自动加入建立的连接是加密的，保护程度不低于升级前手动授权的连接；记录到 `specs/002-host-home-discovery/acceptance.md`
  - 状态（2026-12-22）：通过，见 `acceptance.md` 第 14 节

**Checkpoint**: 默认开启自动加入是安全的

---

## Phase 7: User Story 5 - 默认摆在右边，摆错了点一下换边 (Priority: P2)

**Goal**: 有可用的默认位置和最简单的纠正方式

**Independent Test**: 连上一台后从右侧改到左侧，再从左边缘穿过去

本故事的实现在 T002、T028、T030、T031 里，这一阶段只有验证。

- [x] T046 [US5] 验证 US5 场景 1：依次发现的四台电脑落在右、左、下、上；记录到 `specs/002-host-home-discovery/acceptance.md`
- [x] T047 [US5] 验证 US5 场景 2：选择"移到左侧"后立即显示在左侧，鼠标改从左边缘进入；记录到 `specs/002-host-home-discovery/acceptance.md`
- [x] T048 [US5] 验证 US5 场景 3：第五台显示为"已发现，等待排列"并说明原因，前四台不受影响；记录到 `specs/002-host-home-discovery/acceptance.md`

---

## Phase 8: User Story 6 - 原来的功能都还在，只是收起来了 (Priority: P2)

**Goal**: 老用户不用重新配置；全部设置项都能在"设置"里找到

**Independent Test**: 用上一版的配置启动后角色与连接正确；设置窗口逐项对照

- [x] T049 [US6] 修改 `roamkey-gtk/resources/window.ui`：改作设置窗口——标题、去掉顶部的大图标页、加入"加入前需要我确认"开关；其余设置项原样保留
- [x] T050 [US6] 修改 `roamkey-gtk/src/window/imp.rs`："加入前需要我确认"的模板子控件与信号
- [x] T051 [US6] 修改 `roamkey-gtk/src/window.rs`：Q07 的发送与 V07 的显示；从主窗口打开时展开指定电脑的那一行
- [ ] T052 [US6] 验证 US6 场景 1：用上一版配置好的电脑升级后打开，原有连接继续可用，窗口直接进入对应的主控端或被控端状态；记录到 `specs/002-host-home-discovery/acceptance.md` **部分：用样本配置测过，真机上用真实旧配置升级没有测，见 `acceptance.md` 第 9、11 节**
- [ ] T053 [US6] 验证 US6 场景 2：端口、指纹、灵敏度、释放快捷键、网络锁、剪贴板隐私名单都能在"设置"里找到且作用不变；记录到 `specs/002-host-home-discovery/acceptance.md`
  - 状态（2026-12-22）：通过，见 `acceptance.md` 第 14 节；查出改端口重启后不保持，原来就有，未改；正式签名的 Mac 版上隐私名单不起作用，改好并复测前不算完成
- [x] T054 [US6] 验证 US6 场景 3：自动发现找不到时按 IP 手动添加，那台电脑出现在主控窗口里并可以使用；记录到 `specs/002-host-home-discovery/acceptance.md`

**Checkpoint**: 存量用户无感升级

---

## Phase 9: 收尾

- [x] T055 [P] 修改 `README.md`：新的使用步骤（安装、打开、点"设为主控端"）、角色与信任规则、设置的位置、从上一版升级后的表现
- [x] T056 [P] 修改 `DOC.md`：发现、加入与信任的说明；验证用的四个环境变量
- [x] T065 新建 `roamkey-gtk/examples/ui_selftest.rs`（`roamkey-gtk/Cargo.toml` 加开发依赖 `serde_json`）：不显示窗口，用代码触发主窗口与设置窗口的控件，核对发出的请求与页面切换；同时把由事件触发的提示条与对话框改为跟随用户看得见的窗口（`roamkey-gtk/src/lib.rs`、`window.rs`、`window/imp.rs`、`main_window.rs`、`main_window/imp.rs`、`resources/main_window.ui`）。来由：第 3 轮界面接线后，授权请求等对话框仍挂在平时隐藏的设置窗口上
- [x] T066 修改 `roamkey/src/discovery.rs`、`roamkey/src/service.rs`（必要时 `roamkey/src/network.rs`、`roamkey/src/identity.rs`）：广播内容变化时不得在主循环上同步枚举网卡，改用后台取回的网络快照；单元测试。来由：与 Windows 电脑联测时发现每次角色变化主循环会停 2.4～3.5 秒（见 `acceptance.md`）
- [x] T067 修改 `roamkey/src/discovery.rs`、`roamkey/src/group.rs`、`roamkey/src/roles.rs`：伪造的局域网广播不得绕过“看到多台主控端时让用户选”——发现模块按实例记账（最后一个声称某指纹的实例撤下才算下线；同一指纹内容互相矛盾时视为有争议）；被控端记住本次运行里见过的主控端，见过两台及以上就不再自动加入；主控端对有争议的指纹不新建、不停用、不改址；单元测试。来由：独立复核发现的问题（见 `acceptance.md`）
- [x] T068 修改 `roamkey/src/service.rs`、`roamkey/src/client.rs`、`roamkey/src/config.rs`、`roamkey-ipc/src/lib.rs`：自动建立的连接在用户第一次把鼠标移进那台电脑之前，不与它互通剪贴板和文件；第一次进入后记住并补发当前剪贴板；手动连接不受限；单元测试。来由：独立复核指出陌生设备广播“归属于你”就能不经任何操作收到主控端的剪贴板
- [x] T069 修改 `roamkey/src/service.rs`：在设置里删除授权（或配置文件被外部改动后少了某个指纹）时，同时关闭该指纹已建立的会话并中止它的文件传输。来由：独立复核
- [x] T070 修改 `roamkey/src/service.rs`、`roamkey/src/network.rs`、`roamkey/src/identity.rs`、`roamkey/src/listen.rs`：每 30 秒一次的网络标识查询与监听地址枚举不再在主循环上同步执行。来由：Windows 联测测得待命状态下每约 30 秒迟滞 1.2～2.3 秒
- [x] T071 修改 `roamkey/src/service.rs`：后台启动时算好的那批通知必须先于任何后来的状态变化发出（任何组输入处理之前先执行启动动作）。来由：Windows 联测里出现过一次"界面显示待命、后台其实是主控端"（后台启动慢，界面的请求抢在主循环第一次计时之前被处理）。带单元测试 `group_startup_runs_before_any_other_group_input`；修复后在 Windows 实机上连做 14 次顺序都正确
- [x] T072 修改 `roamkey/src/service.rs`、`roamkey/src/group.rs`、`roamkey/src/discovery.rs`、`roamkey/src/listen.rs`（`roamkey/src/roles.rs` 只改注释）：对 T067–T071 的再次复查（`research.md` 的 R18）指出的五处。(a) 数据门槛只认采集任务在版本协商通过后发出的"已进入"，"开始采集"不再算；(b) 见过的主控端在任何状态下都记；(c) 按实例记账的表加 512 个的上限，关闭发现时清空并逐个报告"不在了"；(d) 握手、接受连接后的复查、撤销会话三处用同一个授权判断函数；(e) 改监听端口时先查网卡再关旧监听。不改 `roamkey/src/capture.rs`。单元测试 12 项：只有"开始采集"时门槛不开；当主控端时见过两台、退出后询问；只见过一台仍自动加入；旧式授权删光后的两种情形；清空记账表、关闭发现、表满三项；授权判断与大小写两条写法三项；改端口的先后顺序
- [x] T057 验证 spec 的边界情形中本机能做到的几条（两台同时设为主控端、计算机名相同、被控端地址变化后位置不变、关闭窗口不断开连接）；记录到 `specs/002-host-home-discovery/acceptance.md`（其中"关闭窗口不断开连接"依据代码，没有实测）
- [x] T058 质量门：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features`（相对 T001 的基线不新增告警）、`cargo build --workspace`、`cargo test --workspace`、能做的 Windows 编译检查；结果写入 `specs/002-host-home-discovery/acceptance.md`
- [x] T059 由未参与实施的子代理做只读复核：对照 `spec.md` 的 25 条功能需求、22 条验收场景与 `acceptance.md` 逐条核对，重点看信任规则有没有绕过的路径；结论写入 `specs/002-host-home-discovery/acceptance.md`（已做：问题 8 条、提示 5 条，逐条处理见 `research.md` 的 R16 与 `acceptance.md` 第 10 节；对四项修复本身的再次复查另行进行，结论补记在 `acceptance.md` 第 10 节）
- [x] T060 提交到当前分支 `fix/macos-stale-modifiers-double-click`，不推送、不打安装包

---

## Phase 10: 修订——主控端的"允许"与"忽略"（2026-12-21，User Story 7）

**来由**：用户 2026-12-21 答复「1b 2允许和忽略 都要支持 和mac最新蓝牙交互学习」中的"2允许和忽略 都要支持 和mac最新蓝牙交互学习"。需求见 `spec.md` 的 User Story 7、FR-007（改写）、FR-026–FR-034、SC-001、SC-003、SC-007；细则见 `research.md` 的 R19；数据见 `data-model.md` 的 E07；接口见 `contracts/interfaces.md` 第 0 节；分工见 `plan.md` 的"增补：主控端的允许与忽略"。

**Goal**：归属于本机、但从未允许过的电脑，主控端不连接，只列出来等用户点"允许"或"忽略"；允许过的电脑以后直接连上。

**Independent Test**：本机起主控端、两台正常的待命电脑和一台"冒充者"，只允许其中一台，核对另一台在等、冒充者什么都拿不到、忽略与重新发现、重启后不再询问。

**约定**：行号是 2026-12-21 读代码时的位置，写作"约 N 行"，以实际代码为准。单元测试一律写在源文件内。示例数据只用 `sample-*`、`192.0.2.x`。

### 准备

- [x] T073 把修订开工时的基线（所在提交、clippy 告警数、`cargo test --workspace` 通过数、能做的 Windows 编译检查结果）追加到 `specs/002-host-home-discovery/acceptance.md` 的新一节"修订：允许与忽略"

### 后台（包 1，Opus，一个执行者按顺序做）

- [x] T074 [US7] 修改 `roamkey-ipc/src/group.rs`：`DeviceStatus` 新增 `WaitingApproval`，文档注释写"归属于本机、用户还没有允许；这类项的 `handle`、`side` 为空"。单元测试：`WaitingApproval` 的序列化往返
- [x] T075 [US7] 修改 `roamkey-ipc/src/lib.rs`：`FrontendRequest` 新增 `AllowDevice(String)`（Q14）、`IgnoreDevice(String)`（Q15），注释写明参数是证书指纹、只对等待允许的电脑生效；`FrontendEvent::DiscoveryFinished` 新增 `#[serde(default)] awaiting_approval: u32`；`ClientConfig::entered` 的注释改为"鼠标进入过，或是用户在主控端点了'允许'之后建立的连接"。单元测试：Q14、Q15 的序列化往返（并入现有约 1385 行的那组）；不带 `awaiting_approval` 的旧 JSON 读成 0；带上时往返不变。完成后先交给主 Agent 合并，以便包 2 开工（`plan.md` 的"先后与并行"）
- [x] T076 [US7] 修改 `roamkey/src/group.rs`（research R19.4 第 1–8 条；data-model E07）：
  - `Request` 新增 `AllowDevice(String)`、`IgnoreDevice(String)`，`from_frontend` 对应 Q14、Q15
  - 新增内存集合"已允许"（最多 32 个）；`user_removed`（约 314 行）改名（建议 `dismissed`），注释写明两种来源
  - 抽出一个"是否等待你允许"的判断，供 `reconcile_host`（约 884 行）与 `tiles`（约 1127 行）共用
  - `reconcile_host` 只为"已允许"集合里的电脑发 `CreateClient`；其余条件（在场、不是 `off`、不在新建中、不在忽略集合、不是认领候选、没有争议、有空位）不变
  - `tiles` 对等待允许的电脑给出 `WaitingApproval`（`handle`、`side` 为空）；已允许但没有空位的给 `WaitingArrangement`；已允许但有争议的给 `Connecting`
  - Q14、Q15 只对等待允许的指纹生效，其余记 `info` 日志后忽略；Q14 生效时记入"已允许"，Q15 记入忽略集合
  - `set_clients`（约 555 行）：连接出现后从"已允许"里去掉；自动连接被删掉时除放进忽略集合外也从"已允许"里去掉
  - `ExitHost` 清空"已允许"；`BecomeHost`、`Discover` 照旧只清空忽略集合
  - `update_round`（约 994 行）结束时数出 `awaiting_approval`
  - 模块开头"Trust boundary"一段补上"`CreateClient` 只为用户允许过的电脑"
  - 单元测试（新写）：① 归属本机的新电脑为 `WaitingApproval`、没有 `CreateClient`、不占位（之后允许的另一台仍落在右侧）；② Q14 后在第一个空位 `CreateClient`，连接回传后"已允许"清掉、状态依次为连接中与已连接；③ Q15 后没有 `CreateClient`、从列表消失，下线再上线仍不出现，Q03 之后重新为 `WaitingApproval`，Q02 再 Q01 之后同样；④ 不处理：时钟走 10 分钟仍是 `WaitingApproval`、没有任何连接动作；⑤ 下线超过宽限后从列表消失，重新上线后再次为 `WaitingApproval`；⑥ 用已有自动连接构造的 `GroupState`：对方出现时直接启用、不出现 `WaitingApproval`，换地址只发 `UpdateClientAddress`；⑦ Q02 清空"已允许"：四侧满时允许的那台，退出再设为主控端后重新为 `WaitingApproval`；⑧ Q14、Q15 对不在场、不归属本机、已有连接、本机不是主控端的指纹都不产生动作；⑨ 四侧满时 Q14 得到 `WaitingArrangement`，腾出一侧后才 `CreateClient`；⑩ 有争议时 Q14 不 `CreateClient`、状态为连接中，争议结束后才 `CreateClient`；⑪ 在设置里删掉自动连接后，Q03 之后为 `WaitingApproval` 而不是重建（改写现有的 `deleted_managed_client_is_not_recreated_until_discover`）；⑫ 一轮发现结束时：两台新电脑都在等时为 (2, 2)，期间允许了一台时为 (2, 1)，新出现的待命无归属电脑（`WaitingConfirm`）计入 `new_devices`、不计入 `awaiting_approval`；⑬ "已允许"满 32 个后 Q14 不再生效；⑭ 两台同时等待时分别允许、忽略互不影响；⑮ 旧手动连接的认领候选不出现 `WaitingApproval`，仍按原样认领（现有测试 `legacy_manual_client_is_claimed_not_duplicated` 保持通过）
  - 改写现有测试：凡是"看到广播就期望 `CreateClient`"的（例如 `host_creates_clients_only_for_computers_it_owns`、`host_places_right_left_bottom_top_then_waits`、`manual_clients_count_as_taken_sides`、`address_change_updates_address_and_keeps_side`、`move_device_swaps_and_saves`、`exit_host_deactivates_managed_clients_and_keeps_sides`、`host_ignores_disputed_computer_until_the_dispute_ends`、发现计数的三条），在测试夹具里加一个 `allow(n)` 辅助函数，在看到广播之后先允许；断言本身不放宽
  - 核对（2026-12-21，逐条对照代码）：15 项新测试都在 `roamkey/src/group.rs`。与上面的描述不同的地方：等待允许的判断与 `tiles` 改用"正在广播，或撤回不到 10 秒"（T100）；`new_devices` 只数这一轮新出现、结束时仍在列表里的电脑（T102）；测试 ⑪ 改名为 `deleted_managed_client_waits_for_approval_after_discover`；"发现计数的三条"里只有 `later_round_counts_only_new_devices` 需要先允许，另外两条的计数不依赖允许，没有改
- [x] T077 [US7] 修改 `roamkey/src/client.rs`：`add_managed_connection`（约 798 行）新增参数 `entered: bool` 并写进 `ClientConfig`；现有测试里的调用（约 1322、1341、1345、1354、1395、1436 行）传 `false`，保持原意。单元测试：`entered = true` 新建的自动连接 `awaits_first_entry` 为假、`mark_entered` 返回假、出现在剪贴板与文件的发送对象里（`send_targets_for`）
- [x] T078 [US7] 修改 `roamkey/src/service.rs`：`handle_frontend_request`（约 941 行起）交给组状态的那一支（约 1157 行）加上 `FrontendRequest::AllowDevice(_)`、`FrontendRequest::IgnoreDevice(_)`；`run_group_action` 执行 `Action::CreateClient`（约 2477 行）时以 `entered = true` 调用 `add_managed_connection`；测试里的两处调用（约 3449、3510 行）传 `false`。单元测试：以 `entered = true` 新建的自动连接，`pass_entry_gate` 返回假（不会再补发剪贴板，托管推导 T18），而 `entered = false` 的仍按 T072 的规则打开门槛
  - 与上面的描述不同：执行 `Action::CreateClient` 的那一步抽成了 `create_allowed_client`，另有测试 `create_client_action_makes_an_entered_connection`（T102）

**Checkpoint（包 1）**：`cargo test -p roamkey-ipc -p roamkey` 通过；`cargo build -p roamkey -p roamkey-cli` 通过。界面包此时编译不过属于预期，由包 2 解决

### 界面（包 2，Sonnet，一个执行者按顺序做；依赖 T074、T075）

- [x] T079 [P] [US7] 修改 `roamkey-gtk/src/device_tile.rs`：`WaitingApproval` 的状态文字键 `device-status-waiting-approval`（`status_text_key`，约 50 行）；状态点（`status_css_class`，约 62 行）与是否淡显（`status_is_dimmed`，约 82 行）都与 `WaitingConfirm` 相同。单元测试：并入约 768 行那组，核对中文文字为"等待你允许"
- [x] T080 [US7] 修改 `roamkey-gtk/resources/main_window.ui` 与 `roamkey-gtk/src/main_window/imp.rs`：主控端画面在方块区与"等待排列"一栏（约 278 行的 `waiting_box`）之间新增"发现了新电脑"一栏：标题、说明（后果句）、放各行的竖向盒子；模板子控件登记到 `imp.rs`
- [x] T081 [US7] 修改 `roamkey-gtk/src/main_window.rs`（research R19.4 第 9 条）：
  - `arrange`（约 108 行）与"等待排列"一栏都跳过 `WaitingApproval`；`refresh_devices` 另画"发现了新电脑"一栏：每台一行，`TileVariant::Swatch` 小方块、计算机名（与方块区一起做同名补尾号）、次要文字（`device_tile::subtitle`）、"忽略"、"允许"（`suggested-action`）；点按钮分别发 Q15、Q14，参数是这一行的指纹；界面不自行删掉这一行，等 V04
  - 没有等待的电脑时整栏隐藏
  - V06 改为读 `awaiting_approval`；`discovery_message`（约 154 行）新增两种结果，对应 `home-found-awaiting`、`home-found-some-awaiting`（托管推导 T25）
  - 被控端：`OwnerStatus::Online` 时 `member_hint`（约 524 行）不再隐藏，改为显示 `controlled-approve-hint`（代入主控端名）；`Connected` 时仍显示原来的 `controlled-hint`；`Offline` 时隐藏
  - 窗口不可见时不调用 `present()`（托管推导 T22）
  - `connect_request` 的注释补上 `AllowDevice`、`IgnoreDevice`
  - 单元测试（纯函数部分）：`arrange` 不包含 `WaitingApproval` 的项；`discovery_message` 的五种结果加两种新结果；被控端提示行在三种状态下的选择
  - 核对（2026-12-21）："窗口不可见时不调用 `present()`"靠的是这次改动没有新增任何 `present()` 调用，没有专门的测试。另有两处实测后的补充（T103）：点过的行 5 秒后恢复可点；没有等待的行时结果文字改回"找到 N 台电脑"
- [x] T082 [P] [US7] 修改 `roamkey-gtk/resources/style.css`、`roamkey-gtk/resources/i18n/en.ftl`、`roamkey-gtk/resources/i18n/zh-CN.ftl`：新一栏每一行的样式（参照现有 `host-choice`）；`contracts/interfaces.md` 第 7 节修订表里的全部文字，`controlled-connecting` 只改文字不改键名。现有"两种语言键集合一致"的测试保持通过
- [x] T083 [US7] 修改 `roamkey-gtk/examples/ui_snapshot.rs`：新增画面——主控端有一台等待允许；主控端有两台等待允许且已有一台已连接；发现结束"找到 2 台新电脑，等待你允许"；发现结束"找到 2 台新电脑，其中 1 台等待你允许"；被控端等待主控端连接。中英文各一张，主控端两台等待的那张另加暗色。约 584 行构造 V06 处补上新字段
- [x] T084 [US7] 修改 `roamkey-gtk/examples/ui_selftest.rs`：在两台等待允许的画面上分别点第一行的"允许"、第二行的"忽略"，核对发出的请求是 Q14、Q15 且指纹对应；点击之后在收到新的 V04 之前，两行都还在

**Checkpoint（包 2）**：`cargo build --workspace` 与 `cargo test --workspace` 通过

### 文档（包 3，Sonnet）

- [x] T085 [P] [US7] 修改 `README.md`：
  - 使用步骤：点"Make This the Host"之后，新电脑出现在"New computers found"一栏，点"Allow"才连上；"Ignore"的含义与持续时间（到下次 Discover 或重新成为主控端为止，应用重启后会再问）
  - "Discover"一节：结果文字的两种新写法
  - "Where a computer is placed"：按被允许的先后落位
  - 被控端："Waiting for the host to connect"与"click Allow there"的含义
  - **Security of automatic joining 一节**按 `research.md` 的"已知风险"改写：主控端不再自动连接新电脑；点"Allow"之前对方拿不到任何东西（不连接、不占位置、收不到键鼠和剪贴板、改不了剪贴板）；剩下的风险是被同名的冒充者骗过，提示里有地址；允许即共享；在设置里删掉连接即撤销允许；本版之前已自动连接的电脑保持原来的"第一次移进去之后才共享"；窗口关着时不会弹出提醒；被控端一侧的风险不变
  - 写完后与包 2 的截图核对英文文字一致
  - 核对（2026-12-21）："被控端一侧的风险不变"是保留了那一条的原文，没有另写一句说明。实测后另补了三处：以前加入过的主控端仍在入站授权名单里（`research.md` 的 R20.3）、发现结果文字的回落、按钮 5 秒后恢复可点
- [x] T086 [P] [US7] 修改 `DOC.md`：发现、加入与信任的说明里加上"等待你允许"状态、Q14 与 Q15、"允许的记录就是自动连接"、`entered` 的新含义、忽略只在内存里

### 验证（主 Agent；依赖包 1、包 2）

验证办法见 `quickstart.md` 第 3 节的第 11–17 项与修订后的第 1、3、4、6、7 项。每一项写进 `acceptance.md` 的"修订：允许与忽略"一节。

- [x] T087 [US7] 验证 US7 场景 1、2、8：新电脑为"等待你允许"、不连接、不占位；允许后 5 秒内已连接、`entered = true`；第一次进入之前剪贴板已能送达；两台各自处理互不影响
  - 状态（2026-12-22）：通过：最后差的“第一次进入之前剪贴板已能送达”已用三台 Mac 的真实剪贴板测过，见 acceptance.md 第 13 节；其余见 12.4
- [x] T088 [US7] 验证 US7 场景 3、4、10：忽略后消失且下线再上线不再出现；点"发现"后重新出现且结果为"找到 1 台新电脑，等待你允许"；退出主控端后提示清空，再设为主控端后重新出现
  - 结果：`acceptance.md` 12.4 的"允许与忽略"一步（忽略、下线再上线、重新发现、退出主控端后清空）
- [x] T089 [US7] 验证 US7 场景 5：10 分钟不处理，提示一直在、没有连接；对方离开后消失、回来后再出现
  - 结果：`acceptance.md` 12.4 的"10 分钟不处理"（41 次查看一直在等，没有自动允许）与"允许与忽略"一步的"离开与回来"
- [x] T090 [US7] 验证 US7 场景 6、11：允许过的电脑在对方重启、换端口、主控端重启、退出再设为主控端之后都直接连上；修订前留下的配置启动后直接连上、`entered` 仍为假
  - 结果：`acceptance.md` 12.4（对方重启、主控端重启、退出再设为主控端、修订前留下的自动连接）与 12.5（换端口、把配置改成修订前的样子）
- [x] T091 [US7] 验证 US7 场景 7 与 SC-007：没有被允许的"冒充者"实例收不到任何键鼠、剪贴板、文件通告；主控端四条边触边都不进入它；它不在主控端的配置与授权名单里；它主动连主控端被拒绝
  - 结果：`acceptance.md` 12.4 的"冒充者什么都拿不到""它主动来连也连不上"。剪贴板一项的依据是它从头到尾没有建立过任何通道，不是真的复制粘贴试出来的
- [x] T092 [US7] 验证 US7 场景 9：被控端在主控端允许之前显示"等待主控端连接"与提示行（事件与截图）
  - 结果：事件见 `acceptance.md` 12.4（被控端看到的主控端还不是"已连接"），画面见 12.7 的 `ui-member-waiting-for-host-*.png`
- [x] T093 [US7] 回归修订过的场景：US2 场景 1、2、3，US3 场景 1，US4 场景 1，US5 场景 1、3（各插入一次 Q14 后重跑），以及 SC-001、SC-003 的请求条数（2 条；2 条 / 窗口开着时 1 条；允许过的 0 条）
  - 结果：`acceptance.md` 12.4 的前十步（都在允许之后重跑）；请求条数：第一台 2 条，窗口开着时新增一台 1 条，允许过的电脑重启后 0 条
- [x] T094 [US7] 按 `quickstart.md` 第 4 节出新增画面的截图并逐张检查：后果句完整、按钮"允许"是主按钮、等待的电脑不在方块区、同名补尾号、中英文各一组
  - 结果：新增 13 张（含 T107 补的同名画面两张），逐张看过，结论在 `acceptance.md` 12.7
- [x] T095 质量门：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features`（相对 T073 的基线不新增告警）、`cargo build --workspace`、`cargo test --workspace`、能做的 Windows 编译检查；结果写入 `acceptance.md`
  - 结果：最后一次在 T109 合并之后，由主 Agent 运行：格式检查退出码 0、代码告警 0 条、测试 731 项通过 0 项失败、三种 Windows 编译检查只有既有的一条告警；`acceptance.md` 12.2
- [ ] T096 [US7] 夜里 3:00 之后（或用户另行同意的时间）在三台 Mac 上：真实的提示样子与点按钮、允许后真实穿越、忽略、SC-001 的 30 秒计时；按 `quickstart.md` 第 5 节的前提与收尾。做不到的记"未测"并写原因
  - 状态（2026-12-22）：部分：允许后被控端真实光标穿越、三台参与、剪贴板都通过（acceptance.md 第 13 节）；真人看提示与点按钮、实体鼠标、30 秒计时要有人在电脑前，装上安装包后测

### 实测与复核之后的补充（2026-12-21）

来由与细则见 `research.md` 的 R20；结果见 `acceptance.md` 的 12.5–12.9、12.12。

- [x] T100 [US7] 修改 `roamkey/src/group.rs`：等待允许的提示不因广播短暂撤回而消失——主控窗口里没有连接的行（等待你允许、等待对方确认）改按"正在广播，或撤回不到 10 秒"判断（`Peer::online`、`OFFLINE_GRACE_MS`）；10 秒内回来时不发出电脑列表事件。**建立连接的条件不放宽**：`reconcile_host` 仍要求对方正在广播；宽限期里点"允许"只记下"已允许"并显示"连接中…"，广播回来后才建连接。单元测试：`waiting_rows_survive_a_short_withdrawal_without_any_event`、`waiting_row_disappears_once_the_grace_is_over`、`short_withdrawal_during_a_round_counts_once`、`allowed_computer_back_after_the_grace_connects_without_asking`。来由：本机实测 7 次里有 4 次两条提示同时消失约半秒，更早一次消失后要点"发现"才回来
- [x] T101 [US7] 修改 `roamkey/src/discovery.rs`、`roamkey/src/service.rs`：收到"不在了"之后自动再问一次网络——`RequeryAfterGone`（第一次撤回后 1.5 秒排一次，一阵子里的多次撤回合并成一次，两次自动查询至少隔 10 秒，发现关闭时不做）与 `Discovery::enabled`；`service.rs` 在定时处理里触发。单元测试在 `discovery.rs`（`requery_runs_once_shortly_after_a_burst_of_withdrawals` 等）。来由：发现用的库对长期运行的查询重发间隔越来越长，误报之后可能很久不回来
- [x] T102 [US7] 修改 `roamkey/src/service.rs`、`roamkey/src/group.rs`：独立复核（T097）提出的四处。(a) 执行"新建连接"时传"已进入"的那一步抽成 `create_allowed_client` 并加测试 `create_client_action_makes_an_entered_connection`；(b) 补测试：大写或带空格的指纹（`allow_and_ignore_accept_any_case_and_surrounding_spaces`）、已允许未连上的电脑归属改走又改回（`allowed_computer_switching_owner_and_back_connects_without_asking`）；(c) 一条恒真的断言改成有意义的断言；(d) 一轮发现的 `new_devices` 只数这一轮新出现、结束时仍在列表里的电脑（`round_counts_only_computers_still_listed`，托管推导 T30）
- [x] T103 [US7] 修改 `roamkey-gtk/src/main_window.rs`、`roamkey-gtk/src/main_window/imp.rs`、`roamkey-gtk/examples/ui_selftest.rs`：(a) "允许""忽略"两个按钮在点击处理里改用弱引用，不再每次刷新都泄漏；(b) 点过的行 5 秒后恢复可点（`APPROVAL_GREY_TIME`、纯函数 `approval_clickable`，托管推导 T29；测试 `clicked_row_is_clickable_again_after_the_grey_time`）；(c) 没有等待的行时，"……等待你允许"的结果文字改回"找到 N 台电脑"，有等待的行时不显示"附近没有新的电脑了"（`visible_discovery_message`，托管推导 T30；测试 `nothing_new_is_hidden_while_computers_wait_for_approval`、`awaiting_results_fall_back_to_plain_count_when_nobody_waits`）；(d) 界面自测里一条恒真的断言改掉，并补上变灰与结果文字的检查（界面自测共 37 项）
- [x] T104 修改 `scripts/dev-instance.sh`：把 `ROAMKEY_LOG_LEVEL` 传给实例，帮助文字写明日志过滤读的是这个变量
- [x] T105 文档跟进：`spec.md`（托管推导 T28–T31、修订记录"修订实测后的补充"）、`research.md`（R20）、`contracts/interfaces.md`（G08、Q14、V06 与第 7、8 节的补充）、`README.md`、`DOC.md`（宽限期、自动再查询、计数规则、按钮恢复可点、以前加入过的主控端仍在入站授权名单里）
- [x] T106 [US7] 修复后重新验证并记入 `acceptance.md` 第 12 节：盯 25 秒的诊断 10 次加带日志的 6 次（提示消失 0 次）、本机 140 项、边界 30 项、"10 分钟不处理"5 项、界面自测 37 项、重出全部新截图、Windows 联测与三机联测用最终代码重跑
  - 结果（`acceptance.md` 12.4–12.9）：诊断 10 次加 6 次，提示消失 0 次；本机 140 项在最终代码上通过；"10 分钟不处理"5 项、界面自测 37 项通过（这两项没有随 T108、T109 重跑）；Windows 联测最终 33 项通过；三机联测最终 3 次为 31、30、31 项通过。**有两处没有查明的偶发失败，如实记在验收记录里**：边界验证在最终代码上跑了 7 次，6 次 30 项通过，1 次 28 项通过（一台已停掉的待命电脑在列表里多留了至少 18 秒，没有复现）；三机联测第 2 次有 1 项失败（center 的角色通知超过脚本等的 1 秒）。另有一次 Windows 联测因主 Agent 用错了本机的程序文件而无效，已重跑
- [x] T107 [US7] 修改 `roamkey-gtk/examples/ui_snapshot.rs`：新增画面 `host-approval-same-name`（两台等待允许的电脑同名），出中英文两张图。来由：T094 要逐张检查"同名补尾号"，原先没有对应的画面
- [x] T108 修改 `roamkey/src/service.rs`、`DOC.md`：主控端收到对方新的地址表时，不再因为"当前会话的地址不在新地址表里"而主动断开，只在端口变了时断开（纯函数 `readdress_requires_reset`；单元测试 `readdress_without_session_does_not_reset`、`readdress_same_port_does_not_reset_even_if_ip_is_not_listed`、`readdress_different_port_resets`）。来由：修订后的三机联测有一次"从 center 触边后右侧收不到输入"；查明对方的广播重新发布时地址表会短暂不完整，会话建在不完整的地址表里没有的地址上时会被主动断开，而触边时没有可用会话，这次进入就被放弃（`research.md` 的 R20.4）。这段逻辑是 002 第一次提交时就有的，不是"允许 / 忽略"修订引入的
  - 结果：3 项单元测试通过；最终 3 次三机联测到触边之后为止，更新地址表的动作共 18 条，连接没有因此断开（`acceptance.md` 12.9）
- [x] T109 修改 `roamkey/src/service.rs`、`README.md`、`DOC.md`：默认的"最快"连接模式下"发现更快的网络接口就断开改连"（`maybe_upgrade_fastest`）加两条限制——鼠标在那台电脑上时不切换；同一台电脑两次切换至少隔 5 分钟（`FASTEST_SWITCH_COOLDOWN`）。后台记下采集最近一次进入的电脑、当时的会话与时刻（`CaptureTarget`），超过 1 小时（`CAPTURE_TARGET_MAX_AGE`）或会话换过即视为已离开。纯函数 `pointer_on_client`、`fastest_switch_allowed`；单元测试 `fastest_switch_blocked_while_pointer_on_client`、`fastest_switch_allowed_when_never_switched`、`fastest_switch_respects_cooldown`、`pointer_on_client_follows_entry_session_and_age`。`README.md` 同时更正一处原有的错误：默认模式是"最快"，不是"自动"。来由：T108 之后的三机联测日志拍到鼠标移过去的同一秒连接被这个功能断开、鼠标被放回主控端（`research.md` 的 R20.4）。这个功能早于本项目的改动；托管推导 T32，用户没有看过
  - 结果：4 项单元测试通过；质量门通过。最终 3 次三机联测里延迟探测没有触发过切换，所以这两条限制没有在真实网络上被实际触发，联测只说明没有带来新问题（`acceptance.md` 12.9、12.11 第 6 条）
- [x] T110 修改 `roamkey/src/service.rs`：停止信号（SIGTERM、SIGINT，Windows 上是 Ctrl-C）的监听改为进入主循环前只登记一次、跨循环保留（`ShutdownSignal`），不再每转一圈重新登记。来由：修订提交（`643c4de`）之后做 003 的回归时，"x 离开网络后提示消失"一项 45 秒超时，查到被停掉的那份实例没有正常退出；原写法下，信号在主循环正忙着处理别的事情时到达就被吞掉，进程不退出，也就发不出下线广播。这是开发前的基线里就有的写法，不是 002 引入的。单元测试 `shutdown_signal_survives_being_unpolled`（监听登记之后、没有被轮询时到达的信号不会丢）
  - 结果（2026-12-21，`acceptance.md` 12.13）：`roamkey` 的单元测试 457 项通过，代码告警 0 条，无界面的 Windows 交叉检查只有既有的一条告警。主 Agent 用隔离实例实测：实例忙于处理请求时发停止信号，修复前 20 次里 8 次第一发没有反应（补发第二次后 0.03 秒内正常退出），修复后 40 次全部一次退出。Windows 分支只做了编译检查，没有运行。带来的一处开发时的小变化：这条测试跑过之后，同一个测试进程不再被 Ctrl-C 直接打断，要等它自己跑完（几秒）

### 复核与收尾

- [x] T097 由未参与包 1、包 2 的子代理（Opus）只读复核：对照 `spec.md` 的 FR-026–FR-034、SC-007、User Story 7 与 `acceptance.md`，重点找"不经允许就新建连接、启用连接或共享数据"的路径（包括认领旧连接、有争议的指纹、四侧已满、退出再设为主控端、配置文件被外部改动）；结论写入 `acceptance.md`，问题逐条在 `research.md` 补记处理
  - 结论：没有找到绕过"允许"的路径；提出 7 条已处理、2 条没有改，另记下一处原有行为。见 `research.md` 的 R20.2、R20.3 与 `acceptance.md` 12.12
- [x] T098 按代码核对 `contracts/interfaces.md` 第 0、2、3、7、8 节的名称与文字，有出入以代码为准改文档；`spec.md` 的 Status 改为"修订已实现"并写明未测项
  - 结果：由只读代理（Sonnet）按代码核对了五节，改了 6 处（`Input::Request` 的范围补上 Q14、Q15；`Advert` 补 `disputed`；`service.rs` 的行号；`user_removed` 已改名为 `dismissed`、"已允许"集合叫 `approved`、上限 `MAX_APPROVED`；常量说明；删掉一句已过时的"允许未使用"标记）。没有逐条对到的：第 2 节 Q01–Q13 的"结果"列（修订没有改它们）、第 7 节界面布局与显示逻辑（只核对了函数与常量存在，文字逐条对过）。发现但没有改的：Q14 的说明没有写"指纹有争议时显示连接中"这一种情况（`spec.md` 的 T20 已写）。`spec.md` 的 Status 已改为"修订已实现"并列出未测项
- [x] T099 提交到当前分支，不推送、不打安装包
  - 结果：随"允许 / 忽略"修订的实现一起提交（这一条所在的提交）；T087、T096 仍未完成，等夜里的真机实测

---

## Phase 11: 缺陷修正——换网络之后连不上（2026-12-23）

来由与修法见 `research.md` 的 R21，预期与回归条件见 `spec.md` 的修订记录"2026-12-23"；结果记入 `acceptance.md` 第 16 节。

- [x] T111 修改 `roamkey/src/discovery.rs`（D01）：监听广播库的地址新增通知，新地址在本机登记的地址里时重新登记当前内容；发现关闭或重启时监听随之结束。测试用真实的广播库复现"先登记、后认出地址"，修复前失败、修复后通过
- [x] T112 修改 `roamkey/src/discovery.rs`、`roamkey/src/service.rs`（D02）：`DiscoveryEvent::Resolved` 带上证书指纹与是否有争议；已有连接优先按指纹对应，缺指纹时按名字。单元测试覆盖 `spec.md` 的后四条回归条件，其中"名字和地址都变了"一条修复前失败。另外：有争议时核实旧广播，争议结束后补报
- [x] T113 格式检查、静态检查、全部测试、Windows 目标检查
- [x] T114 版本号升到 0.19.1，更新日志写明两处修复；从干净副本构建并签名 Mac 与 Windows 安装包，Mac 包公证
- [x] T115 四台电脑更新到 0.19.1，核对设置、身份、配对与连接；实测 D01、D02，不能实测的写明
  - 结果见 `acceptance.md` 第 16 节；换网后自动恢复没有在真机上测

---

## D03　Windows 界面比例（源自用户截图，2026-12-27）

- [x] T116 在 `roamkey-gtk/Cargo.toml` 启用 Windows DPI 接口。
  - 状态（2026-12-27）：已启用接口，Windows 目标链接通过。证据见 `specs/002-host-home-discovery/acceptance.md` 第 17 节。
- [x] T117 在 `roamkey-gtk/src/windows_dpi.rs` 实现系统倍率判断与启动期间的兼容处理，依赖 T116。
  - 状态（2026-12-27）：已实现系统比例判断与初始化处理，两个策略测试通过。Windows 专用线程测试仅链接。证据见 `specs/002-host-home-discovery/acceptance.md` 第 17 节。
- [x] T118 在 `roamkey-gtk/src/lib.rs` 接入 Windows 图形启动流程，依赖 T117。
  - 状态（2026-12-27）：已从 Windows 界面入口接入，主程序已交叉构建。证据见 `specs/002-host-home-discovery/acceptance.md` 第 17 节。
- [x] T119 按 D03-A 运行 `roamkey-gtk/src/windows_dpi.rs` 中的分数、整倍和覆盖策略测试并检查 Windows 链接。
  - 状态（2026-12-27）：D03-A 的策略测试和交叉构建通过，真实显示待 T120。证据见 `specs/002-host-home-discovery/acceptance.md` 第 17 节。
- [ ] T120 按 D03-B 执行 `specs/002-host-home-discovery/acceptance.md` 第 17 节的 Windows 桌面验证。
  - 状态（2026-12-27）：macOS 中文布局检查通过。缺少 Windows 测试桌面，D03-B 未实测。证据见 `specs/002-host-home-discovery/acceptance.md` 第 17 节。

## Dependencies & Execution Order

- Phase 2 里 T002 → T003 → T004 依次进行；T005–T012 与它们互不依赖，可同时进行。
- 后台：T024、T025、T026、T027、T029 依赖 T003；T028 依赖 T002、T027；T030 依赖 T013、T024–T029 与 T039。
- 界面：T015–T017 依赖 T003、T007–T009、T014；T031、T032 依赖 T014；T017 依赖 T031、T032；T018、T019 依赖 T017；T049–T051 依赖 T019。
- 验证任务依赖它所在故事的全部实现任务，以及 T010–T012（验证工具）和 T020（截图）。
- 各轮的分工见 `plan.md` 的"实施编排"：
  - 第 1 轮：T002–T004、T027、T028（一个执行者）；T005–T009（一个执行者）；T010–T012（一个执行者）。
  - 第 2 轮：T013、T026（一个执行者）；T024、T025、T029、T039（一个执行者）；T014–T017、T020、T031、T032（一个执行者）。
  - 第 3 轮：T030、T063、T064（一个执行者）；T018、T019、T049–T051（一个执行者）。
  - 第 4 轮：T055、T056；T059。
- 验证任务与 T058、T060 由主 Agent 完成。
- Phase 10（2026-12-21 修订）：
  - T073 最先做。
  - 包 1：T074 → T075 → T076 → T077 → T078（一个执行者，Opus）。
  - 包 2：T079–T084（一个执行者，Sonnet），依赖 T074、T075；T079、T082 与同包其他任务文件不同，可先做。包 2 的文件与包 1 的 T076–T078 不重叠，T074、T075 合并之后两包可以并行。
  - 包 3：T085、T086（一个执行者，Sonnet），可与包 1、包 2 并行，最后对照包 2 的截图核对文字。
  - T087–T096 依赖包 1、包 2 合并；T097 在 T087–T095 之后；T098、T099 最后。
  - 与 `specs/003-screen-arrangement` 的先后：本阶段的包 1、包 2 宜在 003 第 2a 轮的组状态工作包开工之前合并（`plan.md` 的"先后与并行"）。

## Implementation Strategy

- 先把不接触系统的规则（位置、是否加入、主控端与被控端的状态逻辑）做完并用单元测试验证，再接到发现、监听、连接上。
- User Story 1–3 是最小可用范围：做完后两份实例之间一次点击即可用。
- 白天在本机能验证的全部做完后提交；需要真机的场景在夜里 3:00 之后补测并更新验收记录。
