<!-- xanto-handoff:begin task=449b3d87-dbda-4107-a11c-7cd8e32a328c -->
# 交接说明：修复 RoamKey 跨机器截图复制粘贴

- 更新时间：2026-12-29 21:13
- 涉及的仓库与分支：roamkey（fix/macos-stale-modifiers-double-click）
- 尚未说明的改动：15 项
- 改动记录：完整
- 文件名沿用任务最初的名称，与上面的任务名称不同

## 尚未说明的改动（15 项）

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
- 外部环境：$O 上的 `xanto@192.168.5.28`
- 外部环境：$O 上的 `suconnect@192.168.5.8`
- 外部环境：$O 上的 `xanto@192.168.5.28`
<!-- xanto-handoff:end -->

# 交接说明：修复 RoamKey 跨机器截图复制粘贴

## 结论与背景

实际工作超出任务标题：跨机器截图粘贴已随 0.19.3 发布，之后处理的是「成员机黑屏、重启或解锁后，主控鼠标移过去就像被锁住，成员机不出现鼠标」，对应版本 0.19.4。0.19.4 已于 2026-12-29 在 GitHub 和 Gitee 公开发布。0.19.4 没有解决 Mac mini 的问题；真正原因已于同日登录 Mac mini 查明并现场处理，永久修复已写好，尚未发布。

- 根因已用成员机 MacBook Pro 的日志 `~/Library/Logs/RoamKey/roamkey.log`（无记录依据） 确认，同一台主控 `192.168.5.8` 四次触发，共 123 条记录：
  - 成员机显示器休眠时没有可放置鼠标的屏幕，于是不确认进入；主控要等确认才发输入，而唤醒屏幕只在收到输入时执行，双方互相等待。
  - 主控等待时一直占用键鼠，约 5 秒放弃后，鼠标稍动又立刻被占用，所以感觉一直锁住。
  - 主控只记住最近一台「被告知已锁定」的成员机，较早的一台可能一直收不到解锁。
- 修复：进入请求会点亮成员机屏幕；主控最多 5 秒归还键鼠，之后 2 秒内不再占用；解锁会重复通知到每台成员机确认为止。
- 发布时另外发现并修复：0.19.3 的 Windows 安装包只有外层安装器有签名，装好的 `roamkey.exe` 没有签名，RoamKey 的更新检查会拒绝给它升级。0.19.4 的主程序和卸载程序都已签名。
- 更正之前的两处判断：
  - 日志 `2026-12-29T12:00:35Z` 的 `host locked` 出自 MacBook Pro 本机，不能证明 Mac Studio 当时锁屏。
  - 提交 `63d86b6a3ba4fac8c5d7c3d2726b84b0f4a03af5` 不会清除对端的锁定状态，只修复主控自己停在锁定状态的问题。
- Mac mini 的真正原因（与上面 MacBook Pro 的息屏原因不同，已用 Mac mini 的日志和进程时间确认）：
  - 2026-12-29 06:05:56（美东时间）Mac mini 黑屏，是 macOS 的显示服务 WindowServer 重启，电脑本身没有重启（已连续运行 23 天）。最后一次成功进入是 06:05:54。
  - RoamKey 的界面程序随之结束，但 2026-12-24 启动的后台进程（进程号 35003）留了下来，与显示服务的连接永久失效。此后 43863 次放置鼠标全部返回错误 268435459（`MACH_SEND_INVALID_DEST`），因此从不确认进入。
  - 重新打开 RoamKey 时，新的后台进程发现旧进程占着通信端口就退出了，界面一直在用旧进程。所以退出重进、安装 0.19.4 都没有效果，0.19.4 的代码从未在 Mac mini 上运行过。
- 永久修复：后台进程在启动它的界面程序消失后自行结束；RoamKey 启动时先结束遗留的后台进程；放置鼠标返回上述错误时后台进程退出，由界面程序重新启动。
- Mac mini 的第二个原因：UU远程 在真实显示器（坐标 0–960）右侧加了一块虚拟屏幕（960–2880），从右侧进入的鼠标落在虚拟屏幕上，点击有效但看不见。修复：有真实显示器时，RoamKey 忽略系统标为虚拟的屏幕；没有真实显示器，或虚拟屏幕与真实显示器镜像时照常使用。

## 改动范围

