# Tasks: 新电脑拖进排列面板即接入

**Input**: `specs/013-drag-in-to-allow/spec.md`、`plan.md`、`data-model.md`、`contracts/interfaces.md`

## 状态记录

- 生成日期：2026-12-24
- 自检（2026-12-24）：见文末“清单自检”。
- 未单列的生成文件：`specs/013-drag-in-to-allow/acceptance/` 下的界面截图（由 `ui_snapshot` 生成）。
- 原型（用户要求先给）：`specs/013-drag-in-to-allow/design/prototype.html` 已于 2026-12-24 交付，不在下面的任务里重复。

## Phase 1: 规则、接口与组状态（工作包 A）

- [x] T001 修改 `roamkey-ipc/src/arrangement.rs`：`pick_entry`、`apply_entry` 及单元测试（contracts E13-01、E13-02）
  状态（2026-12-24）：完成。`pick_entry`、`apply_entry` 与 13 条新测试；`cargo test -p roamkey-ipc` 133 通过（隔离副本）。
- [x] T002 修改 `roamkey-ipc/src/lib.rs`：`FrontendRequest::AllowDeviceAt` 及序列化测试（contracts Q17；依赖 T001）
  状态（2026-12-24）：完成。`FrontendRequest::AllowDeviceAt` 与 JSON 测试 `allow_at_request_has_the_documented_json`；`push` 为小写，契约已更正。
- [x] T003 修改 `roamkey/src/group.rs`：`Request::AllowDeviceAt` 的转换、处理与组状态测试（contracts G13-01–G13-04；依赖 T001、T002）
  状态（2026-12-24）：完成。`Request::AllowDeviceAt` 与 `AllowDevice` 共用前置检查 `allowable` 和落位之后的 `allow`；新增 10 条组状态测试；`cargo test -p roamkey` 943 通过（隔离副本）。

## Phase 2: 文字（工作包 B，可与 Phase 1 同时进行）

