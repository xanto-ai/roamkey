<!-- xanto-handoff:begin task=449b3d87-dbda-4107-a11c-7cd8e32a328c -->
# 交接说明：修复 RoamKey 跨机器截图复制粘贴

- 更新时间：2026-12-29 07:25
- 涉及的仓库与分支：roamkey（fix/macos-stale-modifiers-double-click）
- 尚未说明的改动：9 项
- 改动记录：完整
- 文件名沿用任务最初的名称，与上面的任务名称不同

## 尚未说明的改动（9 项）

以下改动在正文里还没有提到：写明它们，或列为「无需动作」并写明理由。

- 配置项：`workspace.dependencies.input-capture.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.input-emulation.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.input-event.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-cli.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-gtk.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-i18n.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-ipc.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-proto.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.package.version`（`Cargo.toml`）（roamkey）
<!-- xanto-handoff:end -->

# 交接说明：修复 RoamKey 跨机器截图复制粘贴

## 结论与背景

已查明并修复截图无法跨机器粘贴的原因。RoamKey 原先的 `ClipboardEvent` 只有文本和文件，微信截图和系统截图写入的图片内容在输入捕获阶段被丢弃，因此远端继续保留旧剪贴板。

当前代码读取图片并统一为 RGBA 像素，通过新增 `ImageOffer` 能力位和现有 TLS/TCP 文件通道传输。接收端完成尺寸、长度和 SHA-256 校验后才写入系统剪贴板。正式打包版本为 `0.19.3`，源码提交为 `60e3006b7a59f2b344dd37fc7001dd48d8c4056d`。

本轮从 MacBook Pro 复核主控端 `suconnect的Mac Studio` 的实时状态。主控的 DTLS 控制会话仍为 `Connected`，局域网 `192.168.5.8:4252` 可达，RoamKey 本机进程和监听端口正常。日志曾在 `2026-12-29T12:00:35Z` 记录 `host locked; releasing outgoing capture`，但随后确认 Mac Studio 桌面是打开的，远程桌面鼠标可以移动，而直接连接主控的键盘和鼠标均无响应，因此不能再把当前故障归因于登录锁屏。退出并重启主控端 RoamKey 后，Mac Studio 的本地输入已恢复；随后左侧 Mac mini 黑屏重启，移动到该设备立即进入锁定状态且 mini 不显示鼠标，用户进一步确认 Mac mini 当前已打开，因此登录界面假设已排除。现象更符合 Mac mini 端 RoamKey 会话没有在重启后重新上报解锁状态，或输入注入权限/后台进程没有恢复。另有主控向成员发起的文件传输持续出现 `tls handshake eof`，每约 5 秒一次，这会影响截图、剪贴板图片或文件传输，但不等同于 DTLS 控制会话断开。主控和 Mac mini 当前实际版本及服务端日志未能远程核对。

针对“输入密码解锁后仍立即锁定”的缺陷，已在 `input-capture/src/macos.rs` 增加周期性解锁检查对 CGEventTap 的强制重新启用。这样即使 macOS 丢失 `com.apple.screenIsUnlocked` 通知，后台轮询也会恢复事件捕获并发送 `Unlocked` 状态。修复后的版本为 `0.19.4`，源码提交 `4d4aad98` 已推送 GitHub 分支 `fix/macos-stale-modifiers-double-click`。Gitee 推送因当前环境没有 Gitee 账号凭据尚未完成，Jenkins 登录授权等待超时，正式包尚未构建。

Jenkins #27 已完成 macOS 与 Windows 双平台正式包。macOS 应用和 DMG 均完成签名、公证、staple 与 validate，Windows 主程序和安装器均完成 SimplySign Authenticode 签名、RFC3161 时间戳和签名验证。

已创建 GitHub/Gitee 的 `v0.19.3` 发布并上传两个安装包，GitHub 更新 feed 已发布为序号 1，主机可发现 `0.19.3`。当前 MacBook Pro 已从 `0.19.2` 手动安装到 `0.19.3` 并重新连回 Mac Studio。

## 改动范围

