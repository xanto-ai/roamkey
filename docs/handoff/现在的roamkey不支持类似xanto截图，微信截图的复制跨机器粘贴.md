<!-- xanto-handoff:begin task=449b3d87-dbda-4107-a11c-7cd8e32a328c -->
# 交接说明：修复 RoamKey 跨机器截图复制粘贴

- 更新时间：2026-12-30 02:22
- 涉及的仓库与分支：roamkey（fix/macos-stale-modifiers-double-click）
- 尚未说明的改动：21 项
- 改动记录：完整
- 文件名沿用任务最初的名称，与上面的任务名称不同

## 尚未说明的改动（21 项）

以下改动在正文里还没有提到：写明它们，或列为「无需动作」并写明理由。

- 配置项：`workspace.dependencies.input-capture.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.input-emulation.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.input-event.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-cli.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-gtk.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-i18n.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-ipc.version`（`Cargo.toml`）（roamkey）
- 配置项：`workspace.dependencies.roamkey-proto.version`（`Cargo.toml`）（roamkey）
- 配置项：`target.cfg(target_os = "macos").dependencies.core-graphics.features`（`input-event/Cargo.toml`）（roamkey）
- 外部环境：$j_url 上的 `curl -ksS -u \""'$J_USER:$J_PASS" -b /tmp/jk.cookies -c /tmp/jk.cookies -H "$FI…`
- 外部环境：$j_url 上的 `curl -ksS -u \""'$J_USER:$J_PASS" -b /tmp/jk.cookies -c /tmp/jk.cookies -H "$FI…`
- 外部环境：$j_url 上的 `curl -ksS -u \""'$J_USER:$J_PASS" -b /tmp/jk.cookies -c /tmp/jk.cookies -H "$FI…`
- 外部环境：$j_url 上的 `curl -ksS -u \""'$J_USER:$J_PASS" -b /tmp/jk.cookies -c /tmp/jk.cookies -H "$FI…`
- 外部环境：$O 上的 `xanto@192.168.5.28`
- 外部环境：$O 上的 `suconnect@192.168.5.8`
- 外部环境：$O 上的 `xanto@192.168.5.28`
- 外部环境：$O 上的 `xanto@192.168.5.28`
- 外部环境：$O 上的 `xanto@192.168.5.28`
- 外部环境：$O 上的 `suconnect@192.168.5.8`
- 外部环境：$O 上的 `xanto@192.168.5.28`
- 外部环境：$O 上的 `suconnect@192.168.5.8`
<!-- xanto-handoff:end -->

# 交接说明：修复 RoamKey 跨机器截图复制粘贴

## 结论与背景

实际工作超出任务标题：跨机器截图粘贴已随 0.19.3 发布，之后处理的是「成员机黑屏、重启或解锁后，主控鼠标移过去就像被锁住，成员机不出现鼠标」，对应版本 0.19.4。0.19.4 没有解决 Mac mini 的问题，真正的两个原因已在 0.19.5 修复。0.19.5 已于 2026-12-29 在 GitHub 和 Gitee 公开发布，发布前在 Mac mini 真机验证通过。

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

- 2026-12-30 按用户要求，软件升级改为按网络情况选择 GitHub 或 Gitee。原来只有下载安装包会自动选较快的一个，检查新版不问 Gitee，打不开 GitHub 的电脑不知道有新版。现在两边同时问，先回答的算数，任意一个能访问就能完成升级。代码已完成并推送，**还没有随任何版本发布**；0.19.5 及更早的版本没有这个能力。
- 2026-12-30 排查用户报告的两个问题，代码已修复并推送，**还没有发布**：
  - 从 Mac Studio 的键盘在 MacBook Pro 上打字时，Windows App 里 Shift+8 变成 8，搜狗输入法切换偶尔失灵。两者同一个原因：RoamKey 转发 Shift 等键时先发一个键码为 0 的事件，也不标明左右键。Windows App 只看左右键标记；搜狗遇到键码 0 只能与上次状态比较来猜，状态过时就会漏掉，随后的正确事件又被它当成重复丢弃。
  - UU远程 连 Windows 时能点击，但鼠标时有时无：原因在 UU远程 的「智能鼠标」模式。它跟随 Windows 是否显示鼠标，Windows 隐藏鼠标时，UU远程 也隐藏本机鼠标（依据是 UU远程 4.48.4 程序内的提示文字，没有现场抓到隐藏的那一刻）。Windows 常见的隐藏情形是没接鼠标或正在打字（推断）。没有改代码。
