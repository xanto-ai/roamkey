# Quickstart: 验证 Windows 文件拖拽与文件粘贴

**Feature**: `specs/005-windows-file-transfer/spec.md` | **Date**: 2026-12-21

本文是验证步骤，分三类：本机可做（第 3 节）、Windows 打包机无桌面可做（第 4 节）、需要能看到桌面（第 5 节）。第 6 节把 31 条验收场景逐条对到这三类。层次 A/B/C/D 的含义见 `research.md` R18：A 纯函数；B Windows 系统调用、无界面；C 隔离实例端到端；D 需要能看到桌面。

做不到的步骤在 `acceptance.md` 里如实写"未测"和原因，**不以单元测试通过代替验收**。项目手头唯一的 Windows 是用户的 Jenkins 打包机，只能经 SSH 跑不带界面的程序：第 5 节里在 Windows 上看或操作的步骤，在用户另外提供可以操作桌面的 Windows 之前**一律记"未测：打包机只能经 SSH 跑不带界面的程序"**，不能写成已完成。

## 1. 通用约定

- 质量门：`cargo fmt --all -- --check` 无差异；`cargo clippy --workspace --all-targets --all-features` 相对 T001 记录的基线不新增告警；`cargo build --workspace`、`cargo test --workspace` 通过。三种 Windows 编译检查（与 003 相同）：
  - `cargo check --target x86_64-pc-windows-msvc -p roamkey-input-event -p roamkey-proto -p roamkey-ipc -p roamkey-input-capture -p roamkey-input-emulation`
  - `cargo check -p roamkey --no-default-features --target x86_64-pc-windows-gnu`
  - 带界面：`cargo check -p roamkey --target x86_64-pc-windows-gnu`，加一组跳过系统库探测的环境变量（做法见 `specs/001-default-on-sharing/acceptance.md` 第 3 节）
- 测试程序交叉编译（供第 4 节在 Windows 上跑 A、B 层）：
  - `cargo test --no-run --target x86_64-pc-windows-gnu -p roamkey-input-capture -p roamkey-input-emulation -p roamkey-proto -p roamkey-input-event`
  - `cargo test --no-run --target x86_64-pc-windows-gnu -p roamkey --no-default-features`
  - 产物路径从命令输出的 `Executable` 行取，放进本机的临时目录。
  - 拷到打包机之前，在本机用 `--list` 列出每个测试程序里的测试名，挑出会创建 `arboard::Clipboard`、调用 `GetClipboardSequenceNumber`、读写 `CF_HDROP`、创建窗口、装钩子、启动辅助进程或 `SendInput` 的测试，记下名字，在打包机上用 `--skip` 一一排除（不靠 `#[ignore]` 的约定）。排除清单写进 `acceptance.md`。
- 隔离实例：一律用 `scripts/dev-instance.sh`（独立配置目录、非 4252 端口、dummy 后端、`ROAMKEY_NO_CLIPBOARD=1`；设了 L10 时改为检查假剪贴板的日志行）。实例不碰系统剪贴板、不弹系统窗口。
- 测试接缝（contracts 7.1）：L09 `ROAMKEY_TEST_DROP_DIR` 固定落点目录；L10 `ROAMKEY_FAKE_CLIPBOARD` 假剪贴板目录；L11 `ROAMKEY_TEST_FILE_LOG` 里程碑日志。dummy 脚本新指令：`dragfiles`、`dragtext`、`drop`（contracts 7.2）。
- 测试样本：在临时目录里生成，名字用 `sample-*`，例如：
  - `sample-tree/`：三层子文件夹、中文名（`sample-文档.txt`）、带空格的名字（`sample a b.txt`）、一个空文件夹 `sample-empty/`；
  - `sample-20/`：20 个小文件；
  - `sample-1g.bin`：1 GB 随机内容；`sample-60m.bin`：60 MB；
  - `sample-bad:name?.txt`：只在 Mac 上可建。
