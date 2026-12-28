# Tasks: 按一次键不会失控连发

**Input**: `specs/012-no-runaway-key-repeat/spec.md`、`plan.md`

## 状态记录

- 生成日期：2026-12-24
- 自检（2026-12-24 三轮复核后修订）：作者文件 7 个（`Cargo.toml`、`key_repeat.rs`、`key_lease.rs`、`lib.rs`、`macos.rs`、`windows.rs`、`examples/key_lease_probe.rs`），各至少对应一条实现任务（T001–T006、T017）；验收场景 17 条（US1 3 条、US2 6 条、US3 4 条、US4 2 条、US5 1 条、SC-004 1 条），由验证任务 T007–T016 覆盖，其中 US2-4、US3-2、US3-4 修订后的行为另由 T022、T025 验证，US2-3（修订）、US2-6 由 T027 验证；独立复核提出的修正为 T018–T020、T023、T024，两端联调提出的修正为 T026；真机探测为 T021；编号连续，无通配符。
- 未单列的生成文件：无。

## Phase 1: 实现

- [x] T001 在 `input-emulation/Cargo.toml` 增加 dev-dependencies（tokio 的 `test-util`、`macros`、`rt`）
  状态（2026-12-24）：已加入 `[dev-dependencies] tokio`（macros、rt、test-util）；`Cargo.lock` 无变化。
- [x] T002 新建 `input-emulation/src/key_repeat.rs`：`RepeatGate`、`run_repeat`（依赖 T001）
  状态（2026-12-24）：`RepeatGate`、`run_repeat` 已落盘；`cargo test -p roamkey-input-emulation` 首版 65 通过 0 失败，最终 111 通过 0 失败，见 `specs/012-no-runaway-key-repeat/acceptance.md`。
- [x] T003 新建 `input-emulation/src/key_lease.rs`：租约状态、常量与到期判定（依赖 T001）
  状态（2026-12-24）：租约状态与三个常量已落盘，含 7 个纯逻辑测试；`cargo test -p roamkey-input-emulation` 首版 65 通过 0 失败，最终 111 通过 0 失败，见 `specs/012-no-runaway-key-repeat/acceptance.md`。
- [x] T004 修改 `input-emulation/src/lib.rs`：`RepeatMode`、`set_repeat_deadline`（T018 起改名为 `set_repeat_confirmed`）、`set_key_lease`、`restore_modifiers`、`renew_key_lease`、`expire_key_leases`，`consume` 与 `release_keys` 接入租约，日志只写数量（依赖 T002、T003）
  状态（2026-12-24）：四个公开方法、两个 trait 方法、`consume`/`release_keys` 接入与日志只写数量均已落盘；`cargo test -p roamkey-input-emulation` 首版 65 通过 0 失败，最终 111 通过 0 失败，见 `specs/012-no-runaway-key-repeat/acceptance.md`。
- [x] T005 修改 `input-emulation/src/macos.rs`：连发改用 `run_repeat` 与闸门，回退间隔改为 83 毫秒（依赖 T002、T004）
  状态（2026-12-24）：连发改用 `run_repeat` 与闸门，回退间隔 83 毫秒；`cargo test -p roamkey-input-emulation` 首版 65 通过 0 失败，最终 111 通过 0 失败，见 `specs/012-no-runaway-key-repeat/acceptance.md`。
- [x] T006 修改 `input-emulation/src/windows.rs`：连发改用 `run_repeat` 与闸门（依赖 T002、T004）
  状态（2026-12-24）：连发改用 `run_repeat` 与闸门；Windows 两个目标 clippy 无警告（本机无法运行 Windows 代码）。

## Phase 2: 验证

- [x] T007 US1-1、US2-2：不续租时 1 秒内只注入一次按下、续租中断超过 250 毫秒后连发暂停，测试在 `input-emulation/src/key_repeat.rs`
  状态（2026-12-24）：`key_repeat::tests::unrenewed_lease_allows_no_repeat_at_all`、`repeat_pauses_once_renewal_stops_for_more_than_the_pause`、`key_lease_tests::leased_press_injects_once_and_limits_repeat_to_the_pause` 通过。
- [x] T008 US2-1、US2-3：持续续租时延迟与间隔不变、暂停未满 1 秒恢复后不重新按下，测试在 `input-emulation/src/key_repeat.rs`
  状态（2026-12-24）：`renewed_lease_repeats_at_the_configured_rate`（2 秒 19 次）、`repeat_resumes_when_renewal_comes_back`、`renewal_within_a_second_extends_repeat_without_pressing_again` 通过。
