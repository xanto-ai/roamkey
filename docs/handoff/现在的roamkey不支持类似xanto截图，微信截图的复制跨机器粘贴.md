<!-- xanto-handoff:begin task=449b3d87-dbda-4107-a11c-7cd8e32a328c -->
# 交接说明：修复 RoamKey 跨机器截图复制粘贴

- 更新时间：2026-12-29 10:59
- 涉及的仓库与分支：roamkey（fix/macos-stale-modifiers-double-click）
- 尚未说明的改动：12 项
- 改动记录：完整
- 文件名沿用任务最初的名称，与上面的任务名称不同

## 尚未说明的改动（12 项）

以下改动在正文里还没有提到：写明它们，或列为「无需动作」并写明理由。

- 配置项：`workspace.dependencies.input-capture.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.input-emulation.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.input-event.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-cli.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-gtk.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-i18n.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-ipc.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-proto.version`（`Cargo.toml`）（roamkey）
- 外部环境：$j_url 上的 `curl -ksS -u \""'$J_USER:$J_PASS" -b /tmp/jk.cookies -c /tmp/jk.cookies -H "$FI…`
- 外部环境：$j_url 上的 `curl -ksS -u \""'$J_USER:$J_PASS" -b /tmp/jk.cookies -c /tmp/jk.cookies -H "$FI…`
- 外部环境：$j_url 上的 `curl -ksS -u \""'$J_USER:$J_PASS" -b /tmp/jk.cookies -c /tmp/jk.cookies -H "$FI…`
- 外部环境：$j_url 上的 `curl -ksS -u \""'$J_USER:$J_PASS" -b /tmp/jk.cookies -c /tmp/jk.cookies -H "$FI…`
<!-- xanto-handoff:end -->

# 交接说明：修复 RoamKey 跨机器截图复制粘贴

## 结论与背景

实际工作超出任务标题：跨机器截图粘贴已随 0.19.3 发布，之后处理的是「成员机黑屏、重启或解锁后，主控鼠标移过去就像被锁住，成员机不出现鼠标」，对应版本 0.19.4。

- 根因已用成员机 MacBook Pro 的日志 `~/Library/Logs/RoamKey/roamkey.log`（无记录依据） 确认，同一台主控 `192.168.5.8` 四次触发，共 123 条记录：
  - 成员机显示器休眠时没有可放置鼠标的屏幕，于是不确认进入；主控要等确认才发输入，而唤醒屏幕只在收到输入时执行，双方互相等待。
  - 主控等待时一直占用键鼠，约 5 秒放弃后，鼠标稍动又立刻被占用，所以感觉一直锁住。
  - 主控只记住最近一台「被告知已锁定」的成员机，较早的一台可能一直收不到解锁。
- 修复：进入请求会点亮成员机屏幕；主控最多 5 秒归还键鼠，之后 2 秒内不再占用；解锁会重复通知到每台成员机确认为止。
- 更正之前的两处判断：
  - 日志 `2026-12-29T12:00:35Z` 的 `host locked` 出自 MacBook Pro 本机，不能证明 Mac Studio 当时锁屏。
  - 提交 `63d86b6a3ba4fac8c5d7c3d2726b84b0f4a03af5` 不会清除对端的锁定状态，只修复主控自己停在锁定状态的问题。
- Mac mini 与 Mac Studio 拒绝远程登录，没有看到它们自己的日志。Mac mini 属于同一原因，是根据相同主控、相同现象推断的，需实机确认。

## 改动范围

- 仓库 `/Volumes/Data/workspace/tool/roamkey`，分支 `fix/macos-stale-modifiers-double-click`，已推送到 GitHub 和 Gitee 的 `xanto-ai/roamkey` 同名分支（Gitee 用本机 `/Users/liuhonglei/workspace/ai/xanto-ai/.env` 的 `GITEE_TOKEN` 推送，未写入仓库或钥匙串）：
  - `6bb8e930`：修复本身，涉及 `roamkey/src/capture.rs`、`roamkey/src/emulation.rs`（仅测试）、`input-emulation/src/lib.rs`、`input-emulation/src/macos.rs`、`input-capture/src/macos.rs`，以及 `docs/GUIDE.md`、`roamkey/CHANGELOG.md`、`specs/018-unlock-entry-recovery/`。
  - `f803a57b32a4c9a1788f7f482e73a1e7038ee9e7`：`scripts/package-macos.sh` 签名失败时最多尝试 5 次。
  - `0c46848962119cd379eaa931cf4d9efab5a44464`：`scripts/package-macos.sh` 公证和装订遇到断网时最多尝试 5 次。
  - 之前的提交 `a8ae7e46`、`63d86b6a`：周期性重新启用输入捕获，版本号升到 0.19.4。
  - 推送时一并带上了官网自动发文提交 `7d5793b7`，它不是本任务的改动。
