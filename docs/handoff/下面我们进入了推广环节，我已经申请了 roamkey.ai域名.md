<!-- xanto-handoff:begin task=41e5ce5d-84fb-4974-8715-0bc3c60aa4bb -->
# 交接说明：RoamKey 官网建站（roamkey.ai，SEO/GEO）与九宫格宣传视频

- 更新时间：2026-12-24 23:24
- 涉及的仓库与分支：mousehop（fix/macos-stale-modifiers-double-click）、工作区之外 /Users/liuhonglei/.rec/claude/accounts/59881/config/projects/-Volumes-Data-workspace-tool-mousehop/memory、工作区之外 /private/tmp/claude-501/roamkey-verify、工作区之外 /private/var/folders/3w/nc3l44bn3rj2r242tfr_bmwr0000gn/T/tmp.dTEnbHJTWc、工作区之外 /private/var/folders/3w/nc3l44bn3rj2r242tfr_bmwr0000gn/T/roamkey-i18n-t053.re6muuqsvU、工作区之外 /private/var/folders/3w/nc3l44bn3rj2r242tfr_bmwr0000gn/T/tmp.Emup3Invj1、工作区之外 /private/tmp/claude-501/rk009-rm2rO5、工作区之外 /private/tmp/claude-501/rk009-review-4EMZyJ、工作区之外 /private/tmp/claude-501/rk010-ozH3Hf、工作区之外 /private/tmp/claude-501/mTIDBY、工作区之外 /private/tmp/claude-501/XqaW29/tr、工作区之外 /private/tmp/claude-501/fcx2MtFL/scripts、工作区之外 /private/tmp/claude-501/rk010-hdr-hrOZBF
- 尚未说明的改动：40 项
- 改动记录：完整
- 文件名沿用任务最初的名称，与上面的任务名称不同

## 尚未说明的改动（40 项）

以下改动在正文里还没有提到：写明它们，或列为「无需动作」并写明理由。

- 外部环境：47.82.148.33 上的 `swapon --show（命令返回失败）`
- 外部环境：47.82.148.33 上的 `timedatectl 2>/dev/null（命令返回失败）`
- 外部环境：47.82.148.33 上的 `ufw status 2>/dev/null`
- 外部环境：47.82.148.33 上的 `docker exec caddy sh -c "cat /etc/caddy/Caddyfile"`
- 外部环境：47.82.148.33 上的 `docker exec caddy sh -c "ls /data/caddy/certificates/* 2>/dev/null | head -20; …`
- 外部环境：47.82.148.33 上的 `docker exec caddy caddy version`
- 外部环境：47.82.148.33 上的 `docker exec caddy sh -c "ls -la /data; cat /data/sg-gateway.caddy | sed -E \"s/…`
- 外部环境：47.82.148.33 上的 `sshd -T 2>/dev/null`
- 外部环境：47.82.148.33 上的 `docker exec caddy caddy version`
- 外部环境：47.82.148.33 上的 `docker exec caddy id`
- 外部环境：47.82.148.33 上的 `$@`
- 外部环境：47.82.148.33 上的 `$@`
- 外部环境：47.82.148.33 上的 `$@`
- 外部环境：47.82.148.33 上的 `$@`
- 外部环境：47.82.148.33 上的 `python3 -c " import sys,json,time seen={} for l in sys.stdin: d=json.loads(l); …`
- 外部环境：$R 上的 `mkdir -p /var/lib/docker/volumes/caddy_data/_data/roamkey-site/logs`
- 外部环境：$R 上的 `scp -q -o BatchMode=yes website/deploy/roamkey.caddy $R:$P/roamkey.caddy`
- 外部环境：$R 上的 `docker exec caddy sh -c 'ls /data/roamkey-site/current/ | head -40 | tr "\n" " …`
- 外部环境：$R 上的 `} > /var/lib/docker/volumes/caddy_data/_data/roamkey-site/Caddyfile.candidate`
- 外部环境：$R 上的 `docker exec caddy caddy adapt --config /data/roamkey-site/Caddyfile.candidate -…`
- 外部环境：$R 上的 `python3 - <<PY`
- 外部环境：$R 上的 `docker exec caddy caddy validate --config /data/roamkey-site/Caddyfile.candidat…`
- 外部环境：$R 上的 `rm -f /tmp/rk-adapt.json /tmp/rk-adapt.err`
- 外部环境：$R 上的 `docker exec caddy caddy validate --config /data/roamkey-site/Caddyfile.candidat…`
- 外部环境：$R 上的 `rm -f /tmp/rk-val.out`
- 外部环境：$R 上的 `docker exec caddy sha256sum /etc/caddy/Caddyfile`
- 外部环境：$R 上的 `cp -p "/opt/xanto/Caddyfile" "$B"`
- 外部环境：$R 上的 `printf "\n# RoamKey 官网 roamkey.ai（2026-12-24）\nimport /data/roamkey-site/roamke…`
- 外部环境：$R 上的 `docker exec caddy tail -3 /etc/caddy/Caddyfile`
- 外部环境：$R 上的 `docker exec caddy caddy reload --config /etc/caddy/Caddyfile --adapter caddyfil…`
- 外部环境：$R 上的 `cat "$B" > "/opt/xanto/Caddyfile"`
- 外部环境：$R 上的 `rm -f /tmp/rk-reload.out`
- 外部环境：$H 上的 `cd 20261224T132725Z && while read p`
- 外部环境：${=ROAMKEY_DEPLOY_SSH_OPTS} 上的 `$ROAMKEY_DEPLOY_HOST df -h /`
- 仓库：tmp.dTEnbHJTWc
- 仓库：roamkey-i18n-t053.re6muuqsvU
- 仓库：tmp.Emup3Invj1
- 仓库：rk009-review-4EMZyJ
- 仓库：rk010-ozH3Hf
- 仓库：rk010-hdr-hrOZBF
<!-- xanto-handoff:end -->

