<!-- xanto-handoff:begin task=75f58326-d2ff-457a-81c9-bbb66aaa2c70 -->
# 交接说明：RoamKey 自动升级方案：GitHub 还是 Cloudflare

- 更新时间：2026-12-25 17:23
- 涉及的仓库与分支：mousehop（fix/macos-stale-modifiers-double-click）、工作区之外 /private/tmp
- 尚未说明的改动：6 项
- 改动记录：完整
- 文件名沿用任务最初的名称，与上面的任务名称不同

## 尚未说明的改动（6 项）

以下改动在正文里还没有提到：写明它们，或列为「无需动作」并写明理由。

- 配置项：`dependencies.base64`（`roamkey/Cargo.toml`）（mousehop）
- 配置项：`dependencies.reqwest.default-features`（`roamkey/Cargo.toml`）（mousehop）
- 配置项：`dependencies.reqwest.features`（`roamkey/Cargo.toml`）（mousehop）
- 配置项：`dependencies.reqwest.version`（`roamkey/Cargo.toml`）（mousehop）
- 配置项：`dependencies.ring`（`roamkey/Cargo.toml`）（mousehop）
- 配置项：`target.cfg(windows).dependencies.windows.features`（`roamkey/Cargo.toml`）（mousehop）
<!-- xanto-handoff:end -->

# 交接说明：点一下，所有电脑一起升级

- 更新时间：2026-12-25
- 涉及的仓库与分支：`/Volumes/Data/workspace/tool/mousehop`，分支 `fix/macos-stale-modifiers-double-click`
- 状态：代码、文字、发版脚本、文档已完成，在一台 Mac 上做过真实升级演练；**没有发布，也没有推送**。Gitee 下载点已接通，0.19.2 的安装包已放上去。Windows 真机、两台真实电脑、正式签名包之间的升级都没有验收

## 结论与背景

- 标题问的是“自动升级走 Cloudflare 还是 GitHub”。结论是走 GitHub 发布页，Gitee 作国内的第二下载点，不用 Cloudflare。用户随后要求按 SDD 做成“点一下，所有电脑一起升级”，并在 2026-12-25 确认了需求，所以这次实际交付的是完整功能，不只是选型。同一天用户又提供了 Gitee 账号，要求把 Gitee 也接通，已完成。
- 做成的样子：
  - 漫键启动时和之后每天查一次新版，有新版就在窗口里提示；不点就不下载、不安装。
  - 在主控电脑上点一次“全部升级”，每台电脑各自下载、核对；都准备好后倒数 10 秒（可以取消），再一起安装、重启、重新连接。
  - 新版打不开时自动换回旧版。
  - 只装有漫键签名、版本更高的安装包；被控电脑只听自己主控端的要求。
- 没有做：Linux 自动安装（只提醒有新版）；替不能上网的电脑转发安装包。
- **现在的代码里没有正式公钥，构建出来的漫键不会查新版。** 要先完成“需要你动手的事项”第 1、2 项。
- 0.19.2 及更早版本没有升级功能，第一个带这个功能的版本仍要在每台电脑上手动安装一次。

需求、设计、任务和验收记录都在 `specs/015-group-auto-update/`。

## 改动范围

- 仓库 `mousehop`，分支 `fix/macos-stale-modifiers-double-click`，只有本地提交：`e6d4505`（代码与文档）、`69c8fae`（验收记录、任务清单和本说明），以及标题为“015：接通 Gitee 下载点”的提交（发版脚本、下载点配置、测试和文档）：
  - 升级逻辑：`roamkey/src/update.rs`、`roamkey/src/update/`；接线在 `roamkey/src/` 的 `service.rs`、`main.rs`、`config.rs`、`connect.rs`、`listen.rs`、`capture.rs`、`emulation.rs`、`notify.rs`、`group.rs`，以及 `roamkey/src/file_transfer/mod.rs`。
  - 电脑之间的消息：`roamkey-proto/src/update.rs`、`roamkey-ipc/src/update.rs` 和各自的 `lib.rs`。新增能力位 `CAP_UPDATE_V1` 与事件 41、42；旧版电脑不认识它们，会显示为“需要手动升级”，键鼠照常能用。
  - 界面：`roamkey-gtk/`（升级卡片、设置里的开关与按钮）；18 种语言各新增 `roamkey-i18n/locales/<语言>/update.ftl`。
  - 发版：`scripts/release-update.py`、`scripts/packaging/update-channels.json`、`roamkey/examples/update_feed.rs`；`scripts/package-macos.sh`、`scripts/package-windows.sh` 增加打包前检查；`scripts/packaging/windows-installer.nsi` 增加只解包的方式。
  - 测试：`scripts/test-release-update.py`、`scripts/test-update-macos.py`；`scripts/dev-instance.sh` 多传 4 个测试变量。
  - 文档：`README.md`、`docs/readme/README.zh-CN.md`、`docs/GUIDE.md`、`DOC.md`、`RELEASING.md`、`roamkey/CHANGELOG.md`、`specs/015-group-auto-update/`、`.specify/discovery/group-auto-update/`。
  - 编译配置：`roamkey/Cargo.toml` 新增依赖 `reqwest`、`ring`、`base64`，增加 Windows 升级要用的系统接口，新增只供开发测试的开关 `update-test`；`roamkey-gtk/Cargo.toml` 新增同名开关；`Cargo.lock` 随之更新。
