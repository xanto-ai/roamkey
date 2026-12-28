# Implementation Plan: 开箱即用——共享能力默认全开

**Branch**: `001-default-on-sharing`（仅作 feature 标识；实际在当前分支 `fix/macos-stale-modifiers-double-click` 上开发） | **Date**: 2026-12-21 | **Spec**: `specs/001-default-on-sharing/spec.md`

**Input**: Feature specification from `specs/001-default-on-sharing/spec.md`（已由用户确认，2026-12-21「1 现在开发」）

## Summary

让新建立的连接一上来就能共享剪贴板和文件，把系统层面的放行压到最少步骤，并让应用开机后自己就绪，同时不改动老用户已有连接的设置。

做法：

- 新建连接和新授权条目的四个共享开关默认为真；已有连接靠现有的"键缺省即关"规则保持原值，不做数据迁移。
- 文件共享从剪贴板开关里拆出来，成为独立的 `file_send` / `file_receive`，缺省时继承剪贴板开关。
- 后台把"对方支不支持文件传输"告诉界面；拖向不支持的电脑时发系统通知；修掉非 macOS 电脑吞掉粘贴键的问题。
- macOS 新增权限引导窗口，授权完成后自行重启；Windows 首次打开时自动请求一次防火墙放行。
- 新增开机自启（三个系统各自的登记方式）和 `--hidden` 启动参数。
- 首次启动时导入上一版 Mousehop 的配置与证书。

决定与理由见 `research.md`，字段见 `data-model.md`，接口见 `contracts/interfaces.md`，验证步骤见 `quickstart.md`。

## Technical Context

**Language/Version**: Rust 1.95.0（`rust-toolchain.toml` 固定）

**Primary Dependencies**: tokio、serde / toml、clap、gtk4 0.9（本机 GTK 4.24.2）、libadwaita 0.7（本机 1.10.0）、webrtc-dtls、rustls。本 feature 不新增依赖。

**Storage**: 用户配置目录下的 `config.toml`；各系统的开机自启登记项（见 `data-model.md`）

**Testing**: `cargo test --workspace`（测试写在源文件内）；界面用离屏渲染截图；本机多实例用独立的 `HOME` 与端口

**Target Platform**: macOS、Windows 必须支持；Linux 保持可用（研究记录 Q09）

**Project Type**: 桌面应用（后台进程加 GTK 界面进程）加命令行

**Performance Goals**: 重启登录后 60 秒内恢复可用（SC-003）

**Constraints**: 不改动网络协议；不改写已有连接的设置；Windows 上的系统提示不超过一次；白天的验证不得停掉或干扰用户正在使用的 Mousehop

**Scale/Scope**: 36 个作者文件（新增 7、修改 29）；16 条验收场景

## Constitution Check

*依据 `.specify/memory/constitution.md` v1.0.0。*

| 原则 | 设计前 | 设计后 | 说明 |
| --- | --- | --- | --- |
| 一、只做被要求的事 | 通过 | 通过 | 导入上一版配置（R11）是让 User Story 5 成立所必需的，已在 spec 标为托管推导。离屏截图工具和本机实例脚本是验证手段，不进入产品 |
| 二、不同系统分别对待 | 通过 | 通过 | 开机自启、防火墙、权限引导按系统分别设计；Windows 部分无法实测，已在 `research.md` 和 `data-model.md` 列为缺口 |
| 三、数据通路不绕行 | 通过 | 通过 | 不改 `roamkey-proto`，协议版本不变；只在权限判断处分流 |
| 四、条件编译收紧 | 通过 | 通过 | 系统专属代码放在模块级 `cfg` 下；可测的纯函数不加系统限制 |
| 五、异步不阻塞 | 通过 | 通过 | 调用外部命令（`netsh`、`reg`、`launchctl` 不需要）放在启动阶段或 `spawn_blocking` |
| 六、Rust 惯用写法 | 通过 | 通过 | — |
| 七、文档与代码同步 | 通过 | 通过 | `README.md`、`DOC.md` 各有一条任务 |

没有需要说明理由的违反项。

## Project Structure

### Documentation (this feature)

```text
specs/001-default-on-sharing/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── interfaces.md
├── checklists/
│   └── requirements.md
├── tasks.md
├── acceptance.md          # 验收记录（实施后写）
└── acceptance/            # 截图与样本（实施后生成）
```

