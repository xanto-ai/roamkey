<!-- xanto-handoff:begin task=8646ccae-29f4-444a-b472-117a1bc453a7 -->
# 交接说明：漫键 RoamKey 新标志、动图教程与 GitHub 开源发布

- 更新时间：2026-12-22 09:21
- 涉及的仓库与分支：mousehop（fix/macos-stale-modifiers-double-click）
- 尚未说明的改动：8 项
- 改动记录：完整
- 文件名沿用任务最初的名称，与上面的任务名称不同

## 尚未说明的改动（8 项）

以下改动在正文里还没有提到：写明它们，或列为「无需动作」并写明理由。

- 配置：`.github/workflows/cachix.yml`（mousehop）
- 配置：`.github/workflows/ci.yml`（mousehop）
- 配置：`.github/workflows/release-plz.yml`（mousehop）
- 配置：`.github/workflows/release.yml`（mousehop）
- 配置：`.github/workflows/workflow-drift-check.yml`（mousehop）
- 配置：`roamkey/src/testdata/legacy-config-center.toml`（mousehop）
- 配置：`roamkey/src/testdata/legacy-config-left.toml`（mousehop）
- 配置：`roamkey/src/testdata/legacy-config-right.toml`（mousehop）
<!-- xanto-handoff:end -->

# 交接：清理旧日志、新标志、动图教程与 GitHub 开源发布

## 结论与背景

