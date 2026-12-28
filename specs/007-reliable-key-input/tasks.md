# Tasks: 按键不丢失

**Input**: 本目录的 `spec.md`、`design.md`、`plan.md`、`research.md`、`data-model.md`、`contracts/interfaces.md`、`quickstart.md`

## 状态记录

- 2026-12-27 主控诊断自检：7 个作者文件对应 T062–T068，4 条验证对应 T069–T072，编号连续，覆盖 D7-04–D7-07。无单列生成物，运行日志不入库。

- 2026-12-26 临时诊断自检：新增 1 个作者文件、1 条实现任务、3 条核验任务，覆盖 D7-01–D7-03。T058–T061 连续，无生成物入库。

- 生成日期：2026-12-24。
- 自检：作者文件 36 个（代码 15、文案 18、文档 3），实现任务 36 条一一对应；验收场景 15 条由 T037–T051 一一对应；编号 T001–T057 连续。
- 归属：T004–T006 由同目录的 mousehop-1a 会话负责连发部分，本任务叠加 FR-003 并验收。

## Phase 1: 基础（协议、状态机、执行层、捕获层）

- [x] T001 `roamkey-proto/src/lib.rs`：L7-01、L7-02 与编解码测试（FR-001、FR-010）
- [x] T002 `roamkey/src/reliable_input.rs`：L7-03、L7-04、统计，以及模拟链路测试（FR-001–FR-004）
- [x] T003 `roamkey/src/lib.rs`：声明新模块
- [x] T004 `input-emulation/src/lib.rs`：L7-05 租约、日志去键名由 mousehop-1a 完成并先行提交（FR-006、FR-009）；失败如实返回由本任务叠加（FR-003）
- [x] T005 `input-emulation/src/macos.rs`：连发受租约控制由 mousehop-1a 完成；注入失败如实返回由本任务叠加（FR-003）
- [x] T006 `input-emulation/src/windows.rs`：连发受租约控制由 mousehop-1a 完成；注入失败如实返回由本任务叠加（FR-003）
- [x] T007 `input-capture/src/lib.rs`：L7-06 停止标记、L7-07 核对（FR-008、FR-012）
- [x] T008 `input-capture/src/macos.rs`：停止标记、按键状态查询（FR-008、FR-012）
- [x] T009 `input-capture/src/windows/event_thread.rs`：停止标记（FR-008）

## Phase 2: US1–US5 接线（依赖 Phase 1）

- [x] T010 `roamkey/src/connect.rs`：变长帧解码、确认放行、断线立即重拨（L7-02、L7-09）
- [x] T011 `roamkey/src/listen.rs`：变长帧解码（L7-02）
- [x] T012 `roamkey/src/capture.rs`：入队、补发、续接、收尾、交还与计数、日志（L7-03、L7-06、L7-09、L7-10）
- [x] T013 `roamkey/src/emulation.rs`：按序执行、确认、续接、排空、租约、日志（L7-04、L7-05、L7-09、L7-10）
- [x] T014 `roamkey/src/service.rs`：未送达事件、续接后恢复返回边（L7-08、L7-09）
- [x] T015 `roamkey/src/notify.rs`：通知文字与测试日志类别（L7-08）

## Phase 3: 文案与文档