- 比对：逐文件比较相对路径与 SHA-256；目录结构用排序后的相对路径列表比对。比对脚本放在本机临时目录，结果摘要写进 `acceptance.md`，不保存用户文件。
- 记录：不写真实主机名、电脑名、地址、指纹、账号；地址用 `192.0.2.x`，电脑用 `sample-mac-a`、`sample-mac-b`、`sample-win`。

## 2. 单元测试应覆盖的规则

在本机 `cargo test --workspace` 中跑（A 层），同一批测试交叉编译后在 Windows 上复跑。

| 模块 | 必须覆盖 |
| --- | --- |
| `names.rs` | 每个不允许的字符换成 `_`；`CON`、`com1.txt`、`LPT9` 等保留名加 `_`；去结尾空格与句点；按 UTF-16 截短到 255 且不截断代理对、保留扩展名；分解形式转合成形式；同目录只差大小写的重名加序号；macOS 规则下只截短到 255 个 UTF-16 单位、不改其他字符；改名计数；改名清单 `renames()` 的内容与顺序 |
| `archive.rs` | 收端按本机规则改名后的目录结构；符号链接：拖拽路径遇到顶层、子目录里、排在普通文件之后的链接都返回 `ContainsLink`、不建链接；粘贴路径在 macOS 规则下原样建链接（现有测试，断言不改），在 Windows 规则下跳过并计数、其余照常收到、链接下面的条目仍整次拒收；`write_archive` 的 `Emit` 照旧发链接条目、`Skip` 不发并计数；路径超过 259 个 UTF-16 单位报"路径过长"；进度回调在 50 MB 处恰好触发一次；中途出错时暂存目录被清掉 |
| `failure.rs` | `classify` 对连接重置、超时、`UnexpectedEof`、磁盘满（Windows 原始错误码 112、39，macOS `ENOSPC`）、拒绝访问、路径过长、自定义负载的分类；八类各一条通知文字；`renamed_text`：1 项、刚好放满、多 1 项时出现"另有 1 个"、长名字的中间截断、上限分别取 255 与 200；`Reason::ContainsLink` 归 `Other` 且文字为"拖拽里有链接"那一句；`links_skipped_text`、`links_not_sent_text` |
| `helper_proto.rs` | 每种行消息的编码与解码往返；坏行报错不崩溃；`decide_delivery` 的全部分支（目标程序权限更高、光标移开 8 px 以上、有新操作、窗口已关、正常投递） |
| `file_drag.rs` | 按压状态机：非文件不越界并记 `drag_blocked`；文件越界后撤销请求只发一次；松手被吞并成对；Esc 在带文件时取消；120 秒后自动回到空闲；`replay`（回放出来的按压）带着文件越界时交出 `Selection`（走"带文件返回"，`Begin` 带 `returning_files`），不进入 `Carry` |
| `paste_filter.rs` | Meta 与 Ctrl 两种修饰键：修饰键按下后 V 被拦、修饰键抬起成对放行；其他键不受影响（15 秒规则在 `file_transfer/mod.rs`，不在这里） |
| `event_thread.rs`（`classify_local_paste`，Windows 上跑） | 只按 Ctrl 时的 V 被拦、自动重复与抬起一并吞掉；带 Shift/Alt/Win 不拦；未布防不拦；带 `PASTE_TAG`、`CANCEL_TAG`、`WINDOWS_EMULATION_TAG` 的不拦 |
| `notify.rs` | L11 每种 `kind` 的 JSON 形状；不含路径与文件名 |
| `roamkey-proto` | Windows 与 macOS 都宣称 `CAP_FILE_DRAG_V1 \| CAP_DRAG_PREVIEW_V1`，Linux 不宣称；旧版对端的能力位解码不变 |
| `target.rs`（`classify_class`） | 桌面（`Progman`、`WorkerW`）、资源管理器（`CabinetWClass`）、任务栏（`Shell_TrayWnd`、`Shell_SecondaryTrayWnd`）、其他程序窗口的分类 |