- [x] T009 US1-2、US1-3：满 1 秒松开、迟到的“松开”不重复注入、再按同一键正常，测试在 `input-emulation/src/lib.rs`
  状态（2026-12-24）：`unrenewed_key_is_released_after_one_second_and_late_release_is_swallowed`、`pressing_again_after_expiry_and_late_release_injects_normally` 通过。
- [x] T010 US2-4、US2-5：满 1 秒后续租重新按下、不在续租里的键不续也不产生按下，测试在 `input-emulation/src/lib.rs`
  状态（2026-12-24）：`renewal_after_expiry_presses_the_key_again_and_resumes_repeat`、`renewal_skips_keys_it_does_not_list` 通过。
- [x] T011 US3-1、US3-2、US3-3：修饰键过期松开、恢复、无事可做，测试在 `input-emulation/src/lib.rs`
  状态（2026-12-24）：`expired_modifier_is_released_but_stays_logically_held`、`restore_modifiers_presses_them_again_and_replays_the_last_state`、`restore_modifiers_does_nothing_when_none_was_released` 通过。
- [x] T012 US4-1、US4-2：租约关闭时连发不受限、过期检查不松开任何键，测试在 `input-emulation/src/lib.rs` 与 `input-emulation/src/key_repeat.rs`
  状态（2026-12-24）：`ungated_repeat_runs_forever_with_exact_delay_and_interval`、`without_lease_repeat_is_unrestricted_and_nothing_expires` 通过。
- [x] T013 US5-1：macOS 回退参数为 500 毫秒与 83 毫秒，测试在 `input-emulation/src/macos.rs`
  状态（2026-12-24）：`macos::tests::missing_repeat_prefs_fall_back_to_the_macos_defaults` 通过。
- [x] T014 Edge Cases：系统连发后端的 250 毫秒松开与 600 毫秒规则、大写锁定不重新按下、关闭租约的清理，测试在 `input-emulation/src/lib.rs`
  状态（2026-12-24）：`system_backend_releases_non_modifiers_at_the_pause_and_modifiers_at_one_second`、`system_backend_presses_again_only_after_six_hundred_ms_from_the_press`、`caps_lock_is_released_on_expiry_but_never_pressed_again`、`turning_the_lease_off_lifts_the_limit_and_forgets_released_keys`、`renewal_never_presses_a_key_that_is_not_held`、`release_keys_skips_keys_the_lease_already_released` 通过。
- [x] T015 `cargo test -p roamkey-input-emulation`、`cargo fmt --check`、`cargo clippy --workspace --all-targets --all-features`、Windows 目标编译与 clippy，结果记入 `specs/012-no-runaway-key-repeat/acceptance.md`
  状态（2026-12-24）：测试 111 通过 0 失败（带与不带 `--features test-util` 相同）；`cargo fmt -p roamkey-input-emulation -- --check` exit 0（没有对整个 workspace 运行格式化，原因见验收记录）；`cargo clippy --workspace --all-targets --all-features` Finished、无代码告警；两个 Windows 目标的 crate clippy（`-D warnings`）无告警。Linux 目标本机未安装，未编译。详见验收记录“检查结果”。
- [x] T016 SC-004：007 接线后在真实设备上丢掉“松开”包、断开连接、移到另一台电脑三种情况下核对删除键，结果记入 `specs/012-no-runaway-key-repeat/acceptance.md`（依赖 `specs/007-reliable-key-input` 接线）
  状态（2026-12-24）：007 接线提交为 `514a9e6` 后，在 right 上用两份隔离实例加可丢包的中继实测。模拟注入 8 个场景通过；真实注入（真实删除键打进临时文本窗口）8 个场景通过：“松开”丢失且链路全断时只删 1 个字并在 1000 毫秒自动松开，卡顿积压不多删，断连、主控端退出、切换屏幕后连发立即停止且删除键不残留按下。没有在两台电脑之间做真实注入，Windows 与 Linux 没有真机结果。详见 `specs/012-no-runaway-key-repeat/acceptance.md` 第 6 节。

## Phase 3: 复核后的修正（来源：2026-12-24 三轮独立只读复核）

- [x] T017 新建 `input-emulation/examples/key_lease_probe.rs`：手动真机探测程序（来源 T015 的真机证据缺口）
  状态（2026-12-24）：已落盘，`cargo build -p roamkey-input-emulation --example key_lease_probe` Finished；经未参与实现的复核者只读复核后才运行，运行结果见 T021。探测发现它在发出最后一次松开后立即退出会让系统收不到该事件，已加退出前等待 300 毫秒并经复核。