- 仓库 `/Volumes/Data/workspace/tool/roamkey`，分支 `fix/macos-stale-modifiers-double-click`，已推送到 GitHub 和 Gitee 的 `xanto-ai/roamkey` 同名分支（Gitee 用本机 `/Users/liuhonglei/workspace/ai/xanto-ai/.env` 的 `GITEE_TOKEN` 推送，未写入仓库或钥匙串）：
  - `6bb8e930`：修复本身，涉及 `roamkey/src/capture.rs`、`roamkey/src/emulation.rs`（仅测试）、`input-emulation/src/lib.rs`、`input-emulation/src/macos.rs`、`input-capture/src/macos.rs`，以及 `docs/GUIDE.md`、`roamkey/CHANGELOG.md`、`specs/018-unlock-entry-recovery/`。
  - `f803a57b32a4c9a1788f7f482e73a1e7038ee9e7`：`scripts/package-macos.sh` 签名失败时最多尝试 5 次。
  - `0c46848962119cd379eaa931cf4d9efab5a44464`：`scripts/package-macos.sh` 公证和装订遇到断网时最多尝试 5 次。
  - `edb99a7e3bd07fa75dc96f6b1fd779b5cf920a56`：0.19.4 的打包和发布提交。`scripts/package-windows.sh` 增加 `--repack`，`ci/jenkins/Jenkinsfile.roamkey-release` 改为先在 Windows 签主程序和卸载程序，回到 macOS 打包，再签安装器；同时更新 `RELEASING.md`、`roamkey/CHANGELOG.md`。
  - 之前的提交 `a8ae7e46`、`63d86b6a`：周期性重新启用输入捕获，版本号升到 0.19.4。
  - `29e81988f196b7c657ebf282298fc4f8962744f5`：Mac mini 问题的永久修复，尚未随版本发布，涉及 `roamkey/src/macos_session.rs`（新增）、`roamkey/src/main.rs`、`roamkey/src/lib.rs`、`roamkey/src/emulation.rs`、`input-emulation/src/error.rs`、`input-emulation/src/macos.rs`、`roamkey/CHANGELOG.md`。
  - 提交标题为「macOS 上忽略看不见的虚拟屏幕」：第二个原因的修复，尚未随版本发布，涉及 `input-event/src/macos_display.rs`（新增）、`input-event/src/lib.rs`、`input-event/Cargo.toml`（新增依赖 `core-foundation`、`core-graphics`、`libc`，工作区原本已在使用，无需动作）、`Cargo.lock`、`input-capture/src/macos.rs`、`input-emulation/src/macos.rs`。
  - 推送时一并带上了官网自动发文提交 `7d5793b7`，它不是本任务的改动。
- 外部环境：
  - Mac mini（`xanto@192.168.5.28`，用户授权登录）：结束了旧后台进程 35003 并重新打开 RoamKey，日志备份在该机 `~/roamkey-diag-20261229/`。另把 UU远程 的虚拟屏幕设为与真实显示器镜像，仅本次登录有效；撤销方法是在「系统设置 → 显示器」里把它改回扩展显示，或注销重新登录。Mac Studio（`suconnect@192.168.5.8`）只读取了日志和状态。由 AI 说明，平台未核对。
  - Jenkins 任务 `https://jk.suconnect.com/job/xanto-packaging/job/roamkey-packaging-0.19.4/`：触发了第 8 至 12 次构建，并替换了任务内的流水线脚本。
  - GitHub `xanto-ai/roamkey`：新建标签和发布 `v0.19.4`，替换预发布 `update-feed` 里的更新信息 `roamkey-update.json`。
  - Gitee `xanto-ai/roamkey`：新建标签和发布 `v0.19.4`。
  - GitHub 和 Gitee 的 `main`：代码仍停在 0.19.2，与本分支历史不同，没有合并。只在其上增加一个文档提交，把 `README.md`、`docs/readme/README.zh-CN.md`、`docs/GUIDE.md` 更新为 0.19.4 的内容，因为仓库首页显示的是 `main` 的 README。

## 需要你动手的事项

1. 在 Mac Studio、Mac mini、Windows 设备和 MacBook Pro 上安装 0.19.4（见「上线步骤」）。Mac mini 负责点亮屏幕，Mac Studio 负责归还键鼠，两台都要装，否则只有一半效果。0.19.2 以及 Windows 上的 0.19.3 不能自动升级，必须手动安装。
2. Apple 凭据无需更换。之前说明里「必须更新 `xanto-apple-password`」不成立：2026-12-29 用 `/Users/liuhonglei/workspace/ai/xanto-ai/.env` 的 `APPLE_ID`、`APPLE_TEAM_ID`、`APPLE_PASSWORD` 查询公证记录成功。
3. 更换曾在对话里明文发送的 Gitee 账号密码，以及 Gitee、GitHub 的 OAuth 应用密钥：在两个网站各自的账号设置和应用设置里操作。本次发布没有使用它们；不更换则看得到对话记录的人可以使用。
4. 更新签名的备用私钥在 MacBook Pro 的 `/tmp/roamkey-reserve-0.19.3.key`，系统可能清理该目录。请复制到离线 U 盘后删除原文件；它与主密钥同时丢失时，已安装的 RoamKey 将无法再自动更新。