- [x] T016 [P] `roamkey-i18n/locales/ar/notify.ftl`：L7-08 文案（FR-011）
- [x] T017 [P] `roamkey-i18n/locales/de/notify.ftl`：L7-08 文案（FR-011）
- [x] T018 [P] `roamkey-i18n/locales/en/notify.ftl`：L7-08 文案（FR-011）
- [x] T019 [P] `roamkey-i18n/locales/es/notify.ftl`：L7-08 文案（FR-011）
- [x] T020 [P] `roamkey-i18n/locales/fr/notify.ftl`：L7-08 文案（FR-011）
- [x] T021 [P] `roamkey-i18n/locales/hi/notify.ftl`：L7-08 文案（FR-011）
- [x] T022 [P] `roamkey-i18n/locales/id/notify.ftl`：L7-08 文案（FR-011）
- [x] T023 [P] `roamkey-i18n/locales/it/notify.ftl`：L7-08 文案（FR-011）
- [x] T024 [P] `roamkey-i18n/locales/ja/notify.ftl`：L7-08 文案（FR-011）
- [x] T025 [P] `roamkey-i18n/locales/ko/notify.ftl`：L7-08 文案（FR-011）
- [x] T026 [P] `roamkey-i18n/locales/nl/notify.ftl`：L7-08 文案（FR-011）
- [x] T027 [P] `roamkey-i18n/locales/pl/notify.ftl`：L7-08 文案（FR-011）
- [x] T028 [P] `roamkey-i18n/locales/pt-BR/notify.ftl`：L7-08 文案（FR-011）
- [x] T029 [P] `roamkey-i18n/locales/ru/notify.ftl`：L7-08 文案（FR-011）
- [x] T030 [P] `roamkey-i18n/locales/tr/notify.ftl`：L7-08 文案（FR-011）
- [x] T031 [P] `roamkey-i18n/locales/vi/notify.ftl`：L7-08 文案（FR-011）
- [x] T032 [P] `roamkey-i18n/locales/zh-Hans/notify.ftl`：L7-08 文案（FR-011）
- [x] T033 [P] `roamkey-i18n/locales/zh-Hant/notify.ftl`：L7-08 文案（FR-011）
- [x] T034 [P] `docs/GUIDE.md`：断线时的表现、未送达提示、两端都要升级
- [x] T035 [P] `DOC.md`：新报文与能力位
- [x] T036 [P] `roamkey/CHANGELOG.md`：变更记录

## Phase 4: 验证（一条场景一条，记录写入 `acceptance.md`）

- [x] T037 US1-1 丢包 0/1/10/30/50% 叠加乱序重复，各 10 万次，差异 0
- [x] T038 US1-2 卡住 1 秒：控制权不丢，恢复后按序补齐
- [x] T039 US1-3 丢包时修饰键组合正确
- [x] T040 US1-4 同时传大文件，差异 0
- [x] T041 US2-1 “松开”晚到 1 秒只出一个字
- [x] T042 US2-2 长按中断后停、恢复后继续
- [x] T043 US2-3 丢“松开”包时按一次删除只删一个
- [x] T044 US3-1 离开前在途的键仍在原电脑执行
- [x] T045 US3-2 进入未确认时打字，确认后按序执行
- [x] T046 US3-3 直接跨到第三台，每键恰好一台
- [x] T047 US4-1 断线 5 秒内恢复，按序补上
- [x] T048 US4-2 超过 5 秒交还控制权并给出次数
- [x] T049 US4-3 断线中夺回立即生效
- [x] T050 US5-1 两端汇总行一致
- [x] T051 US5-2 日志与通知不含按键内容
- [x] T052 旧逻辑下失败、新逻辑下通过的回归：丢一个“松开”包导致少一个字
- [x] T053 与旧版本混用保持现有行为（FR-010）
- [x] T054 `cargo fmt`、`clippy`、`cargo test --workspace`、Windows 目标检查
- [x] T055 两台真实电脑隔离实测，未测平台与场景如实列明
- [x] T056 未参与实施的子代理复核并处理问题
- [x] T057 只暂存本功能改动并提交，导出目录中独立编译通过；更新交接说明

## 临时诊断（2026-12-26，承接 T051）

- [x] T058 `scripts/diagnose-macos-focus.swift` 实现本机企业微信焦点诊断与自检
  状态（2026-12-26）：脚本落盘，类型检查及启动通过。证据见 `specs/007-reliable-key-input/acceptance.md` 的本机临时焦点诊断。