### Source Code (repository root)

本范围的全部作者文件，逐个列出。"新"为新增，"改"为修改。

```text
roamkey-ipc/src/
└── lib.rs                         改  S01–S03、F01、F02、C01–C05、E01–E04 的类型定义与测试

roamkey/src/
├── config.rs                      改  file_* 读写规则、launch_at_login、firewall_prompted、--hidden、导入上一版配置、测试
├── client.rs                      改  文件开关的读写；按内容类型挑选发送目标
├── service.rs                     改  新连接与新授权的默认值；C01–C05、C08 的处理；E01–E04 的发出；启动时核对开机自启
├── emulation.rs                   改  入站接收与反向发送按内容类型判断；握手时带出对方是否支持文件传输
├── connect.rs                     改  出站握手后记录对方是否支持文件传输；文件相关权限改看 file_*
├── capture.rs                     改  拖向不支持的电脑时发出事件（原先只写日志）
├── file_transfer/mod.rs           改  文件 offer 与拉取改看 file_*；非 macOS 不进入待粘贴状态；通知改用 notify 模块
├── notify.rs                      新  系统通知（从 file_transfer 提出）
├── autostart.rs                   新  三个系统的开机自启登记、取消与核对
├── firewall.rs                    改  Windows 规则改为按程序放行 TCP 与 UDP；规则检查与提权的纯函数
├── main.rs                        改  Windows 上启动后台前检查并请求放行；--hidden 的传递
└── lib.rs                         改  声明 notify、autostart 模块

roamkey-gtk/resources/
├── client_row.ui                  改  文件发送、接收两个开关
├── key_row.ui                     改  文件发送、接收两个开关
├── window.ui                      改  "开机自动启动"开关
├── permissions_window.ui          新  权限引导窗口
└── resources.gresource.xml        改  登记 permissions_window.ui

roamkey-gtk/src/
├── lib.rs                         改  接入权限引导窗口；--hidden；处理 E01–E04
├── window.rs                      改  C01–C05 的请求发送；E01–E04 的界面更新；去掉"请手动重启"对话框
├── window/imp.rs                  改  开机自启开关的模板子控件与信号
├── client_row.rs                  改  文件开关与"不支持"说明的绑定
├── client_row/imp.rs              改  文件开关的模板子控件与信号
├── client_object.rs               改  文件开关与是否支持的属性
├── client_object/imp.rs           改  同上（属性定义）
├── key_row.rs                     改  文件开关与"不支持"说明的绑定
├── key_row/imp.rs                 改  文件开关的模板子控件与信号
├── key_object.rs                  改  文件开关与是否支持的属性
├── key_object/imp.rs              改  同上（属性定义）
├── macos_privacy.rs               改  输入监控状态检查；直达系统设置的两个入口
├── permissions_window.rs          新  权限引导窗口（对外接口）
└── permissions_window/imp.rs      新  权限引导窗口（模板子控件）

roamkey-gtk/examples/
└── ui_snapshot.rs                 新  开发用：不显示窗口，把指定界面连同假数据渲染成 PNG

scripts/
└── dev-instance.sh                新  开发用：用独立的 HOME 和端口启动一份隔离的实例

README.md                          改  默认值、文件开关、开机自启、Windows 防火墙、从 Mousehop 升级
DOC.md                             改  文件共享开关与权限引导的说明
```

**Structure Decision**: 沿用现有工作区结构，不新增包。产品代码与文档 34 个文件（新增 5），开发用工具 2 个文件（均为新增）。

## 实施编排

写代码按难度交给子代理（用户 2026-12-21 要求）。主 Agent 负责本文、`tasks.md`、审查、集成、验收和提交，不修改业务代码。

