<!-- xanto-handoff:begin task=449b3d87-dbda-4107-a11c-7cd8e32a328c -->
# 交接说明：修复 RoamKey 跨机器截图复制粘贴

- 更新时间：2026-12-28 10:41
- 涉及的仓库与分支：roamkey（fix/macos-stale-modifiers-double-click）
- 尚未说明的改动：0 项
- 改动记录：完整
- 文件名沿用任务最初的名称，与上面的任务名称不同
<!-- xanto-handoff:end -->

# 交接说明：修复 RoamKey 跨机器截图复制粘贴

## 结论与背景

已查明并修复截图无法跨机器粘贴的原因。RoamKey 原先的 ClipboardEvent 只有文本和文件，微信截图和系统截图写入的图片内容在输入捕获阶段被丢弃，因此远端继续保留旧剪贴板。

当前代码会读取图片并统一为 RGBA 像素，通过新增 ImageOffer 能力位和现有 TLS/TCP 文件通道传输。接收端完成尺寸、长度和 SHA-256 校验后才写入系统剪贴板。版本候选为 0.19.3，当前源码提交为 `d53ffb68c0cb5f29cd00b31c0f179352e3f97d4b`。

已通过 Jenkins 正式打包流程完成 macOS 测试、签名、公证和 DMG 制作。Windows 交叉编译完成，但 Windows Authenticode 签名因 Jenkins 节点的 SimplySign Desktop 未登录而阻塞，当前没有可交付的双平台正式包。

## 改动范围

- 仓库：`/Volumes/Data/workspace/tool/roamkey/`
- 分支：`fix/macos-stale-modifiers-double-click`
- 代码：`input-event`、`input-capture`、`input-emulation`、`roamkey-proto`、`roamkey`，新增 `roamkey/src/file_transfer/image.rs`。
- 发布流水线：`ci/jenkins/Jenkinsfile.roamkey-release` 支持 Windows 节点缺少 `makensis` 时复用 macOS 生成的未签名安装器，并把 Windows 签名留在 Windows 节点完成。
- macOS 公证：`scripts/package-macos.sh` 支持 Jenkins 直接注入 Apple 公证凭据，同时保留钥匙串 profile 方式。`RELEASING.md` 已补充两种方式。
- 版本与文档：`Cargo.toml`、`Cargo.lock`、`README.md`、`docs/GUIDE.md`、`docs/readme/README.zh-CN.md`、`roamkey/CHANGELOG.md`、`build-aux/com.roamkey.RoamKey.metainfo.xml`、`specs/017-image-clipboard/`。
- Jenkins：正确地址为 `https://jk.suconnect.com`，任务为 `xanto-packaging/roamkey-packaging-0.19.3`。已通过 Jenkins API 更新任务配置并触发构建。
- 工作区之外的位置：Jenkins 任务配置已更新。没有直接修改服务器文件、数据库或系统剪贴板。工作区已有未跟踪目录 `.xanto/` 未加入提交。

## 需要你动手的事项

1. 在 Jenkins Windows 节点 `xanto-packaging-windows-x64` 的桌面会话登录 SimplySign Desktop。第 22 次构建已确认 macOS 正式包成功，Windows 在签名 `roamkey.exe` 时报 `signtool timed out; is SimplySign Desktop signed in?`。不登录会继续阻塞 Windows 安装器签名。
2. Jenkins 任务使用已有凭据 `xanto-apple-id`、`xanto-apple-team-id`、`xanto-apple-password` 注入 `RELEASE_MAC_NOTARY_APPLE_ID`、`RELEASE_MAC_NOTARY_TEAM_ID`、`RELEASE_MAC_NOTARY_PASSWORD`。这些是密钥，值从 Jenkins 凭据库获取，不能写入仓库。缺失时 macOS 公证会失败。
3. `RELEASE_MAC_CODESIGN_IDENTITY` 在 Jenkins 流水线中固定为 Developer ID Application 身份，供 macOS 签名使用，不是密钥值配置项。身份证书必须仍在 macOS 发布节点可用。
4. 更新签名公钥 `roamkey/src/update/keys.rs` 的 `RELEASE_KEYS` 已写入候选代码，但正式发布前仍需由发布负责人核对私钥备份和公钥对应关系。私钥只保存在 macOS 登录钥匙串和离线备份，不写入仓库。
5. 若要公开发布，还需在发布环境准备网站更新源和 Gitee 发布凭据。当前没有创建 GitHub Release、Gitee Release、版本标签或更新源。

## 上线步骤

