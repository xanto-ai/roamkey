<!-- xanto-handoff:begin task=449b3d87-dbda-4107-a11c-7cd8e32a328c -->
# 交接说明：修复 RoamKey 跨机器截图复制粘贴

- 更新时间：2026-12-29 08:15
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

已定位并修复 macOS 解锁后 RoamKey 仍把成员机视为锁定、鼠标移入后不出现的问题。input-capture/src/macos.rs 现在会周期性重新启用 CGEventTap，并在屏幕边界重建且本机已解锁时显式发送 HostInputState::Unlocked，用于清理对端残留的锁定门禁。源码版本为 0.19.4，提交为 63d86b6a3ba4fac8c5d7c3d2726b84b0f4a03af5，已推送到 GitHub 分支 fix/macos-stale-modifiers-double-click。

本地和 Jenkins 均已验证源码、格式、编译和测试通过。正式双平台包尚未生成。Jenkins 的第 3、4、5 次构建都在 macOS codesign --timestamp 阶段失败，错误为 A timestamp was expected but was not found。本机改用无时间戳签名后，Apple 公证又返回 401 Invalid credentials，所以没有把未公证包发布到 GitHub 或 Gitee，也没有把它标成正式版本。

## 改动范围

- 仓库：/Volumes/Data/workspace/tool/roamkey/
- 分支：fix/macos-stale-modifiers-double-click
- 源码：input-capture/src/macos.rs
  - 解锁轮询强制重新启用事件 tap。
  - 已解锁时重建边界后发送 Unlocked，重置对端锁定状态。
- 版本与文档：Cargo.toml、Cargo.lock、README.md、docs/GUIDE.md、docs/readme/README.zh-CN.md、roamkey/CHANGELOG.md、build-aux/com.roamkey.RoamKey.metainfo.xml。
- 提交：63d86b6a3ba4fac8c5d7c3d2726b84b0f4a03af5。
- Jenkins：任务 https://jk.suconnect.com/job/xanto-packaging/job/roamkey-packaging-0.19.4/，已执行 #1 至 #5。#1 为旧提交参数错误，#2 至 #5 的源码测试和 bundle 通过，#2 至 #5 的正式签名或外部服务阶段失败。
- 工作区之外的位置：Jenkins 任务配置已创建并更新。没有修改服务器文件、数据库或设备系统设置。
- 本地临时产物：target/packages/RoamKey-0.19.4-macos-arm64-no-notary.dmg 和其 ZIP 仅用于现场验证，未提交。临时无时间戳脚本已删除。
- Gitee：本地已配置远端 gitee，推送因当前环境没有可用 Gitee 凭据而未完成。

## 需要你动手的事项

1. 在 Jenkins 凭据库更新 xanto-apple-password。该值是 Apple Developer 账号生成的 app-specific password，属于密钥，获取位置是 appleid.apple.com。当前本机 .env 的 APPLE_PASSWORD 已被 Apple 返回 401 Invalid credentials，不更新就无法公证正式 macOS 包。
2. 核对 Jenkins 凭据 xanto-apple-id。它是 Apple Developer 账号邮箱，属于账号配置，不是仓库密钥。应与生成 app-specific password 的 Apple 账号一致。
3. 核对 Jenkins 凭据 xanto-apple-team-id。它是 Apple Developer Team ID，示例格式为 10 位字符。应与 Developer ID Application 证书的团队一致。
4. 如果要在本机重试，更新 /Users/liuhonglei/workspace/ai/xanto-ai/.env 中的 APPLE_ID、APPLE_TEAM_ID、APPLE_PASSWORD。这三个值只在本机环境使用，均不要提交到仓库。缺失或过期时本机公证会返回 401。
5. 无需数据库迁移、无需数据迁移、无需新增应用运行配置。源码修复只改变解锁状态恢复流程，缺少任何新配置时不会影响编译，但正式签名会继续被外部凭据阻断。

## 上线步骤

