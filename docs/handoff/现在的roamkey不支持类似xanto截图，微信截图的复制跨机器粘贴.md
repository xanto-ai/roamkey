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

当前代码会读取图片并统一为 RGBA 像素，通过新增 ImageOffer 能力位和现有 TLS/TCP 文件通道传输。接收端完成尺寸、长度和 SHA-256 校验后才写入系统剪贴板。版本候选已提升为 0.19.3，并完成双平台本地构建检查。

正式发布尚未完成。候选提交为 a9efe39d，当前生成的是未签名本地测试包，尚未推送 main、创建 v0.19.3 标签、创建 GitHub Release、同步 Gitee 或发布更新信息。

## 改动范围

- 仓库：/Volumes/Data/workspace/tool/roamkey/
- 分支：fix/macos-stale-modifiers-double-click
- 代码：input-event、input-capture、input-emulation、roamkey-proto、roamkey，新增 roamkey/src/file_transfer/image.rs。
- 版本与文档：Cargo.toml、Cargo.lock、README.md、docs/GUIDE.md、docs/readme/README.zh-CN.md、roamkey/CHANGELOG.md、build-aux/com.roamkey.RoamKey.metainfo.xml、specs/017-image-clipboard/。
- 本地构建产物：target/packages/RoamKey-0.19.3-macos-arm64-unsigned.dmg 和 target/packages/RoamKey-0.19.3-windows-x64-setup-unsigned.exe。target/ 被 Git 忽略，未纳入提交。
- 工作区之外的位置：无。
- 外部环境：未修改服务器、数据库、系统剪贴板、系统配置或环境变量。工作区已有未跟踪目录 .xanto/ 未处理、未加入提交。

## 需要你动手的事项

1. 在可信的 macOS 发布机生成或接入更新签名密钥。位置是 roamkey/src/update/keys.rs，名称是 RELEASE_KEYS，含义是客户端验证更新信息的公钥列表，当前为空，缺失时客户端不会查找可安装的新版本。按 RELEASING.md 的 scripts/release-update.py keygen 生成，私钥放登录钥匙串和离线备份。该项不是环境变量，不能在此记录私钥值。
2. 在 macOS 发布机设置 RELEASE_MAC_CODESIGN_IDENTITY，含义是 Apple Developer ID Application 签名身份，默认未设置时只生成 ad-hoc 签名的本地测试包。只在 macOS 发布环境填写，证书值不写入仓库。
3. 在 macOS 发布机设置 RELEASE_MAC_NOTARY_KEYCHAIN_PROFILE，含义是 notarytool 已保存的公证凭据名称，默认未设置时不执行 Apple 公证，不能交付正式 macOS 包。只在 macOS 发布环境填写，凭据保存在钥匙串。
4. 在 Windows 签名环境设置 RELEASE_WIN_SIGN_COMMAND，含义是接收安装包路径并执行 Authenticode 签名的命令，默认未设置时生成 -unsigned 本地测试包。证书或令牌值不写入仓库。
5. 在能部署 roamkey.ai 的环境设置 RELEASE_SITE_FEED_COMMAND，含义是发布 roamkey-update.json 到网站更新地址，默认未设置时 publish 会拒绝执行。命令中的主机、路径和凭据由网站运维提供，不能写入交接文件。
6. 若继续启用 Gitee 下载点，在发布环境设置 RELEASE_GITEE_TOKEN，含义是上传 Gitee Release 附件的个人访问令牌，默认未设置时 Gitee 通道会阻塞发布。令牌值不写入仓库。
7. 在至少一台 macOS 和一台 Windows 电脑安装同一正式版本，双向验证微信截图复制粘贴。Linux Wayland 和 X11 图片粘贴也各做一次实机验证，当前均未验证。

## 上线步骤

1. 在 /Volumes/Data/workspace/tool/roamkey/ 的 fix/macos-stale-modifiers-double-click 分支审阅并提交本次改动。当前工作区规则不允许切换到其他分支。
2. 在 macOS 发布机补齐 RELEASE_KEYS、RELEASE_MAC_CODESIGN_IDENTITY 和 RELEASE_MAC_NOTARY_KEYCHAIN_PROFILE，在 Windows 签名机补齐 RELEASE_WIN_SIGN_COMMAND，重新构建并确认两个安装包均有正式签名，macOS DMG 通过 Apple 公证。
3. 从包含同一提交的干净 checkout 重新运行测试并构建两个签名安装包，记录 SHA-256。
4. 将提交推送到 main，创建并核对 v0.19.3 标签，使标签指向实际构建源码。
5. 创建 GitHub Release，上传 macOS 安装包、Windows 安装包和 SHA256SUMS.txt。若启用 Gitee，先同步相同的 main 和标签，再上传附件。
6. 准备更新说明，运行 scripts/release-update.py publish --version 0.19.3，确认 GitHub update-feed 和 https://roamkey.ai/update/roamkey-update.json 都能读回同一份签名信息。
7. 在一台 macOS 和一台 Windows 电脑安装正式包并重启 RoamKey，确认双方连接成功，微信截图和普通截图可以跨机器粘贴，文本和文件同步不回归。