- [x] T004 [P] 修改 `roamkey-i18n/locales/ar/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T005 [P] 修改 `roamkey-i18n/locales/de/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T006 [P] 修改 `roamkey-i18n/locales/en/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T007 [P] 修改 `roamkey-i18n/locales/es/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T008 [P] 修改 `roamkey-i18n/locales/fr/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T009 [P] 修改 `roamkey-i18n/locales/hi/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T010 [P] 修改 `roamkey-i18n/locales/id/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T011 [P] 修改 `roamkey-i18n/locales/it/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T012 [P] 修改 `roamkey-i18n/locales/ja/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T013 [P] 修改 `roamkey-i18n/locales/ko/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T014 [P] 修改 `roamkey-i18n/locales/nl/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T015 [P] 修改 `roamkey-i18n/locales/pl/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T016 [P] 修改 `roamkey-i18n/locales/pt-BR/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T017 [P] 修改 `roamkey-i18n/locales/ru/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T018 [P] 修改 `roamkey-i18n/locales/tr/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T019 [P] 修改 `roamkey-i18n/locales/vi/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T020 [P] 修改 `roamkey-i18n/locales/zh-Hans/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T021 [P] 修改 `roamkey-i18n/locales/zh-Hant/main.ftl`：新增 6 个键、改写 5 个键、删除 4 个键（contracts 第 5 节；2026-12-24 修订：不再有 `host-waiting-title`、`host-pending-explain`）
  状态（2026-12-24）：完成。新增 6 个键、改写 5 个键、删除 4 个键；按用户意见先后删去 `host-waiting-title`、`host-pending-explain`；脚本核对 18 个文件无缺键、无已删除的键。
- [x] T022 修改 `roamkey-i18n/src/lib.rs`：引用这些键的测试改为新键与新文字（依赖 T004–T021）
  状态（2026-12-24）：完成。测试里的键与契约一致；`cargo test -p roamkey-i18n` 51 通过，K03、K04、K07、K08、K10 通过（隔离副本）。
- [x] T023 修改 `roamkey-i18n/glossary.toml`：仅当翻译检查要求登记例外时才改，并写明原因（依赖 T004–T021）
  状态（2026-12-24）：完成。`release` 术语对 `host-pending-drop-hint` 加了跳过。

## Phase 3: 界面（工作包 C，依赖 Phase 1、Phase 2）

- [x] T024 修改 `roamkey-gtk/src/arrangement_canvas.rs`：`preview_entry` 与对外的 `guest_motion`、`guest_drop`、`guest_cancel` 及测试（contracts U13-01–U13-04；依赖 T001）
  状态（2026-12-24）：完成。`preview_entry`、`guest_motion`、`guest_drop`、`guest_cancel`、`guest_hint`、`view_scale`；单元测试 `preview_of_a_newcomer_moves_only_the_side_making_room`。
- [x] T025 修改 `roamkey-gtk/src/arrangement_canvas/imp.rs`：外来拖动的预览、落下、取消，与面板自己的拖动互斥（依赖 T024）
  状态（2026-12-24）：完成。外来拖动的预览、落下、取消，与面板自身拖动互斥，期间冻结视图；引导用的虚线框在任何拖动开始时自动撤掉。
- [x] T026 新建 `roamkey-gtk/src/pending_card.rs`：待接入卡片（样子与面板方块一致：里面是一块带壁纸的 `DeviceTile`，左上角移上去才显示的关闭按钮、菜单、拖动信号、置灰；contracts U13-05，spec FR-001）
  状态（2026-12-24）：完成。卡片里是一块 `DeviceTile`（Grid），带壁纸；左上角关闭按钮移上去或聚焦才显示；菜单、拖动信号、置灰。
- [x] T027 修改 `roamkey-gtk/src/lib.rs`：注册 `pending_card` 模块，补上示例程序需要的入口（依赖 T026）
  状态（2026-12-24）：完成。只加了两行（模块与供示例程序用的导出）。
- [x] T028 修改 `roamkey-gtk/resources/main_window.ui`：待接入区、拖动影像层，删除 `approval_list` 与 `waiting_list`（spec FR-021）
  状态（2026-12-24）：完成。待接入区只有标题和卡片；拖动影像层；删除 `approval_*` 与 `waiting_list`。
- [x] T029 修改 `roamkey-gtk/src/main_window/imp.rs`：模板子部件与拖动状态（依赖 T028）
  状态（2026-12-24）：完成。
- [x] T030 修改 `roamkey-gtk/src/main_window.rs`：卡片列表、拖动协调、提示文字切换、三种请求；删除 `refresh_waiting`、`waiting_below`（不再显示“等待对方确认”的电脑，spec FR-021）（contracts U13-06；依赖 T002、T025–T029）
  状态（2026-12-24）：完成。卡片列表、拖动协调、提示三态、三种请求、引导动画；删除 `refresh_waiting`、`waiting_below`、`refresh_approvals`。`cargo test -p roamkey-gtk` 121 通过（隔离副本）。
- [x] T031 修改 `roamkey-gtk/resources/style.css`：卡片、拖动影像、置灰的样式
  状态（2026-12-24）：完成。
- [x] T032 修改 `roamkey-gtk/examples/ui_selftest.rs`：把点“允许”“忽略”的用例换成拖入、面板外松手、Esc、关闭、菜单接入、置灰恢复（依赖 T030）
  状态（2026-12-24）：完成。`pending:` 33 项、`guide:` 13 项；`ui_selftest` 共 198 通过、0 失败（隔离副本的最终代码）。
- [x] T033 修改 `roamkey-gtk/examples/ui_snapshot.rs`：`host-approval-*` 画面换成 `host-pending-*`，加“拖动中”“菜单”画面（依赖 T030）
  状态（2026-12-24）：完成。`host-pending-*` 画面及拖动中、面板外、插入、菜单、置灰、引导画面；截图收在 `specs/013-drag-in-to-allow/acceptance/`。
- [x] T034 修改 `roamkey-gtk/examples/ui_tour.rs`：教程脚本里点“允许”的一步改成拖入，脚本能编译（依赖 T030）
  状态（2026-12-24）：完成。脚本里点“允许”的一步改成拖入；能编译，实施时跑通过一次，最终代码上没有重跑；动图没有重新生成（后续工作）。

## Phase 4: 文档（工作包 D，可与 Phase 3 同时进行）

- [x] T035 [P] 修改 `docs/GUIDE.md`：入门步骤、“Allowing a new computer”一节及其他提到点 Allow 的地方改成拖进排列
  状态（2026-12-24）：完成。入门步骤、“Adding a new computer”一节、安全说明等；按用户意见改写了卡片样子、引导动画、不再显示还没同意加入的电脑三处；保留旧锚点 `allowing-a-new-computer`。
- [x] T036 [P] 修改 `README.md`：入门第 3 步、动图说明、“You decide who joins”一条
  状态（2026-12-24）：完成。动图的替换文字没有改（动图本身待重新生成，见后续工作）。
- [x] T037 [P] 修改 `docs/readme/README.zh-CN.md`：与 `README.md` 对应的三处
  状态（2026-12-24）：完成。动图的替换文字没有改（动图本身待重新生成，见后续工作）。
- [x] T038 [P] 修改 `DOC.md`：界面请求一览里补上 `AllowDeviceAt`，改掉“点允许”的说法
  状态（2026-12-24）：完成。补上 `AllowDeviceAt`，并写明主控窗口怎样画 `WaitingApproval`、不画 `WaitingConfirm`。
- [x] T039 [P] 修改 `roamkey/CHANGELOG.md`：在未发布一节记一条
  状态（2026-12-24）：完成。未发布一节加一条。
- [x] T040 修改 `specs/002-host-home-discovery/spec.md`：加一处指向 `specs/013-drag-in-to-allow` 的标注（主会话）
  状态（2026-12-24）：已在文末“修订记录”追加“2026-12-24：接入方式改为把卡片拖进排列”一节，未改写原条目；`git diff --stat` 显示该文件 +6 行。
- [x] T041 修改 `specs/003-screen-arrangement/spec.md`：加一处指向 `specs/013-drag-in-to-allow` 的标注（主会话）
  状态（2026-12-24）：已在文末“修订记录”追加“2026-12-24：新电脑怎样上画布”一节，未改写原条目；该文件 +6 行。
- [x] T042 修改 `specs/003-screen-arrangement/contracts/interfaces.md`：1.3 与界面请求处加指向 013 契约的标注（主会话）
  状态（2026-12-24）：已在 1.3 小节开头与界面请求的编号说明处各加一条指向 013 契约的补充；该文件 +3 行。
- [x] T043 修改 `specs/002-host-home-discovery/contracts/interfaces.md`：Q14、Q15 处加指向 013 契约的标注（主会话）
  状态（2026-12-24）：已在文首修订说明里加一条 2026-12-24 补充（Q14、Q15 的新入口与 Q17）；该文件 +1 行。

## Phase 5: 验证（一条验收场景一条；记录在 `specs/013-drag-in-to-allow/acceptance.md`）

### User Story 1 - 把卡片拖到面板上，就接入并放好了

- [x] T044 US1-1：下方出现卡片、没有“允许”按钮、面板上没有它的方块，测试在 `roamkey-gtk/examples/ui_selftest.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T045 US1-2：拖到主控端左边松手即接入、5 秒内已连接、鼠标从左边缘进入，测试在 `roamkey-gtk/examples/ui_selftest.rs` 与隔离实例实测
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T046 US1-3：拖动时虚线框标出落点，松手后就在那一格，测试在 `roamkey-gtk/examples/ui_selftest.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T047 US1-4：拖到两台之间即排进去、原来那台仍连着，测试在 `roamkey-ipc/src/arrangement.rs` 与 `roamkey/src/group.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T048 US1-5：松在已有方块正中落到最近空位、那台不动，测试在 `roamkey-ipc/src/arrangement.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T049 US1-6：两张卡片先后拖入互不影响，测试在 `roamkey/src/group.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T050 US1-7：拖入过的电脑重启、换地址、主控端重启后直接回原位，不再出现卡片，测试在 `roamkey/src/group.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。

### User Story 2 - 没拖进去之前，它什么都拿不到

- [x] T051 US2-1：没拖入的电脑不被连接、收不到键鼠、剪贴板、文件通告与清晰壁纸，测试在 `roamkey/src/group.rs` 与隔离实例实测
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T052 US2-2：面板外松手不算允许，测试在 `roamkey-gtk/examples/ui_selftest.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T053 US2-3：已出现虚线框时按 Esc 取消，测试在 `roamkey-gtk/examples/ui_selftest.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T054 US2-4：10 分钟不处理卡片仍在、未连接，测试在 `roamkey/src/group.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。