- 仓库：`/Volumes/Data/workspace/tool/roamkey/`
- 分支：`fix/macos-stale-modifiers-double-click`
- 代码：`input-event`、`input-capture`、`input-emulation`、`roamkey-proto`、`roamkey`，新增 `roamkey/src/file_transfer/image.rs`。
- 本轮修复：`input-capture/src/macos.rs` 在每 2 秒的解锁状态轮询中重新启用 CGEventTap，覆盖密码解锁期间丢失系统解锁通知的情况。
- 发布流水线：`ci/jenkins/Jenkinsfile.roamkey-release` 支持 Windows 节点缺少 `makensis` 时复用 macOS 生成的未签名安装器，并将 Windows 签名留在 Windows 节点完成。归档阶段改为兼容 `/bin/sh` 的 `set -eu`。
- macOS 公证：`scripts/package-macos.sh` 支持 Jenkins 直接注入 Apple 公证凭据，同时保留钥匙串 profile 方式。`RELEASING.md` 已补充两种方式。
- 版本与文档：`Cargo.toml`、`Cargo.lock`、`README.md`、`docs/GUIDE.md`、`docs/readme/README.zh-CN.md`、`roamkey/CHANGELOG.md`、`build-aux/com.roamkey.RoamKey.metainfo.xml`、`specs/017-image-clipboard/`。
- Jenkins：`https://jk.suconnect.com` 的任务 `xanto-packaging/roamkey-packaging-0.19.3` 已通过 API 更新为当前流水线定义并执行 #27。
- Jenkins 归档产物：`RoamKey-0.19.3-macos-arm64.dmg` 和 `RoamKey-0.19.3-windows-x64-setup.exe`。
- 发布地址：GitHub `https://github.com/xanto-ai/roamkey/releases/tag/v0.19.3`，Gitee `https://gitee.com/xanto-ai/roamkey/releases/tag/v0.19.3`。
- 更新 feed：GitHub `https://github.com/xanto-ai/roamkey/releases/download/update-feed/roamkey-update.json`。官网 `https://roamkey.ai/update/roamkey-update.json` 仍返回 404，GitHub feed 已足够让更新器工作。
- 工作区之外的位置：Jenkins 任务配置已更新。没有直接修改服务器文件、数据库或系统剪贴板。工作区已有未跟踪目录 `.xanto/` 未加入提交。

## 需要你动手的事项

1. 通过远程桌面在 Mac Studio 上退出 RoamKey。优先点击菜单栏 RoamKey 图标并选择退出；菜单不可用时打开“活动监视器”，强制结束 `RoamKey` 和 `roamkey daemon`。退出后应先确认直接连接主控的键盘和鼠标恢复响应。
2. 在 Mac mini 桌面已打开的前提下，退出并重新启动 mini 上的 RoamKey，确认菜单栏图标出现并显示已连接。若系统提示权限，重新确认“辅助功能”和“输入监控”均允许 RoamKey。
3. 重启 mini 端 RoamKey 后等待几秒，再回 Mac Studio 移动到 mini。若仍立即锁定，再重启 Mac Studio 上的 RoamKey，重建两端 DTLS 会话。
4. 在 Mac Studio 手动安装 `v0.19.3` 并重新启动 RoamKey。主控当前版本未远程核对，旧版 `0.19.2` 不支持自动更新。
5. 在 Mac Studio、Xanto’s Mac mini 和 Windows 设备上分别安装 `v0.19.3`。这些设备当前仍需本机安装权限或远程桌面权限。
6. 安装完成后重启 RoamKey，确认每台设备显示 `0.19.3` 并重新连回主机，再双向验证微信截图、普通截图、文本和文件同步。
5. `RELEASE_MAC_NOTARY_APPLE_ID`、`RELEASE_MAC_NOTARY_TEAM_ID`、`RELEASE_MAC_NOTARY_PASSWORD` 继续由 Jenkins 凭据 `xanto-apple-id`、`xanto-apple-team-id`、`xanto-apple-password` 提供。它们是密钥，值从 Jenkins 凭据库获取，不写入仓库。当前构建已验证凭据可用，无需重新配置。
6. `RELEASE_MAC_CODESIGN_IDENTITY` 继续使用 Jenkins 流水线中的 Developer ID Application 身份。证书必须保持在 macOS 发布节点，无需新增配置。
7. 更新签名公钥 `roamkey/src/update/keys.rs` 的私钥备份和公钥对应关系仍需发布负责人核对。私钥只保存在 macOS 登录钥匙串和离线备份，不写入仓库。