- 外部环境：Jenkins 任务 `https://jk.suconnect.com/job/xanto-packaging/job/roamkey-packaging-0.19.4/`，由之前的会话创建，本次只触发了第 8 至 10 次构建，没有改任务配置和凭据。任务里的脚本是独立副本，与仓库 `ci/jenkins/Jenkinsfile.roamkey-release` 只差版本号和工作目录。

## 需要你动手的事项

1. 在 Mac Studio、Mac mini、Windows 设备和这台 MacBook Pro 上安装 0.19.4（见「上线步骤」）。Mac mini 负责点亮屏幕，Mac Studio 负责归还键鼠，两台都要装，否则只有一半效果。
2. Apple 凭据无需更换。之前说明里「必须更新 `xanto-apple-password`」不成立：2026-12-29 用 `/Users/liuhonglei/workspace/ai/xanto-ai/.env` 的 `APPLE_ID`、`APPLE_TEAM_ID`、`APPLE_PASSWORD` 查询公证记录成功。
3. 登录 SimplySign Desktop（见「上线步骤」第 5 步），否则 Windows 安装包无法签名，0.19.4 不能发布。
4. 更新签名的备用私钥在 MacBook Pro 的 `/tmp/roamkey-reserve-0.19.3.key`，系统可能清理该目录。请复制到离线 U 盘后删除原文件；它与主密钥同时丢失时，已安装的 RoamKey 将无法再自动更新。

配置项：

- `Cargo.toml` 的 `workspace.package.version`，以及 `workspace.dependencies` 下 `input-event`、`input-capture`、`input-emulation`、`roamkey-proto`、`roamkey-i18n`、`roamkey-ipc`、`roamkey-cli`、`roamkey-gtk` 的 `version`：无需动作，发版时统一从 0.19.3 改为 0.19.4，随代码生效，不分环境，不是密钥。
- `SIGN_RETRY_DELAY`（环境变量，`scripts/package-macos.sh` 读取）：无需动作，签名重试的基础等待秒数，默认 5，缺失时用默认值，不是密钥，只在测试时改小。
- `NOTARY_RETRY_DELAY`（环境变量，`scripts/package-macos.sh` 读取）：无需动作，公证和装订重试的基础等待秒数，默认 15，缺失时用默认值，不是密钥，只在测试时改小。
- Jenkins 上的 `curl` 请求：无需动作，是触发构建和读取日志，不改变服务器配置。没有数据库变更。

## 上线步骤

1. 取 macOS 安装包 `/Volumes/Data/workspace/tool/roamkey/target/packages/RoamKey-0.19.4-macos-arm64.dmg`（在 MacBook Pro 本机，未入库），执行 `shasum -a 256`，应为 `cb2acbbb3965d528cc8f7db74a5c053aac2465569c66c492fa7ff13df5176a6c`。
2. 在 Mac mini 退出 RoamKey，安装该 DMG 并启动，应看到版本 0.19.4。
3. 在 Mac Studio 同样安装，应看到两台重新连接。
4. 按「怎么验证」在两台 Mac 上确认，再给 MacBook Pro 安装。
5. 生成双平台正式包：在 Jenkins Windows 节点 `xanto-packaging-windows-x64` 的桌面登录 SimplySign Desktop，再用 `RELEASE_VERSION=0.19.4`、`SOURCE_REF=fix/macos-stale-modifiers-double-click`、`SOURCE_COMMIT=<分支最新提交>` 触发构建，应看到 SUCCESS 和两个归档安装包。构建期间不要向该分支推送。
6. 用同一次构建的两个安装包，在 GitHub 和 Gitee 创建 `v0.19.4` 发布，标签指向打包所用的提交；再运行 `scripts/release-update.py publish` 更新 GitHub 上的更新信息，应看到 `RoamKey 0.19.4 is published.`。Jenkins 任务没有发布步骤，不会自动完成这一步。用户已于 2026-12-29 同意发布，尚未执行。