- 没有提交、不属于本任务的改动：`input-emulation/`、`specs/012-no-runaway-key-repeat/`、`docs/handoff/` 里其他几份说明、`.xanto/`。
- 工作区之外：本机演练用的临时目录都在 `/private/tmp` 下，收尾时按确切路径删除。
- 外部环境：
  - 新建 Gitee 公开仓库 `https://gitee.com/xanto-ai/roamkey`，推送了 GitHub 上已公开的 `main`、`v0.19.0`、`v0.19.2`，建了发布页 `v0.19.2` 并上传两个安装包；关闭了议题、百科、评论和合并请求，让用户统一去 GitHub 反馈。
  - 测试清理功能时建过临时仓库 `xanto-ai/roamkey-upload-test`，已删除。第一次误设为公开，几分钟后发现并删除重建，里面只有自动生成的说明文件。
  - 没有改动 GitHub、官网或任何服务器。
- 本机：没有停止或替换这台 Mac 上正在用的漫键。演练早期弹出过两条真实的系统通知；系统防火墙当时把正式版那条规则的运行时路径记成了测试程序，之后核对正式版仍是“允许接入”，路径何时恢复未知。

## 需要你动手的事项

**第 4 项（更换 Gitee 凭据）请先做，不受其他项影响。** 第 1 至 3 项按顺序做，都在你平时发版的 Mac 上；只想先合并代码，这三项可以先不做。

1. **生成签名密钥（首次发版前，只做一次）**
   - 做什么：插上一个 U 盘，在仓库根目录运行 `scripts/release-update.py keygen --backup /Volumes/<U 盘名>/roamkey-reserve.key`。
   - 结果：主密钥存进这台 Mac 的登录钥匙串，名称是“RoamKey update signing key”；备用密钥只写进 U 盘；屏幕上打印两个公钥。
   - 不做会怎样：漫键不查新版，正式打包脚本会报错停下。
   - 注意：U 盘与这台 Mac 分开保管。两把密钥都丢了，已装的漫键就再也不能自动升级，只能手动装。
2. **把公钥写进代码**
   - 位置与名称：`roamkey/src/update/keys.rs` 的 `RELEASE_KEYS`。含义：漫键信任的两个公钥。默认值：空。值从第 1 步的输出复制。所有平台共用同一份，不是密钥。缺失时：不查新版，正式打包停下。
   - 写好后提交，再打安装包。
3. **设置官网那一份的发布命令**
   - 位置：运行发版脚本的终端环境变量。名称：`RELEASE_SITE_FEED_COMMAND`。含义：把新版信息文件发布到 `https://roamkey.ai/update/roamkey-update.json` 的命令。没有默认值，完整示例在 `RELEASING.md` 的“The copy on roamkey.ai”。不是密钥。缺失时：发布和撤下都会停下。
   - 它会重新部署整个官网，还需要原有的 `ROAMKEY_DEPLOY_HOST`、`ROAMKEY_DEPLOY_PATH`。
4. **更换 Gitee 的密码和密钥，现在就做**
   - 为什么：密码、应用的 Client Secret 和访问令牌都在聊天里发过。它们没有写进仓库、文档或日志，本机的临时副本已删除，但仍应换掉。
   - 在哪做：Gitee 的个人设置。改密码；重置或删除那个应用（发版用不到它）；删除旧令牌，新建一个，勾选 `user_info` 和 `projects`。
   - 新令牌自己保管，发版时填进运行脚本的终端环境变量 `RELEASE_GITEE_TOKEN`。含义：让脚本往 Gitee 上传。**是密钥**，没有默认值，只在发版的 Mac 上用。缺失时：发布在改动任何东西之前停下；只想发 GitHub 可以加 `--channel github`。
   - 不做会怎样：看到过聊天内容的人可以改动 Gitee 上的仓库。换掉的安装包漫键不会安装，但从网页手动下载的人没有这层保护。
