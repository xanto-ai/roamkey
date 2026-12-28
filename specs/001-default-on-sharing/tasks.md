---

description: "开箱即用——共享能力默认全开 的任务清单"
---

# Tasks: 开箱即用——共享能力默认全开

**Input**: `specs/001-default-on-sharing/` 下的 `plan.md`、`spec.md`、`research.md`、`data-model.md`、`contracts/interfaces.md`、`quickstart.md`

**Tests**: 单元测试随各实现任务一起写（项目惯例是写在源文件内），内容见 `quickstart.md` 第 2 节。每条验收场景另有一条验证任务。

**Organization**: 按用户故事分阶段。一个作者文件只出现在一条实现任务里，放在最先需要它的阶段，描述里写明它为各故事承担的全部改动。

## 状态记录

- 2026-12-26 B01 自检，T061–T068 连续，5 个作者文件对应 5 条实现，3 条回归条件各有 1 条验证。模板计入作者文件，无其他新增生成文件。

- 生成日期：2026-12-21。
- 自检（2026-12-21）：实现任务 36 条，对应 `plan.md` 列出的 36 个作者文件，一一对应，没有通配符和多文件行；验收场景 16 条，由 14 条验证任务覆盖（US1 场景 1 与 2、US4 场景 1 与 2 各合并为一条，因为共用同一样本且必须连续执行）；编号 T001–T054 连续。
- 未单列的生成文件：`Cargo.lock`（本 feature 不新增依赖，预期不变）；`specs/001-default-on-sharing/acceptance/` 下的截图与样本（由验证任务产出）。
- 执行者：实现任务由子代理完成（见 `plan.md` 的"实施编排"），本文件只由主 Agent 修改。
- 2026-12-21 07:10：T001 完成（数字与保存的基线输出核对一致）。T003 完成（Sonnet 实施；主 Agent 审查后把临时目录的创建挪到进程启动之前、把用法提示改为短路径，并独立复测通过，记录见 `acceptance.md` 第 2 节）。
- 2026-12-21 07:20：T002 完成（Opus 实施；主 Agent 独立运行 `list` 与 `main-window`，截图内容是真实界面，运行前后前台应用未变）。T004、T006 完成（Opus 实施；主 Agent 审查改动并复跑：格式无差异、clippy 代码告警 0、测试 263 通过 0 失败 1 忽略）。T005 的代码已写完并通过同一轮检查，但"导入上一版配置"的触发条件经审查后修订（research R11），已退回同一执行者修改，改完再勾。
- 与原计划的出入：截图工具做不到"完全不显示窗口"（界面库只给已显示的控件出图），改为把窗口设成全透明、不可激活、不进程序坞后再取图。
- 2026-12-21 08:05：第 2 轮三个工作包回来并合在一起复跑：格式无差异、clippy 代码告警 0、测试 287 通过 0 失败 1 忽略、五个包的 Windows 编译检查通过。据此勾选：
  - T005（导入规则已按 research R11 的修订改完，补了 4 条测试，失败后可重试）。
  - T007、T011–T015（Opus，沿用第 1 轮的执行者）。执行者给出了全部权限判断点的清单与新建路径的清单；其中 `service.rs`、`capture.rs`、`emulation.rs` 里的几处接线没有单元测试覆盖，要靠验证任务实测。重复授权同一台电脑改为只更新名称、保留原设置（research R03）。
  - T016–T025（Sonnet）。主 Agent 看过"对方不支持"的截图，开关变淡不可操作、说明文字出现、剪贴板开关不受影响。
  - T032–T036（Opus）。主 Agent 看过"只授予了辅助功能"的截图。
- 第 2 轮没有勾的：
  - T026（`window.rs`）：文件开关的请求与显示已完成；开机自启开关的显示要等第 3 轮加上控件；"去掉请手动重启的对话框"已由做权限引导窗口的执行者删掉。第 3 轮接线后再勾。
  - T037（`roamkey-gtk/src/lib.rs`）：权限引导窗口的接入与"启动但不显示主窗口"的入口已完成；把四个新事件分发给窗口留给第 3 轮；另有两处防卡死的修订退回原执行者（见下一条）。