# 交接：漫键官网（roamkey.ai）与宣传视频

更新时间：2026-12-25 04:10 UTC（官网、互动演示、内容栏目、对比系列、文章配图都已上线；0.19.2 已正式发布，官网下载页与更新日志已跟上；每周自动发文等用户打开平台总开关）

## 结论与背景

- 用户要求为漫键 RoamKey 做推广：在新域名 `roamkey.ai` 上建官网（对搜索引擎与 AI 助手最友好、有交互动效、持续发文），并做一支“从 3 台到 9 台九宫格”的宣传视频；给了一台阿里云轻量服务器（国际区，新加坡）。
- **官网已上线**：`https://roamkey.ai` 可访问，18 种语言各 6 个页面。这是四个部分里的第一部分（`specs/008-website-launch`）。
- 已完成：产品与行业研究；四份需求（用户 2026-12-24 确认，首发 18 种语言）；站点本体、发布与退回脚本、访问统计脚本；本机验收；服务器接入与正式域名下的验收；独立的只读证据复核。
- **第二部分已上线**（`specs/009-nine-grid-live-demo`，2026-12-24）：首页首屏的静态演示图换成了一面可以亲手操作的“设备墙”——默认 3 台，可切到 5 台与 9 台；鼠标、手指或方向键把指针推过共用边进入相邻电脑，打的字、复制的文字跟着指针走。没人操作 6 秒后它会自己示范，并依次长到 5 台、9 台再回到 3 台（屏幕窄于 360 像素或浏览器报告的处理器核数、内存不超过 2 时只在 3 台内示范，后者同时让动图一次只播一张）。同时全站加了滚动出现、页面切换过渡、浅色与深色的手动切换；特性段落的动图只在看得见时播放。不执行脚本、系统设了“减少动态效果”或脚本加载失败时，首页仍是原来的静态图加三步文字。
- **超出需求文字的一处**：自动示范“从 3 台长到 9 台”是代理的推导（研究记录 T21），依据是用户的原话与上线后的追问，没有经用户逐条确认；不想要时改回只在当前台数内示范即可。
- **第三部分的内容已上线**（`specs/010-content-publishing`，2026-12-24）：官网新增五个栏目（使用文档、对比、教程、博客、更新日志），共 34 篇文章、每篇 18 种语言；其中用户要求的同类产品对比系列 10 篇（`https://roamkey.ai/compare/`），每条关于其他产品的事实带来源，页面显示核对日期。另有订阅源、每篇的分享预览图、常见问题 16 问。
- **每周自动发文**：流程已建好并实际发出第一篇；平台定时任务已排在每周二、周五，但平台的“主动服务”总开关是关着的，打开之前不会执行（见“需要你动手的事项”第 0 条）。
- **文章配图与按新版改写已上线**（`specs/014-article-media`，2026-12-25）：34 篇文章都有真实窗口截图与网页动画；文章、截图与动画已按 0.19.2 的源码更新（拖卡片加入、后台传文件、复制文字上限 100 MiB）。
- **0.19.2 已正式发布**（超出“建站”的部分，用户 2026-12-24 原话“线上先官网，然后再开始打包发正式服”）：源码、标签 `v0.19.2`、两个签名安装包都在 `https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2`；官网下载页与 18 种语言的更新日志已指向它。
- **尚未进行**：第四部分——宣传视频（`specs/011-promo-video`）。
- 研究结论要点：不用 WordPress，用预先生成的静态站点；AI 助手的爬虫大多不执行脚本，全部正文不靠脚本可读。完整研究见 `.specify/discovery/website-promo/discovery.md`。

## 改动范围