5. **发第一个带升级功能的版本前，补做真机验收**：条件和项目见“风险与未完成”。

其余新增配置，**无需动作**，默认值就能用：

- `scripts/packaging/update-channels.json` 的全部键，各环境共用、都不是密钥，缺失时发版脚本停下：
  - `page`：新版说明页地址，默认是 GitHub 发布页。
  - `channels`：下载点列表，GitHub 必须排第一。每项的 `name`、`type`、`url` 是名称、种类、下载地址样式；GitHub 项的 `repo` 是 `xanto-ai/roamkey`、`enabled` 是 `true`；Gitee 项已填好：`repo`（仓库）是 `xanto-ai/roamkey`、`branch`（默认分支）是 `main`、`enabled`（是否使用）是 `true`、`api`（接口地址）是 `https://gitee.com/api/v5`。
  - `feed`：新版信息的两个存放处。`tag` 是 GitHub 上的固定标签 `update-feed`；`command` 是上面第 3 项的变量名。这两个地址也写死在漫键里，不能单独改。
- 每台电脑的漫键配置文件 `config.toml`，由界面自动写入，每台各自一份，都不是密钥：
  - `update_check`：是否自动查新版。默认开启，关闭后才写入 `false`；没有这一行等于开启。
  - `update_skip`：不再提醒的版本号，如 `"0.21.0"`；默认没有，没有就照常提醒。
- 发版时可选的环境变量，不是密钥：
  - `RELEASE_UPDATE_KEYCHAIN`：改用另一个钥匙串的路径；默认登录钥匙串。
  - `RELEASE_UPDATE_TOOL`：已编译好的签名工具路径；默认现场编译。
- 只供开发测试的变量，不要用在正式环境：`ROAMKEY_UPDATE_TEST`、`ROAMKEY_UPDATE_KEYS`、`ROAMKEY_UPDATE_SOURCES`、`ROAMKEY_UPDATE_ALLOW_UNSIGNED`、`ROAMKEY_TEST_VERSION`、`ROAMKEY_TEST_TARGET`。前五个只对带 `update-test` 开关的构建有效；正式打包脚本会确认这个开关没有默认打开。用法见 `DOC.md` 的“Trying it out”。

- `roamkey/Cargo.toml` 与 `roamkey-gtk/Cargo.toml` 的 `update-test`：编译开关，不是密钥，各环境共用。默认关闭；打开后允许用上面的测试变量替换公钥和下载地址，没有设置 `ROAMKEY_UPDATE_TEST=1` 就不能启动。正式打包不要打开。**无需动作**，因为默认就是关闭的。
- 这两个文件里的其余改动是依赖和系统接口，**无需动作**，编译时自动下载；各环境共用，都不是密钥。`roamkey/Cargo.toml` 里有：
  - `dependencies.reqwest`（`version`、`default-features`、`features`）：访问 https 地址，查新版和下载用。
  - `dependencies.ring`：核对新版信息的签名。
  - `dependencies.base64`：读取签名文字。
  - `target.cfg(windows).dependencies.windows.features`：Windows 上核对安装包签名、替换程序要用的系统接口。

没有数据库变更，也没有直接改动任何服务器。

## 上线步骤

以下步骤除第 4 步外都**未验证**：安装包的上传和核对已对真实的 Gitee 做过，新版信息还没有真的发布过。

1. 完成上一节第 1 至 4 项。应看到：`keys.rs` 里有两个 64 位的公钥并已提交；手上有新的 Gitee 令牌。
2. 确认 GitHub 仓库设置里没有开启发布不可变（release immutability）；如果 `RELEASE_BUILD_ENABLED` 是 `true`，首次运行前先改成 `false`。
3. 按 `RELEASING.md` 改版本号（必须是三段数字）、打 Mac 和 Windows 安装包、建 GitHub 发布页。应看到：两个安装包都已签名，并能从发布页下载。
4. 把 GitHub 上的公开源码和标签同步到 Gitee，在任意目录运行（**不要从本仓库直接推，这里有不公开的内部文档**）：

   ```sh
   copy=$(mktemp -d)
   git clone --bare https://xanto-ai@github.com/xanto-ai/roamkey.git "$copy"
   git -C "$copy" rev-parse main 'vX.Y.Z^{commit}'
   gh api repos/xanto-ai/roamkey/commits/main --jq .sha
   gh api repos/xanto-ai/roamkey/commits/vX.Y.Z --jq .sha
   ```

   应看到：前两行与后两行分别相同，不同就不要往下做。地址里的 `xanto-ai@` 不能省：这台 Mac 的 git 设置会把 `https://github.com/` 转到第三方代理 `gh-proxy.com`，带上用户名才是直连。然后推送：

   ```sh
   git -C "$copy" -c credential.helper= push https://gitee.com/xanto-ai/roamkey.git main vX.Y.Z
   ```

   用户名填 `xanto-ai_0`，密码处填 Gitee 令牌；`-c credential.helper=` 是为了不把令牌存进钥匙串。应看到：`main` 和 `vX.Y.Z` 推送成功。漏了这步，第 6 步预演就会停下并提示 Gitee 上没有这个标签。这几条命令用 `v0.19.2` 试过，推送是试运行，结果是已是最新。