- [x] T018 修改 `input-emulation/src/key_repeat.rs`、`input-emulation/src/lib.rs`、`input-emulation/src/macos.rs`、`input-emulation/src/windows.rs`：闸门改存确认时刻、窗口随首次连发延迟收窄、闸门按对端归属（来源 T002、T005、T006）
  状态（2026-12-24）：`key_repeat::tests::repeat_window_follows_short_delays_down_to_the_floor`、`short_first_delay_without_renewal_allows_no_repeat`、`short_first_delay_with_renewal_repeats_without_gaps`、`delay_below_the_window_floor_allows_a_bounded_burst_without_renewal` 通过。
- [x] T019 修改 `input-emulation/src/key_lease.rs`、`input-emulation/src/lib.rs`：恢复时只重新按下最近按下的非修饰键（来源 T003、T004；US2-4）
  状态（2026-12-24）：`key_lease::tests::only_the_most_recent_non_modifier_press_is_pressed_again`、`key_lease_tests::after_an_outage_only_the_last_pressed_key_is_pressed_again`、`a_key_whose_repeat_a_later_tap_ended_is_not_pressed_again`、`a_refused_press_never_becomes_the_key_pressed_again` 通过。
- [x] T020 修改 `input-emulation/src/lib.rs`：修饰键用到时才恢复，恢复后设置闸门（来源 T004；US3-2、US3-4）
  状态（2026-12-24）：`a_key_press_restores_an_expired_shift_first_and_only_once`、`a_mouse_press_restores_an_expired_shift_first`、`scrolling_restores_an_expired_shift_first`、`motion_releases_and_modifier_events_do_not_restore`、`handles_without_lease_never_restore_modifiers` 通过。
- [x] T022 US2-4（修订）、US3-2（修订）、US3-4：只重新按下最近按下的键、修饰键用到时才恢复、修饰键自己的松开不产生注入，测试在 `input-emulation/src/lib.rs`（依赖 T019、T020）
  状态（2026-12-24）：T019、T020 所列测试，以及 `release_of_an_expired_shift_injects_nothing`、`zero_modifiers_follow_only_once_every_modifier_is_released` 通过。
- [x] T023 修改 `input-emulation/src/key_lease.rs`、`input-emulation/src/lib.rs`：续租重新按下字符键之前先恢复 `held` 里列出的修饰键；修饰键状态重放被拒后留待下次（来源：第二轮复核 N1、N4；US2-4、US3-2）
  状态（2026-12-24）：`renewal_restores_listed_modifiers_before_pressing_a_key_again`、`renewal_does_not_restore_a_modifier_it_does_not_list`、`renewal_pressing_nothing_again_restores_no_modifier`、`refused_modifier_restore_on_renewal_presses_nothing_and_retries`、`a_refused_modifier_state_replay_is_retried_by_the_next_restore`、`key_lease::tests::a_pending_replay_counts_as_needing_a_restore` 通过。
- [x] T024 修改 `input-emulation/src/key_lease.rs`、`input-emulation/src/lib.rs`：修饰键状态快照在之后收到修饰键按键事件时作废，不重放过时的快照（来源：第三轮复核 N6；US3-2）
  状态（2026-12-24）：`a_zero_snapshot_older_than_the_shift_press_is_not_replayed`、`a_crossing_ctrl_snapshot_is_not_replayed_after_later_modifier_keys`、`a_processed_modifier_release_invalidates_the_snapshot`、`an_invalidated_snapshot_leaves_no_pending_replay`、`a_refused_modifier_key_keeps_the_snapshot`、`a_dropped_release_of_a_crossing_ctrl_invalidates_the_snapshot`、`a_dropped_repeated_modifier_press_keeps_the_snapshot`、`a_late_release_of_an_expired_modifier_invalidates_the_snapshot`、`a_refused_modifier_release_keeps_the_snapshot`、`key_lease::tests::invalidating_the_modifier_state_drops_a_pending_replay` 通过。
- [x] T025 T023、T024 修正后的整体回归：`cargo test -p roamkey-input-emulation` 与各目标 clippy（依赖 T023、T024）
  状态（2026-12-24）：同 T015 的最终结果（111 通过 0 失败，clippy 无告警）。
- [x] T026 修改 `input-emulation/src/key_lease.rs`、`input-emulation/src/lib.rs`：续租中断过的键先过观察期（两次续租、间隔至少 150 毫秒）才恢复连发或重新按下（来源：`specs/007-reliable-key-input` 的开发会话在两端联调时发现“积压成批到达会多字”；FR-011）
  状态（2026-12-24）：`LEASE_RECONFIRM_AFTER`、`Renewal::Observing` 已落盘；`key_lease::tests::timely_renewals_never_observe`、`a_lapsed_active_key_is_observed_before_it_extends_again`、`a_gap_during_the_observation_starts_it_over`、`a_lease_release_at_the_pause_mark_is_observed_too` 通过。