- [x] T059 D7-01 核验点击与焦点时序，使用 `scripts/diagnose-macos-focus.swift`
  状态（2026-12-26）：合成时序、真实窗口读取和 4 组自然点击日志通过，原故障未确认复现。证据见 `specs/007-reliable-key-input/acceptance.md` 的本机临时焦点诊断。
- [x] T060 D7-02 核验来源、目标及隐私字段，使用 `scripts/diagnose-macos-focus.swift`
  状态（2026-12-26）：筛选、字段及只读监听检查通过。证据见 `specs/007-reliable-key-input/acceptance.md` 的本机临时焦点诊断。
- [x] T061 D7-03 核验手动停止、到期与文件权限，使用 `scripts/diagnose-macos-focus.swift`
  状态（2026-12-26）：时长边界、提前停止、到期及权限通过。证据见 `specs/007-reliable-key-input/acceptance.md` 的本机临时焦点诊断。

## 主控机临时诊断（2026-12-27，承接 T061）

- [x] T062 `input-capture/src/lib.rs` 声明诊断模块
  状态（2026-12-27）：仅 macOS 声明，编译通过。证据见 `specs/007-reliable-key-input/acceptance.md` 主控机临时诊断。
- [x] T063 `input-capture/src/macos_diagnostics.rs` 聚合状态及回调计数
  状态（2026-12-27）：短时变化和采样间隙测试通过。证据见 `specs/007-reliable-key-input/acceptance.md` 主控机临时诊断。
- [x] T064 `input-capture/src/macos.rs` 接入回调决定，依赖 T063
  状态（2026-12-27）：内存回调分支验证通过，未替换现场程序。证据见 `specs/007-reliable-key-input/acceptance.md` 主控机临时诊断。
- [x] T065 `roamkey/src/reliable_input.rs` 提取可靠队列进度
  状态（2026-12-27）：队列计数测试通过。证据见 `specs/007-reliable-key-input/acceptance.md` 主控机临时诊断。
- [x] T066 `roamkey/src/capture.rs` 定时记录交接进度，依赖 T063、T065
  状态（2026-12-27）：已接入主控循环，过滤器测试通过，现场未部署。证据见 `specs/007-reliable-key-input/acceptance.md` 主控机临时诊断。
- [x] T067 `scripts/diagnose-macos-routing.py` 限时观察已安装版本
  状态（2026-12-27）：自检、短时运行和主控只读探测通过，已按授权启动 24 小时旁路观察。证据见 `specs/007-reliable-key-input/acceptance.md` 主控机临时诊断。
- [x] T068 `DOC.md` 写明两种诊断的证据边界与操作，依赖 T066、T067
  状态（2026-12-27）：已回读启停、字段和限制说明。证据见 `specs/007-reliable-key-input/acceptance.md` 主控机临时诊断。
- [x] T069 D7-04 核验短时状态与回调分支，使用 `input-capture/src/macos_diagnostics.rs`
  状态（2026-12-27）：状态变化、无按键、放行、阻断及通道关闭已核验。证据见 `specs/007-reliable-key-input/acceptance.md` 主控机临时诊断。
- [x] T070 D7-05 核验补发及确认，使用 `roamkey/src/reliable_input.rs`
  状态（2026-12-27）：首次发送、补发和确认的差异已核验。证据见 `specs/007-reliable-key-input/acceptance.md` 主控机临时诊断。
- [x] T071 D7-06 核验限时、权限、轮转与状态变化，使用 `scripts/diagnose-macos-routing.py`
  状态（2026-12-27）：短时轮转、到期、提前停止、容量和权限已核验。主控断开 SSH 后仍有新样本，未验证完整 24 小时。证据见 `specs/007-reliable-key-input/acceptance.md` 主控机临时诊断。
- [x] T072 D7-07 核验隐私、默认关闭及输出，使用 `input-capture/src/macos_diagnostics.rs`
  状态（2026-12-27）：默认关闭与诊断输出字段已核验。证据见 `specs/007-reliable-key-input/acceptance.md` 主控机临时诊断。
