# Implementation Plan: 按一次键不会失控连发

**Feature**: `specs/012-no-runaway-key-repeat` | **Date**: 2026-12-24 | **Spec**: [spec.md](./spec.md)

**分支**: `fix/macos-stale-modifiers-double-click`，基线 `52aa477`，直接在仓库目录开发。

## Summary

被控端收到“按下”后自己连发，直到收到“松开”；“松开”只发一次且会丢。本 feature 在键鼠执行层（`input-emulation` crate）加入**按键租约**：连发只在“最近确认过对方仍按着”时进行，长时间没有确认就把键松开。“仍按着”的信号由 `specs/007-reliable-key-input` 的输入帧提供，本 feature 只提供接口并保证关闭租约时行为不变。

## Technical Context

- **语言与运行时**: Rust（workspace 工具链），Tokio，`async_trait`
- **改动范围**: 仅 `input-emulation` crate。`roamkey-proto`、`roamkey/src/*`、`input-capture` 由 007 的开发会话负责，本 feature 不改。
- **测试**: crate 内单元测试；时间用 `tokio::time`（`start_paused`）推进，不依赖真实键鼠权限
- **平台**: macOS、Windows 用自己合成的连发；Linux 各后端由系统连发
- **约束**: 租约默认关闭，关闭时与 0.19.1 行为一致；日志不写键名

## 现状（行号以 `52aa477` 为准）

- `input-emulation/src/lib.rs:296` `InputEmulation::consume`：用 `pressed_keys` 去重后把按键交给后端。
- `input-emulation/src/lib.rs:392` `release_keys`：离开或断开时松开全部按键，日志含键名。
- `input-emulation/src/macos.rs:396` `spawn_repeat_task`：先注入一次按下，再按系统参数无条件循环注入。
- `input-emulation/src/macos.rs:31` 回退参数 500 毫秒 / 32 毫秒。
- `input-emulation/src/windows.rs:214` `spawn_repeat_task`：同样的无条件循环。

## 设计

### 1. 连发闸门（macOS 与 Windows 共用）

新文件 `input-emulation/src/key_repeat.rs`：

- `RepeatGate`：可克隆的共享句柄，内部存“最近一次确认仍按着的时刻”。`None` 表示不受限（租约关闭，旧行为）；`Some(t)` 表示只在 `now < t + 窗口` 时允许。窗口由 `run_repeat` 按首次连发延迟计算：`min(250ms, max(delay, 150ms))`，这样延迟被调短时，按下时刻的那次确认不会放行第一次连发。
- `async fn run_repeat(delay, interval, gate, emit)`：先等 `delay`，之后每 `interval` 一轮；每一轮（含第一轮）先问闸门，允许才调用 `emit`，不允许就跳过这一轮继续等。因此“暂停”不需要取消任务，续租后下一轮自动恢复。
- 时间一律用 `tokio::time::Instant`，测试可以暂停并推进时钟。

`macos.rs` 与 `windows.rs` 的连发任务改为调用 `run_repeat`，各自只提供“注入一次按下”的闭包。两个后端各持有一个 `RepeatGate`；同一时刻只有最后按下的那个键在连发（现有约定不变），新键按下时闸门重置为不受限，由上层随后设置。

### 2. 后端接口（`trait Emulation`，均有默认实现）

- `fn repeat_mode(&self) -> RepeatMode`：`Synthesized`（macOS、Windows，自己连发，可暂停）或 `System`（默认；Linux 各后端与 dummy，由系统连发，不可暂停）。
- `fn set_repeat_confirmed(&mut self, handle, key, confirmed_at: Option<Instant>)`：默认空实现；`Synthesized` 后端只在 `handle` 与 `key` 都与当前连发任务一致时更新闸门。

### 3. 租约引擎（`InputEmulation`，与后端无关）

新文件 `input-emulation/src/key_lease.rs` 放纯状态与判定，`lib.rs` 负责调用后端。

每个对端（handle）一份状态：是否启用、每个按着的键的 `pressed_at`、`renewed_at`、阶段（`Active` 有效 / `Released` 已被执行层松开但逻辑上仍按着）、最近按下的非修饰键、最近一次修饰键状态快照（之后又收到修饰键按键事件即作废）、“修饰键状态待重放”标记。

常量：`LEASE_PAUSE_AFTER = 250ms`，`LEASE_RELEASE_AFTER = 1s`，`SYSTEM_REPEAT_REPRESS_AFTER = 600ms`，`LEASE_RECONFIRM_AFTER = 150ms`。

观察期：一个键距上次确认超过 250 毫秒、或已被执行层松开之后，下一次续租只记下“开始观察”的时刻，不更新闸门、不重新按下；之后的续租若距上次续租又超过 250 毫秒则重新开始观察，否则在距观察开始满 150 毫秒时才按下表的规则恢复。这样，网络卡住后成批到达的过时续租（紧跟着真实的“松开”）不会造成多余的按下。

公开方法（签名与 `specs/007-reliable-key-input/contracts/interfaces.md` L7-05 一致）：