1. 在 Jenkins 凭据库更新并保存 xanto-apple-password，确认 Apple ID、Team ID 和证书团队一致。
2. 在 https://jk.suconnect.com/job/xanto-packaging/job/roamkey-packaging-0.19.4/ 重新触发构建，参数固定为 RELEASE_VERSION=0.19.4、SOURCE_REF=fix/macos-stale-modifiers-double-click、SOURCE_COMMIT=63d86b6a3ba4fac8c5d7c3d2726b84b0f4a03af5。
3. 等待 Jenkins 返回 SUCCESS，并确认日志包含 macOS notarization accepted、staple/validate、Windows Authenticode 签名和归档两个安装包。
4. 下载 Jenkins 归档的 macOS DMG 和 Windows 安装器，复算 SHA-256。确认文件名、版本和提交一致后，再创建 GitHub v0.19.4 发布并上传两个包。
5. 更新 GitHub update-feed 中的 0.19.4 条目。Gitee 发布需要先补齐 Gitee 账号凭据，再单独推送和核对下载。
6. 在 Mac Studio、Mac mini 和 Windows 设备逐台退出旧版 RoamKey、安装正式包并重启应用。Mac mini 应在桌面已解锁时不再立即锁定，鼠标移入后应显示远程鼠标。

## 怎么验证

- 已通过 cargo test -p roamkey-input-capture，结果为 184 passed; 0 failed; 1 ignored。
- 已通过 cargo test -p roamkey --lib，结果为 1122 passed; 0 failed。
- 已通过 cargo fmt --all -- --check 和 git diff --check。
- Jenkins #3、#4、#5 均实际检出 63d86b6a3ba4fac8c5d7c3d2726b84b0f4a03af5，cargo clippy、cargo test --workspace 和 macOS bundle 生成通过。
- Jenkins #3 失败于 libcairo.2.dylib 的时间戳，#4 失败于 libpcre2-8.0.dylib 的时间戳，#5 失败于 libcairo.2.dylib 的时间戳。
- 本机临时签名试验完成了 Developer ID 签名和 codesign --verify --deep --strict，随后 xcrun notarytool 返回 401 Invalid credentials。该包没有公证和时间戳，因此只作为现场测试候选。
- 本地测试候选包为 target/packages/RoamKey-0.19.4-macos-arm64-no-notary.dmg，SHA-256 为 f5f8a1190c5856e622f8e90c757d6a16a3f74c0cb794686799bb07ffe58f0296，大小为 6,344,739 字节。
- 正式 GitHub/Gitee v0.19.4 发布、Windows 正式安装器、三台设备安装和 Mac mini 现场复测均未完成。

## 怎么退回去

- 源码回退可对提交 63d86b6a3ba4fac8c5d7c3d2726b84b0f4a03af5 使用 git revert，会保留一个明确的回退提交。
- 不要使用覆盖整个工作区的还原命令，以免丢失现有 .xanto/ 或其他未提交改动。
- 本地测试候选包可以直接删除，不影响源码和 Jenkins。它没有公证，不能作为生产发布回退包。
- 没有数据库或持久化数据变更，不存在不可恢复的数据回退。

## 关键决定

- 选择在解锁轮询和边界重建两条路径都发送解锁状态，避免只依赖 macOS 解锁通知。
- 保留正式包的时间戳和公证要求，不把无时间戳或未公证包伪装成生产版本。
- Jenkins 连续重试 3 次后，改用本机证书和凭据做诊断，确认问题同时包含 Apple TSA 网络不稳定和当前公证凭据无效。
- 未创建 GitHub/Gitee v0.19.4 发布，避免让设备自动更新到未完成签名验证的包。

## 风险与未完成

- 正式发布被 Apple app-specific password 无效和时间戳服务失败阻断。
- Windows 正式安装器尚未生成，不能进行双平台安装。
- Mac Studio、Mac mini 和 Windows 设备尚未安装 0.19.4，修复行为尚未做现场验收。
- Gitee 推送仍未完成。
- 直接连接 Mac Studio 的物理键盘、鼠标和 Mac mini 的锁定状态只能依赖用户现场描述，当前没有设备 SSH、屏幕共享或服务端日志核对证据。

## 证据

- GitHub 分支已包含提交 63d86b6a3ba4fac8c5d7c3d2726b84b0f4a03af5。
- Jenkins #3、#4、#5 的最终结果均为 FAILURE，失败日志均明确包含 A timestamp was expected but was not found。
- 本机无时间戳签名试验的最终日志明确包含 Error: HTTP status code: 401. Invalid credentials。
- 本机 app 的 codesign --verify --deep --strict 已通过，TeamIdentifier=K3JMLZ72QT，但没有 Timestamp 字段。
- 本地源码测试和格式检查均已通过。
## 人工补充
