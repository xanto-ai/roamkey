# 验证指南：开箱即用——共享能力默认全开

怎样证明这份需求做到了。字段与接口的定义见 `data-model.md` 和 `contracts/interfaces.md`，这里只写怎么跑、看什么。

## 0. 约定

- 白天的验证不得停掉或干扰用户正在使用的 Mousehop（端口 4252）。本机启动的实例一律使用独立的 `HOME` 和别的端口，键鼠后端用 dummy。
- 需要停掉 Mousehop 的步骤只在夜里 3:00 之后做，测完恢复（研究记录 Q17）。
- 所有临时目录用 `mktemp -d` 新建并记下路径，用完按记下的路径删除。
- dummy 后端不隔离系统剪贴板：连通的两份隔离实例只要剪贴板或文件开关开着，就会读写真实的系统剪贴板。白天让两份实例连接之前，先把这一对的四个共享开关全部关掉并确认。
- 让一份实例连另一份时，地址填默认路由所在网卡的地址；这台电脑上有隧道网卡，"连一个外部地址再看本端地址"取到的是隧道地址，连不通。
- 给本机隔离实例用的目录要短，用 `mktemp -d /tmp/rk.XXXXXX`：界面与后台的通信套接字在实例的 `HOME` 之下，路径总长超过系统上限（约 104 字符）就建不出来。macOS 默认的 `mktemp -d` 目录实测会超（113 字符）。

## 1. 质量门

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --message-format=short
cargo build --workspace
cargo test --workspace
cargo check --target x86_64-pc-windows-msvc -p roamkey-input-event -p roamkey-proto -p roamkey-ipc -p roamkey-input-capture -p roamkey-input-emulation
```

期望：格式无改动；clippy 没有代码告警（开发前基线为 0 条，Cargo 清单与构建脚本的既有告警不计）；构建与测试通过；Windows 编译检查通过。

主程序包与界面包的 Windows 编译检查（需要 mingw-w64 与 Rust 的 `x86_64-pc-windows-gnu` 目标）另外两条，做法与期望见 `acceptance.md` 第 1、3 节。

## 2. 单元测试应覆盖的内容

| 内容 | 所在文件 | 对应 |
| --- | --- | --- |
| 上一版的配置（没有共享开关的键、只有 `clipboard_send = true`）读回后各开关不变，文件开关等于剪贴板开关 | `roamkey/src/config.rs` | US5 场景 1、FR-012 |
| 入站授权的两种旧格式读回后文件开关等于剪贴板开关 | `roamkey-ipc/src/lib.rs` | FR-012 |
| 新建连接、新授权条目四个开关为真，保存再读回不变 | `roamkey-ipc/src/lib.rs`、`roamkey/src/config.rs` | US5 场景 2、FR-001、FR-002 |
| 文件开关保存后显式写出；剪贴板开关仍然只在为真时写出 | `roamkey/src/config.rs` | data-model D02 |
| 导入上一版配置：只在漫键还没有自己的配置时发生（没有证书，且配置文件不存在或为空）；已有证书或已有非空配置时不导入、不覆盖；原目录不变；失败不阻止启动，且下次启动会再试 | `roamkey/src/config.rs` | research R11 |
| 文字只发给开了剪贴板发送的电脑，文件只发给开了文件发送的电脑 | `roamkey/src/client.rs` | FR-004 |
| 关掉文件发送后对方来取文件被拒；只关剪贴板时文件仍可取 | `roamkey/src/file_transfer/mod.rs` | US2 场景 1、2 |
| 不支持文件粘贴的系统收到文件通告后不拦截粘贴键 | `roamkey/src/file_transfer/mod.rs` | US2 场景 3 |
| 开机自启：各系统登记项的内容；开发版判定；路径变化后的改正 | `roamkey/src/autostart.rs` | US4 |
| 防火墙：`netsh` 输出的解析（规则不存在、路径不符、已放行）；提权命令的拼装 | `roamkey/src/firewall.rs` | US3 场景 1 |
| 权限引导：各项状态组合下显示什么、何时触发重启 | `roamkey-gtk/src/permissions_window.rs` 或 `macos_privacy.rs` | US3 场景 2、3、4 |

## 3. 本机隔离实例

```sh
scripts/dev-instance.sh start <名称> <端口>    # 用独立 HOME 启动一份后台，dummy 后端
scripts/dev-instance.sh stop <名称>
```

用两份实例验证：

1. 在实例 A 里通过请求新建一条指向实例 B 的连接，查看 A 的 `config.toml`：四个共享开关为真（US1 场景 1 的前提、US5 场景 2）。
2. 通过请求把这条连接的剪贴板发送关掉，查看 `config.toml`；停掉并重新启动实例 A，再查看，仍然是关（US1 场景 4）。
3. 把上一版实际保存的 `config.toml` 和证书放进一个新 `HOME` 的 `.config/mousehop/`，启动新版，逐值核对导入后的连接开关与原文件一致（US5 场景 1）。样本取自这三台 Mac 上 Mousehop 实际写出的配置，只读复制，不改原件。

## 4. 界面截图

```sh
cargo run -p roamkey-gtk --example ui_snapshot -- <界面名> <输出.png>
```

需要的画面：每台电脑一行里的文件开关（开、关、对方不支持、本机不支持）；设置里的开机自启开关；权限引导窗口（两项都未授予、只授予一项、全部授予）。截图存入 `specs/001-default-on-sharing/acceptance/`。

## 5. 开机自启

在独立 `HOME` 下：

1. 用模拟的"正式安装路径"调用登记，检查生成的文件内容与 `data-model.md` D04 一致。
2. 关闭开关，检查文件已删除（US4 场景 3）。
3. 用 `--hidden` 启动界面，确认进程在运行而没有窗口显示（US4 场景 1 的"不弹出主窗口"部分）。

真实的"重启并登录后自动启动"不在本机验证范围内，记为未测。

## 6. 夜里 3:00 之后（需要停掉 Mousehop）

1. 记录三台 Mac 上 Mousehop 的进程与启动方式；确认键鼠已空闲。
2. 停掉 Mousehop，启动新版。
3. 两台 Mac 之间：新建连接后不打开任何开关，A 复制一段文字到 B 粘贴，再反向（US1 场景 1、2）；文件拖拽与文件粘贴（US2 场景 1、2，取决于系统授权，见研究记录 Q22）。
4. 停掉新版，恢复 Mousehop，确认三台都已恢复运行并能互相穿越。

## 7. 无法在现有条件下验证的

| 场景 | 原因 |
| --- | --- |
| US2 场景 3 的真机部分、US3 场景 1 | 需要 Windows 电脑，用户答复实测时提供 |
| US3 场景 2、3、4 的真机流程 | 需要一台从未给漫键授权的 Mac，且有人在电脑前操作系统设置 |
| US4 场景 1、2 的"重启并登录" | 需要真实的重新登录 |