## 3. 本机可做（macOS，A 层 + C 层）

所有步骤用隔离实例，不停掉正在使用的 Mousehop，不碰系统剪贴板。

1. **质量门**：第 1 节全部命令。
2. **Mac 之间的回归**（守住 FR-026 的代码层面）：现有文件传输测试全部通过；`file_drag` 拆分前后，macOS 采集的测试结果相同。
3. **拖拽，两份实例**（主控端 A 用 dummy 采集脚本，被控端 B 设 L09、L11）：
   1. A 脚本：`dragfiles <sample-tree>` → `begin` → 移动 → `drop`。核对 B 的 L09 目录与样本一致；B 的 L11 有 `preview_shown{count:1}`、`drop_target{test_dir}`、`delivered`；来源目录不变。
   2. 预置同名：L09 目录里先放一个 `sample-tree`，再拖一次：原有的不变，新的叫 `sample-tree (1)`（macOS 规则）。
   3. Esc：`drop` 前发 `key 1 down`、`key 1 up`：B 的 L11 没有 `drop_target`，目录不变。
   4. `dragtext` → `begin`：A 的 L11 有 `drag_blocked`，B 的日志里没有进入事件。
   5. 20 个文件、空文件夹、1 GB：逐一比对。
4. **被控端带文件返回、中转**（三份实例 A 主控、B、C 被控）：B 脚本 `dragfiles` + `begin`（带文件返回 A），A 设 L09；再做 B 经 A 到 C。核对落点与来源目录。
5. **粘贴，两份实例 + L10**：A 的假剪贴板 `files` 写样本路径；B 端脚本发 Ctrl+V（Mac 被控端用 Meta+V）。核对 B 的 L11 有 `paste_replayed`、B 的 `files` 里写进了下载好的路径且内容一致；先 `files` 后改成 `text` 再粘贴：不下载。
6. **15 秒**：用 1 GB 样本（或限速）粘贴：B 的 L11 有 `notice{paste_ready}`、没有 `paste_replayed`；再发一次 Ctrl+V：不再出现新的下载（A 的日志没有第二次文件请求）。
7. **失败**：传输中停掉来源实例：接收端 L11 `failed{connection_lost}`，L09 目录无残留，暂存目录为空；只读目录作 L09：`failed{not_writable}`。
8. **通知文字**：L11 的 `notice` 与第 2 节单元测试的文字核对；本机 Mac 实例显示的系统通知可以看（本机通知不影响别人），但不是必做。
9. **符号链接，Mac 与 Mac 之间**（T084 的拖拽部分、T085）：样本 `sample-links/` 里放一个普通文件和一个指向它的符号链接。拖拽：这次不传输，L09 目录里没有这次的任何条目、暂存目录已删，接收端 L11 有 `failed{other, reason:contains_link}` 与 `notice{failed}`，来源端没有 `notice{send_failed}`。粘贴（回归核对，与改动前相同）：接收端建出了同样指向的链接、其余文件都在，L11 `delivered{skipped_links:0}`，没有 `links_skipped`、`links_not_sent`、`failed`。
10. **改名清单**：本机 Mac 实例收不到需要改名的名字，改名清单的端到端放在第 4 节第 2 步（Windows 实例）。

## 4. Windows 打包机无桌面可做（A、B、C 层）

前提：用户已提供连接方式（连接信息不写进任何项目文件）。这台电脑是用户另一个项目的 Jenkins 打包机（研究记录 Q16），注意事项按主 Agent 记下的"Windows 打包机上跑测试"的约定，以及 003 quickstart 第 6 节里"白天可以做的"那部分（那一节"夜里做的（真实键鼠或桌面）"不适用于本 feature）：