| 轮次 | 工作包 | 文件 | 执行者 | 依据 |
| --- | --- | --- | --- | --- |
| 1 | 数据模型 | `roamkey-ipc/src/lib.rs`、`roamkey/src/config.rs`、`roamkey/src/client.rs`，以及为保持全工作区可编译所需的最小改动 | Opus | 旧格式兼容是全局的基础，出错会波及所有后续工作 |
| 1 | 离屏截图工具 | `roamkey-gtk/examples/ui_snapshot.rs` | Opus | 可行性没有实际验证过，需要摸索 |
| 1 | 本机实例脚本 | `scripts/dev-instance.sh` | Sonnet | 简单 |
| 2 | 权限判断分流 | `service.rs`、`emulation.rs`、`connect.rs`、`capture.rs`、`file_transfer/mod.rs`、`notify.rs` | Opus（沿用第 1 轮数据模型的执行者） | 涉及多条权限路径和中转，容易漏 |
| 2 | 每行的文件开关 | `client_row.*`、`client_object*`、`key_row.*`、`key_object*`、`window.rs` 中对应的请求与事件 | Sonnet | 与现有剪贴板开关对称，照着写 |
| 2 | 权限引导窗口 | `permissions_window.*`、`macos_privacy.rs`、`resources.gresource.xml`、`roamkey-gtk/src/lib.rs` 中的接入点 | Opus | 系统授权的状态与重启时机容易出错 |
| 3 | 开机自启与防火墙 | `autostart.rs`、`firewall.rs`、`main.rs`、`roamkey/src/lib.rs`、`window.ui`、`window/imp.rs`，以及 `window.rs`、`roamkey-gtk/src/lib.rs` 里余下的接线 | Sonnet | 逻辑直白，但要等前两轮把共用文件改完 |
| 4 | 文档 | `README.md`、`DOC.md` | Sonnet | 简单 |
| 4 | 只读复核 | 全部改动与验收记录 | Opus（未参与实施） | 方法要求由未参与实施者复核 |

同一轮内的工作包文件互不重叠。第 2 轮里 `window.rs` 归"每行的文件开关"，`roamkey-gtk/src/lib.rs` 归"权限引导窗口"；双方需要对方文件里的改动时不自己动手，写进交接结果，由第 3 轮完成。

## 验证安排

| 验收场景 | 白天在本机能做到的 | 需要夜里 3:00 之后或其他条件的 |
| --- | --- | --- |
| US1 场景 1、2 | 本机两份隔离实例：新连接的配置里四个开关为真；剪贴板帧的发送与接收能在日志里对上 | 两台真实电脑之间的复制粘贴 |
| US1 场景 3 | 隐私名单的现有单元测试；确认默认开启没有绕过名单的代码路径 | — |
| US1 场景 4 | 本机隔离实例：通过请求关闭，核对配置文件，重启后再核对 | — |
| US2 场景 1、2 | 文件传输的本地节点测试：新连接可传、关闭 `file_send` 后被拒、只关剪贴板时文件仍可传 | 两台真实 Mac 之间的拖拽与粘贴（还需要系统授权，见研究记录 Q22） |
| US2 场景 3 | 单元测试加界面截图：对方不支持时的说明与通知；不进入待粘贴状态 | Windows 实机 |
| US3 场景 1 | 规则解析与命令拼装的单元测试 | Windows 实机 |
| US3 场景 2、3、4 | 权限引导窗口各状态的截图；"何时重启"的判断函数单元测试 | 一台从未授权的 Mac 上走完整流程 |
| US4 场景 1、2 | 登记项内容的单元测试；在独立 `HOME` 下实际登记与取消；本机用 `--hidden` 启动后确认没有窗口 | 真实的重启并登录 |
| US4 场景 3 | 独立 `HOME` 下关闭开关后登记项被删除 | — |
| US5 场景 1 | 用上一版实际保存的配置文件做样本，启动新版后逐值核对 | — |
| US5 场景 2 | 在同一份升级后的配置上新建连接，核对四个开关为真 | — |

做不到的场景在验收记录里如实写"未测"和原因，不以单元测试通过代替。

## Complexity Tracking

无。

## B01 · Windows 托盘修复

沿用 R09 和 L01，不改数据、协议、配置或平台范围。由主执行者按依赖顺序完成同一条图标生成路径和自测，交给未参与实施的复核者检查证据。

- `roamkey-gtk/resources/icons/roamkey-tray.png` 从托盘 SVG 导出透明模板。
- `roamkey-gtk/src/windows_tray_icon.rs` 读取内嵌模板，缩放并生成主题像素，覆盖无插件回归。
- `roamkey-gtk/src/lib.rs` 仅在 Windows 和测试中接入像素模块。
- `roamkey-gtk/src/windows_tray.rs` 从像素创建图标，失败时不注册空位，补充 Windows 原生句柄测试。
- `roamkey-gtk/resources/icons/roamkey-tray.svg` 仅更新注释，标明 Windows 模板的同步方式。
