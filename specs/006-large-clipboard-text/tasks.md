# Tasks: 大段文字剪贴板同步

**Input**: 本目录的 `spec.md`、`plan.md`、`research.md`、`data-model.md`、`contracts/interfaces.md`、`quickstart.md`

## 状态记录

- 生成日期：2026-12-22。
- 自检：作者文件 30 个（代码 10、文案 18、文档 2），实现任务 30 条一一对应；验收场景 16 条由 T031–T046 一一对应；编号 T001–T047 连续；T048–T056 为复核后追加。
- 状态（2026-12-22）：全部完成，证据见 `acceptance.md`。T040 有一条附带说明。`roamkey/src/main.rs` 因内存修正也有改动（T054）。

## Phase 1: 基础

- [x] T001 `roamkey-proto/src/lib.rs`：L6-01、L6-02、L6-03 与编解码测试
- [x] T002 `input-capture/src/clipboard.rs`：剪贴板变化标记，供写入前核对（L6-06）
- [x] T003 `input-emulation/src/clipboard.rs`：锁内核对后写入（L6-06）

## Phase 2: US1–US4 实现

- [x] T004 `roamkey/src/file_transfer/text.rs`：当前长文字、取回、应答、校验、写入（L6-04、L6-06、L6-07）与测试
- [x] T005 `roamkey/src/file_transfer/mod.rs`：请求号、推送、事件与撤销接线
- [x] T006 `roamkey/src/client.rs`：长文字按剪贴板开关选目标（FR-010）
- [x] T007 `roamkey/src/emulation.rs`：收发开关、能力位筛选（L6-01）
- [x] T008 `roamkey/src/service.rs`：通告、补发、转发、作废、通知（L6-05–L6-09）
- [x] T009 `roamkey/src/notify.rs`：测试日志类别；Linux 通知出口（L6-08）
- [x] T010 `roamkey-gtk/src/lib.rs`：Linux 显示通知（L6-08）

## Phase 3: 文案与文档

- [x] T011 [P] `roamkey-i18n/locales/ar/notify.ftl`：L6-08 文案
- [x] T012 [P] `roamkey-i18n/locales/de/notify.ftl`：L6-08 文案
- [x] T013 [P] `roamkey-i18n/locales/en/notify.ftl`：L6-08 文案
- [x] T014 [P] `roamkey-i18n/locales/es/notify.ftl`：L6-08 文案
- [x] T015 [P] `roamkey-i18n/locales/fr/notify.ftl`：L6-08 文案
- [x] T016 [P] `roamkey-i18n/locales/hi/notify.ftl`：L6-08 文案
- [x] T017 [P] `roamkey-i18n/locales/id/notify.ftl`：L6-08 文案
- [x] T018 [P] `roamkey-i18n/locales/it/notify.ftl`：L6-08 文案
- [x] T019 [P] `roamkey-i18n/locales/ja/notify.ftl`：L6-08 文案
- [x] T020 [P] `roamkey-i18n/locales/ko/notify.ftl`：L6-08 文案
- [x] T021 [P] `roamkey-i18n/locales/nl/notify.ftl`：L6-08 文案
- [x] T022 [P] `roamkey-i18n/locales/pl/notify.ftl`：L6-08 文案
- [x] T023 [P] `roamkey-i18n/locales/pt-BR/notify.ftl`：L6-08 文案
- [x] T024 [P] `roamkey-i18n/locales/ru/notify.ftl`：L6-08 文案
- [x] T025 [P] `roamkey-i18n/locales/tr/notify.ftl`：L6-08 文案
- [x] T026 [P] `roamkey-i18n/locales/vi/notify.ftl`：L6-08 文案
- [x] T027 [P] `roamkey-i18n/locales/zh-Hans/notify.ftl`：L6-08 文案
- [x] T028 [P] `roamkey-i18n/locales/zh-Hant/notify.ftl`：L6-08 文案
- [x] T029 `docs/GUIDE.md`：剪贴板说明与限制（原定写在 README.md，手册拆分后改到这里）
- [x] T030 `roamkey/CHANGELOG.md`：变更记录

## Phase 4: 验证（一条场景一条，记录写入 `acceptance.md`）

- [x] T031 US1-1 主控端 → 被控端 1 MiB
- [x] T032 US1-2 被控端 → 主控端 1 MiB
- [x] T033 US1-3 经主控转发到第三台
- [x] T034 US1-4 恰好 100 MiB
- [x] T035 US1-5 短文字与旧版本
- [x] T036 US2-1 超限提示
- [x] T037 US2-2 旧版本提示
- [x] T038 US2-3 断线提示且剪贴板不变
- [x] T039 US2-4 正在接收与可以粘贴
- [x] T040 US3-1 传输期间键鼠不停顿
- [x] T041 US3-2 发送端后复制的短文字胜出
- [x] T042 US3-3 接收端本机后复制的内容胜出
- [x] T043 US4-1 剪贴板开关生效且与文件开关无关
- [x] T044 US4-2 未授权者被拒
- [x] T045 US4-3 隐私名单
- [x] T046 US4-4 日志不含内容
- [x] T047 全工作区 `cargo test`、`cargo fmt --check`、`clippy` 通过，与基线对比

## 独立复核后的修正（2026-12-22）

- [x] T048 `input-capture/src/clipboard.rs`：L6-10 监听逻辑，含“读取很慢的剪贴板”测试
- [x] T049 `roamkey-proto/src/lib.rs`、`file_transfer/text.rs`、`service.rs`：`age_ms` 与按复制时刻作废（L6-02、L6-06）
- [x] T050 `file_transfer/mod.rs`、`text.rs`：文件写剪贴板走写入锁；已失效的反向请求有回应（L6-04、L6-06）
- [x] T051 `text.rs`：Windows 剪贴板被占用时延长重试
- [x] T052 `docs/GUIDE.md`：Linux 与 X11 的限制，提示的前提
- [x] T053 真实 macOS 剪贴板上重测 US2-3（重复复制同一段）、US3-2、US4-3，文字 50 MiB 以上
- [x] T054 内存：连续传输 100 MiB 后不累积（实测）
- [x] T055 启动时已有的长文字不盖掉别人更新的内容；没有标记的系统照常写入；接力内容不误伤（L6-10）
- [x] T056 `README.md`、`docs/readme/README.zh-CN.md`：每次 4 KiB 改为 100 MiB