### User Story 3 - 不认得的电脑，关掉卡片就不再出现

- [x] T055 US3-1：点关闭后卡片消失、不连接，掉线回来也不再出现，测试在 `roamkey-gtk/examples/ui_selftest.rs` 与 `roamkey/src/group.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T056 US3-2、US3-3：点“发现”后卡片回来可照常拖入；应用重启后仍不出现，测试在 `roamkey/src/group.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。

### User Story 4 - 不方便拖动时，也能接入

- [x] T057 US4-1：卡片菜单“接入”落在自动位置并连上，测试在 `roamkey-gtk/examples/ui_selftest.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T058 US4-2：只用键盘打开菜单并接入，测试在 `roamkey-gtk/examples/ui_selftest.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。

### User Story 5 - 界面上的话跟着改

- [x] T059 US5-1（2026-12-24 改写）：标题下面没有说明文字；有卡片且没人在拖时播放引导动画，播 3 轮后停，一开始拖就消失，动画不接入也不改排列；关闭界面动画时不播放，测试在 `roamkey-gtk/src/main_window.rs` 的单元测试与 `roamkey-gtk/examples/ui_selftest.rs`，截图由 `roamkey-gtk/examples/ui_snapshot.rs` 生成
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T060 US5-2：发现结果是拖入的说法，界面各处不再出现“等待你允许”，测试在 `roamkey-i18n/src/lib.rs` 与 `roamkey-gtk/examples/ui_selftest.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T061 US5-3：被控端提示“请在主控端上把这台电脑拖进排列里”，测试在 `roamkey-i18n/src/lib.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T062 US5-4：18 种语言都有这些文字、没有缺失或回退，用 `roamkey-i18n/src/checks.rs` 的检查核对
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。

