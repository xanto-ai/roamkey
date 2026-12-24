# Quickstart / 验证指南

编译与测试使用独立目录：`export CARGO_TARGET_DIR=target/rk007`。

1. 状态机与模拟链路：`cargo test -p roamkey reliable_input --release`
   - 丢包 0%、1%、10%、30%、50%，叠加乱序与重复，各 10 万次按键，两端逐项一致。
2. 全部测试与静态检查：`cargo test --workspace`；`cargo fmt --all --check`；`cargo clippy --workspace --all-targets --all-features`。
3. Windows 目标检查：`cargo check --target x86_64-pc-windows-msvc`，涉及 `input-capture`、`input-emulation`、`roamkey`。
4. 两台真实电脑的隔离联测：独立配置目录、非 4252 端口、dummy 键鼠后端，关闭剪贴板。
   - 中间经过一个按比例丢包、乱序、重复、可整体卡住的 UDP 中继。
   - 用 `ROAMKEY_DUMMY_SCRIPT` 打 1 万次按键，对比目标端 `ROAMKEY_DUMMY_LOG` 的执行序列。
   - 依次做：丢包、卡住 1 秒、断开 3 秒、断开 8 秒、对端退出、经过离开与重新进入。
   - 核对两端日志的汇总行能对上，且日志里没有键名。
5. 对端换成 0.19.1：输入仍可用，日志不出现新报文。