- [x] T027 US2-3（修订）、US2-6：积压成批到达不多字、真长按卡顿后约 200 毫秒恢复、观察期中断与放弃，测试在 `input-emulation/src/lib.rs`（依赖 T026）
  状态（2026-12-24）：`a_stall_backlog_does_not_type_an_extra_key`（两种后端）、`a_short_stall_backlog_neither_presses_nor_reopens_the_gate`、`a_released_key_comes_back_on_the_third_frame_after_a_stall`、`an_active_key_reopens_its_gate_on_the_third_frame_after_a_stall`、`a_gap_during_the_observation_starts_it_over`、`an_abandoned_observation_releases_a_second_after_the_last_renewal` 通过；整体回归同 T015。
- [x] T021 SC-001 真机探测：在本机用真实 macOS 后端注入 F20，核对三个阶段系统实际收到的按下与松开，结果记入 `specs/012-no-runaway-key-repeat/acceptance.md`（依赖 T017–T020、T023、T024、T026）
  状态（2026-12-24）：三个阶段均与预期一致：不续租时按下 1 次、977 毫秒自动松开；长按卡顿恢复时按下 28 次、2939 毫秒松开、3653 毫秒重新按下；旧逻辑对照一直连发到断开（19 次）。详见 `specs/012-no-runaway-key-repeat/acceptance.md` 第 4 节。

## Phase 4: 退出时最后一次“松开”可能丢失（来源：`spec.md` 缺陷记录（二），2026-12-25）

- [ ] T028 核实缺陷：给 `input-emulation/examples/key_lease_probe.rs` 增加“按着 F20 时结束执行层并立即退出”的阶段和可调的退出前等待，在本机用真实 macOS 后端测出不同等待时长下 F20 残留按下的次数；每次之后查询并在残留时补发松开。结果记入 `specs/012-no-runaway-key-repeat/acceptance.md` 第 8 节
- [x] T029 修改 `input-emulation/src/macos.rs`：记录最近一次注入事件的时刻，`terminate()` 返回前补足规定的等待时长，近期没有注入时不等待（FR-012；依赖 T028 确定时长）
  状态（2026-12-25）：`POST_SETTLE`（300 毫秒）与 `LastPost` 已落盘；文件里唯一的 `event.post` 在 `post()` 内，鼠标、按键、连发任务、修饰键、大写锁定各发送点都经过它；`terminate()` 在 `reset()` 之后补足等待，`destroy()` 不等待。经未参与实现的复核者只读核对，未发现必须改的问题。
- [x] T030 FR-012 的自动化测试：刚注入过则等待、等待只补足差额、没有近期注入则不等待，测试在 `input-emulation/src/macos.rs`（依赖 T029）
  状态（2026-12-25）：`macos::tests` 新增 `settle_waits_the_full_time_right_after_a_post`、`settle_only_waits_out_the_rest`、`settle_returns_at_once_without_a_recent_post`、`clones_share_the_last_post`，测的是 `terminate()` 调用的同一个 `LastPost::settle`；未覆盖“每个发送点都记录”和“在 `reset()` 之后调用”，这两点靠读代码核对。
- [ ] T031 SC-005 真机复验：用 T028 的探测阶段（探测程序自身不加等待）连续 20 次，核对 F20 没有残留，结果记入 `specs/012-no-runaway-key-repeat/acceptance.md` 第 8 节（依赖 T029）
- [ ] T032 回归：`cargo test -p roamkey-input-emulation`、`cargo fmt -p roamkey-input-emulation -- --check`、`cargo clippy --workspace --all-targets --all-features`（依赖 T029、T030）
- [x] T033 “本机新启动的程序收到连接握手却不应答”（`acceptance.md` 6.5，不属于本 feature）的调查：试过的条件、排除的原因、结论与仍未知之处记入 `specs/012-no-runaway-key-repeat/acceptance.md` 第 9 节；属于程序缺陷时另记缺陷并修复
  状态（2026-12-25）：已查明是 right 的系统防火墙扣住发给未批准程序的数据、等人点“允许”，不是程序缺陷；用无关的小程序复现。结论、已排除项与仍未查明之处见 `specs/012-no-runaway-key-repeat/acceptance.md` 第 9 节。没有改产品代码。