- 2026-12-30 按用户要求做了 0.19.6 的本机正式包（已签名、已公证），只装在 MacBook Pro 上供测试，**没有公开发布**。

## 改动范围

- 仓库 `/Volumes/Data/workspace/tool/roamkey`，分支 `fix/macos-stale-modifiers-double-click`，已推送到 GitHub 和 Gitee 的 `xanto-ai/roamkey` 同名分支（Gitee 用本机 `/Users/liuhonglei/workspace/ai/xanto-ai/.env` 的 `GITEE_TOKEN` 推送，未写入仓库或钥匙串）：
  - `6bb8e930`：修复本身，涉及 `roamkey/src/capture.rs`、`roamkey/src/emulation.rs`（仅测试）、`input-emulation/src/lib.rs`、`input-emulation/src/macos.rs`、`input-capture/src/macos.rs`，以及 `docs/GUIDE.md`、`roamkey/CHANGELOG.md`、`specs/018-unlock-entry-recovery/`。
  - `f803a57b32a4c9a1788f7f482e73a1e7038ee9e7`：`scripts/package-macos.sh` 签名失败时最多尝试 5 次。
  - `0c46848962119cd379eaa931cf4d9efab5a44464`：`scripts/package-macos.sh` 公证和装订遇到断网时最多尝试 5 次。
  - `edb99a7e3bd07fa75dc96f6b1fd779b5cf920a56`：0.19.4 的打包和发布提交。`scripts/package-windows.sh` 增加 `--repack`，`ci/jenkins/Jenkinsfile.roamkey-release` 改为先在 Windows 签主程序和卸载程序，回到 macOS 打包，再签安装器；同时更新 `RELEASING.md`、`roamkey/CHANGELOG.md`。
  - 之前的提交 `a8ae7e46`、`63d86b6a`：周期性重新启用输入捕获，版本号升到 0.19.4。
  - `29e81988f196b7c657ebf282298fc4f8962744f5`：Mac mini 第一个原因的修复，已随 0.19.5 发布，涉及 `roamkey/src/macos_session.rs`（新增）、`roamkey/src/main.rs`、`roamkey/src/lib.rs`、`roamkey/src/emulation.rs`、`input-emulation/src/error.rs`、`input-emulation/src/macos.rs`、`roamkey/CHANGELOG.md`。
  - 提交标题为「macOS 上忽略看不见的虚拟屏幕」：第二个原因的修复，已随 0.19.5 发布，涉及 `input-event/src/macos_display.rs`（新增）、`input-event/src/lib.rs`、`input-event/Cargo.toml`（新增依赖 `core-foundation`、`core-graphics`、`libc`，工作区原本已在使用，无需动作）、`Cargo.lock`、`input-capture/src/macos.rs`、`input-emulation/src/macos.rs`。
  - `c116bbaf4de69b7a807bccea247f8cc825199598`：0.19.5 的打包和发布提交，只改版本号、下载地址和更新日志。
  - `2ff62dc1fe0f84d034e645c66b67db8d84f95e63`：检查新版也问 Gitee，尚未发布。涉及 `roamkey/src/update/keys.rs`、`roamkey/src/update/fetch.rs`（仅测试）、`scripts/release-update.py`、`scripts/test-release-update.py`、`scripts/packaging/update-channels.json`、18 种语言的 `roamkey-i18n/locales/*/update.ftl`、`docs/GUIDE.md`、`RELEASING.md`、`DOC.md`、`roamkey/CHANGELOG.md`、`specs/015-group-auto-update/`。
  - `1ab75aa222f5975ede9ba12211031c14f5aa35ac`：转发的修饰键与真实键盘一致，尚未发布。涉及 `input-emulation/src/macos.rs`、`roamkey/CHANGELOG.md`。
  - `fbbbe35c`：版本号改为 0.19.6，只改 `Cargo.toml`、`Cargo.lock`。README 下载地址和更新日志的版本标题留到公开发布时再改。
  - 推送时一并带上了官网自动发文提交 `7d5793b7`，它不是本任务的改动。
