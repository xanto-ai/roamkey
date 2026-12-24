# Implementation Plan: 官网上线（roamkey.ai）

**Branch**: `008-website-launch`（仅作标识，在当前分支 `fix/macos-stale-modifiers-double-click` 上开发） | **Date**: 2026-12-24 | **Spec**: [spec.md](spec.md)

**Input**: `specs/008-website-launch/spec.md`；研究记录 `.specify/discovery/website-promo/discovery.md`

## Summary

在仓库的 `website/` 目录建一个预先生成的静态站点：6 个页面 × 18 种语言，全部正文在生成的 HTML 里，脚本只做增强。版本信息、系统支持表、语言清单各只有一个来源。构建后的自动检查拦住缺页、缺翻译、失效链接和页面信息缺失。发布是“生成、检查、同步到服务器的新目录、切换指针”，退回是把指针切回上一个目录。服务器上只放静态文件和一段站点配置，不装新程序。

## Technical Context

**Language/Version**: TypeScript 与 Astro 组件；包管理用 pnpm。Astro 7.5 要求 Node 22.23.4 以上，而本机系统 Node 是 v22.22.2，所以在 `website/package.json` 里用 `devEngines.runtime` 让 pnpm 在项目内取用 Node 22.24，不改系统 Node（2026-12-24 实施时发现并补记）

**Primary Dependencies**: Astro（静态输出，实施时取当前稳定版并以其官方文档为准）；不引入界面框架、动画库与网页字体

**Storage**: 无数据库。内容是仓库里的文件；访问记录是服务器入口服务写的日志文件

**Testing**: `website/scripts/check.mjs`（对生成结果做结构检查）；Lighthouse（手机档）测速度；axe 做无障碍检查；`curl` 不执行脚本取页面

**Target Platform**: 生成的静态文件由服务器上已有的 Caddy 2 提供；访客为各主流浏览器的当前版本

**Project Type**: 静态网站（单项目，位于 `website/`，与 Rust 工作区互不依赖）

**Performance Goals**: 手机档 LCP ≤ 2.5 秒、INP ≤ 200 毫秒、CLS ≤ 0.1（SC-002）

**Constraints**: 全部正文不靠脚本可读（FR-007）；不用 cookie（FR-018）；仓库文件里不出现服务器地址、密码与内部设备信息（FR-022）；不改动服务器上已有服务，改共用配置须先得到用户同意（FR-014，Q09）

**Scale/Scope**: 6 个页面 × 18 种语言 = 108 个页面，另加站点地图、爬虫规则、`llms.txt`

## Constitution Check

- 一、只做被要求的事：只做 spec 的 6 个页面与上线所需的脚本；互动演示、内容栏目、视频留给 009、010、011。通过。
- 二至六（系统行为、数据通路、条件编译、异步、Rust 写法）：本 feature 不改 Rust 代码，不适用。
- 七、文档与代码同步：`website/README.md` 说明构建、检查、发布；官网上线后在根目录 `README.md` 加官网链接（任务 T072，上线后做）。通过。
- 质量门：Rust 的 `cargo fmt`、`clippy`、`cargo test` 不受影响，不需要运行；本 feature 的门是 `pnpm build` 与 `node scripts/check.mjs`。

## Project Structure

### Documentation (this feature)

```text
specs/008-website-launch/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/site-contract.md
├── checklists/requirements.md
├── tasks.md
└── acceptance.md          # 验收时生成
```

### Source Code (repository root)

