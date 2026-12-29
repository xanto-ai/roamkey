# 验收记录：息屏、锁屏与重启后恢复跨屏

## 四条路径与回归测试

- 退出重进：`a_new_edge_reports_unlocked_even_without_a_transition`、`a_new_connection_of_a_host_starts_unlocked`。
- 成员机重启后解锁（显示器休眠）：`an_entry_wakes_a_sleeping_display`、`a_computer_that_wakes_up_in_time_is_entered`。
- 主控重启后重连：`a_new_connection_of_a_host_starts_unlocked`，覆盖相同地址与新地址。
- 鼠标跨边界：`a_computer_that_does_not_answer_gives_the_mouse_back`（新旧两种协议）、`every_computer_that_heard_of_the_lock_hears_of_the_unlock`、`a_host_that_reports_its_unlock_may_enter_again`。

临时去掉对应处理后，`an_entry_wakes_a_sleeping_display`、`a_computer_that_does_not_answer_gives_the_mouse_back`、`every_computer_that_heard_of_the_lock_hears_of_the_unlock`、`a_new_connection_of_a_host_starts_unlocked` 均失败，恢复后通过。

## 自动化验收

- `cargo test --workspace` 的全部单元测试程序：1861 通过，0 失败，1 个原有忽略项。其中 `roamkey-input-capture` 185，`roamkey` 库 1128。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo fmt --all -- --check`、`git diff --check`：通过。

## 未完成的实机验收

测试用模拟系统代替真实显示器。以下步骤需在真机确认：

1. Mac mini 息屏或锁屏后，从 Mac Studio 移动鼠标过去，数秒内屏幕点亮并出现鼠标。
2. 退出 Mac mini 上的 RoamKey 后移动鼠标过去，Mac Studio 的键鼠最多 5 秒恢复，且可以移开。
3. 重启 Mac mini 并登录、重启 Mac Studio 的 RoamKey，两种情况下都能正常跨屏。