- 审查后退回修订的两点（权限引导窗口）：启动时只有缺"辅助功能"才自动弹出引导；辅助功能授予后"输入监控"迟迟不显示为已授予时，给出手动重启的按钮。原因：现有代码说明 macOS 13 起辅助功能已连带涵盖监听权限，"输入监控"的预检在各版本上是否同步变化没有实测过（research U3），不能让它把用户卡住或每次启动都弹。
- 界面文字 X03、X04、X08 的措辞修订（`contracts/interfaces.md`），第 3 轮改代码。

## Format: `[ID] [P?] [Story] Description`

- **[P]**: 文件不同、没有先后依赖，可以并行
- **[Story]**: 所属用户故事

---

## Phase 1: 准备

**Purpose**: 基线与验证工具

- [x] T001 把开发前的基线（clippy 告警数、测试通过数、所在提交）写入 `specs/001-default-on-sharing/acceptance.md`
- [x] T002 [P] 新建 `roamkey-gtk/examples/ui_snapshot.rs`：不显示窗口，把指定界面连同假数据渲染成 PNG（research R13）
- [x] T003 [P] 新建 `scripts/dev-instance.sh`：用独立的 `HOME`、指定端口和 dummy 后端启动、停止一份隔离的后台实例（quickstart 第 3 节）

---

## Phase 2: 基础（数据模型）

**Purpose**: 配置与前后台之间的类型。后面所有故事都依赖它。

**⚠️ CRITICAL**: 这一阶段完成前不开始任何用户故事

- [x] T004 修改 `roamkey-ipc/src/lib.rs`：按 `contracts/interfaces.md` 加入 S01–S03、F01、F02、C01–C05、E01–E04；入站授权两种旧格式的兼容读取（data-model D03）；相应单元测试
- [x] T005 修改 `roamkey/src/config.rs`：`file_send`、`file_receive` 的读取与写回规则（data-model D02）；`launch_at_login`、`firewall_prompted`（D01）；全局参数 `--hidden`（L01）；首次启动导入上一版配置与证书（research R11）；相应单元测试
- [x] T006 修改 `roamkey/src/client.rs`：文件开关的读写；发送目标按内容类型挑选（文字看剪贴板开关，文件看文件开关）；相应单元测试

**Checkpoint**: 全工作区可以编译，原有测试全部通过

---

## Phase 3: User Story 1 - 连上就能跨电脑复制粘贴 (Priority: P1) 🎯 MVP

**Goal**: 新建立的连接不用打开任何开关就能互相复制粘贴文字

**Independent Test**: 两份全新的实例建立连接后，配置里四个共享开关为真；一端复制的文字另一端能粘贴

- [x] T007 [US1] 修改 `roamkey/src/service.rs`：新建连接用 F01、新授权用 F02（C06、C07）；处理 C01–C05 并在改动后保存配置（含 C08）；发出 E01–E04；启动时按 `launch_at_login` 核对开机自启登记；文件相关的权限判断改看文件开关；接收剪贴板帧时按内容类型判断
- [x] T008 [US1] 验证 US1 场景 1、2：两台全新连接的电脑互相复制粘贴文字，过程中不打开任何开关；记录到 `specs/001-default-on-sharing/acceptance.md`
  - 状态（2026-12-22）：通过，见 acceptance.md 第 12 节
- [x] T009 [US1] 验证 US1 场景 3：隐私名单里的应用复制的内容不会同步出去；记录到 `specs/001-default-on-sharing/acceptance.md`
  - 状态（2026-12-22）：通过，见 acceptance.md 第 12 节