```text
website/
├── package.json
├── astro.config.mjs
├── tsconfig.json
├── .gitignore
├── README.md
├── src/
│   ├── data/
│   │   ├── site.ts              # 站点地址、仓库地址、发布者、邮箱
│   │   ├── release.json         # 当前公开版本：版本号、日期、各系统安装包（全站唯一来源）
│   │   └── support.ts           # 各系统支持表
│   ├── i18n/
│   │   ├── locales.ts           # 18 种语言：地址前缀、语言标记、书写方向、本语言名称、发布者写法
│   │   ├── index.ts             # 取文案、拼地址、列出各语言版本
│   │   └── strings/
│   │       ├── en.json          # 英文原文（全部页面的文字）
│   │       ├── zh-hans.json
│   │       ├── zh-hant.json
│   │       ├── ja.json
│   │       ├── ko.json
│   │       ├── de.json
│   │       ├── fr.json
│   │       ├── es.json
│   │       ├── pt-br.json
│   │       ├── it.json
│   │       ├── nl.json
│   │       ├── pl.json
│   │       ├── ru.json
│   │       ├── tr.json
│   │       ├── ar.json
│   │       ├── hi.json
│   │       ├── id.json
│   │       └── vi.json
│   ├── layouts/Base.astro       # 页面骨架：语言、方向、页头页脚
│   ├── components/
│   │   ├── Head.astro           # 标题、描述、规范地址、各语言版本标注、分享信息、结构化数据
│   │   ├── Header.astro
│   │   ├── Footer.astro
│   │   ├── LangSwitcher.astro
│   │   ├── LangHint.astro       # “本页有你的语言版本”提示
│   │   ├── DownloadButton.astro # 按系统给安装包，无脚本时三种系统都列出
│   │   ├── FeatureRow.astro
│   │   ├── SupportTable.astro
│   │   ├── FaqList.astro
│   │   ├── PageHome.astro
│   │   ├── PageDownload.astro
│   │   ├── PageFacts.astro
│   │   ├── PageFaq.astro
│   │   ├── PagePrivacy.astro
│   │   └── PageNotFound.astro
│   ├── pages/
│   │   ├── [...slug].astro      # 生成 18 种语言 × 5 个页面，以及各语言的“页面不存在”页
│   │   ├── 404.astro            # 根目录的“页面不存在”页
│   │   ├── sitemap.xml.ts
│   │   ├── robots.txt.ts
│   │   └── llms.txt.ts
│   ├── scripts/enhance.ts       # 系统识别、语言提示、下载点击记录、首屏动图替换
│   └── styles/global.css
├── public/
│   ├── favicon.svg
│   └── og.png                   # 分享预览图
├── scripts/
│   ├── sync-media.mjs           # 把 docs/assets/tour 与图标复制进 public/media（不重复保存素材）
│   ├── check.mjs                # 构建后的自动检查
│   ├── deploy.sh                # 发布
│   ├── rollback.sh              # 退回
│   └── stats.mjs                # 从访问日志生成统计
└── deploy/roamkey.caddy         # 站点配置片段（接入服务器已有的 Caddy）
```

**Structure Decision**: 单独的 `website/` 目录，自带依赖清单，不进入 Cargo 工作区。一个路由文件按“语言 × 页面”生成全部页面，页面正文各是一个组件，18 种语言的文字各是一个文件，这样翻译可以按文件并行、互不冲突。素材沿用 `docs/assets/tour`，构建时复制，不另存一份。

## 关键设计

- **地址**：英文在根路径；其余语言在 `/<前缀>/`，前缀见 `contracts/site-contract.md`。页面地址以 `/` 结尾。
- **各语言版本标注**：每页列出 18 个语言版本（含自身）加默认版本（指向英文）；规范地址指向本语言的本页。
- **未翻译检查**：非英语文件里与英文完全相同的值必须列入该语言的“保持原样”清单（品牌名、文件名、代码），否则检查失败。
- **阿拉伯语**：页面方向设为从右到左，样式只用逻辑方向属性；代码与文件名保持从左到右。
- **下载按钮**：HTML 里三种系统的入口都在；脚本识别系统后把对应的那个提为主按钮。点击时用 `sendBeacon` 请求 `/b/dl/<系统>`，只为在访问日志里留一条记录。
- **首屏画面**：先显示静态图（JPEG，作为最大内容元素），页面加载完成后再换成动图；设置了“减少动态效果”时不换。
- **结构化数据**：软件信息（不含评分）、发布者、网站、页面层级；常见问题页另加问答标记。
- **发布**：服务器上 `roamkey-site/releases/<时间戳>/` 存每次发布，`current` 是指向其中一个的相对软链接；发布只新增目录并切换链接，保留最近 5 份。
- **证书与跳转**：站点配置里为 `roamkey.ai` 走公开签发，`www` 与 `http` 显式永久跳转到 `https://roamkey.ai`（服务器全局关闭了自动跳转）。
- **统计**：入口服务为本站单独写 JSON 访问日志；`stats.mjs` 离线汇总。AI 爬虫按研究记录 A20–A23 的名称识别。
- **是否进入公开仓库**：`website/` 不含密钥与内部信息，按公开内容对待，不改 `scripts/publish-public.py` 的排除规则；服务器地址只通过环境变量传给发布脚本。

## 与用户相关的外部条件

- 域名解析（D03）：用户把 `roamkey.ai` 与 `www.roamkey.ai` 指到服务器后，才能签发证书并做正式域名下的验收（US4）。
- Q09：同意后才把 `deploy/roamkey.caddy` 接入服务器上共用的入口配置。
- 谷歌站长工具（D06）：需要用户本人登录谷歌账号完成验证（US6 场景 4）。

## Complexity Tracking

无违反项。