1. 在 `xanto-packaging-windows-x64` 的桌面会话登录 SimplySign Desktop，确认证书可用。
2. 在 Jenkins 任务 `xanto-packaging/roamkey-packaging-0.19.3` 重新触发构建，参数使用 `RELEASE_VERSION=0.19.3`、`SOURCE_REF=fix/macos-stale-modifiers-double-click` 和当前完整提交 SHA。
3. 等待 macOS 测试、签名、公证、Windows 签名和归档全部完成。成功时应看到 Jenkins 构建结果为 `SUCCESS`，并生成 macOS DMG 与 Windows 安装器两个归档文件。
4. 下载 Jenkins 归档文件，核对 SHA-256、macOS staple/validate 结果和 Windows Authenticode 时间戳签名。
5. 由发布负责人决定是否推送 `main`、创建 `v0.19.3` 标签、创建 GitHub/Gitee Release 和发布更新源。当前这些步骤未执行。
6. 在至少一台 macOS 和一台 Windows 电脑安装正式包并重启 RoamKey，双向验证微信截图、普通截图、文本和文件同步。

## 怎么验证

- `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings` 和 `git diff --check` 已通过。
- Jenkins 第 22 次构建的 workspace 测试已通过，日志没有测试失败。之前同一代码路径的完整测试记录为 `roamkey 1122`、`roamkey-gtk 147`、`roamkey-i18n 51`、`input-capture 184`、`input-emulation 119`、`roamkey-ipc 134`、`roamkey-proto 72` 全部通过。
- Jenkins 第 22 次 macOS 正式 DMG 已完成签名、公证、staple 和 validate。SHA-256 为 `d119b7b0a54e6bb61d148ab2451c02569cd27b052d61e83e60898ff21918402c`。
- Jenkins 第 22 次 Windows 交叉编译和未签名安装器生成成功，未签名安装器 SHA-256 为 `9314f8b9ee84336fb2e95fadca97e76fb6587bb673bd27adff07e9072744e75d`。正式签名未完成。
- 真实 macOS、Windows 双机微信截图跨机器粘贴尚未验证。Linux Wayland 和 X11 图片粘贴也尚未做实机验证。
- Jenkins 第 19、20、21 次分别暴露了 Windows SimplySign 未登录和 macOS 钥匙串交互限制。第 22 次已绕过 macOS 钥匙串限制，剩余阻塞仅是 Windows 签名会话。

## 怎么退回去

- 本地未提交前按文件逐项恢复本次改动，不要使用会覆盖工作区其他任务的整体还原命令。
- 已提交但尚未推送的代码可使用 `git revert <提交号>` 生成回退提交。当前候选提交已推送到远端分支 `fix/macos-stale-modifiers-double-click`，未推送 `main`。
- Jenkins 任务配置可恢复为之前的流水线定义，但会重新暴露 macOS 钥匙串交互限制和 Windows 节点缺少 `makensis` 的问题。
- 若已公开发布 `v0.19.3`，按 `RELEASING.md` 的撤回流程撤回更新推荐并恢复下载页。已安装新版本的电脑不会自动降级。
- 没有数据库迁移和持久化图片数据。回退后图片不会跨机器同步，文本、文件和键鼠功能不受数据迁移影响。

## 关键决定

- 版本候选使用三段式 `0.19.3`，与仓库手工发布约定一致。
- 图片统一传输为 RGBA，通告走新增能力位和小型协议帧，像素走 TLS/TCP，不把大图片塞进 UDP 输入帧。
- 图片上限为 100 MiB RGBA 数据，接收前校验长度、尺寸和 SHA-256。
- Jenkins Windows 节点没有 `makensis`，流水线保留 NSIS 可用时的生成路径，并在缺失时使用 macOS 已生成的未签名安装器后在 Windows 节点签名。
- macOS Jenkins 默认钥匙串会出现 `User interaction is not allowed`，流水线改用 Jenkins 注入的 Apple 凭据直接调用 `xcrun notarytool`，同时保留 profile 兼容路径。
- 当前分支不是 `main`，本轮只形成发布候选，不把未完成 Windows 签名的包公开为正式版本。

## 风险与未完成

- Windows Jenkins 节点的 SimplySign Desktop 未登录，Windows Authenticode 签名和最终安装器未完成。
- 双端双平台真实安装和微信截图实机验收未完成。
- 当前分支尚未合并或推送到 `main`，未创建 `v0.19.3` 标签和 GitHub/Gitee Release。
- 更新源发布、网站更新信息和 Gitee 附件同步未执行。
- Linux 图片粘贴依赖 arboard 和桌面环境，Wayland/X11 真实行为仍需验证。
- 图片传输失败目前记录日志并保持接收端剪贴板不变，未新增专门的图片失败通知文案。

## 证据

- 输入捕获图片监视测试、假剪贴板图片写入测试、协议图片通告往返和错误尺寸拒绝测试已通过。
- Jenkins 任务 `https://jk.suconnect.com/job/xanto-packaging/job/roamkey-packaging-0.19.3/22/` 已实际运行。第 22 次的 macOS 公证和 DMG staple/validate 日志已核对。
- 第 22 次 Jenkins 日志已核对 Windows 交叉构建和未签名安装器哈希，Windows 签名失败原因为 SimplySign Desktop 会话超时。
- 代码提交 `d53ffb68c0cb5f29cd00b31c0f179352e3f97d4b` 已推送到远端分支 `fix/macos-stale-modifiers-double-click`。
- GitHub/Gitee 正式发布状态未核对，因为本轮没有执行公开发布。

## 人工补充
