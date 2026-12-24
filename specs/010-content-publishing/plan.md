# Implementation Plan: 内容栏目与持续发文

**Branch**: `010-content-publishing`（仅作标识，在当前分支 `fix/macos-stale-modifiers-double-click` 上开发） | **Date**: 2026-12-24 | **Spec**: [spec.md](spec.md)

**Input**: `specs/010-content-publishing/spec.md`；研究记录 `.specify/discovery/website-promo/discovery.md`；前序交付 `specs/008-website-launch`、`specs/009-nine-grid-live-demo`（均已上线，线上发布名 `20261224T122537Z`）

## Summary

给官网加上五个内容栏目（使用文档、对比、教程、博客、更新日志）与首批 33 篇内容，每篇 18 种语言；文章是仓库里的 Markdown 文件，新增一篇只需新增它自己的文件，列表、首页“最新文章”、站点地图、订阅源、预览图自动跟上。发布前有 12 条自动检查，不过就不上线。发布后向 IndexNow 提交地址并留下发布记录。最后启用每周两篇的自动发文：平台的定时任务触发代理按手册写作、独立核对事实、翻译、发布。

## Technical Context

**Language/Version**: TypeScript、Astro 组件、Markdown；Node 22.24（与前两部分相同）

**Primary Dependencies**: Astro 7.5.3 自带的内容集合与 Markdown 渲染。至多新增一个开发依赖用于在脚本里解析 YAML 信息区（`yaml`，锁定版本）；不引入界面框架与订阅源生成库

**Storage**: 仓库里的文件（`website/content/`）。无数据库

**Testing**: `node --test "tests/*.test.mjs"`（检查规则的单元测试，样例在测试里临时生成）；`website/scripts/content-check.mjs`；`website/scripts/check.mjs`（扩充对内容页的检查）；`ROAMKEY_CONTENT_DIR` 指向临时内容目录的构建演练；无头 Chrome 回读；Lighthouse；schema.org 校验器

**Target Platform**: 静态文件，由已上线的服务器提供；服务器配置不改动。预览图与发布在这台 Mac 上进行

**Project Type**: 静态网站（`website/`）

**Performance Goals**: 文章页手机档 LCP 不超过 2.5 秒、CLS 不超过 0.1、不新增脚本；一次发布不超过 10 分钟（SC-004）

**Constraints**: 前两部分的全部约定继续成立；官网只写已公开版本（0.19.0）的事实；对比页的每条事实带来源与核对日期（FR-006）；不改服务器配置；仓库文件不出现内部设备信息（FR-019）；`website/` 下的源码注释与脚本输出用英文

**Scale/Scope**: 首批 33 篇 × 18 种语言 = 594 个文章页，加 90 个列表页，全站从 108 页增加到 792 页；界面文字新增约 45 条 × 18 种语言；选题 30 个以上

## Constitution Check

- 一、只做被要求的事：评论、站内搜索、邮件订阅、到第三方社区发帖都不做（spec 的假设）；真正的 301 跳转需要改服务器配置，列为后续事项。通过。
- 二至六：不改 Rust 代码，不适用。
- 七、文档与代码同步：`website/README.md` 补充内容栏目。`docs/GUIDE.md` 与两份 `CHANGELOG.md` 不改。通过。
- 质量门：`pnpm --dir website build`、`node website/scripts/check.mjs`（含内容检查）、`pnpm --dir website test`。Rust 的质量门不受影响，不运行。

## 设计要点

详见 [research.md](research.md) 与 [contracts/content-contract.md](contracts/content-contract.md)。

- 一篇一个目录、一种语言一个文件；英文是原文，17 种译文由翻译步骤生成并入库（R1）。
- 仍用一条路由生成全部页面（R3）；地址与锚点 18 种语言相同（R2、R4）。
- 对比页的事实写在表格与段落里，来源用脚注，可机械检查（R5）。
- 产品事实的机械检查只拦得住版本号、受管的数字与否定清单；每篇另有独立的事实核对（R6）。
- 预览图每篇每语言一张，发布时画，不入库（R9）。
- 改地址后的跳转用立即跳转的页面，不改服务器配置（R12）。
- 自动发文由平台的定时任务触发，可用 `schedule.json` 或取消定时任务两种办法暂停（R14）。

## Project Structure

### Documentation (this feature)

```text
specs/010-content-publishing/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/content-contract.md
├── checklists/requirements.md
├── tasks.md
└── acceptance.md          # 验收时生成
```

### Source Code (repository root)

新增的作者文件（56 个）。

基础与脚本（23 个）：