## 怎么验证

- cargo test --workspace 已实际运行并以退出码 0 结束。roamkey 1122 个通过、roamkey-gtk 147 个通过、roamkey-i18n 51 个通过、input-capture 184 个通过、input-emulation 119 个通过、roamkey-ipc 134 个通过、roamkey-proto 72 个通过，文档测试通过。
- cargo fmt --all -- --check、cargo clippy --workspace --all-targets --all-features -- -D warnings 和 git diff --check 均已通过。
- macOS 本地构建成功，版本 0.19.3，签名为 adhoc，TeamIdentifier=not set。产物 target/packages/RoamKey-0.19.3-macos-arm64-unsigned.dmg，SHA-256 为 fb3f0b96c0c4755f16048ac85b8e2fb92379a5562a53e2268d6b52a3291a00eb，大小 19313797 字节。
- Windows 本地交叉构建成功，PE 头为 MZ，未发现 Authenticode 标记。产物 target/packages/RoamKey-0.19.3-windows-x64-setup-unsigned.exe，SHA-256 为 89d6d720d27ecf3002742f2b89a5d058f11e2000c0feb4ae07274c898ba4b37c，大小 20472401 字节。
- 微信截图、macOS Universal Clipboard、Windows DIB、Linux Wayland/X11 跨机器粘贴尚未在真实电脑验证。
- 正式 GitHub/Gitee 发布、签名更新信息和网站更新源尚未验证。

## 怎么退回去

- 本地未提交前按文件逐项恢复本次改动，不要使用会覆盖工作区其他任务的整体还原命令。
- 若已提交但尚未推送，使用 git revert <提交号> 生成回退提交，或在发布负责人确认后删除本地候选提交。
- 若已发布 v0.19.3，按 RELEASING.md 的 scripts/release-update.py withdraw --version 0.19.3 撤回更新推荐，并将下载页恢复到上一版。已安装新版本的电脑不会自动降级。
- 没有数据库迁移和持久化图片数据。回退后图片不会跨机器同步，文本、文件和键鼠功能不受数据迁移影响。

## 关键决定

- 版本候选使用三段式 0.19.3，与仓库手工发布约定一致。
- 图片统一传输为 RGBA，通告走新增能力位和小型协议帧，像素走 TLS/TCP，不把大图片塞进 UDP 输入帧。
- 图片上限为 100 MiB RGBA 数据，接收前校验长度、尺寸和 SHA-256。
- 当前分支不是 main，遵守工作区规则不切换分支、不创建 worktree、不推送远端，因此本轮只形成发布候选，不把未签名包公开为正式版本。

## 风险与未完成

- 正式发布被签名和外部发布条件阻塞：RELEASE_KEYS 为空，macOS 签名与公证变量未设置，Windows 签名命令未设置，网站更新源和 Gitee 凭据未设置。
- 当前分支尚未合并或推送到 main，未创建 v0.19.3 标签和 GitHub Release。
- 双端双平台真实安装和微信截图实机验收未完成。
- Linux 图片粘贴依赖 arboard 和桌面环境，Wayland/X11 真实行为仍需验证。
- 图片传输失败目前记录日志并保持接收端剪贴板不变，未新增专门的图片失败通知文案。

## 证据

- input-capture 图片监视测试通过，2×1 RGBA 图片只报告一次且不会被当作文本。
- input-emulation 假剪贴板图片写入测试通过，宽高和 RGBA 字节可回读。
- roamkey-proto 图片通告往返、尺寸错误拒绝和标签兼容测试通过。
- 工作区测试最终结果为 1122/0、147/0、51/0、184/0、119/0、134/0、72/0，均为通过/失败。
- 双平台本地包已核对版本、大小、SHA-256 和签名状态，均来自当前工作区构建。
- GitHub 远端查询显示 v0.19.3 Release 不存在，main 当前提交为 4dec5447352bb3e03ec527dac1b97c24b3661b68；候选提交尚未推送。

## 人工补充