- [x] T010 [US1] 验证 US1 场景 4：关闭某台电脑的剪贴板共享后不再同步，重启后仍保持；记录到 `specs/001-default-on-sharing/acceptance.md`
  - 状态（2026-12-22）：通过，含重启后保持，见 acceptance.md 第 12 节

**Checkpoint**: 文字剪贴板默认可用

---

## Phase 4: User Story 2 - 文件拖过去、粘过去默认就能用 (Priority: P1)

**Goal**: 文件共享默认开启、可单独关闭；对方不支持时说得清楚

**Independent Test**: 新连接可以传文件；只关文件开关时文字剪贴板照常；对方不支持时有说明和通知

- [x] T011 [P] [US2] 修改 `roamkey/src/emulation.rs`：入站接收与反向发送按内容类型判断；握手时把对方是否支持文件传输交给上层；文件拖拽的权限改看文件开关
- [x] T012 [P] [US2] 修改 `roamkey/src/connect.rs`：出站握手后记录对方是否支持文件传输（S03）；文件相关权限改看文件开关
- [x] T013 [P] [US2] 修改 `roamkey/src/capture.rs`：把文件拖向不支持的电脑时发出事件，不再只写日志
- [x] T014 [P] [US2] 修改 `roamkey/src/file_transfer/mod.rs`：文件通告与拉取改看文件开关；不支持文件粘贴的系统收到文件通告后只登记来源、不进入待粘贴状态并告知上层；通知改用 `notify` 模块；相应测试
- [x] T015 [P] [US2] 新建 `roamkey/src/notify.rs`：系统通知（macOS 沿用现有做法，其他系统写日志）
- [x] T016 [P] [US2] 修改 `roamkey-gtk/resources/client_row.ui`：在剪贴板开关之后加入文件发送、文件接收两个开关（X01、X02）
- [x] T017 [US2] 修改 `roamkey-gtk/src/client_row.rs`：文件开关与"不支持"说明（X03、X04）的绑定
- [x] T018 [US2] 修改 `roamkey-gtk/src/client_row/imp.rs`：文件开关的模板子控件与信号
- [x] T019 [US2] 修改 `roamkey-gtk/src/client_object.rs`：文件开关与是否支持文件传输的属性
- [x] T020 [US2] 修改 `roamkey-gtk/src/client_object/imp.rs`：上述属性的定义
- [x] T021 [P] [US2] 修改 `roamkey-gtk/resources/key_row.ui`：加入文件发送、文件接收两个开关
- [x] T022 [US2] 修改 `roamkey-gtk/src/key_row.rs`：文件开关与"不支持"说明的绑定
- [x] T023 [US2] 修改 `roamkey-gtk/src/key_row/imp.rs`：文件开关的模板子控件与信号
- [x] T024 [US2] 修改 `roamkey-gtk/src/key_object.rs`：文件开关与是否支持文件传输的属性
- [x] T025 [US2] 修改 `roamkey-gtk/src/key_object/imp.rs`：上述属性的定义
- [x] T026 [US2] 修改 `roamkey-gtk/src/window.rs`：发送 C01–C05；按 E01–E04 更新界面与提示；去掉"请手动重启"的对话框（改由权限引导窗口负责）
- [ ] T027 [US2] 验证 US2 场景 1：新连接上把文件从一台拖到另一台，期间不打开任何开关；记录到 `specs/001-default-on-sharing/acceptance.md`
  - 状态（2026-12-22）：部分：传输用测试键鼠测过；要有人用实体鼠标在主控端拖起文件，装上安装包后测
- [ ] T028 [US2] 验证 US2 场景 2：新连接上复制文件到另一台粘贴；记录到 `specs/001-default-on-sharing/acceptance.md`
  - 状态（2026-12-22）：部分：三台 Mac 之间用测试键鼠与隔离剪贴板测过；在访达里真的按 ⌘V 未测，装上安装包后测