5. 先做“风险与未完成”里的真机验收，通过后再继续。
6. 新建更新说明 `notes/en.md`（必需）、`notes/zh-Hans.md` 等（现在还没有这个文件夹，内容由发版人写）。先在终端里设置 `RELEASE_GITEE_TOKEN`（用 `read -rs RELEASE_GITEE_TOKEN && export RELEASE_GITEE_TOKEN` 粘贴，不留在命令历史里），然后在仓库根目录预演：

   ```sh
   scripts/release-update.py publish --first --version X.Y.Z \
       --macos target/packages/RoamKey-X.Y.Z-macos-arm64.dmg \
       --windows target/packages/RoamKey-X.Y.Z-windows-x64-setup.exe \
       --notes notes --dry-run
   ```

   应看到：列出将要做的事，没有报错，外部没有任何变化。`--first` 只在第一次用。
7. 去掉 `--dry-run` 再运行一次。应看到最后一行 `RoamKey X.Y.Z is published.`。中途停下时，按提示排除原因后重跑同一条命令。
8. 提交 `website/public/update/roamkey-update.json`（由第 7 步的发版脚本生成，现在还没有），否则下次部署官网会把它弄丢。
9. 官网随这个版本一起改，本次没有改。两种说法都会变得不对：“不会自动更新”和“只在局域网里工作”；隐私说明要写明查新版会访问 GitHub 和 roamkey.ai、下载时会访问 GitHub 或 Gitee，不发送电脑信息。已找到的位置如下，改之前请再搜一遍：
   - `website/src/i18n/strings/*.json`：18 种语言各有两处 `update`，一处在“已知限制”（`limits`），一处在常见问题；“只在局域网里工作”“中间没有任何服务器”和隐私说明也在这些文件里，如 `zh-hans.json` 第 89、372、408、494 行。
   - `website/content/docs/encryption/`：局域网的说法。
   - `website/content/docs/installation/`、`website/content/guides/roamkey-on-linux/`、`website/content/blog/introducing-roamkey/`、`website/content/compare/` 下各篇的中英文。
   - `website/content/facts.json`：规则 `self-update` 会拦下“漫键会自动升级”的英文写法；规则 `beyond-local-network` 要一并核对。
10. 在每台电脑上手动安装这个版本。从下一个版本起才能点一下一起升。

## 怎么验证

- 开发机：
  - `cargo test --workspace` 应全部通过。
  - `python3 scripts/test-release-update.py` 应显示 34 项通过（要用 Homebrew 的 Python）。
  - `scripts/test-update-macos.py` 应显示 `11 of 11 scenarios passed, 0 problems around them`。期间菜单栏会多两个图标，正在打字的窗口可能短暂失去焦点。
- Gitee：不登录打开 `https://gitee.com/xanto-ai/roamkey/releases/tag/v0.19.2`，能下载两个安装包，SHA-256 与 GitHub 发布页上的一致。
- 发布后：`scripts/release-update.py verify` 每一行都应是 `ok`。
- 真机：两台电脑都装好带升级功能的版本，再发一个更高的版本；在主控端点一次“全部升级”，两台都应变成新版并重新连接，设置和排列不变。

## 怎么退回去

- 代码：还没有推送，用 `git revert` 退回本任务的提交即可。`config.toml` 里多出的 `update_check`、`update_skip` 可以留着，旧版会忽略不认识的键（看代码得出，没有装旧版试）。
- 已发布的版本有问题：运行 `scripts/release-update.py withdraw --version X.Y.Z`（未在真实环境验证）。没升级的电脑不再提示；已经升级的不会自动降级，要发一个版本号更高的修正版。
- 停用 Gitee：把 `scripts/packaging/update-channels.json` 里 Gitee 的 `enabled` 改成 `false`、保留 `repo`，再发布一次当前版本。仓库可以留着；要删就在 Gitee 的仓库设置里删，已下载的安装包不受影响。
- 不可恢复的：撤下的版本号不能再用；两把签名密钥都丢失后，已装的漫键不能再自动升级。

