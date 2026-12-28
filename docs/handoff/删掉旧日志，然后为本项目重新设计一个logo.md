<!-- xanto-handoff:begin task=8646ccae-29f4-444a-b472-117a1bc453a7 -->
# 交接说明：漫键 RoamKey 新标志、动图教程与 GitHub 开源发布

- 更新时间：2026-12-24 06:20
- 涉及的仓库与分支：mousehop（fix/macos-stale-modifiers-double-click）、工作区之外 /Users/liuhonglei/.rec/claude/accounts/59881/config/projects/-Volumes-Data-workspace-tool-mousehop/memory
- 尚未说明的改动：3 项
- 改动记录：完整
- 文件名沿用任务最初的名称，与上面的任务名称不同

## 尚未说明的改动（3 项）

以下改动在正文里还没有提到：写明它们，或列为「无需动作」并写明理由。

- 配置：`roamkey-i18n/glossary.toml`（mousehop）
- 配置：`roamkey/Cargo.toml`（mousehop）
- 仓库：memory
<!-- xanto-handoff:end -->

# 交接：清理旧日志、新标志、动图教程与 GitHub 开源发布

## 结论与背景

- 范围超出标题。用户一次提了四件事：删掉旧日志、重新设计标志、参照 stablyai/orca 的介绍页做动图教程、在 GitHub 账户 xanto-ai 下新建 roamkey 项目并合法开源。
- 旧日志：0.18.1 之前的版本会把控制其他电脑时按的每个键写进日志，可能含密码。三台 Mac 上这部分日志已删除。
- 新标志：一枚键帽分成左右两台电脑，指针正跨过中缝，左深蓝、右琥珀。
- 介绍页：英文与简体中文两版，七段动图。原来的长手册移到 `docs/GUIDE.md`。
- 公开仓库：[xanto-ai/roamkey](https://github.com/xanto-ai/roamkey)，许可证 GPL-3.0-or-later，与上游相同。
- 第一个公开版本：[RoamKey 0.19.0](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.0)，含 Mac 与 Windows 安装包，用公司证书签名。用户 2026-12-22 确认公司同意在签名里公开公司名称。
- 四台电脑已升级：用户随后要求“全车升级”，三台 Mac（left、right、center）和 Windows 打包机都已从 0.18.1 升到 0.19.0，设置和配对保留，互相已连上。
- 换网络后连不上，已修复并更新到 0.19.1（2026-12-23）：路由器重启后四台电脑断联，查出漫键的两个缺陷，修好后打了 0.19.1，四台都已更新，互相已连上。**0.19.1 没有公开发布**，GitHub 上最新的仍是 0.19.0。
  - 缺陷一：电脑换网络后，有时不再向局域网广播自己，之后也不补发，主控端发现不了它。
  - 缺陷二：从旧版沿用的连接只按电脑名认对方；电脑名随网络变化时，主控端收到新地址也不用。
- Mac 接收文件改为后台进行（2026-12-24，已完成并提交到本地分支，还没有打包）：起因是从主控端往 Mac mini 拖文件夹没有反应。查出新系统的访达窗口不再说明自己是哪个文件夹，漫键把它当成了普通程序窗口，传输期间一动鼠标键盘就放弃并删掉已收的文件，提示又借别的程序发出、系统没有允许，所以什么都看不到。
  - 现在在访达窗口或桌面松手、或按一次 ⌘V 后，可以立即做别的事，文件传完自动放进去。
  - 进度、取消、完成与失败由漫键自己的小窗显示，在屏幕右上角。
  - 只改了 Mac 接收端。Windows 和 Linux 的行为不变，新旧版本可以互传。
  - **还没有打包，四台电脑装的仍是 0.19.1，不含这项改动。**

## 改动范围

- 本地仓库 `/Volumes/Data/workspace/tool/mousehop`，分支 `fix/macos-stale-modifiers-double-click`，提交 `e733936`、`0570657`、`8596862`、`7690eab`、`67127ee`、`1689d47`、`8874d40`、`f20038b`、`9d0a0aa`、`0032de8`、`5b025b2`、`3824478`、`e6d6eee`、`4ce847a`、`f967e38`（修复换网络后连不上）、`80bb055`（版本号 0.19.1），以及只改交接说明和内部文档的提交。这个分支本身没有推送，公开仓库里是整理过的版本。
  - 标志：`roamkey-gtk/resources/com.roamkey.RoamKey.svg`、`roamkey/assets/com.roamkey.RoamKey.svg`（两份相同）、`roamkey-gtk/resources/icons/roamkey-tray.svg`、`assets/icons/png/roamkey-512.png`。
  - 介绍页：`README.md`、`docs/readme/README.zh-CN.md`、`docs/GUIDE.md`、`screenshots/roamkey-prefs.png`。
  - 动图：成品在 `docs/assets/tour/`，源文件在 `docs/tour/`，界面录制工具 `roamkey-gtk/examples/ui_tour.rs`。
  - 安装包：`scripts/package-macos.sh`、`scripts/packaging/windows_layout.py`、新文件 `scripts/packaging/licenses.py`（把许可证放进安装包）；版本号改为 0.19.0。
  - 换网络后连不上：`roamkey/src/discovery.rs`、`roamkey/src/service.rs`、`DOC.md`、`specs/002-host-home-discovery/`。
  - 0.19.1 的版本号：`Cargo.toml`、`Cargo.lock`、`roamkey/CHANGELOG.md`、`build-aux/com.roamkey.RoamKey.metainfo.xml`。介绍页的下载链接仍指向 0.19.0。
  - 发布：`NOTICE`、`RELEASING.md`、`.github/workflows/`、`scripts/publish-public.py`；测试样例配置移到 `roamkey/src/testdata/`。
  - 后台接收文件：提交 `50e6d91`。代码在 `roamkey/src/file_transfer/`（新文件 `finder.m`、`window.m`、`transfers.rs`、`place.rs`、`paste.rs`），文字在 `roamkey-i18n/`，说明在 `docs/GUIDE.md`、`DOC.md`、`roamkey/CHANGELOG.md`，需求与验收在 `specs/005-windows-file-transfer/`，研究记录在 `.specify/discovery/async-file-transfer/`。
- GitHub：新建公开仓库 `xanto-ai/roamkey`，只有 `main` 分支，当前提交 `4acec334ecda266089c743917912697f99b377a6`，对应本地 `4ce847a`。标签 `v0.19.0` 指向 `01a2f8498cb8e71efcdf8f4ed433eb34109e330e`，对应本地 `e6d6eee`；`main` 只比它多一项测试写法的修正。
  - 2026-12-23 经用户同意，强制覆盖过一次公开历史，把 45 个中文提交标题改成英文。覆盖前 `main` 为 `e235d97110a23bd0b28ea8197cda0ef87392cd07`，标签为 `c866b3acdab2a862f7fc5ae60cd08d52265f5985`，安装包是用后者构建的。
  - 原有的 `xanto-ai/mousehop` 没有动。
- 三台 Mac（right、center、left）：
  - 清理旧日志时动了 `~/Library/Logs/Mousehop/` 与 `~/Library/Logs/RoamKey/`。
  - 升级时把 `/Applications/RoamKey.app` 换成 0.19.0，旧版移进废纸篓，名为 `RoamKey 0.18.1.app`。
  - 新增设置备份 `~/.config/roamkey.backup-0.18.1/`，含 `config.toml` 与 `roamkey.pem`（本机身份证书，属于密钥，目录只有本人可读）。
  - 2026-12-23 再换成 0.19.1，旧版移进废纸篓，名为 `RoamKey 0.19.0.app`；新增设置备份 `~/.config/roamkey.backup-0.19.0/`，内容同上。
  - 2026-12-23 恢复连接时：在 left 上把“自动发现”关掉再打开，设置里因此多了一行 `mdns_discovery = true`，与默认值相同；在 right 上重新加入 center，并在 center 上允许了 right，right 回到 center 右边。
- Windows 打包机：
  - `%LOCALAPPDATA%\Programs\RoamKey` 升级为 0.19.0，由安装程序完成。
  - 新增设置备份 `%LOCALAPPDATA%\RoamKey.backup-0.18.1\`，内容同上。
  - 2026-12-23 再升级为 0.19.1；新增设置备份 `%LOCALAPPDATA%\RoamKey.backup-0.19.0\`；“自动发现”同样关开过一次，设置里多了一行 `mdns_discovery = true`。
  - 临时上传目录 `E:\roamkey-test`、`E:\roamkey-up`、`E:\roamkey-sign` 和一次性计划任务都已删除。Jenkins 没有改动。
- 以上四台的改动由 AI 说明，平台未核对；与远程实际状态已核对。仓库里没有对应文件。

## 需要你动手的事项

- 确认新版用着正常后，可以删掉四台电脑上的设置备份（位置见“改动范围”）和三台 Mac 废纸篓里的旧版。不删也不影响使用；备份里有身份证书，不要发给别人。
- 决定是否把 0.19.1 公开发布到 GitHub。不发布的话，从 GitHub 下载 0.19.0 的人仍会遇到换网络后连不上。安装包已备好，步骤见“上线步骤”。
- 决定是否开发“检查新版”功能。现在漫键不会提示有新版，用户只能自己去 GitHub 看。
- 决定是否把“后台接收文件”打包并更新四台电脑。不更新的话，往 Mac 的访达窗口拖文件，传输期间一动鼠标键盘仍会丢。步骤同“发布新版安装包”，不公开发布时可跳过 GitHub 部分。
- 更新到含“后台接收文件”的版本后，在每台 Mac 上做一次：第一次在访达里粘贴别的电脑复制的文件时，系统会问“漫键想要控制访达”，请点“允许”。
  - 位置：系统弹窗；以后可在“系统设置 → 隐私与安全性 → 自动化”里改。不分环境，不是密钥。
  - 不允许时：粘贴按以前的方式进行：第一次被问到时点“不允许”，这一次要再按一次 ⌘V；以后 15 秒内传完会自动粘贴，超过 15 秒要再按一次。拖拽不受影响。
- `.github/workflows/release.yml`、`release-flatpak.yml`、`aur-publish.yml`、`release-update-metainfo.yml`、`release-update-site.yml`：新增运行条件，读 GitHub 仓库变量 `RELEASE_BUILD_ENABLED`。
  - 在哪填：`xanto-ai/roamkey` 的 Settings → Secrets and variables → Actions → Variables；只有这一处，不分环境；不是密钥。
  - 含义：设为 `true` 后，每次发布都会自动打包并上传。默认不设置，流程显示为“已跳过”；手动运行不受影响。
  - 注意：自动打的包没有公司签名，会和正式安装包放在一起，不建议打开。
- `.github/workflows/release-plz.yml`：新增运行条件，读 GitHub 仓库变量 `RELEASE_PLZ_ENABLED`。
  - 在哪填：`xanto-ai/roamkey` 的 Settings → Secrets and variables → Actions → Variables；只有这一处，不分环境；不是密钥。
  - 含义：设为 `true` 后才自动发布版本。默认不设置，流程显示为“已跳过”，不影响使用。
  - 启用前先配置密钥 `RELEASE_PLZ_TOKEN`（从 GitHub 账号取得）与 `CARGO_REGISTRY_TOKEN`（从 crates.io 账号取得）；不配置就启用会运行失败。
- `.github/workflows/cachix.yml`：新增运行条件，读 GitHub 仓库变量 `CACHIX_ENABLED`。
  - 在哪填：同上；不分环境；不是密钥。
  - 含义：设为 `true` 后才构建 Nix 缓存。默认不设置，流程显示为“已跳过”。
  - 启用前先配置密钥 `CACHIX_AUTH_TOKEN`（从 Cachix 账号取得）；不配置就启用会运行失败。
- 本机 git 配置 `publish.forbidden`（多条，只在这台电脑的本仓库里）：发布脚本用来拦截公司名、姓名、内网地址等。换电脑发布要重新设置；缺失时脚本只做通用密钥检查并提示。查看方法：`git config --get-all publish.forbidden`。
- 无需动作：
  - `build-aux/macos-lsui-element.plist` 的 `NSAppleEventsUsageDescription`，以及 `build-aux/macos/*.lproj/InfoPlist.strings` 里的同名文字（18 种语言）：系统询问“控制访达”时显示的说明，原来说的是发送键鼠事件，与实际用途不符，已改。打包时自动带上。
  - `ROAMKEY_TEST_TRANSFER_WINDOW`、`ROAMKEY_TEST_PASTE_DIR`：新增的环境变量，只供自动测试使用，默认不设置；不设置时没有任何影响。含义见 `DOC.md` 的 L13、L14。
  - `Cargo.toml`：只把版本号从 0.19.0 改为 0.19.1，没有新增配置项。
  - `.github/workflows/ci.yml` 与 `.github/workflows/release.yml`：在 Windows 编译界面库那一步新增环境变量 `RUSTUP_TOOLCHAIN`，值固定为 `stable`，不是密钥，已写在文件里。原因：编译界面库的工具要求比项目固定版本更新的 Rust。只影响这一步，漫键本身仍用项目固定的版本。
  - `.github/workflows/ci.yml`：新增 `workflow_dispatch`，可以在 GitHub 页面上手动启动自动测试，没有参数。
  - `.github/workflows/ci.yml`：自动测试不再包含 Intel Mac（`macos-15-intel`）；测试命令新增参数 `--no-fail-fast`，有一项失败也会把其余的跑完；新增 `timeout-minutes`，值为 90，测试挂住时最多占用 90 分钟；Windows 的界面库编好后立刻存入缓存（新增步骤 `Windows - save gtk cache`），后面的测试失败也不用重新编译。
  - `.gitattributes`：新增，内容为 `* text=auto eol=lf`，让所有系统取到的代码都用同一种换行符。现有文件本来就是这种格式，内容没有变化。
  - `.github/workflows/workflow-drift-check.yml`：已删除。它只用于上游作者的几个仓库互相比对，对本项目没有用。
  - `roamkey/src/testdata/legacy-config-center.toml`、`legacy-config-left.toml`、`legacy-config-right.toml`：自动测试读旧版配置用的样例，从 `specs/` 复制过来，因为公开版不含 `specs/`。程序运行时不读取；里面的地址、名称、证书指纹都是样例，与本机配置里的真实指纹没有重合。
  - `roamkey-gtk/resources/` 等图标改动：重新编译后自动生效。

## 上线步骤

公开仓库已经推送。以后更新公开仓库：

1. 在本仓库把改动提交到当前分支，提交说明末尾加一行 `Public-Subject: <英文标题>`，公开版只显示这个英文标题；只改内部文档的提交不用加。缺少时发布脚本会停止并指出是哪个提交。应看到：`git status` 里没有要发布的未提交改动（未提交的内容不会带上）。
2. 运行 `scripts/publish-public.py`。应看到：“检查通过”和提交号；命中敏感内容会列出并停止。
3. 运行 `scripts/publish-public.py --push`。应看到：`main -> main`，且不需要强制推送。

公开发布 0.19.1（安装包已经打好，由用户决定是否做；未验证）：

1. 把 `README.md`、`docs/readme/README.zh-CN.md` 里的下载链接改为 0.19.1 并提交。这两个文件里现在有另一个任务没提交的改动，注意分开。
2. 在 GitHub 上建 `v0.19.1` 标签，指向公开版提交 `429469163cef42230fd1b03c8002d52603346a80`（对应本地 `80bb055`，安装包从它构建）。它还没有推送，运行 `scripts/publish-public.py --push` 时会一起推上去。
3. 建草稿版本，上传 `target/packages/` 里的两个 0.19.1 安装包和 `SHA256SUMS.txt`，核对校验值后公开。应看到：下载页最新版本是 0.19.1。

发布新版安装包（步骤也写在 `RELEASING.md`）：

1. 改版本号、更新日志和两份介绍页里的下载链接，提交。
2. 运行 `scripts/publish-public.py` 得到公开版提交号，从这个提交导出干净副本，在副本里跑测试并运行 `scripts/package-windows.sh`、`scripts/package-macos.sh`。应看到：测试 0 失败，`target/packages/` 里有两个名称不带 `unsigned` 的安装包。
3. 签名所需的环境变量见 `RELEASING.md`。Windows 签名要求打包机的桌面上 SimplySign 已登录；闲置后第一次签名可能超时，重试一次即可。
4. 给同一个提交打标签，在 GitHub 上先建草稿、上传安装包和 `SHA256SUMS.txt`，核对校验值后再公开，最后运行 `scripts/publish-public.py --push`。

## 怎么验证

1. 打开 [项目主页](https://github.com/xanto-ai/roamkey)：标志、七段动图正常显示并循环播放，右侧显示 GPL-3.0 license。
2. 打开中文版介绍页：动图里的文字是中文。
3. 重新编译后打开程序：程序坞、菜单栏图标是新标志。
4. 在任意一台 Mac 上运行 `grep -acE 'key: ?[0-9]+' ~/Library/Logs/RoamKey/*`：每个文件都是 0。

5. 从 [下载页](https://github.com/xanto-ai/roamkey/releases) 下载安装包，与 `SHA256SUMS.txt` 对照；Mac 打开时没有安全警告。

6. 后台接收文件（需要先装上含这项改动的版本）：从另一台电脑往 Mac 的访达窗口拖一个几百 MB 的文件夹，松手后马上点别处、打字、关掉那个窗口。右上角应出现小窗显示进度，传完后文件夹完整出现在原来的位置。再试一次在访达里按 ⌘V。

## 怎么退回去

- 后台接收文件：还原“改动范围”里列出的提交即可；没有改通信格式和设置格式，没有数据需要迁移。尚未安装到任何电脑，不需要在电脑上退回。
- 标志与介绍页：还原上面列出的本地提交，再运行发布脚本。
- 公开仓库：可在 GitHub 上改为私有或删除；但已经公开过的内容可能已被别人复制，收不回来。
- 0.19.0 安装包：可在 GitHub 上删除这个版本，并还原介绍页的下载链接；已被别人下载的收不回来。
- 四台电脑从 0.19.1 退回 0.19.0（未验证）：做法与下面退回 0.18.1 相同，安装包换成 `target/packages/RoamKey-0.19.0-macos-arm64.dmg` 和 `target/packages/RoamKey-0.19.0-windows-x64-setup.exe`，备份目录换成 `roamkey.backup-0.19.0`（Windows 为 `RoamKey.backup-0.19.0`）。设置格式没有变化。退回后换网络连不上的问题会重新出现。
- 四台电脑退回 0.18.1（未验证）：
  1. 退出漫键。
  2. Mac：打开本仓库 `target/packages/RoamKey-0.18.1-macos-arm64.dmg`，把漫键拖进“应用程序”覆盖；也可以用废纸篓里的 `RoamKey 0.18.1.app`。Windows：运行 `target/packages/RoamKey-0.18.1-windows-x64-setup.exe`。这两个文件只在 right 这台 Mac 上，不在 git 里。
  3. 设置格式没有变化，一般不用还原。确实需要时，先退出漫键，再把备份目录里的两个文件复制回 `~/.config/roamkey/`（Windows 为 `%LOCALAPPDATA%\RoamKey\`）。备份之后改过的设置会丢，例如 18:28 调整过的电脑排列。
  4. 新旧版本能互相连接，可以逐台退回。
- 公开历史改回中文标题（推送未验证，一般不需要）：在本仓库取出改动前的脚本 `git show 1f015bd:scripts/publish-public.py`，以 `4ce847a` 之后没有新代码提交为前提，运行它会原样生成旧的 `e235d97110a23bd0b28ea8197cda0ef87392cd07`（已验证能生成），再强制推回 `main`，并把标签推回 `c866b3acdab2a862f7fc5ae60cd08d52265f5985`。
- 旧日志：已删除，不可恢复。

## 关键决定

- “旧日志”按之前向用户提的问题理解：原问题是“三台 Mac 上漫键和旧版 Mousehop 里含按键记录的日志要不要删”。本次用户的“删掉旧日志”是答复。升级到 0.18.1 之后的日志保留，用于排查问题。
- 公开版保留上游全部提交，提交号不变，作者署名完整；`LICENSE` 一字未改；`NOTICE` 写明来源版本与修改日期。
- 我们自己的提交在公开版里做了整理：去掉 `specs/`、`.specify/`、`docs/handoff/`，因为里面有公司名、内部电脑情况和对话原话；作者改为 GitHub 账号的匿名邮箱，不公开工作邮箱。本地分支不受影响。
- 新建独立仓库，没有沿用 GitHub 的 fork 关系；来源在介绍页和 `NOTICE` 里写明。
- 动图用 WebP 格式，与 orca 相同，比 GIF 清晰且小。漫键窗口全部由真实界面生成，桌面和其他应用是示意画面，页面上已注明。
- 介绍页如实写明：不会自动更新、Windows 传文件有待更多实测、Linux 的排列功能没有测过。
- 公开版的提交标题一律用英文，本地分支保留中文说明。英文标题写在 `scripts/publish-public.py` 和提交说明的 `Public-Subject:` 行里。趁仓库还没有星标、复刻和 issue 时覆盖历史，影响最小。

- 后台接收文件怎样得知目的地：松手时向访达投递一个“文件承诺”，访达告知文件夹后立即答复取消，访达不会留下任何东西。没有采用“让访达自己等文件传完”，因为那样断网时会留下半个文件，也不能取消。
- 收到的内容先放在漫键自己的缓存里，收完再放进目的地。代价是往移动硬盘拖时，系统盘也要有足够空间，最后多复制一次。
- 小窗由漫键自己显示，不走系统通知，因此不受系统通知设置影响。

## 风险与未完成

- 后台接收文件，没有测过的：
  - 网络磁盘、iCloud 云盘里的文件夹、有配额的磁盘，以及真正的移动硬盘（用磁盘映像代替）。
  - 首次粘贴时系统询问“控制访达”的真实弹窗（需要本人点选）。
  - Windows 桌面上的真实拖放；Linux 图形界面上的实际运行。
  - 完整清单见 `specs/005-windows-file-transfer/acceptance.md` 第 12.8 节。
- 换网络后连不上，0.19.1 已修复，但装上之后没有真的让电脑换一次网络来验证。
  - 没做的原因：换网会断开远程连接，电脑可能停在另一个网络上回不来。
  - 预期：两台电脑回到同一个网络后，最坏约 22 秒自动连上，是按代码估算的。10 秒内连换两次网约 32 秒。
  - 再遇到时的办法：在连不上的那台电脑上，把设置里的“自动发现”关掉再打开。
  - 依据：两个缺陷都有自动测试复现，去掉修复就失败。新增的广播测试只在 Mac 上运行过；Windows 上只编译通过，Linux 上没有编译也没有运行。
  - 原因与修法见 `specs/002-host-home-discovery/research.md` 的 R21。
- 0.19.0 安装包里写的提交号是 `c866b3ac`，与标签 `v0.19.0` 现在的提交号不同。原因是公开历史的标题后来改成了英文，代码完全一致；0.19.1 安装包里写的是 `42946916`，与它的公开版提交一致。
- 改标题之前的旧提交已不在公开仓库的任何分支或标签上，但知道旧提交号的人可能仍能在 GitHub 上打开，直到 GitHub 自行清理。
- 自动测试的结果见“证据”。
- 已知问题，没有修：在 Windows 上，`roamkey cli` 这类“发一条命令就退出”的用法，命令可能丢失。
  - 原因：Windows 上命令行与后台程序用本机网络连接通信；命令行退出后，后台程序若还在往这个连接写状态，Windows 会丢掉对方已发来但还没读的内容。Mac 和 Linux 用另一种连接方式，不受影响；上游的写法有同样的隐患。
  - 依据：自动测试 `a_request_left_by_a_frontend_that_hung_up_is_still_read` 在 Windows 上一直等不到那条命令，挂了一个半小时。没有在真实 Windows 电脑上用命令行复现过。
  - 现状：这项测试在 Windows 上标注为跳过，原因写在 `roamkey-ipc/src/listen.rs`。要彻底修，需要让命令行等后台程序确认收到再退出，两端都要改，并在 Windows 上实测。
- Intel Mac 没有自动测试：Homebrew 不再为它提供现成的界面库，从源码编译要好几个小时；上游 Mousehop 已在 2026-12-21 停止发布 Intel 版（[上游说明](https://github.com/jondkinney/mousehop/pull/100)）。漫键是否继续支持 Intel Mac 还没有决定，`.github/workflows/release.yml` 里的 Intel 安装包步骤保留未动，将来在 GitHub 上自动打包时很可能卡在同一处。
- 新版 macOS 会给小尺寸的传统图标垫一层灰底，旧标志也一样；要去掉需改用苹果新的图标格式，本次没有做。
- 菜单栏与托盘图标用程序实际的渲染方式出图检查过，没有在 Windows 和 Linux 的真实托盘里看过。
- 本机 `~/Library/Logs/Mousehop/` 里留下 `ping-monitor.sh`、`ping-pro.log`，是 12 月上旬的网络测速记录，没有按键内容，没有删。
- 长文字剪贴板功能已由另一个任务做完，但没有提交，也没有在两台真实电脑之间测过，所以 0.19.0 和 0.19.1 都不含。见 `docs/handoff/在主设备中的剪贴版，复制了大段字符串，到当前机器，却复制不过来查明原因.md`。
- 升级之后没有验证到的：没有用真实鼠标跨屏操作过，也没有看过四台电脑上的窗口画面，只核对了进程、版本、签名、设置和连接日志；没有试过退回 0.18.1。
- 屏幕休眠时，漫键每 2 秒往日志写一条“没有可用显示器”（`update_bounds: no usable active displays`），0.18.1 就有，只会让日志变多，没有改。
- 少数 Rust 依赖库的源码包本身没带许可证全文，安装包里只列出了名称、许可证类型和源码地址。

## 证据

- 后台接收文件（2026-12-24，详见 `specs/005-windows-file-transfer/acceptance.md` 第 12 节）：
  - 只含这项改动的代码：Mac 测试 1585 项通过、0 失败、2 项忽略；Linux 1396 项通过、0 失败、2 项忽略；三种系统的编译检查都没有因这项改动新增的告警。
  - 本机两份实例互传 72 项全过，含取消、断开、退出、强制结束、磁盘写满、目的地中途被删；另有“网络无声中断”和“只取消其中一份”各 3 次。
  - Windows 打包机：互传 40 项全过，单元测试 837 项通过、0 失败；新 Mac 配旧 Windows 33 项、旧 Mac 配新 Windows 40 项全过；测试目录、防火墙规则与进程没有残留。
  - 真正断网 3 次（用防火墙切断测试程序的网络）：30 秒后自己停下并说明，没有留下不完整的文件，恢复后自己连上。
  - 真实访达：在 Mac mini（macOS 15.7.7）上跑，三种视图、子文件夹、磁盘映像（APFS、exFAT）、桌面共 33 次拖拽，1 GB 拖拽与粘贴各 5 次，全部到位；传输中滚动、点击、按键、切换程序、关窗口都不影响。
    - 最终提交的代码完整重跑一轮，50 项全过；另补测了不允许漫键控制访达、完全不能发系统通知两种情况，都正常。
    - 过程中发现并修好一个缺陷：在 macOS 15 上往另一块盘放文件每次都失败。
  - 由没有参与开发的复核者查过四轮，没有必须先改的问题。
- 日志：center 删除前有约 8.97 万行按键记录；三台删除后逐个文件复查都是 0 行，后台进程号没变，日志仍在写入。
- 标志：16 像素到 512 像素、深浅背景都渲染查看过；按介绍页步骤构建 macOS 应用成功，系统取到的应用图标是新标志。
- 公开版代码：导出干净副本，在 macOS 上格式、静态检查通过，测试 1286 项通过、0 失败、1 项忽略。
- 隐私：对全部待公开提交与文件扫描，没有密钥、真实地址、设备名、姓名、工作邮箱。另取本机配置里的 4 个真实证书指纹反查公开仓库全部历史，重合 0 个。
- 自动测试：公开仓库 `main` 当前提交 `4acec334ecda266089c743917912697f99b377a6` 全部通过（[运行记录](https://github.com/xanto-ai/roamkey/actions/runs/51474952357)）。
  - Linux：1161 项通过、0 失败、1 项跳过。
  - Windows：1194 项通过、0 失败、3 项跳过；其中一项是“风险与未完成”里写的已知问题，另两项会弹出窗口，默认不跑。
  - Apple 芯片 Mac：1286 项通过、0 失败、1 项跳过。
  - 标签 `v0.19.0` 改标题之前的提交 `c866b3acdab2a862f7fc5ae60cd08d52265f5985` 那一轮，Linux 和 Mac 通过，Windows 有 1 项失败：`fastest_switch_blocked_while_pointer_on_client` 的写法在刚开机的机器上会算错时间。正式代码没有同类写法，安装包不受影响；测试已在 `4ce847a` 修正。
- 四台电脑升级（2026-12-22，美东时间）：
  - 安装包重新从 GitHub Releases 下载，与 `SHA256SUMS.txt` 一致；换上之前逐台再验一次校验值和签名。
  - 顺序与时间：left 17:08、right 17:10、center 17:31、Windows 19:12。Windows 等到 Jenkins 两个任务之间的空档才装，用时 16 秒，装前装后都没有 Jenkins 任务在跑。
  - 四台都是 0.19.0，签名有效，界面与后台都在运行；三台 Mac 的键鼠权限仍然有效，不用重新授权。
  - center 的日志里有与另外三台的 `connected @` 记录，三台都显示已连接。
  - 设置，升级刚完成时：身份证书四台都没变；三台 Mac 的设置内容与备份一致，只有自动记录的最近连接地址不同。
  - 设置，全部做完后再次比对：四台与备份都有同一处差异，right 这台电脑的方块从主控端的上方移到了右边（center 上对应的连接方向也从 `top` 变为 `right`，搜索次数从 5 变为 6）。其他设置和配对没有变化。
  - 这处差异不是升级造成的，是升级后有人在 center 上操作的结果，所以没有改回去。依据是 center 的系统日志与漫键日志：18:20 屏幕被解锁，18:28:04 漫键窗口切到前台，18:28:23 记录 `update pos 0 top -> right`，18:28:38 重新搜索了一次电脑。此时 center 已升级近一小时，升级过程没有打开过窗口；日志里也没有自动修正排列的记录。没有向操作的人确认过。
  - 新版日志里按键记录为 0 行，错误为 0 条，三台 Mac 没有崩溃记录。
- 0.19.1（2026-12-23，美东时间）：
  - 检查：在不含其他任务改动的干净副本上，测试 1303 项通过、0 失败、1 项忽略；格式和静态检查没有问题；Windows 目标检查通过。
  - 安装包：Mac 包通过苹果公证，Windows 包签名有效。SHA-256：Mac `f2338334ff7a888169fc405ee539478d71e8b0cc9c1a2b8d65db3878b9612a5c`，Windows `ad2640f985ee5d24940772af42d19afb63df2a8b741d37feb7e39cbf5848d728`。
  - 更新时间：left 22:17、right 22:18、center 22:19、Windows 22:20。Windows 用时 15 秒，装前装后都没有 Jenkins 任务在跑，Jenkins 的进程没有变。
  - 四台都在运行 0.19.1，身份证书没变；设置与更新前的备份内容相同，center 只是条目顺序变了。
  - center 上三台都显示已连接，日志有更新后的 `connected @`，报错 0 条。
- 恢复连接（2026-12-23 20:47 至 20:49）：left 重新广播后 center 随即连上，说明缺陷一的原因找对了；随后 Windows 和 right 也连上。
  - 排查时误向 center 的漫键后台发了一段空数据，内存一度升到约 1.2 GB，并留下一行 `invalid json` 日志；内存之后自行降回约 48 MB，没有其他影响。
- 公开历史改成英文标题：
  - 覆盖前后逐个比对 46 个提交，代码、作者、日期、署名都相同，只有标题和提交号不同；上游提交不变。
  - 覆盖后从 GitHub 读取最近 100 个提交，标题里没有非英文字符。
  - 发布页仍是公开的最新版本，三个文件和 GitHub 记录的校验值都没变；没有触发任何打包或发布流程。
- 0.19.0 安装包：
  - 从公开提交 `c866b3acdab2a862f7fc5ae60cd08d52265f5985` 的干净副本构建，打包前测试 1286 项通过、0 失败；程序自报的提交号与它一致（标签后来随英文标题移到了新提交号，代码相同）。
  - Mac：通过苹果公证；用独立设置目录实际启动过，窗口正常打开，系统取到的是新图标。
  - Windows：在真机上核对签名有效、带时间戳，版本与图标正确。
  - 隐私：两个安装包里只出现签名中的公司信息（公司名称、所在省市、统一社会信用代码），没有姓名、邮箱、本机路径和内网地址。
  - 发布后以未登录身份重新下载，校验值与本地一致；五个自动打包流程都显示“已跳过”。
- 动图：13 个文件都从 GitHub 下载核对过；用浏览器打开英文与中文页面截图，动图正常显示。

## 人工补充