配置项：

- `Cargo.toml` 的 `workspace.package.version`，以及 `workspace.dependencies` 下 `input-event`、`input-capture`、`input-emulation`、`roamkey-proto`、`roamkey-i18n`、`roamkey-ipc`、`roamkey-cli`、`roamkey-gtk` 的 `version`：无需动作，发版时统一从 0.19.3 改为 0.19.4，随代码生效，不分环境，不是密钥。
- `SIGN_RETRY_DELAY`（环境变量，`scripts/package-macos.sh` 读取）：无需动作，签名重试的基础等待秒数，默认 5，缺失时用默认值，不是密钥，只在测试时改小。
- `NOTARY_RETRY_DELAY`（环境变量，`scripts/package-macos.sh` 读取）：无需动作，公证和装订重试的基础等待秒数，默认 15，缺失时用默认值，不是密钥，只在测试时改小。
- Jenkins 任务 `roamkey-packaging-0.19.4` 的流水线脚本（直接在服务器上修改）：无需动作。
  - 改了什么：Windows 部分改为上述三步签名，删掉「没有 makensis 时直接使用未签名安装包」的做法。
  - 备份：MacBook Pro 的 `/tmp/jk_cfg_before.xml`，系统可能清理。
  - 仓库对应文件：`ci/jenkins/Jenkinsfile.roamkey-release`，只差版本号和工作目录。
  - 与远程实际状态：已核对，写入后读回一致。由 AI 说明，平台未核对。
- 其他对 Jenkins 的 `curl` 请求：无需动作，是触发构建和读取日志、安装包。没有数据库变更。

## 上线步骤

1. 在 Mac mini 退出 RoamKey，从 `https://github.com/xanto-ai/roamkey/releases/tag/v0.19.4` 或 `https://gitee.com/xanto-ai/roamkey/releases/tag/v0.19.4` 下载 `RoamKey-0.19.4-macos-arm64.dmg`，拖入「应用程序」覆盖旧版并启动，应看到版本 0.19.4。
2. 在 Mac Studio 同样安装，应看到两台重新连接。
3. 在 Windows 设备下载并运行 `RoamKey-0.19.4-windows-x64-setup.exe`，应看到版本 0.19.4。
4. 在 MacBook Pro 同样安装 DMG，应看到版本 0.19.4。
5. 按「怎么验证」在两台 Mac 上确认。

## 怎么验证

- 让 Mac mini 息屏或锁屏，从 Mac Studio 把鼠标移过去：数秒内屏幕点亮并出现鼠标（未验证）。
- 退出 Mac mini 上的 RoamKey，再把鼠标移过去：Mac Studio 的键鼠最多 5 秒恢复，并且能移开（未验证）。
- 重启 Mac mini 并登录后、重启 Mac Studio 的 RoamKey 后，各跨屏一次，都应正常（未验证）。
- 仍有问题时，取两台 Mac 的 `~/Library/Logs/RoamKey/roamkey.log`（无记录依据），在 Mac Studio 上搜索 `does not answer handover`，在 Mac mini 上搜索 `withholding Ack`。

## 怎么退回去

- 停止向用户推送 0.19.4：`scripts/release-update.py withdraw --version 0.19.4`，运行时用 `--channels-file` 指定只含 GitHub 更新信息的渠道文件（未验证）。已升级的电脑不会降级，0.19.4 这个版本号也不能再次发布，这一点不可恢复。
- 设备：重新安装 `https://github.com/xanto-ai/roamkey/releases/tag/v0.19.3`。协议没有变，新旧版本可以混用，设置和授权保留。
- 源码：对 `6bb8e930`、`f803a57b`、`0c468489`、`edb99a7e` 分别执行 `git revert`。

## 关键决定

- 由进入请求点亮屏幕，屏幕未亮时仍不确认，主控重复请求。没有采用「没屏幕也先确认」，那样鼠标位置会错，输入会落到未知位置。
- 沿用原有的 5 秒期限，给外接显示器留出点亮时间；放弃后只冷却 2 秒，兼顾能移开和能很快重试。
- 签名失败改为重试，没有去掉时间戳或公证。
- 第 11 次构建虽然成功，但主程序没有签名，没有发布，改好流水线后用第 12 次构建发布。
- 标签直接打在打包提交上，没有合并 `main`，与 0.19.3 的做法一致。因此每次发布后要单独更新 `main` 上的 README 下载地址。