- 外部环境：
  - Jenkins 新建任务 `https://jk.suconnect.com/job/xanto-packaging/job/roamkey-packaging-0.19.5/`，由 0.19.4 的任务复制，只改版本号；流水线与仓库 `ci/jenkins/Jenkinsfile.roamkey-release` 一致（已核对，由 AI 说明，平台未核对）。第 1 次构建成功。
  - GitHub、Gitee 新建标签和发布 `v0.19.5`，GitHub 的更新信息改为编号 3。
  - Gitee `xanto-ai/roamkey` 新建分支 `update-info`，只放更新信息 `roamkey-update.json` 和一份说明，不含源代码。内容与 GitHub 上的编号 3 相同。地址写在程序里，不要删除这个分支。
  - MacBook Pro：`/Applications/RoamKey.app` 换成 0.19.6，原 0.19.5 保留在 `/Applications/RoamKey.app.0.19.5-old`。
  - Mac mini（`xanto@192.168.5.28`，用户授权登录）：结束了旧后台进程 35003 并重新打开 RoamKey，日志备份在该机 `~/roamkey-diag-20261229/`。已从 0.19.4 升级到 0.19.5，旧版应用备份为 `~/roamkey-diag-20261229/RoamKey-0.19.4.app.bak`（无记录依据）。UU远程 的虚拟屏幕曾临时设为镜像，现已恢复为扩展显示。Mac Studio（`suconnect@192.168.5.8`）读取了日志和状态，并触发了「全部升级」。由 AI 说明，平台未核对。
  - Jenkins 任务 `https://jk.suconnect.com/job/xanto-packaging/job/roamkey-packaging-0.19.4/`：触发了第 8 至 12 次构建，并替换了任务内的流水线脚本。
  - GitHub `xanto-ai/roamkey`：新建标签和发布 `v0.19.4`，替换预发布 `update-feed` 里的更新信息 `roamkey-update.json`。
  - Gitee `xanto-ai/roamkey`：新建标签和发布 `v0.19.4`。
  - GitHub 和 Gitee 的 `main`：代码仍停在 0.19.2，与本分支历史不同，没有合并。只在其上增加一个文档提交，把 `README.md`、`docs/readme/README.zh-CN.md`、`docs/GUIDE.md` 先后更新为 0.19.4、0.19.5 的内容，因为仓库首页显示的是 `main` 的 README。

## 需要你动手的事项

1. 在 Windows 设备（`xanto`，`192.168.5.10`）上手动安装 0.19.5（见「上线步骤」）。RoamKey 报告它的版本过旧，不能自动升级；三台 Mac 已全部升级到 0.19.5。不升级则 Windows 不会收到之后的自动更新。
2. Apple 凭据无需更换。之前说明里「必须更新 `xanto-apple-password`」不成立：2026-12-29 用 `/Users/liuhonglei/workspace/ai/xanto-ai/.env` 的 `APPLE_ID`、`APPLE_TEAM_ID`、`APPLE_PASSWORD` 查询公证记录成功。
3. 更换曾在对话里明文发送的 Gitee 账号密码，以及 Gitee、GitHub 的 OAuth 应用密钥：在两个网站各自的账号设置和应用设置里操作。本次发布没有使用它们；不更换则看得到对话记录的人可以使用。
4. 更新签名的备用私钥在 MacBook Pro 的 `/tmp/roamkey-reserve-0.19.3.key`，系统可能清理该目录。请复制到离线 U 盘后删除原文件；它与主密钥同时丢失时，已安装的 RoamKey 将无法再自动更新。
5. 在 MacBook Pro 上测试 0.19.6（见「怎么验证」），通过后决定是否公开发布。公开发布前要在 Windows 打包节点登录 SimplySign。不发布则其他用户得不到 Shift、输入法切换的修复，打不开 GitHub 的电脑也仍收不到升级提示；这类电脑第一次要手动安装 0.19.6。
6. 在 UU远程 连接 Windows 的窗口里，打开「外设」→「鼠标」→「鼠标模式」，把「智能鼠标」改成「使用主控端鼠标」（未验证）。不做则鼠标仍会时有时无。