- 仓库 `/Volumes/Data/workspace/tool/mousehop`，分支 `fix/macos-stale-modifiers-double-click`，官网与内部文档只提交在本地；产品源码到 `296879c` 为止已推送到公开仓库 `xanto-ai/roamkey` 的 `main`（公开提交 `4dec544`，标签 `v0.19.2`）：
  - 提交 `dfd6248`：研究记录、四份需求、第一部分的计划与任务清单。
  - 提交 `ed01c90`：站点源文件 `website/`、验收记录、计划与约定的更新。
  - 提交 `70150fb`：线上验收记录；`README.md` 与 `docs/readme/README.zh-CN.md` 各加一处官网链接；`website/public/favicon.ico`；简体中文一处用词。
  - 提交 `6fc713f`：第一部分的只读证据复核结论与两处更正。
  - 提交 `25a2aa8`：第二部分的计划、技术研究、实现约定与任务清单。
  - 提交 `eca7828`：第二部分的全部实现（51 个文件）——`website/src/demo/`（演示规则、输入与绘制、自动示范）、`website/src/components/DemoWall.astro` 与 `ThemeToggle.astro`、`website/src/styles/demo.css` 与 `motion.css`、两份单元测试、18 种语言各新增 29 条文字并改写 1 条、`docs/tour/wallpapers/` 新增 6 张壁纸、检查脚本与素材同步脚本的相应改动。
  - 提交 `9f2a222`：只读复核后补做的“性能低的电脑上降低复杂度”（6 个文件）。
  - 提交 `43f2492`、`58f9fae`：第二部分的验收记录、任务勾选与两轮只读复核的结论。
  - 第三部分：`5bc9698`（计划与约定）、`31596c9`、`df5bda9`、`853fb68`、`5b4fa85`（栏目、检查与发布程序、英文内容）、`1608555`（对比页核对后更正）、`78371e7`（17 种语言译文）、`d7867e9`（页头在中等宽度不再溢出）、`8aee0a8`（首批发布记录）、`30452c1`（验收记录）、`30ced29`（自动发文程序补缺口）、`6086633`（选题顺序）、`46ade89`（手册只看公开版本、打开开关）、`5ce59d1`（自动流程第一篇）、`30b69c7`（验收记录）、`2bdb992`（补三个选题），`22e8d9a`（只读复核后的更正与发布前把关），以及其后的发布记录与验收记录。
  - 第 014 项与 0.19.2：`f0594ce`、`303af46`（文章配图）、`66f5429`（发布记录）、`d663ef5`（验收登记）、`66b9734`（文章与素材按 0.19.2 更新）、`296879c`（发布 0.19.2：版本号、更新日志、下载地址）、`ccf20cb`（公开发布脚本补英文标题、官网源码不进公开仓库）、`75fd2aa`（发布记录）。
  - 提交 `4a4cdd7`：复制文字上限 100 MiB 的产品代码。它是同一目录里另一个任务做完但没有提交的改动，由本任务一并提交；其中一处测试时序与 `docs/GUIDE.md` 三处更正是本任务改的。
  - 0.19.2 发布之后：`5a3e3a2`（下载页与更新日志文章）、`a79ad70`、`c4eb286`（发布记录与日期）、`3b76f4e`（按只读复核更正，补齐验收记录）、`0e18e35`（发布记录）。
  - 本文件没有提交：文件开头由平台维护的部分含服务器地址，按“项目文件不写真实设备信息”的约定留在本地。
- `.specify/feature.json` 保持指向 `specs/005-windows-file-transfer`（同一工作目录有其他会话在并行开发）。
- 产品代码与 `docs/GUIDE.md`：只有上面 `4a4cdd7` 与 `296879c` 两次。
- 工作区之外（本机）：
  - `~/.ssh/known_hosts` 新增网站服务器的主机指纹。
  - 代理记忆目录里“官网域名与网站服务器”一条记录（不含密码）。
  - 临时目录里的验收工具、演练目录与原始输出（`/tmp/claude-501/roamkey-verify`、`/tmp/claude-501/roamkey-site-rehearsal`、`/tmp/claude-501/roamkey-caddy-dl`，以及第二部分的 `/tmp/claude-501/rk009-rm2rO5`），可随时删除；删除后第二部分的验收脚本（`roamkey-verify/demo.mjs`）也就没有了，它没有入库。
- 外部环境：
  - 网站服务器：见“需要你动手的事项”里的“服务器改动”。
  - 域名：用户本人在 Spaceship 添加了两条 A 记录；代理只做了查询。
  - 证书：入口服务向 Let's Encrypt 为 `roamkey.ai` 与 `www.roamkey.ai` 各申请了一张证书，联系邮箱 `open@suconnect.com`。
  - 即时通知接口 IndexNow（`api.indexnow.org`）：发布时提交新增与改动的公开页面地址，累计 828 个次。
  - 向 schema.org 官方校验器提交过四个页面（第一部分）与八个页面（第三部分）的内容；向第三方多地区检测服务提交过官网地址。都是公开内容。
- 文件开头“尚未说明的改动”里列出的几项：
  - 服务器上的只读查询（`ufw status`、`df -h`、`sshd -T`、`caddy version`、`id`、查看主配置与证书目录、`tail`、`sha256sum`、`caddy adapt`、`caddy validate` 等）：没有改动——无需动作。
  - 服务器上建目录、传配置片段、备份与追加主配置、重载入口服务：即“服务器改动”里 2026-12-24 接入官网的那几项；其中的候选配置与 `/tmp/rk-*` 是当时的临时文件，已删——无需动作。
  - `validator.schema.org` 上的提交：只是把公开页面交给官方校验器检查——无需动作。
  - 标为“仓库”的 `tmp.…`、`rk009-…`、`rk010-…`、`roamkey-i18n-…`、`tr`、`mTIDBY`：本机临时演练目录，不是交付内容——无需动作。
  - `roamkey-i18n/glossary.toml`：不是本任务的改动，是同一工作目录里另一个会话在改——无需动作。
  - 服务器上的 `swapon --show`、`timedatectl`：2026-12-23 登录被拒时拼在同一条命令里的只读查询，没有执行成功——无需动作。
  - `memory`：即上面说的代理记忆记录——无需动作。

## 需要你动手的事项