## 关键决定

- **GitHub 为主，Gitee 是第二个下载点，不用 Cloudflare。** 安装包本来就在 GitHub；多一处存储就多一处维护。Gitee 条款限制大量外链请求，所以每天查新版不走它，只在真正下载时用。
- **Gitee 上没有该版本的标签就不上传。** 否则 Gitee 可能会按它当时的 `main` 自己建标签，指向旧源码。源码同步先保持手动，没有做成自动，因为推错分支会公开内部文档。
- **不按国家或 IP 选下载点。** 开着代理时容易判错，所以下载前试速，用快的，中断后换另一个接着下。
- **签名密钥不放在 GitHub 上。** 这样只拿到 GitHub 权限的人发不出能被漫键接受的新版信息。代价是发版必须用保管密钥的那台 Mac。
- **每台电脑各自下载**，不由主控端转发，做法简单，也不占键鼠的连接。代价是不能上网的电脑要手动装。
- **有一台准备失败就停下来问**，不自动跳过，避免不知不觉装成不同版本。
- **整份应用一次交换**，不逐个覆盖文件，中途断电也不会留下半新半旧的程序。

## 风险与未完成

- 没有验收，建议在首个正式版本之前补做：
  - Windows 真机：解包、签名核对、替换、换回旧版。目前只确认代码能通过编译检查、安装脚本能编译。
  - 正式签名的两个版本之间升级，以及升级后“辅助功能”等系统权限还在不在。
  - 两台真实电脑一起升级，特别是 Mac 主控、Windows 被控。
  - 升级时正在传文件或同步剪贴板；锁屏、睡眠、真实断电。
- 发布时才能验收：在真实的 GitHub 和 roamkey.ai 上发布新版信息；公司代理。
- 国内直连 Gitee、GitHub 的速度没有测，本机走代理测不准，要找一台不走代理的国内电脑。
- Gitee 的限制：每个仓库的附件共 1 GB，约能放 25 个版本，满了用 `scripts/release-update.py gitee-prune` 清旧版；条款禁止大量外链请求，下载量大了可能被停用，那时漫键会从 GitHub 下载。Gitee 不支持断点续传，下载中断会从头再来。
- 已知限制：在 Mac 上，换成新版后的 40 秒内断电，而新版又恰好打不开时，不会自动换回旧版，要重新安装。
- 新版打不开时，换回旧版并重新连上约需 51 秒，期间键鼠不能跨屏。
- 准备升级时出现过一次 0.37 秒的键鼠停顿，按键没有丢。停在主控端发送的一侧，根本原因没有查实；之后 7 次没有重现。真机验收时要留意。
- 极短的文件传输若正好碰上倒数归零，会被打断。
- 升级后开机启动是否仍然有效，没有验证。
- 翻译没有请各语言的母语者看过。
- 顺带发现、没有处理（原来就有）：漫键界面启动时可能让正在打字的窗口短暂失去焦点；设置里“源代码”一行的图标不显示。

## 证据

- 逐条验收、实测数字和复核结论：`specs/015-group-auto-update/acceptance.md`。
- 只含提交内容的副本里，全工作区测试 1839 项通过、0 失败；工作区里还有别的任务没提交的 4 项测试，合计 1843 项也都通过；格式检查、全工作区静态检查、不含图形界面的 Windows 编译检查都以 0 退出。
- 原始输出在本机的 `target/rk015-evidence/`，不在 git 里，换电脑或清理编译目录后就没有了。
- 发版脚本 34 项测试通过；界面自检 284 项通过；18 种语言共 2160 个画面都放得下。
- Gitee：0.19.2 的两个安装包与 GitHub 上的逐字节相同；漫键的下载代码能从真实的 Gitee 下载，GitHub 找不到文件时会改用 Gitee，内容不对时拒绝。清理功能在临时私有仓库里真实删除过。
- 真实升级演练：11 个场景全部通过。
  - 都在同一台 Mac 上，用模拟键鼠。正常升级后 13 至 21 秒恢复可用；新版打不开时约 51 秒换回旧版。
  - 准备升级时键鼠最长停顿 34 至 55 毫秒；9 次里有 1 次是 365 毫秒，原因没有查实。

## 人工补充