- **不干扰构建**：不在打包机上构建本项目（程序与测试程序都在本机交叉编译后拷过去）；开始前只读查看 Jenkins 代理当前有没有构建任务，有就等；1 GB 的传输只在没有构建时做，做完立即删除样本。
- **改动只限两样**：一个单独的测试目录（例如 `%TEMP%\roamkey-005-test\`，下文记作 `<测试目录>`）和一条临时防火墙规则。不往共用目录（含 Cargo 共用缓存、Jenkins 工作目录）写任何东西；不改用户级与系统级环境变量（不用 `setx`）、不改注册表、不改系统设置。
- **进程级环境变量**：启动实例与测试程序时，只对这一个进程把 `LOCALAPPDATA`、`TEMP`、`TMP` 指向 `<测试目录>` 下的子目录。这样配置、日志、`Cache\drops`、`Cache\received`、`pending-cleanup.txt`、测试用临时目录都落在 `<测试目录>` 里，不会写进真实的 `%LOCALAPPDATA%\RoamKey`（那里是用户的配置位置，`roamkey/src/config.rs` 约 76 行）。
- **防火墙**：只加一条按程序路径放行的规则（TCP 与 UDP），程序路径指向 `<测试目录>` 里的那个 `roamkey.exe`；测完删除。
- **实例**：测试用配置里预置 `launch_at_login = false`；端口不是 4252；dummy 采集与回放后端；每个实例必须设 L04 或 L10 之一（`dev-instance.sh` 是 bash 脚本，打包机上是手动启动，不会自动加 `ROAMKEY_NO_CLIPBOARD=1`），启动后在日志里核对对应的那一行，找不到就立即停掉；日志级别用 `ROAMKEY_LOG_LEVEL`；dummy 脚本开头给 `wait 1`。
- **不跑的东西**：会碰真实剪贴板的测试与实例（C6，主 Agent 已确认）；辅助进程（`--roamkey-native-drop` 的任何模式）、拖影、任何会建窗口或装钩子的程序；不连本机测试实例以外的地址；不拔网线、不改网络。
- **收尾核对四项**：`<测试目录>` 已删；防火墙规则按名称和程序路径都查不到；没有残留进程；启动项里没有新增条目。另外核对真实的 `%LOCALAPPDATA%\RoamKey` 没有因本次测试新建或改动。结果写进 `acceptance.md`。

步骤：

1. **A、B 层测试**：拷第 1 节的测试程序过去运行。B 层包括：
   - `MoveFileExW` 不带替换标志时目标已存在的错误码（U5），以及 `numbered` 的序号逻辑在 NTFS 上的结果；
   - 原始错误码 112、39、5、206 到 `FailureKind` 的映射（U12）；
   - 隐藏属性的暂存目录建立与删除、`pending-cleanup.txt` 的写入与下次启动时的清理；
   - 资源管理器保留名、大小写不敏感的重名在 NTFS 上的实际表现；
   - 查询普通进程的令牌提升状态（U9 的一半；注意 SSH 会话本身是管理员身份，结果只能说明"能查到"，不能说明非提权进程能否查到提权进程）；
   - 按第 1 节的排除清单用 `--skip` 排除会碰剪贴板、建窗口、装钩子、注入输入或启动辅助进程的测试（C6）。
   - 辅助进程在 SSH 会话里的表现（无桌面时"回到这里放不了并保存到接收文件夹"的退化路径）**不在打包机上做**，记未测：原因是辅助进程会建窗口、可能装钩子。
2. **Mac 实例 → Windows 实例（拖拽）**：Windows 实例设 L04、L09（`<测试目录>\drop\`）与 L11；本机 Mac 实例作主控端，脚本同第 3 节第 3 步。核对：
   - `sample-tree`、`sample-20`、空文件夹、1 GB（记用时，与本机两份 Mac 实例之间的用时比较，SC-004 只是参考，因为不是两台真 Mac）；
   - `sample-bad:name?.txt` 到达后名为 `sample-bad_name_.txt`，L11 `delivered{renamed:1}`、`notice{renamed, listed:1, more:0}`，实例日志里有"sample-bad:name?.txt → sample-bad_name_.txt"；再拖一个含 30 个这类名字的文件夹：`notice{renamed}` 的 `more` 大于 0、日志里 30 行齐全；
   - `sample-links/`（本机建的符号链接随样本发过去，T084）：拖拽不传输，`<测试目录>\drop\` 里没有这次的任何条目、暂存目录已删，Windows 实例 L11 有 `failed{other, reason:contains_link}`；
   - 同名带序号；Esc；停掉本机的来源实例后无残留；`<测试目录>` 里设成拒绝写入的目录作 L09 时 `failed{not_writable}`（SSH 是管理员身份，用显式的"拒绝"权限项，不要只靠只读属性）。
3. **Windows 实例 → Mac 实例（拖拽）**：Windows 实例（设 L04）用 dummy 采集作主控端，`dragfiles` 指向 `<测试目录>` 里的样本；本机 Mac 实例设 L09。核对内容一致、Windows 上来源目录不变。另在 `<测试目录>` 里建一个含目录联接的样本（用不需要管理员的方式建；建不出来就记未测并写明原因），拖过去：不传输，本机 L09 目录里没有这次的任何条目，Mac 实例 L11 有 `failed{other, reason:contains_link}`（T084）。
4. **Windows 作被控端带文件返回、经主控端到第三台**：本机 Mac 实例 A 主控、Windows 实例 W（设 L04）与本机另一份实例 B 被控；W 的 dummy 脚本 `dragfiles` + `begin`。
5. **粘贴**：两边都设 L10（假剪贴板目录在 `<测试目录>` 里），方向各做一次，核对第 3 节第 5、6 步的同样内容。符号链接（T084，D15）：Mac → Windows 粘贴 `sample-links/`，Windows 上没有链接、其余文件都在，Windows 实例 L11 `delivered{skipped_links:1}` 与 `notice{links_skipped, count:1}`；Windows → Mac 粘贴含目录联接的样本，Mac 上没有链接、其余文件都在、Mac 实例 L11 `delivered{skipped_links:0}` 且没有链接相关的通知，Windows 实例 L11 有 `notice{links_not_sent, count:1}`；两个方向都没有 `failed`。
6. **收尾核对四项**，外加真实 `%LOCALAPPDATA%\RoamKey` 没有变化。

## 5. 需要能看到桌面（D 层）

Mac 的部分在三台 Mac 上做（需停掉 Mousehop，按用户安排的时段）。**Windows 的部分打包机做不了**：在用户另外提供一台可以操作桌面的 Windows 之前，下面凡是在 Windows 上看或操作的步骤，一律在 `acceptance.md` 里记"未测：打包机只能经 SSH 跑不带界面的程序"，对应的验收任务不能勾成完成。

1. **US1**：Mac 鼠标把 `sample-tree` 拖到 Windows 桌面、资源管理器文件夹窗口；看光标旁的图标、名称、数量；松手前按 Esc；同名带序号；期间有没有系统提示；Windows 11 资源管理器开多个标签时放进的是哪个（U6）。
2. **US2**：Windows 作主控端从资源管理器拖出；Mac 主控端在 Windows 上拖起拖回；经主控端到第三台；拖完后资源管理器里来源文件位置不变（U3）、拖完后第一次点击正常（U4）；拖选中的文字、拖窗口碰边：鼠标留在 Windows 上（U1、U2）。
3. **US3**：真实剪贴板两个方向；多文件与文件夹；大文件超过 15 秒时看通知、再按一次粘贴；复制文字后粘贴；键盘在 Mac 上、开启"Command 当作 Ctrl"时按 ⌘V。
4. **US4**：名字含 `:` `?` 的文件看改名与通知（U14）。
5. **US5**：超过 50 MB 时看通知；拔网线；任务栏松手看提示与资源管理器显示；没有写入权限的文件夹；受控文件夹访问开启时的表现（U7，有条件才做）。
6. **US6**：网页上传区、记事本（U8、U10）；记事本这类不接收文件拖入的窗口；文件到齐前点一下别处；以管理员身份运行的程序。
7. **SC-007**：`DOC.md` 的 Mac 三机文件拖放复测步骤全部重做。
8. **SC-001、SC-002、SC-005 的次数要求**：各按规定次数做，记成功次数与用时。

## 6. 逐条对应验收场景

"—"表示该层没有可做的内容。第三列在 Windows 上的部分，打包机做不了，记未测（第 5 节开头）。

| 场景 | 本机可做（第 3 节） | Windows 无桌面（第 4 节） | 需要桌面（第 5 节） |
| --- | --- | --- | --- |
| US1-1 | 3.3.1 | 4.2 | 5.1（含"没有系统提示"） |
| US1-2 | 3.3.1 | 4.2 | 5.1 |
| US1-3 | 3.3.1（`preview_shown{count}`） | 4.2（同） | 5.1 看图标与名称 |
| US1-4 | 3.3.3 | 4.2 | 5.1 |
| US1-5 | 3.3.2 | 4.1（U5）、4.2 | 5.1 |
| US2-1 | — | 4.3 | 5.2 |
| US2-2 | 3.4 | 4.4 | 5.2 |
| US2-3 | 3.4 | 4.4 | 5.2 |
| US2-4 | 3.4（来源目录不变） | 4.3、4.4 | 5.2（U3） |
| US2-5 | 3.3.4、第 2 节 `file_drag` | 4.3 同样做 `dragtext` | 5.2（U1、U2） |
| US3-1 | 3.5 | 4.5 | 5.3 |
| US3-2 | 3.5 | 4.5 | 5.3 |
| US3-3 | 3.5 | 4.5 | 5.3 |
| US3-4 | 3.6 | 4.5 | 5.3 看通知 |
| US3-5 | 3.5 | 4.5 | 5.3 |
| US3-6 | 第 2 节 `paste_filter` | 4.5 | 5.3 |
| US4-1 | 3.3.5 | 4.2 | — |
| US4-2 | 3.3.5 | 4.2 | — |
| US4-3 | 3.3.5 | 4.2（记用时） | — |
| US4-4 | 第 2 节 `names`、`failure` 的 `renamed_text` | 4.2（含改名清单与"另有 N 个"） | 5.4 看通知（Windows 一侧未测） |
| US4-5 | 3.3.5 | 4.2 | — |
| US5-1 | 3.3.5 的 1 GB（`receiving`） | 4.2 | 5.5 看通知 |
| US5-2 | 3.7 | 4.2 | 5.5 拔网线 |
| US5-3 | 第 2 节 `failure` | 4.1（U12） | 有条件时 5.5 |
| US5-4 | 第 2 节 `classify_class` | 4.1 只跑 `classify_class`；辅助进程的退化路径不在打包机上做，记未测 | 5.5 |
| US5-5 | 3.7 | 4.2 | 5.5 |
| US6-1 | 第 2 节 `decide_delivery` | — | 5.6 |
| US6-2 | 同上 | — | 5.6 |
| US6-3 | 同上 | — | 5.6 |
| US6-4 | 同上 | — | 5.6 |
| US6-5 | 同上 | 4.1（U9 的一半） | 5.6 |

## 7. 本轮做不到的

- 两台 Windows 之间的拖拽与粘贴（只有一台 Windows）。
- Linux（不在范围）。
- 第 5 节里 Windows 的部分在打包机上全部做不到；US6 在打包机上只剩决策逻辑的单元测试。
- 打包机上不做：真实剪贴板（C6）、辅助进程与拖影、`GetClipboardSequenceNumber`（U11）、写满磁盘或小配额卷、拔网线。
- SC-001、SC-002 的次数与 3 秒要求、SC-006 的"开关 0 个、管理员操作 0 次"，在 Windows 一侧都要真实桌面，记未测。
- SC-004 的"同一网络下两台真 Mac"对比需要三台 Mac 的时段；Windows 一侧只记 Mac 实例 → Windows 实例的用时作参考，不作达标结论。