0. **打开平台的“主动服务”总开关**（不做的话，每周自动发文到点不会执行，网站不会有新文章）
   - 在哪做：灿兔（Xanto）的设置里，找到“主动服务”总开关并打开（具体菜单位置未核对）。
   - 到点时这台 Mac 要开着、灿兔要在运行。每次做什么、怎样暂停，见下面“第三部分新增的配置项”。
   - 下一次排期：2026-12-25 15:07 UTC（美国东部时间 10:07）。

1. **谷歌站长工具**（不做不影响访问，只是看不到收录数据；任务 T096）
   - 在哪做：用自己的谷歌账号登录 Google Search Console，添加“网域”资源 `roamkey.ai`。
   - 做什么：它会给一条 TXT 记录，加到 Spaceship 的解析里完成验证；然后提交站点地图 `https://roamkey.ai/sitemap.xml`。
2. **重置服务器 root 密码**（建议）
   - 原因：密码出现在对话里。发布已改用密钥登录，重置密码不影响发布。
   - 在哪做：阿里云控制台“重置密码”。密钥名称与用途：服务器 root 登录密码；不写入任何文件。
3. **决定是否实测“服务器重启后官网自动恢复”**（任务 T105）
   - 现状：只核对了入口容器的自动重启策略与 Docker 开机自启，没有重启服务器（会影响同机的其他线上服务）。建议在下次计划内重启后看一眼 `https://roamkey.ai`。
4. **2027-02-23 之后复查证书是否已自动续期**（任务 T103）
   - 做什么：执行“怎么验证”里的证书命令，到期日应晚于 2027-03-24。
5. **决定两件与 0.19.2 有关的事**
   - 是否修正“电脑名太长时自动发现失效”（见“风险与未完成”）。不修只影响名字超过 54 个字节的电脑，公开仓库首页的自动测试标志会一直显示失败。
   - 其余电脑是否升级到 0.19.2。2026-12-25 时 Windows 与一台 Mac 是 0.19.1，主控端是 0.19.2-rc.1，另一台 Mac 是 0.19.2。长文字与按键补发要两端都是新版。
6. **决定是否修正说明文件里的 Linux 构建命令**（后续事项）
   - `README.md` 与 `docs/GUIDE.md` 的 `sudo apt install …` 没有 `libdbus-1-dev`，而持续集成的配置里装了它。官网的命令已加上；两份说明文件没有改，也没有在 Linux 上实测是否确实缺它。
7. **官网源码要不要公开**：现在不公开（发布脚本已排除 `website/`，因为它含部署脚本、发布记录与联系邮箱）。要公开时告诉代理即可；不处理没有影响。

配置项（官网发布脚本读取的环境变量，都不写入仓库；只在执行发布的机器上设置）：

- `ROAMKEY_DEPLOY_HOST`：发布目标的登录串，形如 `root@<服务器>`；不是密钥但属于内部信息；与 `ROAMKEY_DEPLOY_PATH` 一起使用；缺失时发布脚本报用法错误退出（状态 2）。
- `ROAMKEY_DEPLOY_PATH`：服务器上官网目录的主机路径，即入口服务数据卷目录下的 `roamkey-site`（数据卷的主机路径用 `docker volume inspect caddy_data` 查看）；缺失时同上。
- `ROAMKEY_DEPLOY_SSH_OPTS`：可选，传给 ssh 的额外选项；本次用的是 `-o BatchMode=yes`。
- `ROAMKEY_DEPLOY_LOCAL`：可选，设为本机已存在的目录时发布到本机，用于演练；同时设置时以它为准。
- `ROAMKEY_DIST_DIR`、`ROAMKEY_CHECK_CMD`、`ROAMKEY_SYNC_MEDIA_CMD`、`ROAMKEY_BUILD_CMD`：可选，演练时替换构建产物目录与各步骤的命令；默认值见 `website/scripts/deploy.sh --help`。
- 站点配置片段 `website/deploy/roamkey.caddy` 里的可见设置：证书联系邮箱 `open@suconnect.com`（公开邮箱）；访问日志每 24 小时滚动、单个文件上限 50 MiB、最多保留 120 个旧文件、滚动后 90 天删除。不是密钥。日后若改日志滚动参数，按片段里的说明要重启入口服务才生效，需另行征得同意。

第二部分新增或改动的配置项：

- 服务器配置、环境变量、站点配置片段 `website/deploy/roamkey.caddy`：都没有改——无需动作。
- `website/package.json` 的 `scripts.test`：新增，值为 `node --test "tests/*.test.mjs"`，用来跑演示规则的单元测试；只在开发机上用，各环境相同，不是密钥；缺失时 `pnpm --dir website test` 报找不到脚本，不影响构建与发布——无需动作。
- 访客浏览器里的存储项 `roamkey.theme`（`localStorage`）：访客点了页头的外观按钮后写入 `dark` 或 `light`；所选与系统外观相同时删除；不是 cookie，不发往服务器；没有它时页面跟随系统外观。隐私页已在 18 种语言里补了这一句——无需动作。
- 文件开头列出的 `website/tsconfig.json`：第一部分建站时新建的 TypeScript 设置，第二部分没有改；`roamkey/Cargo.toml`：不是本任务的改动，是同一工作目录里另一个会话在改——都无需动作。

第三部分新增的配置项：

