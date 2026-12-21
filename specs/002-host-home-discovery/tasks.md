---

description: "极简首屏与主控端自动发现 的任务清单"
---

# Tasks: 极简首屏与主控端自动发现

**Input**: `specs/002-host-home-discovery/` 下的 `plan.md`、`spec.md`、`research.md`、`data-model.md`、`contracts/interfaces.md`、`quickstart.md`

**Tests**: 单元测试随各实现任务一起写（项目惯例是写在源文件内），内容见 `quickstart.md` 第 2 节。每条验收场景另有一条验证任务。

**Organization**: 按用户故事分阶段。一个作者文件只出现在一条实现任务里，放在最先需要它的阶段，描述里写明它为各故事承担的全部改动。

## 状态记录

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
- [ ] T034 [US2] 验证 US2 场景 2：鼠标移过主控端右边缘后可以操作被控端，被控端显示"已连接到主控端"与主控端名称；记录到 `specs/002-host-home-discovery/acceptance.md` **部分：数据通路在三台电脑之间实测通过，真实指针的穿越没有测，见 `acceptance.md` 第 9、11 节**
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
- [ ] T045 [US4] 验证 US4 场景 6：自动加入建立的连接是加密的，保护程度不低于升级前手动授权的连接；记录到 `specs/002-host-home-discovery/acceptance.md` **依据代码与单元测试，没有抓包，见 `acceptance.md` 第 9 节**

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
- [ ] T053 [US6] 验证 US6 场景 2：端口、指纹、灵敏度、释放快捷键、网络锁、剪贴板隐私名单都能在"设置"里找到且作用不变；记录到 `specs/002-host-home-discovery/acceptance.md` **部分：设置项都在（截图），没有逐项操作，见 `acceptance.md` 第 9 节**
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

## Implementation Strategy

- 先把不接触系统的规则（位置、是否加入、主控端与被控端的状态逻辑）做完并用单元测试验证，再接到发现、监听、连接上。
- User Story 1–3 是最小可用范围：做完后两份实例之间一次点击即可用。
- 白天在本机能验证的全部做完后提交；需要真机的场景在夜里 3:00 之后补测并更新验收记录。