## 风险与未完成

- 用户已确认 Mac mini 上能看到鼠标（2026-12-29）。退出重进、重启后解锁、主控重启后重连三种情况还没有逐项在真机确认。
- 0.19.4 不区分虚拟屏幕，靠镜像临时避开：注销、重启或 UU远程 重新创建虚拟屏幕后，看不到鼠标的问题可能重现，修复要等新版本发布。
- 忽略虚拟屏幕后，从另一台电脑过来的鼠标到不了虚拟屏幕，本机鼠标和 UU远程 不受影响。AirPlay 屏幕保留；Sidecar（用 iPad 作第二屏）是否带 AirPlay 标记没有设备可测（未验证），若没有，鼠标将到不了 iPad。
- 永久修复发布之前，如果 Mac mini 再次黑屏并要求登录，无法进入的问题会重现；临时办法是在「活动监视器」里结束所有 `roamkey` 进程再打开 RoamKey。
- 永久修复没有在真实的 WindowServer 重启中验证，因为那会注销用户并关闭所有程序。
- 四条路径由自动化测试覆盖，测试用模拟系统代替真实显示器。
- 0.19.4 是在真机确认之前公开的。如果真机仍有问题，需要修复后再发更高版本。
- Windows 上的 0.19.3 用户不会自动收到升级，只能手动安装。
- Jenkins 仍没有自动发布步骤，本次由 AI 运行 `scripts/release-update.py` 发布；`specs/016-jenkins-release/spec.md` 里计划的这部分没有做。
- 更新信息只在 GitHub，`https://roamkey.ai/update/roamkey-update.json` 不存在；访问不了 GitHub 的电脑收不到升级提示。
- macOS 重启后首次登录之前 RoamKey 还没启动，无法从主控输入密码，这不在修复范围内。
- Mac Studio 每约 5 秒向 MacBook Pro 发起一次随即断开的文件传输连接（`tls handshake eof`），原因未查，与本问题无关。

## 证据

- 工作区全部单元测试程序：1861 通过，0 失败，1 个原有忽略项；其中 `roamkey-input-capture` 185，`roamkey` 库 1128。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo fmt --all -- --check`、`git diff --check` 通过。
- 新增测试覆盖四条路径，对应关系见 `specs/018-unlock-entry-recovery/acceptance.md`。临时去掉修复后，4 个关键测试均失败，恢复后通过。
- 永久修复用真实程序验证：界面进程被强制结束后，没有修复的后台进程继续运行（重现问题），有修复的约 2 秒内结束。新增 5 个自动化测试。
- 虚拟屏幕的修复在 Mac mini 上用真实的 UU远程 屏幕验证：恢复成扩展显示时，系统报告 2 块屏幕，RoamKey 只采用真实显示器；镜像时结果不变。测试后已恢复镜像。新增 4 个自动化测试。完整的新版本还没有装到 Mac mini。
- 签名重试用模拟的 `codesign` 验证：失败 2 次和 4 次后能成功，连续失败 5 次时报错退出。
- 2026-12-29 在发布提交 `edb99a7e3bd07fa75dc96f6b1fd779b5cf920a56` 的代码上再次执行 `cargo test -p roamkey-input-capture`（185 通过）、`cargo test -p roamkey --lib`（1128 通过）、`cargo fmt --all -- --check`、`git diff --check`，退出码均为 0。
- Jenkins 第 12 次构建由 `edb99a7e3bd07fa75dc96f6b1fd779b5cf920a56` 产出，结果 SUCCESS，下载后的 SHA-256 与 Jenkins 一致：
  - `RoamKey-0.19.4-macos-arm64.dmg`：`ce4cdef42fc4dd5ff36474d185a2b3596021da7dc54ac8aaccff92aa017e732b`，DMG 与应用均为 `Notarized Developer ID`，应用版本 0.19.4。
  - `RoamKey-0.19.4-windows-x64-setup.exe`：`f6a81beacf1c7eaa3ba63250f9240d867e5b2bee30242014791b2ce5a3095739`，安装器、主程序、卸载程序在 Windows 节点均为签名并验证成功；解开安装包后确认主程序带签名。
- 发布时从 GitHub 和 Gitee 的公开地址重新下载了全部 4 个文件，与本地一致。
- `scripts/release-update.py publish` 输出 `RoamKey 0.19.4 is published.`；随后 `verify` 全部为 `ok`，更新信息编号为 2，提供 0.19.4 和 0.19.3。

## 人工补充