- 范围超出标题。用户一次提了四件事：删掉旧日志、重新设计标志、参照 stablyai/orca 的介绍页做动图教程、在 GitHub 账户 xanto-ai 下新建 roamkey 项目并合法开源。
- 旧日志：0.18.1 之前的版本会把控制其他电脑时按的每个键写进日志，可能含密码。三台 Mac 上这部分日志已删除。
- 新标志：一枚键帽分成左右两台电脑，指针正跨过中缝，左深蓝、右琥珀。
- 介绍页：英文与简体中文两版，七段动图。原来的长手册移到 `docs/GUIDE.md`。
- 公开仓库：[xanto-ai/roamkey](https://github.com/xanto-ai/roamkey)，许可证 GPL-3.0-or-later，与上游相同。

## 改动范围

- 本地仓库 `/Volumes/Data/workspace/tool/mousehop`，分支 `fix/macos-stale-modifiers-double-click`，提交 `e733936`、`0570657`、`8596862`、`7690eab`、`67127ee`、`1689d47`、`8874d40`、`f20038b`、`9d0a0aa`、`0032de8`、`5b025b2`、`3824478`。这个分支本身没有推送，公开仓库里是整理过的版本。
  - 标志：`roamkey-gtk/resources/com.roamkey.RoamKey.svg`、`roamkey/assets/com.roamkey.RoamKey.svg`（两份相同）、`roamkey-gtk/resources/icons/roamkey-tray.svg`、`assets/icons/png/roamkey-512.png`。
  - 介绍页：`README.md`、`docs/readme/README.zh-CN.md`、`docs/GUIDE.md`、`screenshots/roamkey-prefs.png`。
  - 动图：成品在 `docs/assets/tour/`，源文件在 `docs/tour/`，界面录制工具 `roamkey-gtk/examples/ui_tour.rs`。
  - 发布：`NOTICE`、`RELEASING.md`、`.github/workflows/`、`scripts/publish-public.py`；测试样例配置移到 `roamkey/src/testdata/`。
- GitHub：新建公开仓库 `xanto-ai/roamkey`，只有 `main` 分支，当前提交 `33ddbeb1fb98c6c714326e452d8f1d233aafbac6`，对应本地 `3824478`。原有的 `xanto-ai/mousehop` 没有动。
- 三台 Mac（right、center、left）：只动了 `~/Library/Logs/Mousehop/` 与 `~/Library/Logs/RoamKey/`。Windows 电脑没有动。

## 需要你动手的事项

- 决定要不要在 GitHub 上发布安装包。在哪做：`xanto-ai/roamkey` 的 Releases；做什么：上传签名后的 Mac 与 Windows 安装包，并把介绍页“安装”一节改成下载链接；不做会怎样：访客只能自己从源码构建，尝试的人会少很多。注意：安装包的签名会公开证书上的公司名称。
- 决定何时出新版并升级电脑。新标志只在代码里，电脑上装的 0.18.1 仍是旧图标。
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
  - `.github/workflows/ci.yml` 与 `.github/workflows/release.yml`：在 Windows 编译界面库那一步新增环境变量 `RUSTUP_TOOLCHAIN`，值固定为 `stable`，不是密钥，已写在文件里。原因：编译界面库的工具要求比项目固定版本更新的 Rust。只影响这一步，漫键本身仍用项目固定的版本。
  - `.github/workflows/ci.yml`：新增 `workflow_dispatch`，可以在 GitHub 页面上手动启动自动测试，没有参数。
  - `.github/workflows/ci.yml`：自动测试不再包含 Intel Mac（`macos-15-intel`）；测试命令新增参数 `--no-fail-fast`，有一项失败也会把其余的跑完；新增 `timeout-minutes`，值为 90，测试挂住时最多占用 90 分钟；Windows 的界面库编好后立刻存入缓存（新增步骤 `Windows - save gtk cache`），后面的测试失败也不用重新编译。
  - `.gitattributes`：新增，内容为 `* text=auto eol=lf`，让所有系统取到的代码都用同一种换行符。现有文件本来就是这种格式，内容没有变化。
  - `.github/workflows/workflow-drift-check.yml`：已删除。它只用于上游作者的几个仓库互相比对，对本项目没有用。
  - `roamkey/src/testdata/legacy-config-center.toml`、`legacy-config-left.toml`、`legacy-config-right.toml`：自动测试读旧版配置用的样例，从 `specs/` 复制过来，因为公开版不含 `specs/`。程序运行时不读取；里面的地址、名称、证书指纹都是样例，与本机配置里的真实指纹没有重合。
  - `roamkey-gtk/resources/` 等图标改动：重新编译后自动生效。

## 上线步骤

公开仓库已经推送。以后更新公开仓库：

1. 在本仓库把改动提交到当前分支。应看到：`git status` 里没有要发布的未提交改动（未提交的内容不会带上）。
2. 运行 `scripts/publish-public.py`。应看到：“检查通过”和提交号；命中敏感内容会列出并停止。
3. 运行 `scripts/publish-public.py --push`。应看到：`main -> main`，且不需要强制推送。

## 怎么验证

1. 打开 [项目主页](https://github.com/xanto-ai/roamkey)：标志、七段动图正常显示并循环播放，右侧显示 GPL-3.0 license。
2. 打开中文版介绍页：动图里的文字是中文。
3. 重新编译后打开程序：程序坞、菜单栏图标是新标志。
4. 在任意一台 Mac 上运行 `grep -acE 'key: ?[0-9]+' ~/Library/Logs/RoamKey/*`：每个文件都是 0。

## 怎么退回去

- 标志与介绍页：还原上面列出的本地提交，再运行发布脚本。
- 公开仓库：可在 GitHub 上改为私有或删除；但已经公开过的内容可能已被别人复制，收不回来。
- 旧日志：已删除，不可恢复。

## 关键决定

- “旧日志”按之前向用户提的问题理解：原问题是“三台 Mac 上漫键和旧版 Mousehop 里含按键记录的日志要不要删”。本次用户的“删掉旧日志”是答复。升级到 0.18.1 之后的日志保留，用于排查问题。
- 公开版保留上游全部提交，提交号不变，作者署名完整；`LICENSE` 一字未改；`NOTICE` 写明来源版本与修改日期。
- 我们自己的提交在公开版里做了整理：去掉 `specs/`、`.specify/`、`docs/handoff/`，因为里面有公司名、内部电脑情况和对话原话；作者改为 GitHub 账号的匿名邮箱，不公开工作邮箱。本地分支不受影响。
- 新建独立仓库，没有沿用 GitHub 的 fork 关系；来源在介绍页和 `NOTICE` 里写明。
- 动图用 WebP 格式，与 orca 相同，比 GIF 清晰且小。漫键窗口全部由真实界面生成，桌面和其他应用是示意画面，页面上已注明。
- 介绍页如实写明：没有安装包、Windows 传文件有待更多实测、Linux 的排列功能没有测过。

## 风险与未完成

- 自动测试的结果见“证据”。
- 已知问题，没有修：在 Windows 上，`roamkey cli` 这类“发一条命令就退出”的用法，命令可能丢失。
  - 原因：Windows 上命令行与后台程序用本机网络连接通信；命令行退出后，后台程序若还在往这个连接写状态，Windows 会丢掉对方已发来但还没读的内容。Mac 和 Linux 用另一种连接方式，不受影响；上游的写法有同样的隐患。
  - 依据：自动测试 `a_request_left_by_a_frontend_that_hung_up_is_still_read` 在 Windows 上一直等不到那条命令，挂了一个半小时。没有在真实 Windows 电脑上用命令行复现过。
  - 现状：这项测试在 Windows 上标注为跳过，原因写在 `roamkey-ipc/src/listen.rs`。要彻底修，需要让命令行等后台程序确认收到再退出，两端都要改，并在 Windows 上实测。
- Intel Mac 没有自动测试：Homebrew 不再为它提供现成的界面库，从源码编译要好几个小时；上游 Mousehop 已在 2026-12-21 停止发布 Intel 版（[上游说明](https://github.com/jondkinney/mousehop/pull/100)）。漫键是否继续支持 Intel Mac 还没有决定，`.github/workflows/release.yml` 里的 Intel 安装包步骤保留未动，将来在 GitHub 上自动打包时很可能卡在同一处。
- 新版 macOS 会给小尺寸的传统图标垫一层灰底，旧标志也一样；要去掉需改用苹果新的图标格式，本次没有做。
- 菜单栏与托盘图标用程序实际的渲染方式出图检查过，没有在 Windows 和 Linux 的真实托盘里看过。
- 本机 `~/Library/Logs/Mousehop/` 里留下 `ping-monitor.sh`、`ping-pro.log`，是 12 月上旬的网络测速记录，没有按键内容，没有删。
- 长文字剪贴板功能正由另一个会话开发，未提交，公开版不含。做完后要把两份介绍页里的“4 KiB”改掉。

## 证据

- 日志：center 删除前有约 8.97 万行按键记录；三台删除后逐个文件复查都是 0 行，后台进程号没变，日志仍在写入。
- 标志：16 像素到 512 像素、深浅背景都渲染查看过；按介绍页步骤构建 macOS 应用成功，系统取到的应用图标是新标志。
- 公开版代码：导出干净副本，在 macOS 上格式、静态检查通过，测试 1286 项通过、0 失败、1 项忽略。
- 隐私：对全部待公开提交与文件扫描，没有密钥、真实地址、设备名、姓名、工作邮箱。另取本机配置里的 4 个真实证书指纹反查公开仓库全部历史，重合 0 个。
- 自动测试：公开仓库提交 `33ddbeb1fb98c6c714326e452d8f1d233aafbac6` 全部通过（[运行记录](https://github.com/xanto-ai/roamkey/actions/runs/51116811972)）。
  - Linux：1161 项通过、0 失败、1 项跳过。
  - Windows：1194 项通过、0 失败、3 项跳过；其中一项是“风险与未完成”里写的已知问题，另两项会弹出窗口，默认不跑。
  - Apple 芯片 Mac：1286 项通过、0 失败、1 项跳过。
- 动图：13 个文件都从 GitHub 下载核对过；用浏览器打开英文与中文页面截图，动图正常显示。

## 人工补充
