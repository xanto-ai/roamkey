<!-- xanto-handoff:begin task=972161e4-20e2-41db-9f2a-e3c49f665379 -->
# 交接说明：排查 RoamKey 鼠标和键盘焦点错位

- 更新时间：2026-12-27 10:18
- 涉及的仓库与分支：mousehop（fix/macos-stale-modifiers-double-click）
- 尚未说明的改动：2 项
- 改动记录：完整
- 文件名沿用任务最初的名称，与上面的任务名称不同

## 尚未说明的改动（2 项）

以下改动在正文里还没有提到：写明它们，或列为「无需动作」并写明理由。

- 外部环境：.*center\b 上的 `ssh .*center\\b`
- 外部环境：.*mini specs docs scripts | cut -c1-190 | head -25; rg -ni shift.{0,10}tab\b 上的 `ssh .*mini' specs docs scripts | cut -c1-190 | head -25; rg -ni 'shift.{0,10}ta…`
<!-- xanto-handoff:end -->

# macOS 跨机键鼠错位与企业微信窗口焦点的临时诊断

## 结论与背景

- 增加主控 Mac 跨屏期间的临时诊断。此前交接 957 的整段汇总有 475 次按下，但主控机 Xanto 仍收到一段键盘事件。此前另一次排查曾见安全输入开启，不能据此认定每次原因一致。本次只补取证，没有修复或改变转发行为。

- 在排查基础上增加了限时诊断。用户点击企业微信聊天窗口，键盘输入却进入背后的文档。系统日志能看到窗口排序及活跃外观，不能据此确认文字由哪个控件接收。
- 旧工具仅在 macOS 接收端观察 RoamKey 发往企业微信的鼠标按下和松开。尚未确定根因，未修改键鼠行为。

## 改动范围

- 仓库 mousehop（`/Volumes/Data/workspace/tool/mousehop`），分支 `fix/macos-stale-modifiers-double-click`。主控侧改动在 `@mousehop:input-capture/src/lib.rs`、`@mousehop:input-capture/src/macos.rs`、`@mousehop:input-capture/src/macos_diagnostics.rs`、`@mousehop:roamkey/src/capture.rs`、`@mousehop:roamkey/src/reliable_input.rs`，另有 `@mousehop:scripts/diagnose-macos-routing.py` 与 `@mousehop:DOC.md`。
- 主控机 `192.168.5.8` 的 SSH 查询（包括 `sh -s`、`exec /bin/sh -s` 和一次内存 Python 探测）只读取状态和日志。没有写入应用文件，无需备份。自动记录中的 center、mini 正则搜索文本无需动作，不能据此推断有远端改动。以上由 AI 说明，平台未核对。

- 仓库 `/Volumes/Data/workspace/tool/mousehop`，分支 `fix/macos-stale-modifiers-double-click`，基线 `ce8042d0b98f49b6c59933306ff0ea6caa4d69d7`。独立工具 `@mousehop:scripts/diagnose-macos-focus.swift`，对应 `@mousehop:specs/007-reliable-key-input/spec.md`、`@mousehop:specs/007-reliable-key-input/plan.md`、`@mousehop:specs/007-reliable-key-input/research.md`、`@mousehop:specs/007-reliable-key-input/data-model.md`、`@mousehop:specs/007-reliable-key-input/tasks.md` 和 `@mousehop:specs/007-reliable-key-input/acceptance.md`。
- 本机临时日志 `~/Library/Logs/RoamKey/focus-5038B6A2-A0D6-4134-8201-2714CC9D72E6.log`（无记录依据）。2026-12-26 23:10:08 美东时间启动，时限 1800 秒。没有登录启动项，不改应用配置，不涉及服务器。

## 需要你动手的事项

- 无需额外动作。主控机临时诊断已启动。遇到错位先暂停敏感输入，记下本机时间即可，不必发送输入内容。
- 主控机 `192.168.5.8` 新增一份日志 `/Users/suconnect/Library/Logs/RoamKey/routing-f7hi_mri.jsonl`（无记录依据），权限 0600。进程 43272 由 `@mousehop:scripts/diagnose-macos-routing.py` 通过 SSH 从标准输入运行，未安装脚本、未覆盖原文件，无需备份。与远程实际状态已核对，由 AI 说明，平台未核对。没有新配置或启动项。
- 内部计数复用主控进程已有的非密钥环境变量 `ROAMKEY_LOG_LEVEL`。仅在运行含此次改动的主控版本时，按实例在原过滤器中加 `key_path=debug`，示例 `info,key_path=debug`。缺省过滤器不输出内部诊断。接收端无需设置。未修改在用机的环境变量。
- 无需动作：旧的企业微信临时实例的计划运行时段已过，未确认其结束标记。
- 本机项目指针 `@mousehop:.specify/feature.json` 的 `feature_directory` 此前从 `specs/002-host-home-discovery` 切至 `specs/007-reliable-key-input`，用于定位项目资料。非密钥，不分部署环境，缺失时须在文档工具中显式指定目录，不影响应用运行。

## 上线步骤