- [ ] T029 [US2] 验证 US2 场景 3：对方不支持文件传输时，键鼠和文字剪贴板照常，界面明确说明；记录到 `specs/001-default-on-sharing/acceptance.md`　**状态（2026-12-21）：部分：截图与两个方向的单元测试；真机部分需要 Windows 电脑，未测**

**Checkpoint**: 文件共享默认可用且可单独关闭

---

## Phase 5: User Story 3 - 首次打开，系统层面的放行一次办完 (Priority: P2)

**Goal**: Windows 至多一次系统提示；macOS 有逐项引导并自行重启

**Independent Test**: 权限引导窗口各状态显示正确；防火墙规则的检查与请求逻辑正确

- [x] T030 [US3] 修改 `roamkey/src/firewall.rs`：Windows 规则改为按程序路径放行 TCP 与 UDP（L02）；规则检查与提权命令写成可在各系统测试的函数；相应单元测试
- [x] T031 [US3] 修改 `roamkey/src/main.rs`：Windows 上启动后台之前检查规则、必要时请求一次放行并记下 `firewall_prompted`；把 `--hidden` 交给界面
- [x] T032 [US3] 修改 `roamkey-gtk/src/macos_privacy.rs`：输入监控的状态检查；打开系统设置里辅助功能、输入监控两个面板的入口；"何时重启"的判断函数与单元测试
- [x] T033 [US3] 新建 `roamkey-gtk/src/permissions_window.rs`：权限引导窗口的对外接口，显示内容由传入的各项状态决定
- [x] T034 [US3] 新建 `roamkey-gtk/src/permissions_window/imp.rs`：权限引导窗口的模板子控件
- [x] T035 [US3] 新建 `roamkey-gtk/resources/permissions_window.ui`：逐项列出名称、原因、状态和直达按钮
- [x] T036 [US3] 修改 `roamkey-gtk/resources/resources.gresource.xml`：登记 `permissions_window.ui`
- [x] T037 [US3] 修改 `roamkey-gtk/src/lib.rs`：缺少授权时显示权限引导窗口，授予齐全后自行重启；`--hidden` 时不显示主窗口（Windows 托盘创建失败时仍显示）；把 E01–E04 分发给窗口
- [ ] T038 [US3] 验证 US3 场景 1：全新安装的 Windows 首次打开，联网放行自动完成且至多一次系统提示；记录到 `specs/001-default-on-sharing/acceptance.md`　**状态（2026-12-21）：未测：需要 Windows 电脑，连接方式尚未取得**
- [ ] T039 [US3] 验证 US3 场景 2：从未授权的 Mac 首次打开，引导页逐项列出权限、状态和直达入口；记录到 `specs/001-default-on-sharing/acceptance.md`　**状态（2026-12-21）：部分：各授权组合的截图；真机流程未测，原因见 acceptance.md 第 9 节**
- [ ] T040 [US3] 验证 US3 场景 3：逐项授予后应用自行重启并进入首屏；记录到 `specs/001-default-on-sharing/acceptance.md`　**状态（2026-12-21）：未测：需要一台从未授权的 Mac 且有人在场操作；重启时机有单元测试**
- [ ] T041 [US3] 验证 US3 场景 4：某项权限被拒绝或撤销后，应用指出缺哪一项和怎么开启；记录到 `specs/001-default-on-sharing/acceptance.md`　**状态（2026-12-21）：部分：截图；与条文的出入见 acceptance.md 第 10 节；真机流程未测**

**Checkpoint**: 首次使用的系统放行步骤压到最少

---

## Phase 6: User Story 4 - 开机后自己就绪 (Priority: P2)

**Goal**: 登录系统后应用在后台启动并恢复连接；可以关闭

**Independent Test**: 登记项内容正确、可登记可取消；`--hidden` 启动不出现窗口