```text
website/
├── src/
│   ├── content.config.ts               # 内容集合与信息区的字段定义
│   ├── data/content.ts                 # 栏目、地址、排序、上下篇、相关文章、语言版本
│   ├── markdown/plugins.mjs            # 站内链接加语言前缀、统一锚点、站外链接属性、表格外框
│   ├── components/
│   │   ├── PageSection.astro           # 栏目列表页
│   │   ├── PageArticle.astro           # 文章页
│   │   └── ArticleList.astro           # 列表条目（列表页与首页“最新文章”共用）
│   ├── styles/article.css              # 文章与列表的样式（只进内容页）
│   └── pages/[...lang]/feed.xml.ts     # 每种语言的订阅源
├── scripts/
│   ├── content-check.mjs               # 发布检查（约定第 7 节）
│   ├── og.mjs                          # 画预览图
│   ├── publish.mjs                     # 发布：检查、更新日期、上传、通知、记录
│   ├── notify.mjs                      # 向 IndexNow 提交地址
│   └── review.mjs                      # 到期复核清单与发文状态
├── tests/content-check.test.mjs        # 检查规则的单元测试
├── public/indexnow-key.txt             # IndexNow 的公开密钥文件
└── content/
    ├── README.md                       # 写作与发布手册
    ├── products.json
    ├── facts.json
    ├── topics.json
    ├── redirects.json
    ├── schedule.json
    ├── published.json
    └── publish-log.jsonl
```

英文原文（33 个）：

```text
website/content/
├── docs/
│   ├── getting-started/en.md           # Getting Started、Roles
│   ├── adding-a-computer/en.md         # Allowing a new computer、Discover、Adding a computer by IP address
│   ├── who-may-control/en.md           # Who may control a computer
│   ├── arranging-computers/en.md       # Arranging computers
│   ├── changing-the-host/en.md         # Changing the host
│   ├── clipboard-sync/en.md            # Clipboard Sync 及其小节（不含复制文件）
│   ├── copying-files/en.md             # Copying files、Windows、Windows limitations、Limitations
│   ├── settings-and-language/en.md     # Settings、Language
│   ├── encryption/en.md                # Encryption、Security of automatic joining
│   ├── os-support/en.md                # OS Support、Caveats、Android & IOS、Detailed OS Support
│   ├── installation/en.md              # Installation、Launch at Login、两节 Upgrading
│   ├── configuration/en.md             # Configuration、Sharing defaults、Command as Control、Require a modifier、Multi-homed peers
│   ├── command-line/en.md              # Usage、Logs、Systemd Service
│   └── building-from-source/en.md      # 三种编译安装方式、Conditional compilation、Dependencies & Compiling from Source
├── compare/
│   ├── synergy/en.md
│   ├── deskflow/en.md
│   ├── input-leap-and-barrier/en.md
│   ├── lan-mouse/en.md
│   ├── mouse-without-borders/en.md
│   ├── logitech-flow/en.md
│   ├── apple-universal-control/en.md
│   ├── sharemouse/en.md
│   └── software-kvm-overview/en.md     # 同类软件总览
├── guides/
│   ├── what-is-a-software-kvm/en.md    # 软件 KVM 是什么，和硬件切换器的区别
│   ├── computers-cannot-connect/en.md  # 电脑找不到对方、连不上怎么办
│   ├── share-keyboard-and-mouse-between-mac-and-windows/en.md
│   ├── copy-and-paste-between-computers/en.md
│   ├── roamkey-on-linux/en.md          # Wayland 与 X11 下能做什么、不能做什么
│   └── three-or-more-computers/en.md   # 三台及以上怎样排列
├── blog/
│   ├── introducing-roamkey/en.md
│   ├── encryption-by-default/en.md
│   └── eighteen-languages/en.md
└── changelog/
    └── 0-19-0/en.md
```

修改的作者文件（36 个）：