- 仅启动一次临时观察，不发布或升级应用。

1. 主控机时间 2026-12-27 16:16:41（UTC+01:00）以独立进程执行 `/usr/bin/python3 -B - --seconds 86400`。已取得进程号 43272 和上列日志路径，无需再次启动。
2. 退出 SSH 后重新连接，核对文件、进程和新样本。预计 2026-12-28 16:16:41（UTC+01:00）到期，接近 16 MiB 会提前停止。日志保留，重启不会自动再启动。完整时长未验证。
3. 未验证。需要内部计数时另行安排主控机更新，启动含改动的版本并使用上节过滤器。跨屏后检查主控机 `~/Library/Logs/RoamKey/roamkey.log`（无记录依据） 中的 `key_path`。不并行启动第二个守护进程。

- 旧的企业微信诊断无需上线。以后需要再次采集时，在这台 Mac 上确认两个应用都在运行，在仓库根目录执行 `/usr/bin/swift scripts/diagnose-macos-focus.swift --seconds 1800`。看到新日志路径与进程号后开始计时。范围为 1 至 3600 秒。终端缺少辅助功能或输入监听权限时直接退出。

## 怎么验证

- 主控机诊断在仓库根目录执行 `/usr/bin/python3 -B scripts/diagnose-macos-routing.py --self-test`。按两端交接号及各自时间核对安全输入、监听、移动与按键进度，结合主控机 WindowServer 的投递目标。具体字段和限制见 `@mousehop:DOC.md`。

- 在仓库根目录运行 `/usr/bin/swift scripts/diagnose-macos-focus.swift --self-test`，应提示自检通过。
- 检查对应日志的开始与结束标记。文件时间为协调世界时。按序号关联一次按下或松开的前后记录，查看指针下、可接收、焦点窗口及控件所属窗口，检查实际时差和有无后续事件。未知值不能用来推断焦点；有其他点击介入时不单独归因。
- 已观察到 4 组 RoamKey 发往企业微信的真实点击，未确认复现原故障。请勿在真实共享文档中输入测试内容。

## 怎么退回去

- 主控机后台实例到期自行停止。若需提前结束（现场未验证），先用 `ps -p 43272 -o pid,lstart,comm` 确认是 2026-12-27 16:16:41 启动的 Python，并用 `lsof -a -p 43272 /Users/suconnect/Library/Logs/RoamKey/routing-f7hi_mri.jsonl` 核对同一文件（节点 741447701）。两项均匹配才执行 `kill -TERM 43272`，检查进程退出和日志末行 `stop`。只在不再需要证据时删除上述文件，删除不可恢复。无需回退应用。

- 前台运行时按 Control+C，或等到时限自动退出。后台实例须对照启动日志、进程启动时间和完整脚本路径核实身份后再定向停止，不能按进程名称批量结束。
- 只删除自己对应的诊断文件即可清除该份记录，删除后不可恢复。移除独立脚本不影响已安装的 RoamKey。无需回退用户已有改动。

## 关键决定

- 主控机现有应用仅作系统状态观察。新代码复用现有键鼠回调与交接统计，只记数量和处理决定。相关模块共享统计口径，由主会话串行实现与验证。

- 使用单独的只读工具，不替换应用。仅匹配 `/Applications/RoamKey.app` 与 `/Applications/企业微信.app` 下指定的可执行文件。只监听鼠标按钮，不监听键盘，不记录标题、键码和正文。单份上限 200 万字节，权限 0600。
- 企业微信在前台时约每 120 毫秒采样一次，点击前最多回看 350 毫秒。点击后计划在 80、350 毫秒复查。使用窗口编号，编号转换依赖 macOS 非公开接口，失败显示未知。

## 风险与未完成

- 安全输入可能短于采样间隔，轮转可能造成读取缺口。独立脚本不可见内部拦截决定。内部计数不会证明应用最终收到哪些字符。没有主动重现真实故障，未在主控机运行新二进制。

- 只观察系统能归属给两个指定进程的点击。若系统未提供进程信息、事件未到达本机或目标不匹配，日志可能只有启停记录。焦点快照不能证明文字最终落点。
- 短时退出已验证。30 分钟实例实际终态及再次复现均未验证。日志含位置与窗口编号，排查结束后可自行删除。

## 证据

- 2026-12-27 主控机 16:16:58 重新连接核验，进程 43272 的父进程为 1，仍持有本次日志。已有 17 个采样，监听 10504 启用，交接 1003 与接收端记录一致。主控应用两个进程的启动时间均未变化。

- 2026-12-27 主控机只读探测识别到交接 994、监听进程 10504，查询时安全输入关闭。临时工具自检与限时测试通过，详细证据见 `@mousehop:specs/007-reliable-key-input/acceptance.md` 的主控机临时诊断。

- `@mousehop:specs/007-reliable-key-input/acceptance.md` 记录了类型检查、内存样本、现场窗口编号、退出时间与文件权限。实测前 8 个鼠标事件生成 24 条记录，其中 4 条有未知值。未安装或重启任何业务应用。

## 人工补充
