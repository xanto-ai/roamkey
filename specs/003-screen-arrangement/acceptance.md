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

### 第 1 轮之后（2026-12-21）

范围：协议（多跳的 3 个定长事件、编组的 2 个变长帧、两个能力位）、排列规则、壁纸色块与配色、采集抽象层与 macOS 的"只报告"边界。这一轮只加新的类型和纯函数，还没有任何调用方，程序的行为与 002 相同。

跑质量门时，工作区里同时有 002 的补充修复（T072，已另行提交为 `375e4ea`）；它只动 `roamkey` 包的五个文件，与本轮改的文件不重叠。

| 命令 | 结果 | 与基线相比 |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 退出码 0，无差异 | 相同 |
| `cargo clippy --workspace --all-targets --all-features --message-format=short` | 退出码 0；代码告警 0 条 | 相同 |
| `cargo build --workspace` | 退出码 0 | 相同 |
| `cargo test --workspace` | 退出码 0；通过 639 项、失败 0 项、忽略 1 项（`roamkey` 326、`roamkey-gtk` 56、`input-capture` 73、`input-emulation` 25、`input-event` 10、`roamkey-ipc` 93、`roamkey-proto` 56） | 多 113 项，其中 101 项属于本轮，12 项属于 002 的 T072 |
| Windows msvc 五包检查 | 退出码 0；代码告警 0 条 | 相同 |
| Windows gnu 无界面检查 | 退出码 0；代码告警 1 条（`roamkey/src/main.rs:183:4`，既有） | 相同 |
| Windows gnu 带界面检查 | 退出码 0；代码告警 0 条 | 相同 |

- 本轮新增的 101 项测试：协议 32 项（`roamkey-proto`）、排列规则 36 项与壁纸色块 21 项（`roamkey-ipc`）、采集抽象层 9 项与 macOS 后端 3 项（`input-capture`）。
- 排列规则的测试里有随机操作：固定种子 1 万次，另三个种子各 3000 次，61 台电脑逐台移除 20 轮；每一步之后都检查"不重叠、连成一片、主控端在原点"。补位找不到平移量的兜底分支在这些测试里一次也没有走到。
- 这些都是单元测试，只说明规则本身按约定工作，不代表任何验收场景已经通过。
- 只有编译保证、没有测试的：macOS 事件回调里"只报告"的那条分支（不开始抓取、队列满时丢弃、把事件留给系统）。没有用合成事件去驱动它，因为一旦走错到普通抓取的路径，会真的移动并隐藏正在使用的光标。系统是否真的把光标留在屏幕边内，留到真机实测。
- 实现与接口约定的出入已回写到 `contracts/interfaces.md`（1.3、5.7、9.1 各节末尾的"实现后回写"）与 `data-model.md` 第 4 节：旧配置迁移函数多一个主控端参数并分两遍处理；接缝只报右和下；采集层缺省方法的写法；`set_report_only` 是异步函数；本轮只有 macOS 实现了"只报告"，dummy 与 Windows 在后面的轮次实现。

### 第 2a 轮的第一部分之后（2026-12-21）

范围：路由表与换目标的判定（`roamkey/src/route.rs`）、被控端出口边界的规划（`roamkey/src/exit_edges.rs`）、测试用的虚拟桌面（`input-event/src/dummy_desktop.rs` 与两个 dummy 后端、`scripts/dev-instance.sh`）。前两个是纯函数，还没有调用方；虚拟桌面只在设置了 `ROAMKEY_DUMMY_SCREEN` 时启用。第 2a 轮其余四个工作包（主控端换目标的接线、被控端出口的接线、变长帧分派、组状态）排在 002 的"允许 / 忽略"修订之后做，因为它们与那次修订改同一批文件。

| 命令 | 结果 | 与上一轮相比 |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 退出码 0 | 相同 |
| `cargo clippy --workspace --all-targets --all-features --message-format=short` | 退出码 0；代码告警 0 条 | 相同 |
| `cargo build --workspace` | 退出码 0 | 相同 |
| `cargo test --workspace` | 退出码 0；通过 686 项、失败 0 项、忽略 1 项（`roamkey` 349、`roamkey-gtk` 56、`input-capture` 80、`input-emulation` 29、`input-event` 23、`roamkey-ipc` 93、`roamkey-proto` 56） | 多 47 项 |
| Windows 三项检查 | 退出码都是 0；代码告警只有既有的 `roamkey/src/main.rs:183:4` 一条 | 相同 |

- 新增的 47 项测试：路由 17 项、出口边界 6 项、虚拟桌面 13 项、dummy 回放端 4 项、dummy 采集端 7 项。
- 质量门之后有一处小修：dummy 采集端原先不管有没有开虚拟桌面都声称"支持只报告"，改为开了虚拟桌面才算支持（没开时它发不出碰边报告）。小修之后只重跑了相关部分：格式检查退出码 0；`input-capture` 81 项通过（多 1 项）、`input-emulation` 29 项、`input-event` 23 项、`roamkey` 349 项，都没有失败；clippy 代码告警 0 条。Windows 三项检查没有在小修之后重跑（小修只动 dummy 后端的一个函数和测试）。
- **对 002 的回归**：dummy 后端是 002 本机验证的基础，所以用这一轮的程序重跑了 002 的两套本机验证——十步流程 86 项通过、0 项失败，边界情形 27 项通过、0 项失败，没有残留进程（这次重跑在小修之前；小修不影响没开虚拟桌面时的行为，002 的验证不开虚拟桌面）。
- 实现与接口约定的出入已回写到 `contracts/interfaces.md` 第 8 节与 9.4 节末尾。其中一条改了约定：`ROAMKEY_DUMMY_SCREEN` 不设置时整个虚拟桌面功能关闭，而不是起草时写的"默认 1920x1080"。