- 平台定时任务“官网自动发文”（不在仓库里）：每周二、周五 15:07 UTC（星期必须写成 `TUE,FRI`，平台把数字 1 当作周日）。每次按 `website/content/README.md` 的 “Automatic publishing” 写一篇、独立核对、译成 17 种语言、检查通过才上线、只提交到本地仓库。取消：在平台的定时任务列表里取消。
- 本机 git 私有配置（`.git/config`，不进提交）：`roamkey.deployHost`（登录串，内部信息）、`roamkey.deployPath`（服务器上的官网目录）、`roamkey.deploySshOpts`（`-o BatchMode=yes`）。定时任务从这里读发布目标；换电脑或重新克隆后要重新设置，缺失时自动发文停下并报告，不会误发。取值见上面的 `ROAMKEY_DEPLOY_*`。
- `website/content/schedule.json`：自动发文的开关与节奏，各环境只有这一份，不是密钥。`enabled`（现为 `true`；改为 `false` 即暂停，程序强制）、`perWeek`（2，只作说明）、`days`（`tue`、`fri`，要与定时任务一致）、`failures`（连续失败次数，满 2 自动停用，恢复时改回 0）、`pausedReason`（停用原因）。文件缺失或写错时自动发文停止并报错，手工发布不受影响。
- `website/public/indexnow-key.txt`：即时通知接口要求的公开标识文件，本来就要让所有人读到，不是密钥；缺失时通知会被拒，文章照常上线。
- 环境变量，都可选，只在演练或特殊机器上设置，不是密钥：`ROAMKEY_CONTENT_DIR`（换一个内容目录，默认 `website/content`）、`ROAMKEY_INDEXNOW_ENDPOINT`（换通知接口地址，默认官方接口）、`ROAMKEY_CHROME`（画预览图用的浏览器路径，默认找本机 Google Chrome；找不到时发布中止）。
- 发布的机器上要有：Google Chrome、ImageMagick（`magick`）、18 种语言的字体。这台 Mac 已具备——无需动作。

数据变更：无——无需动作。

服务器改动（2026-12-24，由 AI 说明，平台未核对；“已核对”指 AI 在操作后读回过远程实际状态）：

- 入口服务的主配置（主机上入口服务的配置目录里的 `Caddyfile`）
  - 改了什么：末尾追加一行注释与一行 `import /data/roamkey-site/roamkey.caddy`；原地追加，文件编号与属主不变。
  - 备份：同目录的 `Caddyfile.bak-20261224-before-roamkey`（校验值与改前一致）。
  - 仓库里的对应文件：没有（主配置不在本仓库）；被引入的片段是 `website/deploy/roamkey.caddy`。
  - 状态：已核对（追加后与事先校验过的副本逐字节相同；重载成功，容器未重启）。
- 入口服务数据卷里的新目录 `roamkey-site/`
  - 内容：`roamkey.caddy`（与仓库文件校验值一致）、`releases/`（五份发布，最多保留 5 份）、`current`（指向 `releases/20261224T195617Z`）、`logs/access.log`（无记录依据）。约 90 MB，日志会增长，有上限。
  - 备份：新增内容，无需备份。
  - 状态：已核对。
- 入口服务保存的证书：`roamkey.ai` 与 `www.roamkey.ai` 各一张，由入口服务自动管理。状态：已核对。
- root 的登录授权文件 `/root/.ssh/authorized_keys`
  - 改了什么：追加一行本机公钥，注释为 `roamkey-website-deploy-20261224`（4 行变 5 行）。
  - 备份：同目录的 `authorized_keys.bak-20261224-pre-roamkey-deploy`。
  - 仓库里的对应文件：没有。
  - 状态：已核对（密钥登录成功）。
- 第二部分上线（2026-12-24）只用发布脚本新增了三份发布并切换 `current`（第一次上线 `20261224T122537Z`；补做后的 `20261224T132631Z` 是提交命令写错时发出的，发布记录标着“含未提交改动”，内容与随后的提交相同；提交后重新发布为 `20261224T132725Z`），另做过几次只读查询；没有改入口配置，没有重载。状态：已核对（发布后读回 `current` 的指向与线上首页内容，线上首页与本机构建逐字节相同）。
- 第三部分上线（2026-12-24）只用发布脚本新增三份发布并切换 `current`：首批内容 `20261224T185055Z`、自动流程第一篇 `20261224T193054Z`、对比页更正 `20261224T195617Z`（当前）；发布脚本按“保留 5 份”删掉了最旧的 `20261224T081300Z`、`20261224T082114Z` 与 `20261224T122537Z`。入口配置没有改，没有重载。状态：已核对。
- 2026-12-25 只用发布脚本新增四份发布并切换 `current`：`20261225T012756Z`、`20261225T022115Z`、`20261225T032415Z`、`20261225T040724Z`（当前），更早的按“保留 5 份”删除。入口配置没有改。状态：已核对。
- 没有重启任何容器，没有安装任何程序，没有改动其他站点的配置。

## 上线步骤

**0.19.2：已完成**，以后发版照同样顺序：

1. 改版本号并提交（步骤见 `RELEASING.md`），从该提交导出干净副本，跑测试并打两个签名安装包。跑测试时 `CARGO_TARGET_DIR` 要指向干净目录。
2. `python3 scripts/publish-public.py` 检查通过后加 `--push`；把标签推到它输出的公开提交上。
3. 先建草稿 Release，传齐两个安装包与 `SHA256SUMS.txt`，再公开；匿名下载核对校验值。
4. 改 `website/src/data/release.json` 并新增更新日志文章，提交后执行 `node website/scripts/publish.mjs`，把它写出的发布记录与日期改动也提交。

