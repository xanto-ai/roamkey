# 验收记录：像摆显示器一样排列电脑

- 需求：`specs/003-screen-arrangement/spec.md`
- 验证步骤的来源：`specs/003-screen-arrangement/quickstart.md`
- 记录规则：每条写明约定、实际做了什么、用的样本、看到的结果。没有做的写"未测"和原因。单元测试通过不等于验收场景通过，两者分开记。
- 不写入本文的内容：验证用电脑的真实名称、地址、账号、指纹，以及运行中看到的用户文件名。示例一律用角色名和 `192.0.2.x`、`sample-*`。

## 1. 开发前基线（T001）

- 所在提交：`840d646`（002 提交之后、本 feature 任何代码改动之前）。
- 取法：下面的结果是 2026-12-21 对 002 最终代码运行得到的，`840d646` 的代码与当时一致（之后只改了文档）。没有为本 feature 重新运行一遍。

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check` | 退出码 0，无差异 |
| `cargo clippy --workspace --all-targets --all-features --message-format=short` | 退出码 0；代码告警 0 条；另有 15 行非代码 `warning`（Cargo 清单里 `default-features` 的提示与构建脚本调用 `ar` 时打印的用法，开发前就有） |
| `cargo build --workspace` | 退出码 0 |
| `cargo test --workspace` | 退出码 0；通过 526 项、失败 0 项、忽略 1 项（314、56、61、25、10、36、24） |
| `cargo check --target x86_64-pc-windows-msvc -p roamkey-input-event -p roamkey-proto -p roamkey-ipc -p roamkey-input-capture -p roamkey-input-emulation` | 退出码 0；代码告警 0 条 |
| `cargo check -p roamkey --no-default-features --target x86_64-pc-windows-gnu` | 退出码 0；代码告警 1 条：`roamkey/src/main.rs:183:4` 的 `start_service` 未使用（001 之前就有） |
| 带界面的 Windows 检查：`cargo check -p roamkey --target x86_64-pc-windows-gnu`，加一组跳过系统库探测的环境变量（做法见 `specs/001-default-on-sharing/acceptance.md` 第 3 节） | 退出码 0；代码告警 0 条 |

- 002 留下的实测手段可以直接沿用：本机多实例验证、Windows 电脑上的无界面联测、另一台 Mac 上的无界面联测（做法与注意事项见 `specs/002-host-home-discovery/acceptance.md` 第 3、7、8 节）。
- 仍然没有的：真实鼠标指针的穿越（需要系统授权，用户尚未决定做法）、Windows 上带界面的程序。本 feature 里依赖它们的验收场景会照此标注。

## 2. 各轮合并后的质量门

每一轮的工作包交回、合并进工作区之后，由主 Agent 自己运行同一组命令（与第 1 节相同的七条），不采信执行者自报的结果。结果按轮次记在下面。