| 方法 | 行为 |
|---|---|
| `set_key_lease(&mut self, handle, enabled: bool)` | 默认关闭。关闭时清除该对端的租约记录、把后端闸门设回不受限，并把已被执行层松开的键从 `pressed_keys` 移除 |
| `async restore_modifiers(&mut self, handle) -> Result<(), EmulationError>` | 把因过期松开、逻辑上仍按着的修饰键重新按下（大写锁定除外），再重放最近一次修饰键状态；没有这样的键时什么都不做。重放有两个条件：快照没有被之后的修饰键按键事件作废，且已没有修饰键仍处于松开状态；不满足时推迟到下一次恢复，重放被拒也留待下次。调用方不必每批输入都调用：`consume` 会在需要时自动做同样的恢复 |
| `async renew_key_lease(&mut self, handle, held: &[u32]) -> Result<(), EmulationError>` | 只处理 `held` 中且记为按着的键：刷新 `renewed_at` 并把闸门的确认时刻更新为现在（失效过的键须先过观察期，见上）；已被松开的非修饰键里，只有“最近按下的那个”在此重新按下（`System` 后端需满足 600 毫秒规则，大写锁定除外）；重新按下之前先恢复 `held` 里列出的已松开修饰键并重放修饰键状态，恢复失败则本轮不重新按下。不在记录里的键一律忽略 |
| `async expire_key_leases(&mut self) -> Result<Option<std::time::Instant>, EmulationError>` | 处理到期的键并返回下一次该调用的时刻；没有启用租约且按着的键时返回 `None` |

`consume` 的变化（仅租约开启时）：

- 非修饰键按下、鼠标按下、滚轮：转发之前先自动恢复因过期松开的修饰键（与 `restore_modifiers` 相同）。修饰键自己的按下与松开、鼠标移动不触发恢复。
- 新的按下：照常交给后端，记录租约，把闸门的确认时刻设为现在。
- 松开：若该键阶段是 `Released`，只清记录不注入；否则照常。
- 修饰键事件：记下最近一次，照常交给后端。

过期规则：

- `Synthesized` 后端：确认过期（默认 250 毫秒）由闸门自己拦住，引擎不需要动作；满 1 秒把键在系统层面松开，阶段改为 `Released`。
- `System` 后端：非修饰键满 250 毫秒就松开；修饰键满 1 秒松开。
- 松开了修饰键时，随后补一条清零的修饰键事件（与现有 `release_keys` 的做法一致）。

`release_keys` / `destroy`：阶段为 `Released` 的键不重复注入“松开”；清除租约记录；日志改为只写数量。

### 4. 回退连发参数

`macos.rs` 的 `DEFAULT_REPEAT_INTERVAL` 由 32 毫秒改为 83 毫秒，`DEFAULT_REPEAT_DELAY` 保持 500 毫秒。依据：在没有设置连发参数的 macOS 26 上，`NSEvent.keyRepeatDelay` 为 0.5 秒、`NSEvent.keyRepeatInterval` 为 0.0833 秒。Windows 的回退值不动（它能从系统读到参数，回退只在读取失败时使用，没有实测依据）。

### 5. 明确不做

- 不改 `update_pressed_keys` 的去重（“松开”丢失后下一次按下被吞），由 007 的可靠通道解决。
- `consume` 的失败返回语义（007 的 FR-003）不是本 feature 的内容。原定由 007 在本 feature 提交之后叠加；实际上 007 的开发会话在本 feature 提交之前就把它写进了同一批文件（`error.rs`、`lib.rs`、`macos.rs`、`windows.rs`、`wlroots.rs`、`libei.rs`、`Cargo.toml`），两边的改动已经交织，因此随本 feature 一次提交，提交说明里注明出处。它的需求、测试与验收归 `specs/007-reliable-key-input`。
- 不加能力位、不加线上报文。

## Project Structure

```text
specs/012-no-runaway-key-repeat/
├── spec.md
├── plan.md
├── tasks.md
├── acceptance.md
└── checklists/requirements.md

input-emulation/
├── Cargo.toml              # dev-dependencies：tokio 的 test-util
└── src/
    ├── key_repeat.rs       # 新：RepeatGate、run_repeat 及测试
    ├── key_lease.rs        # 新：租约状态、判定及测试
    ├── lib.rs              # 接口、consume/release_keys 接入、引擎测试
    ├── macos.rs            # 连发改用 run_repeat、闸门、回退参数
    └── windows.rs          # 连发改用 run_repeat、闸门

input-emulation/examples/
└── key_lease_probe.rs      # 手动真机探测：用真实 macOS 后端注入 F20
```

没有持久数据变化，不需要 `data-model.md`。对外接口即上表，约定正文在 007 的 `contracts/interfaces.md` L7-05，不另存一份。

## 验证

- 单元测试覆盖 spec 的全部验收场景（见 tasks.md 的对应关系）。
- `cargo test -p roamkey-input-emulation`、`cargo fmt --check`、`cargo clippy --workspace --all-targets --all-features`；Windows 目标做编译与 clippy 检查。构建用独立的 target 目录，不覆盖 `target/debug/roamkey`。
- 真机（执行层）：在本机用 `input-emulation/examples/key_lease_probe.rs` 向系统注入 F20，另用只监听 F20 的脚本统计系统实际收到的按下与松开，核对旧逻辑失控、新逻辑只出一次。脚本首次运行前交未参与实现的子代理只读复核。
- 真机（端到端）：007 接线后与其开发会话一起做 SC-004。

## 风险

- 连发逻辑重写可能改变长按手感：用测试固定“延迟与间隔不变”，并在真机验收里长按核对。
- 两个会话共用一个工作目录：本 feature 只动 `input-emulation`，提交时只暂存自己的文件。