配置项：

- `scripts/packaging/update-channels.json` 的 `feed` 新增一项 `gitee`（键 `name`、`type`、`repo`、`branch`、`api`、`url`）：无需动作。含义是更新信息在 Gitee 的位置，值为仓库 `xanto-ai/roamkey`、分支 `update-info`；不分环境，不是密钥；`url` 必须与 `roamkey/src/update/keys.rs` 里的地址一致，缺失时发布不会更新 Gitee 上的那一份，测试会报错。
- `RELEASE_GITEE_TOKEN`（环境变量，`scripts/release-update.py` 读取）：是密钥。以前只在启用 Gitee 下载点时需要，现在 `publish` 和 `withdraw` 都必须有。值取自 `/Users/liuhonglei/workspace/ai/xanto-ai/.env` 的 `GITEE_TOKEN`；缺失时脚本在改动任何内容之前停下。
- `Cargo.toml` 的 `workspace.package.version`，以及 `workspace.dependencies` 下 `input-event`、`input-capture`、`input-emulation`、`roamkey-proto`、`roamkey-i18n`、`roamkey-ipc`、`roamkey-cli`、`roamkey-gtk` 的 `version`：无需动作，发版时统一修改，先后为 0.19.4、0.19.5，随代码生效，不分环境，不是密钥。
- `SIGN_RETRY_DELAY`（环境变量，`scripts/package-macos.sh` 读取）：无需动作，签名重试的基础等待秒数，默认 5，缺失时用默认值，不是密钥，只在测试时改小。
- `NOTARY_RETRY_DELAY`（环境变量，`scripts/package-macos.sh` 读取）：无需动作，公证和装订重试的基础等待秒数，默认 15，缺失时用默认值，不是密钥，只在测试时改小。
- Jenkins 任务 `roamkey-packaging-0.19.4` 的流水线脚本（直接在服务器上修改）：无需动作。
  - 改了什么：Windows 部分改为上述三步签名，删掉「没有 makensis 时直接使用未签名安装包」的做法。
  - 备份：MacBook Pro 的 `/tmp/jk_cfg_before.xml`，系统可能清理。
  - 仓库对应文件：`ci/jenkins/Jenkinsfile.roamkey-release`，只差版本号和工作目录。
  - 与远程实际状态：已核对，写入后读回一致。由 AI 说明，平台未核对。
- 其他对 Jenkins 的 `curl` 请求：无需动作，是触发构建和读取日志、安装包。没有数据库变更。

## 上线步骤

1. 三台 Mac：已于 2026-12-30 从 Mac Studio 用「全部升级」完成，无需再做。
2. Windows 设备：从 `https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5` 或 `https://gitee.com/xanto-ai/roamkey/releases/tag/v0.19.5` 下载 `RoamKey-0.19.5-windows-x64-setup.exe` 并运行，应看到版本 0.19.5，并重新连接到 Mac Studio。
3. 按「怎么验证」逐项确认。

## 怎么验证