- [x] T042 [US4] 新建 `roamkey/src/autostart.rs`：三个系统的登记、取消与核对（data-model D04）；开发版判定；相应单元测试
- [x] T043 [US4] 修改 `roamkey/src/lib.rs`：声明 `notify`、`autostart` 两个模块
- [x] T044 [US4] 修改 `roamkey-gtk/resources/window.ui`：在通用分组里加入"开机自动启动"开关（X05、X06）
- [x] T045 [US4] 修改 `roamkey-gtk/src/window/imp.rs`：开机自启开关的模板子控件与信号
- [ ] T046 [US4] 验证 US4 场景 1、2：重启并登录后应用自动在后台启动、不弹主窗口，原有连接自行恢复；记录到 `specs/001-default-on-sharing/acceptance.md`
  - 状态（2026-12-22）：未测：要真的重新登录一次，会打断用户的登录会话；装上安装包后测
- [ ] T047 [US4] 验证 US4 场景 3：关闭"开机自动启动"后不再自动启动；记录到 `specs/001-default-on-sharing/acceptance.md`　**状态（2026-12-21）：部分：关闭即删除登记项并保持已在本机隔离实测；真实重新登录未测**

**Checkpoint**: 被控端重启后不需要人去打开应用

---

## Phase 7: User Story 5 - 老用户升级不被打扰 (Priority: P3)

**Goal**: 已有连接的共享设置保持原值，新连接用新默认值

**Independent Test**: 用上一版实际保存的配置启动新版，逐值核对

本故事的实现在 T004、T005 里，这一阶段只有验证。

- [x] T048 [US5] 验证 US5 场景 1：升级前剪贴板共享为关的连接，升级后仍为关；用上一版实际保存的配置做样本；记录到 `specs/001-default-on-sharing/acceptance.md`
- [x] T049 [US5] 验证 US5 场景 2：升级后新建的连接剪贴板与文件共享默认开启；记录到 `specs/001-default-on-sharing/acceptance.md`

---

## Phase 8: 收尾

- [x] T050 [P] 修改 `README.md`：新连接的默认值、文件开关、开机自启与 `--hidden`、Windows 防火墙自动放行、从 Mousehop 升级与新旧版本不能互连、手写配置时开关缺省的含义
- [x] T051 [P] 修改 `DOC.md`：文件共享开关与剪贴板开关分开后的说明、权限引导窗口
- [x] T052 质量门：`quickstart.md` 第 1 节的五条命令全部达到期望；结果记入 `specs/001-default-on-sharing/acceptance.md`
- [x] T053 由未参与实施的子代理只读复核改动与验收记录；按复核意见补齐后把结论记入 `specs/001-default-on-sharing/acceptance.md`
- [x] T054 把本 feature 可实测的部分提交到当前分支（不推送）

### 实测与复核后补上的修复（2026-12-21）

- [x] T055 修改 `roamkey/src/service.rs`：把启动时核对开机自启登记项挪到创建采集任务之前，`run()` 进入主循环前不再等待（实测发现的连接退步，见 acceptance.md 第 6 节）
- [x] T056 修改 `roamkey/src/service.rs`：被控端把文件拖回不支持文件传输的主控端时给出提示、不登记拖拽；判断写成纯函数并测试（FR-005）
- [x] T057 修改 `roamkey/src/autostart.rs`、`roamkey/src/firewall.rs`：Windows 上调用 `reg.exe`、`netsh` 不弹出控制台窗口；提权脚本带回子进程的退出码
- [x] T058 修改 `roamkey/src/config.rs`、`roamkey/src/main.rs`：配置文件存在但读不出来时跳过防火墙询问、不写盘
- [x] T059 修改 `roamkey/src/autostart.rs`、`README.md`：Flatpak 沙箱里不登记开机自启并说明；README 补充手改配置的生效时机与非 ASCII 路径的已知限制
- [x] T060 修改 `roamkey-gtk/src/window.rs`、`roamkey-gtk/examples/ui_snapshot.rs`：提示条文字先转义；示例地址改用文档保留地址