## 怎么验证

- 让 Mac mini 息屏或锁屏，从 Mac Studio 把鼠标移过去：数秒内屏幕点亮并出现鼠标（未验证）。
- 退出 Mac mini 上的 RoamKey，再把鼠标移过去：Mac Studio 的键鼠最多 5 秒恢复，并且能移开（未验证）。
- 重启 Mac mini 并登录后、重启 Mac Studio 的 RoamKey 后，各跨屏一次，都应正常（未验证）。
- 仍有问题时，取两台 Mac 的 `~/Library/Logs/RoamKey/roamkey.log`（无记录依据），在 Mac Studio 上搜索 `does not answer handover`，在 Mac mini 上搜索 `withholding Ack`。

## 怎么退回去

- 设备：重新安装 `https://github.com/xanto-ai/roamkey/releases/tag/v0.19.3`。协议没有变，新旧版本可以混用，设置和授权保留。
- 源码：对 `6bb8e930`、`f803a57b` 分别执行 `git revert`。
- 没有不可恢复的内容。

## 关键决定

- 由进入请求点亮屏幕，屏幕未亮时仍不确认，主控重复请求。没有采用「没屏幕也先确认」，那样鼠标位置会错，输入会落到未知位置。
- 沿用原有的 5 秒期限，给外接显示器留出点亮时间；放弃后只冷却 2 秒，兼顾能移开和能很快重试。
- 签名失败改为重试，没有去掉时间戳或公证。

## 风险与未完成

- Windows 安装包尚未产出。Jenkins 第 8 次构建因 `/Users/Shared` 磁盘空间不足失败，第 9 次因上传公证时断网失败，第 10 次的 macOS 部分全部通过，停在 Windows 签名：`signtool timed out; is SimplySign Desktop signed in?`。
- macOS 安装包是在 MacBook Pro 本机构建的，不是 Jenkins 产物。签名和公证的重试在 Jenkins 第 10 次构建中各触发 1 次并恢复成功，装订的重试只经过模拟验证。
- 四条路径由自动化测试覆盖，测试用模拟系统代替真实显示器；真机点亮屏幕和跨屏尚未验证。
- 0.19.4 没有创建 GitHub/Gitee 发布，本分支的代码在 GitHub 和 Gitee 都已推送。两个网站的最新公开版本都是 0.19.3（2026-12-29 已核对）。
- macOS 重启后首次登录之前 RoamKey 还没启动，无法从主控输入密码，这不在修复范围内。
- Mac Studio 每约 5 秒向 MacBook Pro 发起一次随即断开的文件传输连接（`tls handshake eof`），原因未查，与本问题无关。

## 证据

- 工作区全部单元测试程序：1861 通过，0 失败，1 个原有忽略项；其中 `roamkey-input-capture` 185，`roamkey` 库 1128。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo fmt --all -- --check`、`git diff --check` 通过。
- 新增测试覆盖四条路径，对应关系见 `specs/018-unlock-entry-recovery/acceptance.md`。临时去掉修复后，4 个关键测试均失败，恢复后通过。
- 签名重试用模拟的 `codesign` 验证：失败 2 次和 4 次后能成功，连续失败 5 次时报错退出。
- 2026-12-29 在提交 `f803a57b32a4c9a1788f7f482e73a1e7038ee9e7` 上再次执行 `cargo test -p roamkey-input-capture`（185 通过）、`cargo test -p roamkey --lib`（1128 通过）、`cargo fmt --all -- --check`、`git diff --check`，退出码均为 0。
- macOS 安装包由提交 `6d3f130aa80ad20eecd47c1eeb80b565908838da` 构建，代码与 `f803a57b` 相同，之后只改了本说明。DMG 和其中的应用均通过 `stapler`/`spctl`/`codesign --verify --deep --strict`，来源为 `Notarized Developer ID`，SHA-256 为 `cb2acbbb3965d528cc8f7db74a5c053aac2465569c66c492fa7ff13df5176a6c`。

## 人工补充
