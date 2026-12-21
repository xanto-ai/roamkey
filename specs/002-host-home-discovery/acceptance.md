# 验收记录：极简首屏与主控端自动发现

- 需求：`specs/002-host-home-discovery/spec.md`
- 验证步骤的来源：`specs/002-host-home-discovery/quickstart.md`
- 记录规则：每条写明约定、实际做了什么、用的样本、看到的结果。没有做的写"未测"和原因。单元测试通过不等于验收场景通过，两者分开记。
- 不写入本文的内容：验证用电脑的真实名称、地址、账号、指纹，以及运行中看到的用户文件名。示例一律用角色名和 `192.0.2.x`、`sample-*`。

## 1. 开发前基线（T001）

- 所在提交：`9e161d2`（001 提交之后、本 feature 任何代码改动之前）。
- 取法：下面的结果是 2026-12-21 08:15 对 001 最终代码运行得到的；`9e161d2` 的代码与当时一致（之后只改了文档和截图）。没有为本 feature 重新运行一遍。

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check` | 退出码 0，无差异 |
| `cargo clippy --workspace --all-targets --all-features --message-format=short` | 退出码 0；代码告警 0 条；另有 15 行非代码 `warning`（5 行是 Cargo 清单里 `default-features` 的提示，10 行是构建脚本调用 `ar` 时打印的用法说明） |
| `cargo build --workspace` | 退出码 0 |
| `cargo test --workspace` | 退出码 0；通过 315 项、失败 0 项、忽略 1 项（165、22、52、20、10、22、24） |
| `cargo check --target x86_64-pc-windows-msvc -p roamkey-input-event -p roamkey-proto -p roamkey-ipc -p roamkey-input-capture -p roamkey-input-emulation` | 退出码 0 |
| `cargo check -p roamkey --no-default-features --target x86_64-pc-windows-gnu` | 退出码 0；代码告警 1 条：`roamkey/src/main.rs:183:4` 的 `start_service` 未使用（001 之前就有） |
| 带界面的 Windows 检查：`cargo check -p roamkey --target x86_64-pc-windows-gnu`，加一组跳过系统库探测的环境变量（做法见 `specs/001-default-on-sharing/acceptance.md` 第 3 节） | 退出码 0；代码告警 0 条 |

- Windows 的检查只说明代码能通过编译；所有 Windows 行为都没有在真机上运行过。