```text
website/
├── astro.config.mjs                    # 接入 Markdown 插件
├── package.json                        # 新脚本；YAML 解析的开发依赖
├── README.md                           # 内容栏目、发布与自动发文
├── scripts/
│   ├── check.mjs                       # 先调用内容检查；检查内容页、列表、订阅源、跳转页
│   └── sync-media.mjs                  # 调用预览图脚本
├── src/
│   ├── i18n/index.ts                   # 内容页的地址、语言版本、修改日期
│   ├── i18n/strings/en.json            # 栏目名、文章页与列表页的界面文字、3 个新问题
│   ├── i18n/strings/zh-hans.json       # 以下 17 个文件：同步翻译
│   ├── i18n/strings/zh-hant.json
│   ├── i18n/strings/ja.json
│   ├── i18n/strings/ko.json
│   ├── i18n/strings/de.json
│   ├── i18n/strings/fr.json
│   ├── i18n/strings/es.json
│   ├── i18n/strings/pt-br.json
│   ├── i18n/strings/it.json
│   ├── i18n/strings/nl.json
│   ├── i18n/strings/pl.json
│   ├── i18n/strings/ru.json
│   ├── i18n/strings/tr.json
│   ├── i18n/strings/ar.json
│   ├── i18n/strings/hi.json
│   ├── i18n/strings/id.json
│   ├── i18n/strings/vi.json
│   ├── data/site.ts                    # 常见问题增加 3 问并指向站内详细页面
│   ├── layouts/Base.astro              # 内容页的页面信息入口
│   ├── components/Head.astro           # 文章的分享信息、结构化数据、订阅源链接
│   ├── components/Header.astro         # “资源”菜单
│   ├── components/Footer.astro         # 五个栏目与订阅地址
│   ├── components/PageHome.astro       # “最新文章”
│   ├── components/FaqList.astro        # 回答后的详细页面链接
│   ├── pages/[...slug].astro           # 列表页、文章页、跳转页的路由
│   ├── pages/sitemap.xml.ts            # 加入内容页
│   └── pages/llms.txt.ts               # 加入文章清单
.specify/discovery/website-promo/discovery.md   # 清单状态与新增的托管推导
docs/handoff/下面我们进入了推广环节，我已经申请了 roamkey.ai域名.md   # 交接说明（不提交）
```

不改动：`website/deploy/roamkey.caddy`（服务器配置不变）、`website/scripts/deploy.sh`、`website/scripts/rollback.sh`、`website/scripts/stats.mjs`、`website/src/demo/`、Rust 代码、`docs/GUIDE.md`、根目录 `README.md`、`CHANGELOG.md`、`roamkey/CHANGELOG.md`。

未单列的生成文件：

- 17 种语言的译文 `website/content/<栏目>/<地址名>/<语言>.md`（首批 33 × 17 = 561 个），由翻译步骤从英文原文生成并入库，由 `K03-structure` 检查整体把关（`research.md` R1）。
- `website/public/og/`（预览图，不入库）、`website/public/media/`、`website/dist/`。

**Structure Decision**: 沿用 `website/` 单项目结构；内容放在 `website/content/`，与页面源码 `website/src/` 分开，写作者只需要碰这一个目录。

## 实施编排

- 实施中的调整（2026-12-24，工作包 A 完成后）：新增作者文件 `website/src/data/content-dir.mjs`（构建与各脚本共用的内容目录定位）与 `website/src/components/PageRedirect.astro`（跳转页是独立文档，不套站点布局）；多修改了 `website/src/i18n/locales.ts`、`website/src/components/LangSwitcher.astro`、`website/src/components/LangHint.astro`（语言切换要认内容页的地址）、`website/src/styles/global.css`（“资源”菜单与页脚）、`website/.gitignore`（预览图目录）、`website/pnpm-lock.yaml`。作者文件由 92 个变为 100 个（新增 58、修改 42）。其余取舍见约定第 12 节。
- 约定与首批内容清单由主会话先定；英文界面文字由工作包 A 起草、主会话核对。
- 工作包 A（基础，难）：内容集合、路由、文章页与列表页、页面信息、站点地图、订阅源、跳转页、Markdown 插件、内容检查与单元测试、预览图、发布与通知脚本、手册。用一篇样例文章自测，交回时构建、检查、测试全过。
- 工作包 B（对比事实核实，需联网）：逐个打开 8 个产品的官网、文档或仓库，核实对比表各项，交回一份带来源链接与核对日期的事实表（放在临时目录，不入库）。与 A 并行，不碰仓库文件。
- 工作包 C（英文原文）：A、B 完成后进行。C1 使用文档 14 页（依据 `git show e6d6eee:docs/GUIDE.md`）；C2 对比 9 页（依据 B 的事实表）；C3 教程 6 篇、博客 3 篇、更新日志 1 页、常见问题 3 问、选题清单。三者的文件互不重叠，可以并行；各自用 `content-check.mjs` 自测。
- 工作包 D（独立事实核对）：没有参与写作的代理逐篇对照来源核对 C 的 33 篇，结果写进发布记录的素材；主会话据此改正。
- 工作包 E（翻译）：英文定稿后，每种语言一个代理，翻译 33 篇与新增的界面文字；各自只写自己语言的文件，用 `content-check.mjs` 自测结构一致。
- 主会话保留：全部文档、验收脚本与实测、不合格样例演练、发布上线、线上验证、定时任务的启用、交接说明、任务勾选。子代理不登录服务器。

## Complexity Tracking

无需说明的偏离。