---

### B01 · 还原 Windows 托盘入口（来源 T037、L01）

- [x] T061 从原图导出 `roamkey-gtk/resources/icons/roamkey-tray.png`
  - 状态（2026-12-26）：已导出 64 像素透明模板，重新生成逐字节相同。证据见 `specs/001-default-on-sharing/acceptance.md` 第 13 节。
- [x] T062 在 `roamkey-gtk/src/windows_tray_icon.rs` 实现模板着色和测试，依赖 T061
  - 状态（2026-12-26）：已完成缩放、着色及双主题测试。证据见 `specs/001-default-on-sharing/acceptance.md` 第 13 节。
- [x] T063 在 `roamkey-gtk/src/lib.rs` 接入像素模块，依赖 T062
  - 状态（2026-12-26）：已接入 Windows 与测试构建，其他系统正式构建不包含此模块。证据见 `specs/001-default-on-sharing/acceptance.md` 第 13 节。
- [x] T064 在 `roamkey-gtk/src/windows_tray.rs` 修复注册和失败路径，依赖 T063
  - 状态（2026-12-26）：已修复注册与创建失败路径，主程序和测试程序已链接。Windows 原生测试未执行。证据见 `specs/001-default-on-sharing/acceptance.md` 第 13 节。
- [x] T065 验证 B01-A，禁用插件运行 `roamkey-gtk/src/windows_tray_icon.rs` 的像素测试
  - 状态（2026-12-26）：空插件环境下六个尺寸和两种主题的像素断言通过。证据见 `specs/001-default-on-sharing/acceptance.md` 第 13 节。
- [x] T066 验证 B01-B，检查注册失败路径并运行 `roamkey-gtk/src/lib.rs` 的启动保护测试
  - 状态（2026-12-26）：已核对失败分支及四种启动决策。未在 Windows 注入 GDI 故障。证据见 `specs/001-default-on-sharing/acceptance.md` 第 13 节。
- [ ] T067 验证 B01-C，实测折叠区和交互，记录在 `specs/001-default-on-sharing/acceptance.md`
  - 状态（2026-12-26）：尚缺 Windows 11 桌面，未验证实际折叠区图标、主题切换与左右键。证据见 `specs/001-default-on-sharing/acceptance.md` 第 13 节。
- [x] T068 在 `roamkey-gtk/resources/icons/roamkey-tray.svg` 注释中指明 T061 模板的更新方式
  - 状态（2026-12-26）：已更新源图注释，验证模板可重复生成。证据见 `specs/001-default-on-sharing/acceptance.md` 第 13 节。

## Dependencies & Execution Order

- Phase 1 的 T002、T003 与 Phase 2 互不依赖，可同时进行。
- Phase 2（T004 → T005、T006）完成后才能开始各故事。
- T007 依赖 Phase 2。T011–T015 依赖 Phase 2，彼此文件不同。
- 界面一侧：T016–T025 依赖 T004；T026 依赖 T017、T022。
- T033–T037 依赖 T032；T037 与 T026 分属不同文件，可同时进行。
- T031 依赖 T030、T005；T042 依赖 T005；T044、T045 依赖 T004。
- 验证任务依赖对应的实现任务；需要 Windows、真实重新登录或未授权 Mac 的验证任务在条件具备前保持未勾。

### 并行机会

- 第 1 轮：T004–T006（一个执行者）、T002、T003。
- 第 2 轮：T007 与 T011–T015（一个执行者）、T016–T026（一个执行者）、T032–T037（一个执行者）。
- 第 3 轮：T030、T031、T042–T045（一个执行者）。
- 第 4 轮：T050、T051。

## Implementation Strategy

先做 Phase 2 与 US1、US2（两者共用同一批权限判断的改动，合在一起才有可验证的结果），这是最小可用的增量。US3、US4 各自独立。US5 的实现已包含在 Phase 2，最后统一验证。