- 从 Mac Studio 把鼠标移到 Mac mini，鼠标应出现在真实显示器上（已验证）。
- 退出 Mac mini 上的 RoamKey 再打开，跨屏一次（已验证，见「证据」）。
- 重启 Mac mini 并登录后，跨屏一次（用户于 2026-12-30 确认已解决）。
- 重启 Mac Studio 的 RoamKey，重新连接后跨屏一次（用户于 2026-12-30 确认已解决）。
- 让 Mac mini 息屏或锁屏，再把鼠标移过去，数秒内屏幕点亮并出现鼠标（未验证）。
- MacBook Pro 已装好 0.19.6，用 Mac Studio 的键盘在 MacBook Pro 的 Windows App 里按 Shift+8，应得到星号；单按左 Shift 和右 Shift，搜狗应每次都切换中英文（取决于搜狗里启用的是哪个键）（未验证）。
- 仍有问题时，取两台 Mac 的 `~/Library/Logs/RoamKey/roamkey.log`（无记录依据），在 Mac Studio 上搜索 `does not answer handover`，在 Mac mini 上搜索 `withholding Ack`。

## 怎么退回去

- 停止向用户推送 0.19.5：`scripts/release-update.py withdraw --version 0.19.5`，运行时用 `--channels-file` 指定去掉 roamkey.ai 一项、保留 GitHub 和 Gitee 的渠道文件（未验证）。已升级的电脑不会降级，0.19.5 这个版本号也不能再次发布，这一点不可恢复。
- MacBook Pro 退回 0.19.5：退出 RoamKey，把 `/Applications/RoamKey.app` 移走，再把 `/Applications/RoamKey.app.0.19.5-old` 改名为 `RoamKey.app`（未验证）。测试通过后可删除这个旧版。
- 设备：重新安装 `https://github.com/xanto-ai/roamkey/releases/tag/v0.19.4`。协议没有变，新旧版本可以混用，设置和授权保留。
- 源码：对 `6bb8e930`、`f803a57b`、`0c468489`、`edb99a7e`、`29e81988`、`ce38de92`、`2ff62dc1`、`1ab75aa2` 中要撤销的提交按从新到旧执行 `git revert`（未验证）。
- 撤销 `2ff62dc1` 时，Gitee 的 `update-info` 分支可以留着：已发布的版本都不读它。发布 0.19.6 之后就不能再删。

## 关键决定

- 由进入请求点亮屏幕，屏幕未亮时仍不确认，主控重复请求。没有采用「没屏幕也先确认」，那样鼠标位置会错，输入会落到未知位置。
- 沿用原有的 5 秒期限，给外接显示器留出点亮时间；放弃后只冷却 2 秒，兼顾能移开和能很快重试。
- 有真实显示器时忽略虚拟屏幕，没有做成设置项；保留 AirPlay 屏幕和镜像中的虚拟屏幕，避免丢掉看得见的画面。
- 后台进程随界面程序结束，代价是界面程序意外崩溃时共享也会停止，重新打开即可恢复。
- 0.19.5 先装到 Mac mini 验证，再公开发布。
- 修饰键改为模仿真实键盘，每次变化只发一个事件，没有针对 Windows App 或搜狗做特殊处理，其他程序同样受益。
- Gitee 上的更新信息放在单独的分支里，没有用发布页附件：替换分支里的文件一步完成，附件要先删后传，中间会取不到。
- 没有做「选择 GitHub 或 Gitee」的设置项，由程序自动判断；没有去掉 roamkey.ai，等用户决定是否启用。
- 签名失败改为重试，没有去掉时间戳或公证。
- 第 11 次构建虽然成功，但主程序没有签名，没有发布，改好流水线后用第 12 次构建发布。
- 标签直接打在打包提交上，没有合并 `main`，与 0.19.3 的做法一致。因此每次发布后要单独更新 `main` 上的 README 下载地址。

## 风险与未完成