**官网**

第一、第二、第三部分都已上线，实际执行的步骤与结果分别记录在 `specs/008-website-launch/acceptance.md` 、`specs/009-nine-grid-live-demo/acceptance.md` 与 `specs/010-content-publishing/acceptance.md`。今后发文章用 `node website/scripts/publish.mjs`（做法见 `website/content/README.md`）；更新官网其他内容：

1. 在仓库根目录设置 `ROAMKEY_DEPLOY_HOST` 与 `ROAMKEY_DEPLOY_PATH`（见上），执行 `website/scripts/deploy.sh`。
2. 它会依次同步演示图、构建、检查、上传、切换；检查不过会中止且线上不变。做完应看到 `deploy finished: current -> releases/<时间戳>`，约 40 秒。
3. 打开 `https://roamkey.ai` 确认改动可见。

## 怎么验证

- 可访问：`curl -s -o /dev/null -w '%{http_code}\n' https://roamkey.ai/` 应为 200；`http://roamkey.ai/`、`http://www.roamkey.ai/`、`https://www.roamkey.ai/` 应为 301 并指向 `https://roamkey.ai/`。
- 证书：`echo | openssl s_client -connect roamkey.ai:443 -servername roamkey.ai 2>/dev/null | openssl x509 -noout -issuer -dates`，颁发者为 Let's Encrypt，到期日 2027-03-24（续期后会更晚）。
- 当前线上是哪一份：设置好环境变量后执行 `website/scripts/rollback.sh --list`。
- 站点（本机）：`node website/scripts/sync-media.mjs`、`pnpm --dir website build`、`node website/scripts/check.mjs`，最后应输出 `check: OK. 18 languages, 356 text keys each, 810 pages, …, 34 articles`；`pnpm --dir website test` 应为 148 项通过。
- 文章：打开 `https://roamkey.ai/compare/`，应列出 10 篇；每篇有对比表、来源列表与核对日期。
- 自动发文：`node website/scripts/review.mjs` 会列出开关状态、剩余选题与最近的发布；`website/content/publish-log.jsonl` 每发一次多一行。
- 首页演示：打开 `https://roamkey.ai`，不点击，把鼠标从中间那台电脑向右推过边缘，指针应出现在右边电脑上；选“9 computers”应变成三行三列；不动鼠标约 6 秒后它会自己示范，约 15 秒时长到 9 台。
- 访问统计：把服务器上 `roamkey-site/logs/` 里的日志取回本机，执行 `node website/scripts/stats.mjs <日志文件…>`。

## 怎么退回去

- **退回之前先停自动发文**（把 `website/content/schedule.json` 的 `enabled` 改为 `false`）：退回只换线上那一份，仓库内容不变，下一次发布会把撤下的内容重新发上去。要长期撤下的内容，还要在仓库里改掉。
- 退回上一份官网内容：`website/scripts/rollback.sh`（约 10 秒）；指定某一份：`website/scripts/rollback.sh <发布名>`。
- 停止自动发文：把 `website/content/schedule.json` 的 `enabled` 改为 `false`，或在平台上取消定时任务；已上线的文章不受影响。
- 撤下某一篇：删掉它的目录并在 `redirects.json` 登记旧地址指向栏目列表，再发布（做法见 `website/content/README.md`）。
- 撤掉全部内容栏目：`website/scripts/rollback.sh 20261224T132725Z`，线上回到第二部分（未验证；服务器只留 5 份发布，再发 2 次后这一份就会被删，之后只能从仓库的旧提交重新构建）。已提交给搜索引擎的地址会变成 404，直到它们重新抓取。
- 回到没有九宫格演示的第一部分：服务器上已没有那一份发布，只能从提交 `70150fb` 重新构建后发布（未验证）。
- 把官网从服务器上撤下：删掉主配置末尾那两行（或用备份 `Caddyfile.bak-20261224-before-roamkey` 的内容原地覆盖），在入口容器里校验后重载；`roamkey-site/` 目录可随后删除。撤下后域名仍指向服务器，会得到空白页。
- 撤掉发布用的登录公钥：从 `/root/.ssh/authorized_keys` 删掉注释为 `roamkey-website-deploy-20261224` 的那一行。
- 域名解析：在 Spaceship 把两条 A 记录改回或删除。
- 仓库：回退对应的提交。
- 不可恢复的：已签发的证书会留在公开的证书透明度日志里（域名因此已被扫描程序发现）。

## 关键决定

用户本人的决定（2026-12-24）：

- 官网首发 18 种语言；同意发布到 `roamkey.ai` 正式环境，每部分验收通过即上线。
- 域名解析由用户本人处理（已完成）。
- 发布者写“小联科技”，邮箱 `open@suconnect.com`，其他语言自行翻译。
- 自动写好的文章检查通过就上线；站长工具用谷歌的；视频先直接放官网服务器。
- 同意改动服务器上共用的入口配置与追加登录公钥：答复原文是“统一”，代理按同音的“同意”理解后执行（此前的提问是“两项都同意的话回一句‘同意’”）。