### 整体

- [x] T063 质量门：在“`git archive HEAD` 加本次补丁”的临时目录里实际运行 `cargo fmt --check`、`cargo clippy --workspace --all-targets --all-features`、`cargo test --workspace`，结果记入 `specs/013-drag-in-to-allow/acceptance.md`
  状态（2026-12-24）：完成。隔离副本里 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features`、`cargo test --workspace --no-fail-fast` 退出码均为 0；见验收记录第 3 节。
- [x] T064 隔离实例端到端：经界面请求通道发 `AllowDeviceAt`，核对设备列表、连接状态与没拖入的那台，记入 `specs/013-drag-in-to-allow/acceptance.md`
  状态（2026-12-24）：完成。9 组全部通过；见验收记录第 6 节。
- [x] T065 真实窗口里用指针拖卡片（占用本机屏幕与指针；做不到就写未测及原因），记入 `specs/013-drag-in-to-allow/acceptance.md`
  状态（2026-12-24）：完成。用户在主控端（测试版 0.19.2-rc.1）的真实窗口里亲手拖入一次：同一秒内连上，插到两台之间，测完移除后排列恢复。卡片的壁纸、没有说明文字、引导动画三项用户没有说明看到的情况，仍列为未确认；见验收记录第 11 节。
- [x] T066 Windows 目标的交叉编译检查（带界面的程序无法实测时写未测），记入 `specs/013-drag-in-to-allow/acceptance.md`
  状态（2026-12-24）：完成。三组编译检查退出码均为 0；见验收记录第 4 节。带界面的程序没有在 Windows 上运行过。
- [x] T067 写 `specs/013-drag-in-to-allow/acceptance.md`：逐条验收场景的实际操作、结果与没有测到的部分
  状态（2026-12-24）：完成。逐条写了实际操作、结果与没有测到的部分；质量门数字取自隔离副本里最终代码上的运行。
- [x] T068 交未参与实现的子代理做只读证据复核，按结论补验
  状态（2026-12-24）：完成。总评“修正后可以交付”；一处会让窗口崩溃的缺陷和两处小问题已修复并补了 4 条自测，文档问题已改，一处低优先级的建议没有改；见验收记录第 10 节。修复之后没有做第二轮独立复核。
- [x] T069 只暂存本 feature 的改动并提交到 `fix/macos-stale-modifiers-double-click`，不推送
  状态（2026-12-24）：完成。提交 `b81a60b`（72 个文件）；共用的 6 个文件只暂存了本功能的部分，暂存内容与通过质量门的隔离副本逐文件一致；没有推送。
- [x] T070 写 `docs/handoff/roamkey当前新设备接入，点击允许，在排位置.md`
  状态（2026-12-24）：完成。`docs/handoff/roamkey当前新设备接入，点击允许，在排位置.md`，随后一个提交入库。

## Phase 6: 用户看过原型后的修订（2026-12-24 追加）

用户答复「不要有等待对方确认，这个确认模型情况是关闭，也就是无需确认，另外卡片的样式，采取和面板上的一致，有壁纸就行，不要搞长方形」后追加。T004–T021、T026、T028、T030、T035、T038 的描述已按修订后的文档改写；下面是新增的任务。

同日用户又答复「待接入的电脑下的文字描述移除，然后用个动画来引导用户拖上去」：T004–T021 的键数、T059 的描述已改写；引导动画的实现归入 T024（`guest_hint`）、T025、T028、T030、T031（contracts U13-07、U13-08），不另加文件。

- [x] T071 修改 `roamkey-gtk/src/device_tile.rs`：删除不再使用的 `TileVariant::Compact`（工作包 C；依赖 T030）
  状态（2026-12-24）：完成。`TileVariant::Compact` 已从代码和样式里删除。
- [x] T072 US1-8：卡片与面板方块同样的形状、大小、壁纸底与文字，角上写“待接入”，测试在 `roamkey-gtk/examples/ui_selftest.rs`，截图由 `roamkey-gtk/examples/ui_snapshot.rs` 生成
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。
- [x] T073 US1-9：还没有同意加入的电脑在主控窗口里不显示，同意后以卡片出现，测试在 `roamkey-gtk/src/main_window.rs` 与 `roamkey-gtk/examples/ui_selftest.rs`
  状态（2026-12-24）：验证完成，实际操作、结果与没有测到的部分见 `specs/013-drag-in-to-allow/acceptance.md` 第 5 节对应行。

## 依赖与编排

- Phase 1 与 Phase 2 互不依赖，同时进行；Phase 3 依赖两者；Phase 4 的 T035–T039 与 Phase 3 同时进行。
- T004–T021 标 `[P]`（18 个各自独立的文件），实际交给同一个实施者按语言逐个完成，避免术语不一致。
- T024–T034 共用 `roamkey-gtk` 的核心文件，由同一个实施者串行完成。
- T040–T043、T063–T070、T072、T073 的验收由主会话完成；T071 归工作包 C。

## 清单自检

- 日期：2026-12-24
- plan.md“Project Structure”列出的作者文件 46 个（其中 18 个语言文件；2026-12-24 修订时增加 `roamkey-gtk/src/device_tile.rs`）；每个恰好出现在一条任务里：实现类 T001–T043 共 43 条对应 43 个文件，T071 对应 `roamkey-gtk/src/device_tile.rs`，`specs/013-drag-in-to-allow/acceptance.md` 对应 T067，交接说明对应 T070。
- spec 的验收场景 22 条（US1 九条、US2 四条、US3 三条、US4 两条、US5 四条；其中 US1-8、US1-9 是 2026-12-24 修订时新增）；每条恰好出现在一条验证任务里：T044–T062 共 19 条加 T072、T073，其中 T056 合并 US3-2 与 US3-3（同一份样本连续操作）。
- 没有通配符，没有一行多文件的实现任务；编号 T001–T073 连续。