- 息屏后点亮还没有在 Mac mini 真机确认。
- 本机测试包与将来公开的 0.19.6 可能不是同一个文件；公开后 MacBook Pro 不会再提示升级到 0.19.6，需要手动重装一次才与公开版一致。
- 0.19.4 遗留的后台进程如果与新启动的 RoamKey 在同一次登录里，macOS 会认为 RoamKey 已经打开而拒绝再开（`open` 报错 -600）；在「活动监视器」结束 `roamkey` 进程或注销即可。0.19.5 不再留下这种进程。
- 忽略虚拟屏幕后，从另一台电脑过来的鼠标到不了虚拟屏幕，本机鼠标和 UU远程 不受影响。AirPlay 屏幕保留；Sidecar（用 iPad 作第二屏）是否带 AirPlay 标记没有设备可测（未验证），若没有，鼠标将到不了 iPad。
- 永久修复没有在真实的 WindowServer 重启中验证，因为那会注销用户并关闭所有程序。
- 四条路径由自动化测试覆盖，测试用模拟系统代替真实显示器。
- 官网 `https://roamkey.ai/` 仍提供 0.19.2 的下载，没有更新。
- Windows 上的 0.19.3 用户不会自动收到升级，只能手动安装。
- Jenkins 仍没有自动发布步骤，本次由 AI 运行 `scripts/release-update.py` 发布；`specs/016-jenkins-release/spec.md` 里计划的这部分没有做。
- 按网络选择 GitHub 或 Gitee 已完成但未发布；在那之前，访问不了 GitHub 的电脑仍收不到升级提示。没有在真的屏蔽了 GitHub 的网络里从旧版升级过（未验证）。
- Shift 和输入法的修复还没有在 Windows App、搜狗里实际打字验证。用户确认出问题时用的是 Mac Studio 的键盘，与查到的原因相符。
- Karabiner-Elements 15.3.0 的后台组件没有完整运行，配置里的符号映射几乎全部停用，目前不起作用，与上述问题无关。
- Gitee 替换文件后，旧内容最多还会显示约一分钟。
- `https://roamkey.ai/update/roamkey-update.json` 仍不存在，发布时要用去掉这一项的渠道文件。
- macOS 重启后首次登录之前 RoamKey 还没启动，无法从主控输入密码，这不在修复范围内。
- Mac Studio 每约 5 秒向 MacBook Pro 发起一次随即断开的文件传输连接（`tls handshake eof`），原因未查，与本问题无关。

## 证据