代理的推导（未经用户逐条确认，记录在研究记录 T01–T21 与 `specs/010-content-publishing/research.md`）：

- 每周自动发文 2 篇、周二与周五；由本机的平台定时任务执行，不在服务器上装程序。
- 对比页复核按核对日期满 90 天提醒；改地址后用立即跳转的页面，不改服务器配置。
- 不用 WordPress，用 Astro 生成静态站点；放弃的是后台写作界面。
- 17 种非英语版本由 AI 依据产品用语翻译，没有母语者审校；每页留译文反馈入口。
- 发布者的外文写法用 “Xiaolian Technology”；公司若有正式外文名需用户告知。
- 官网只放静态文件，不在共用服务器上装新程序；静态文件放进入口服务已挂载的数据卷，避免重建容器影响其他服务。
- 官网写已公开版本的事实，不写开发中的功能。例外：用户 2026-12-24 决定官网先按 0.19.2 更新，再发布 0.19.2。
- 新版号定为 0.19.2（0.19.1 没有公开过，主控端试用的是 0.19.2-rc.1）；用户未反对。
- 两个平台的安装包一起发布，没有先单独发布 Mac 版。
- Mac 自动测试的两项失败没有撤回 0.19.2：0.19.0 的代码相同，不是新引入的。
- Synergy 的按月方案只对部分访客显示，照实写进对比页。
- 访问日志每天滚动一次，使隐私页“最多保留 91 天”的说法成立。
- 首屏静态图另存一份较小的 WebP，动图在静态图画出来之后再加载。
- 发布用的登录公钥用的是本机默认的那把（`~/.ssh/id_ed25519`），没有另建专用密钥。
- 首页演示无人操作时自动从 3 台长到 5 台、9 台再循环（T21）。放弃的是“只在访客自己选的台数内示范”。
- 演示用普通页面元素与手写脚本实现，不用画布与动画库；不锁定鼠标指针，鼠标一出演示区就回到普通网页；不读取访客的系统剪贴板，演示里的复制粘贴只在页面内。
- 页面切换用浏览器自带的跨页面过渡，不改成单页应用；每个页面仍是独立的 HTML。
- 滚动出现时文字只位移、不淡入，只有图片淡入（最初的做法让文字对比度不足，实测后改掉）。
- 首页首屏最大的那张图保持为原来的静态图，演示脚本在它画出来之后才加载。

## 风险与未完成

- **电脑名太长时自动发现失效（没有修）**：`roamkey/src/discovery.rs` 把主机名与 9 个字符拼成广播名，超过 63 字节时第三方库 `mdns-sd` 崩溃，自动发现停止。依据是代码与公开仓库 Mac 自动测试的报错（运行 51715915671，重跑仍是同两项失败）；“测试机名字太长”是推断，日志没有打印名字。建议按字符边界截短。
- **Windows 上的 0.19.2**：发布前只验了签名并确认程序能启动。用户 2026-12-25 要求在 Windows 上做完整测试，已在平台派发协作任务“在 Windows 真机上完整测试漫键 0.19.2”（2026-12-25 04:20 UTC 创建，结果未回）；它会把那台 Windows 从 0.19.1 升级到 0.19.2，结果写入 `specs/005-windows-file-transfer/windows-desktop-acceptance.md`（无记录依据）。之后按结果更新官网与发布说明里“还没有在真实的 Windows 桌面上完整跑过”的说法。
- **已知小问题（没有改）**：主控端每约 5 秒探测一次对方的文件通道，对方日志出现 `tls handshake eof` 告警，不影响使用；这是日志现象，原因是推测。
- **长文字与按键补发**只在 Mac 之间实测过，Windows 与 Linux 没有。
- **停在哪里**：第一部分只剩需要用户或时间的三项（T096 谷歌站长工具、T103 续期复查、T105 重启恢复实测）；第二部分已上线并写了验收记录；第三部分内容已上线，定时任务到点执行还没有发生过，满 4 周与满 8 周的两项指标要以后核实；第四部分（宣传视频）只有已确认的需求，尚未做计划。
- **做官网其他改动期间，自动发文会停下**：网站目录里有没提交的改动，或有提交后还没手工发布过的改动时，自动发文拒绝执行，等手工发布一次后恢复。
- **自动发文由 AI 写、AI 核对、AI 翻译**，没有人审；机器检查只认得固定写法。限定见 `specs/010-content-publishing/acceptance.md` 第九节。
- **产品手册里顺带发现、没有改的几处**：`docs/GUIDE.md` 的 Linux 桌面文件路径、Arch 包名（应为 `gtk4`）、一条配置示例的注释，以及“encrypts all network traffic using DTLS”一句（文件传输用的是 TLS）。
- **产品事实页**加菜单后在模拟慢网下慢约 150 毫秒，仍远低于上限，没有处理。
- **第二部分只在一种浏览器里测过**：一台 Mac 上的无头 Chrome。Safari、Firefox、真实手机与平板、真实输入法、真实读屏软件都没有测；触屏、“减少动态效果”、处理器降速都是浏览器的模拟。“交互响应”一项实验室里测不到。新增 29 条、改写 1 条文字的 17 种译文无人审校。详见 `specs/009-nine-grid-live-demo/acceptance.md` 的“未进行的项目与限定”。
- **验收脚本没有入库**：在本机临时目录，清理后重做验收要重写或另存。
- **服务器与其他线上服务共用**：今后每次改入口配置仍有影响其他服务的可能；本次接入前后对已有 25 个地址的探测结果完全相同，但探测是在服务器本机发出的，没有比较外网路径与原有站点的证书状态。
- **扫描**：证书签发后几分钟内就有程序扫描 `/.env`（无记录依据） 之类的地址（都是 404）。站点是纯静态文件，没有可泄露的内容。
- **访问统计按浏览器标识分类，不核实身份**：冒名的扫描会被计入“AI 爬虫”。
- **速度**：第一部分上线时线上首页主要内容出现 2.2 秒（上限 2.5 秒，只测了一次）。第二部分上线前后各测 3 次，中位数 1.87 秒与 1.70 秒，没有测到变慢；单次之间相差可达 0.8 秒，测量机经代理出网，只有这一个测量点。
- **译文质量**：17 种语言无人审校。**演示图片**只有英文与简体中文两套。
- **只在模拟环境里看过**：Windows、Linux、手机上的观感没有在真机上打开；浏览器里点下载按钮后的实际下载动作没有执行（下载用命令行验证过）。
- **磁盘**：服务器系统盘剩约 12 GB；视频上线时要再核一次空间。
- **本机端口探测不可信**：本机出网走代理隧道。
- **全自动发文**：用户已选择检查通过即上线；谷歌的指南要求 AI 内容发布前由人核查事实，这一风险已向用户说明。