## 上线步骤

1. 通过远程桌面退出 Mac Studio 上的 RoamKey，确认直接连接主控的物理键盘和鼠标恢复响应。
2. 在 Mac mini 桌面上退出并重启 RoamKey，确认菜单栏图标出现，且“辅助功能”“输入监控”权限已允许。
3. 回到 Mac Studio 移动到左侧 Mac mini，确认不再立即进入锁定状态，并且 mini 屏幕出现远程鼠标。
4. 从 [GitHub v0.19.3 发布](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.3) 或 [Gitee v0.19.3 发布](https://gitee.com/xanto-ai/roamkey/releases/tag/v0.19.3) 下载对应平台安装包。
5. 在 Mac Studio、Xanto’s Mac mini 和 Windows 设备逐台安装并重启 RoamKey；应重新连回 Mac Studio。
6. 确认每台设备显示 `0.19.3`，验证键鼠切换、微信截图、普通截图、文本和文件同步；主控日志中的 `tls handshake eof` 应停止增长。
7. `main` 合并和后续官网 feed 部署仍由发布负责人决定。

## 怎么验证

- `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings` 和 `git diff --check` 已通过。
- Jenkins #27 工作区测试已通过，日志中的图片、剪贴板、文件传输和粘贴过滤测试均为 `ok`。
- Jenkins #27 macOS 日志显示 `The staple and validate action worked!`，DMG SHA-256 为 `80c2794b514473967e0a255e38b2bb33efe4be01e98a8823bab69d5c71f92d44`。
- Jenkins #27 Windows 日志显示主程序和安装器均为 `Successfully signed`、`Successfully verified`，并显示 `sha256 RFC3161` 时间戳。Windows 安装器 SHA-256 为 `e31e79f4139127914f8c08e87f8f44b891cf6823f0e45b412f4a3c7feb361e0d`。
- Jenkins #27 归档阶段已实际列出两个文件，并成功执行 `archiveArtifacts` 和指纹记录。
- GitHub feed 序号 1 已实际返回并列出 `0.19.3`。
- 当前 MacBook Pro 的 `CFBundleShortVersionString` 已核对为 `0.19.3`，进程日志显示 `version 0.19.3; can update itself: Yes`，并重新连接 `192.168.5.8`。
- MacBook Pro IPC 实时核对显示 `ROLE Member`，主控 `suconnect的Mac Studio` 的 `OwnerStatus` 为 `Connected`，主控文件传输能力为 `supported=true`。
- MacBook Pro 到 `192.168.5.8` 的 `ping` 和 TCP `4252` 端口核对成功，本机 `roamkey daemon` 正在监听 TCP/UDP `4252`。
- MacBook Pro 日志在 `2026-12-29T12:00:35Z` 记录主控锁定后释放捕获；用户随后确认 Mac Studio 桌面已打开、远程桌面鼠标可移动，但主控物理键盘和鼠标均无响应。退出并重启主控端 RoamKey 后本地输入恢复。用户再确认左侧 Mac mini 黑屏重启后，移动到该设备立即锁定且 mini 不显示鼠标。从 `2026-12-29T12:02:26Z` 起持续记录来自 `192.168.5.8` 的 `tls handshake eof`。
- 真实 Mac Studio、Mac mini、Windows 三台远端设备的安装和微信截图跨机器粘贴尚未验证。Linux Wayland 和 X11 图片粘贴也尚未做实机验证。

## 怎么退回去

- 本地未提交前按文件逐项恢复本次改动，不要使用会覆盖工作区其他任务的整体还原命令。
- 已提交但尚未推送的代码可使用 `git revert <提交号>` 生成回退提交。当前代码和 Jenkins 归档脚本修复已推送到远端分支 `fix/macos-stale-modifiers-double-click`，未推送 `main`。
- Jenkins 任务配置可恢复为旧的流水线定义，但会重新暴露归档节点不支持 `pipefail` 的问题，也会丢失当前 Windows 签名兼容路径。
- 若已公开发布 `v0.19.3`，按 `RELEASING.md` 的撤回流程撤回更新推荐并恢复下载页。已安装新版本的电脑不会自动降级。
- 没有数据库迁移和持久化图片数据。回退后图片不会跨机器同步，文本、文件和键鼠功能不受数据迁移影响。

## 关键决定

- 版本使用三段式 `0.19.3`，与仓库手工发布约定一致。
- 图片统一传输为 RGBA，通告走新增能力位和小型协议帧，像素走 TLS/TCP，不把大图片塞进 UDP 输入帧。
- 图片上限为 100 MiB RGBA 数据，接收前校验长度、尺寸和 SHA-256。
- Jenkins Windows 节点没有 `makensis`，流水线保留 NSIS 可用时的生成路径，并在缺失时使用 macOS 已生成的未签名安装器后在 Windows 节点签名。
- macOS Jenkins 默认钥匙串会出现 `User interaction is not allowed`，流水线改用 Jenkins 注入的 Apple 凭据直接调用 `xcrun notarytool`，同时保留 profile 兼容路径。
- Jenkins 归档节点使用 `/bin/sh`，因此归档脚本采用 `set -eu`，避免依赖 `pipefail`。
- 当前分支不是 `main`，本轮只形成已签名的发布候选，不自动公开发布版本。

## 风险与未完成

- Jenkins 正式包和 GitHub/Gitee 发布已完成，仍有 3 台远端设备需要手动安装。
- 当前分支尚未合并或推送到 `main`。
- 官网更新 feed 尚未部署，当前由 GitHub feed 提供更新信息。
- 旧版 `0.19.2` 不支持自动更新，无法从成员机代替 Mac Studio 主机发起群组更新。
- `0.19.4` 解锁恢复修复已完成源码测试，GitHub 分支已更新；尚未通过 Jenkins 打正式包，Gitee 分支和远端设备仍未更新。
- Mac Studio 与 Mac mini 的当前版本、mini 端 RoamKey 是否重新上报解锁状态、输入注入权限是否有效，以及主控端 TLS EOF 的具体服务端原因未能远程核对。当前判断基于 MacBook Pro 成员端的实时 IPC、网络和日志证据，以及用户对主控桌面、物理输入和 mini 黑屏重启的现场描述。
- Linux 图片粘贴依赖 arboard 和桌面环境，Wayland/X11 真实行为仍需验证。
- 图片传输失败目前记录日志并保持接收端剪贴板不变，未新增专门的图片失败通知文案。

## 证据

- 输入捕获图片监视测试、假剪贴板图片写入测试、协议图片通告往返和错误尺寸拒绝测试已通过。
- Jenkins #27：`https://jk.suconnect.com/job/xanto-packaging/job/roamkey-packaging-0.19.3/27/`，结果 `SUCCESS`。
- Jenkins #27 使用源码提交 `60e3006b7a59f2b344dd37fc7001dd48d8c4056d`，参数和 Windows 节点 checkout 提交一致。
- Jenkins #27 已核对 macOS 公证、DMG staple/validate、Windows Authenticode 签名、RFC3161 时间戳、签名验证和归档日志。
- 已直接下载 Jenkins #27 的两个 artifact 并复算 SHA-256。macOS DMG 为 19,443,030 字节，Windows 安装器为 20,485,016 字节，哈希与归档日志一致。
- 代码提交 `60e3006b7a59f2b344dd37fc7001dd48d8c4056d` 已推送到远端分支 `fix/macos-stale-modifiers-double-click`。
- GitHub/Gitee `v0.19.3` 发布已核对，两个 artifact 均可下载。
- GitHub 更新 feed 序号 1 已核对，内容列出 `0.19.3`。
- MacBook Pro 本机安装结果已核对。
- MacBook Pro 成员端已核对主控控制会话仍连接、主控锁定事件和重复 TLS 握手 EOF。用户现场确认 Mac Studio 桌面已打开、远程桌面鼠标可移动、直接连接的键盘和鼠标无响应，退出并重启主控端 RoamKey 后恢复；随后确认 Mac mini 黑屏重启后已重新打开，但移动过去仍立即锁定且无远程鼠标。由于没有 Mac Studio 或 Mac mini 的 SSH、屏幕共享和服务端日志权限，两台设备的版本、权限和锁定状态未核对。
- `cargo test -p roamkey-input-capture` 已通过 184 个测试，`cargo test -p roamkey --lib` 已通过 1122 个测试，均包含锁屏恢复相关测试。
- Mac Studio、Mac mini、Windows 设备的安装状态尚未核对。

## 人工补充