- 2026-12-30 本机包 `target/packages/RoamKey-0.19.6-macos-arm64.dmg`，由 `fbbbe35c` 构建，SHA-256 `548b1946f02fbc0a1a60133a376c6d9c7102519a24066ed5d8a315e1102b2ba9`，系统判定为 `Notarized Developer ID`。安装后日志为 `version 0.19.6`，权限保留，Mac Studio 约 1 秒内重新连上。
- 2026-12-30 在 `1ab75aa222f5975ede9ba12211031c14f5aa35ac` 的代码上：`roamkey-input-capture` 186 通过，`roamkey` 库 1133 通过，其余工作区测试、严格 clippy、`cargo fmt --all -- --check`、`git diff --check` 退出码均为 0；新增 3 个修饰键测试。
- 修饰键的原因：在 MacBook Pro 上只监听修饰键，看到 RoamKey 进程发出键码 0 的事件；Windows App Beta 11.4.6 的程序用标记 `0x2`、`0x4` 判断左右 Shift，RoamKey 0.19.5 不发送这两个标记；搜狗输入法的程序对键码 0 用前后状态相减来推断按键，并丢弃状态相同的后续事件。
- 用右 Control 实测系统传递：旧写法收到键码 0 和 62 两个事件、没有右键标记；新写法只收到键码 62、标记 `0x42000` 一个事件，松开后没有残留。
- 2026-12-30 在 `2ff62dc1fe0f84d034e645c66b67db8d84f95e63` 的代码上：`cargo test -p roamkey-input-capture` 186 通过，`cargo test -p roamkey --lib` 1133 通过，`cargo test --workspace`、严格 clippy、`cargo fmt --all -- --check`、`git diff --check` 退出码均为 0；`scripts/test-release-update.py` 35 项通过。
- 用漫键自己的代码逐个访问真实网站，相当于另一个打不开：GitHub 查到新版 7.8 秒、下载 41.5 秒；Gitee 查到新版 0.7 秒、下载 9.4 秒，两边的安装包都通过核对。连续读取 Gitee 25 次均成功，内容与 GitHub 逐字节相同。
- 0.19.5：`cargo test --workspace`、严格 clippy、`cargo fmt --all -- --check`、`git diff --check` 通过；其中 `roamkey-input-capture` 186，`roamkey` 库 1132，1 个原有忽略项。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo fmt --all -- --check`、`git diff --check` 通过。
- 新增测试覆盖四条路径，对应关系见 `specs/018-unlock-entry-recovery/acceptance.md`。临时去掉修复后，4 个关键测试均失败，恢复后通过。
- 永久修复用真实程序验证：界面进程被强制结束后，没有修复的后台进程继续运行（重现问题），有修复的约 2 秒内结束。新增 5 个自动化测试。
- 虚拟屏幕的修复在 Mac mini 上用真实的 UU远程 屏幕验证：恢复成扩展显示时，系统报告 2 块屏幕，RoamKey 只采用真实显示器；镜像时结果不变。测试后已恢复镜像。新增 4 个自动化测试。
- 2026-12-29 在 Mac mini 真机验证 0.19.5 正式安装包：
  - 强制结束界面程序，0.19.4 的后台进程按预期遗留；启动 0.19.5 后日志记录 `ending daemon 57967, whose RoamKey app is gone`，旧进程被替换。
  - 强制结束 0.19.5 的界面程序，后台进程约 2 秒内自行结束；正常退出后没有遗留进程。
  - 重新打开后用户从 Mac Studio 跨屏，142 个输入全部执行。
  - 虚拟屏幕恢复为扩展显示后，用户再次跨屏，鼠标落在真实显示器的 959 处（0.19.4 时为 2879），222 个输入全部执行。
- 2026-12-30 从 Mac Studio 触发「全部升级」：Mac Studio 和 MacBook Pro 下载、核对、倒计时后同时重启，约 45 秒完成，两台日志均为 `the new version works`；Mac mini 已是 0.19.5。Mac Studio 的 RoamKey 因此重启过一次，之后的跨屏尚待用户操作。
- 0.19.5 由 `c116bbaf4de69b7a807bccea247f8cc825199598` 构建，SHA-256：`RoamKey-0.19.5-macos-arm64.dmg` 为 `a3e0430d0a119af624d9e57eca514195f1eacc7adff962b328ce810ba2417723`，`RoamKey-0.19.5-windows-x64-setup.exe` 为 `e09fb3d8f264f6c74458888a3e8a839467766311959b76dc66a5f4f041696b4e`。签名、公证通过，从 GitHub 和 Gitee 重新下载后一致，`verify` 全部为 `ok`。
- 签名重试用模拟的 `codesign` 验证：失败 2 次和 4 次后能成功，连续失败 5 次时报错退出。
- 2026-12-29 在发布提交 `edb99a7e3bd07fa75dc96f6b1fd779b5cf920a56` 的代码上再次执行 `cargo test -p roamkey-input-capture`（185 通过）、`cargo test -p roamkey --lib`（1128 通过）、`cargo fmt --all -- --check`、`git diff --check`，退出码均为 0。
- Jenkins 第 12 次构建由 `edb99a7e3bd07fa75dc96f6b1fd779b5cf920a56` 产出，结果 SUCCESS，下载后的 SHA-256 与 Jenkins 一致：
  - `RoamKey-0.19.4-macos-arm64.dmg`：`ce4cdef42fc4dd5ff36474d185a2b3596021da7dc54ac8aaccff92aa017e732b`，DMG 与应用均为 `Notarized Developer ID`，应用版本 0.19.4。
  - `RoamKey-0.19.4-windows-x64-setup.exe`：`f6a81beacf1c7eaa3ba63250f9240d867e5b2bee30242014791b2ce5a3095739`，安装器、主程序、卸载程序在 Windows 节点均为签名并验证成功；解开安装包后确认主程序带签名。
- 发布时从 GitHub 和 Gitee 的公开地址重新下载了全部 4 个文件，与本地一致。
- `scripts/release-update.py publish` 输出 `RoamKey 0.19.4 is published.`；随后 `verify` 全部为 `ok`，更新信息编号为 2，提供 0.19.4 和 0.19.3。

## 人工补充
