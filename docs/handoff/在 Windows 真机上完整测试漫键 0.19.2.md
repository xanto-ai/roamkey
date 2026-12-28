<!-- xanto-handoff:begin task=44f2656f-c13d-4f13-b0a1-df6d55e0d314 -->
# 交接说明：在 Windows 真机上完整测试漫键 0.19.2

- 更新时间：2026-12-25 01:41
- 涉及的仓库与分支：mousehop（fix/macos-stale-modifiers-double-click）
- 尚未说明的改动：2 项
- 改动记录：完整

## 尚未说明的改动（2 项）

以下改动在正文里还没有提到：写明它们，或列为「无需动作」并写明理由。

- 外部环境：192.168.5.10 上的 `powershell -NoProfile -Command "$PSVersionTable.PSVersion.ToString(); (Get-CimI…`
- 外部环境：192.168.5.10 上的 `powershell -NoProfile -Command "(Get-CimInstance Win32_OperatingSystem).Caption…`
<!-- xanto-handoff:end -->

# 在 Windows 真机上完整测试漫键 0.19.2

## 结论与背景

- 任务来源：用户 2026-12-25 要求在 Windows 上完整测试漫键（RoamKey）0.19.2，由平台派发为本协作任务（见 `docs/handoff/下面我们进入了推广环节，我已经申请了 roamkey.ai域名.md` 第 261 行）。
- 当前状态：**尚未开始实测，停在登录 Windows 电脑这一步**。
- 原因：唯一可用的 Windows 是用户另一个项目的 Jenkins 打包机（Windows 11）。连接方式按约定不写入任何项目文件（`.specify/discovery/ux-max/discovery.md` 的 Q16）。2026-12-25 用户在对话里先后给了两组账号与密码（账号名相同、密码不同）；该地址上确实是 Windows 的 SSH 服务（`OpenSSH_for_Windows_9.5`），但两组都被拒绝：第一组 2 次、第二组 2 次（sshpass 与 expect 各 1 次，排除了登录工具的问题）。共 4 次失败，为免触发账号锁定（Windows 11 默认 10 次锁定）没有再试，需要用户在那台电脑上核对。
- 另一个限制：历次记录都写明这台电脑只能经 SSH 跑不带界面的程序，看不到、也操作不了桌面。0.19.2 的“完整测试”里凡是要看或操作桌面的部分（真实键鼠穿越、真实剪贴板、托盘菜单、通知气泡、从资源管理器拖文件），需要用户另给能操作桌面的方式，否则只能记为未测。

## 改动范围

- 仓库 `/Volumes/Data/workspace/tool/mousehop`，分支 `fix/macos-stale-modifiers-double-click`：只新增本交接文件。
- 没有改动代码、规格文档、那台 Windows 电脑或任何外部环境。
- 工作区里已有的未提交改动（`input-emulation/src/macos.rs`、`input-emulation/examples/key_lease_probe.rs`、`specs/012-no-runaway-key-repeat/*` 及其他交接文件）属于别的任务，本任务没有动。

## 需要你动手的事项

1. 在那台 Windows 11 打包机上核对 SSH 登录：执行 `whoami` 看实际账号名；确认密码是 Windows 登录密码（绑定微软账号时是微软账号密码，不是 PIN）；可在那台电脑上用 `ssh 账号@localhost` 自测一次。然后在对话里给出能登录的一组（2026-12-25 给的两组都被拒绝）。只在对话里使用，不写进项目文件。不提供则本任务无法开始。
2. 决定桌面相关部分怎么测：
   - 给一个能看到并操作桌面的方式（例如远程桌面）；或
   - 由人坐在那台电脑前按步骤操作，测试者在另一端看日志与结果；或
   - 只测 SSH 能做到的部分，其余记为未测。
3. 确认测试时段：这台电脑在跑 Jenkins 构建、有人登录着桌面；升级到 0.19.2 需要退出正在运行的 0.19.1，键鼠共享会短暂中断。

## 上线步骤

- 本任务不涉及上线。测完后若结论改变，再按结果更新官网与发布说明里“还没有在真实的 Windows 桌面上完整跑过”的说法（另行处理）。

## 怎么验证

- 实测结果计划写入 `specs/005-windows-file-transfer/windows-desktop-acceptance.md`（无记录依据）（尚未创建）。

## 怎么退回去

- 目前没有任何改动需要退回；删除本文件即可。

## 关键决定

- 没有去别的账号的会话记录里翻连接信息（平台规则禁止），也没有在局域网里扫描猜测哪台是 Windows。

## 风险与未完成

- 全部测试项未开始。
- 即使拿到 SSH，桌面相关场景仍做不了，除非有第 2 项里的桌面操作方式。

## 证据

- 2026-12-25：地址的 22 端口返回 `SSH-2.0-OpenSSH_for_Windows_9.5`，服务器接受公钥、密码、键盘交互三种方式；用户先后给的两组账号与密码共 4 次被拒绝（`Permission denied`）。
- 2026-12-25 只读核对：`specs/005-windows-file-transfer/windows-desktop-acceptance.md`（无记录依据） 不存在；`~/.ssh/config` 没有主机条目；`.specify/discovery/ux-max/discovery.md` Q16 写明连接信息不入文件。

## 人工补充