## 证据

- 全部验收结果：`specs/008-website-launch/acceptance.md`（本机验收、线上验收、独立核对、只读证据复核）。
- 线上（2026-12-24）：两张证书受信任、到期 2027-03-24；三种非规范地址 301 到规范地址；12 个国外节点全部 200；Lighthouse 手机档首页 2.2 秒、下载页 1.5 秒、产品事实页 0.9 秒、布局偏移 0；线上发布 37 秒、退回 9 秒，约每 4 秒一次共 150 次探测全部正常；线上文件与本机构建逐文件一致（143 个）；两个安装包完整下载后校验值与页面一致。
- 原有服务：接入前后 4 个容器的启动时间与重启次数、监听端口、25 个地址的应答完全相同。
- 本机：构建 108 页；检查脚本通过；四种宽度 × 108 页无横向溢出；axe 216 次检查零问题（颜色对比度有 176 次工具未能判定）；发布、中止、退回、改版本号演练通过。
- 独立核对：产品事实对照公开版文档与代码，查出 10 处并已修正；17 种语言的界面用语 340 处逐字比对，338 处相同、2 处为语法变格。
- 只读证据复核：未参与实施的子代理独立抽查线上各项，与记录一致；它指出的几处说得过满的地方已更正。
- 任务清单：`specs/008-website-launch/tasks.md` 共 105 条，完成 100 条，其余见该文件的“状态记录”。
- 第二部分的全部验收结果：`specs/009-nine-grid-live-demo/acceptance.md`。要点：构建 108 页、检查脚本通过、单元测试 56 项通过；同一份验收脚本（31 个测试、217 条断言）与复核后补写的 35 条断言在本机与 `https://roamkey.ai` 各跑一遍，都是全部通过；三种布局的相邻方向 4、8、24 个全通，没有邻居的边全部挡住；指针跟随每秒 60 帧（处理器降速 4 倍时相同）；18 种语言首页 axe 36 次检查零问题；第一部分的两份回归脚本原样重跑无问题；线上首页与本机构建逐字节相同。
- 第二部分的任务清单：`specs/009-nine-grid-live-demo/tasks.md` 共 94 条，其余见该文件的“状态记录”。只读证据复核做了两轮：第一轮“修正后可以交付”，指出的问题已处理；第二轮“可以交付”。见验收记录末尾。
- 第三部分的全部验收结果：`specs/010-content-publishing/acceptance.md`。要点：线上 198 个对比页面全部 200，都有对比表、来源与核对日期；684 个文章与栏目页在 4 种宽度下无横向溢出；单元测试 133 项通过；停用后触发不发文、恢复后照常；文章页手机档主要内容出现最慢 1.48 秒。任务清单 151 条完成 148 条；只读复核两轮，结论“可以交付”。
- 第 014 项：`specs/014-article-media/acceptance.md`。更新后的官网（`20261225T032415Z`）线上 630 个文章页与 `20261225T040724Z` 逐页打开，图片都正常，没有横向溢出；只读复核结论“可以交付”。
- Windows 安装包 `RoamKey-0.19.2-windows-x64-setup.exe`，SHA-256 `de987427ab69376ddbc234da9627055ff50d53ee01403aee328b5b3df13f0aef`，签名有效并带时间戳。两个安装包从 GitHub 匿名下载后校验值一致。
- 0.19.2：干净构建目录里完整测试两遍，都是 1665 项通过、0 失败。Mac 安装包 `RoamKey-0.19.2-macos-arm64.dmg`，SHA-256 `f304ff60d31a9b247cf70f27966a3ef1f875cc8adda936d3ef6d25e92eeffb56`，签名、公证与票据校验通过；另一个会话把一台 Mac 从 0.19.1 换装到它，启动正常并自动连上主控端。
- 长文字：两台真实 Mac 互传 1、20、100 MiB，双向校验值一致；超限提示、开关、传输中断都符合设计。

## 人工补充
