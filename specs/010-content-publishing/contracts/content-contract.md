# 实现约定：内容栏目与持续发文

本文是 `website/` 里内容相关部分必须满足的约定，也是验收脚本据以断言的依据。`specs/008-website-launch/contracts/site-contract.md` 与 `specs/009-nine-grid-live-demo/contracts/demo-contract.md` 继续成立；与它们冲突时先改本文再改实现。

## 1 目录与文件

```text
website/content/
├── README.md                     写作与发布手册（英文）
├── docs/<地址名>/<语言>.md        使用文档
├── compare/<地址名>/<语言>.md     对比
├── guides/<地址名>/<语言>.md      教程
├── blog/<地址名>/<语言>.md        博客
├── changelog/<地址名>/<语言>.md   更新日志（地址名形如 0-19-0）
├── products.json                 其他产品的名称清单
├── facts.json                    产品事实的检查规则
├── topics.json                   选题清单
├── redirects.json                旧地址 → 新地址
├── schedule.json                 自动发文的开关与节奏
├── published.json                已发布状态（由发布脚本维护）
└── publish-log.jsonl             发布记录（由发布脚本追加）
```

- 语言代码与文件名用官网的 18 个代码（`en`、`zh-hans`、`zh-hant`、`ja`、`ko`、`de`、`fr`、`es`、`pt-br`、`it`、`nl`、`pl`、`ru`、`tr`、`ar`、`hi`、`id`、`vi`）。`en.md` 是原文。
- 地址名：`^[a-z0-9]+(-[a-z0-9]+)*$`，同一栏目内唯一，18 种语言相同。
- 环境变量 `ROAMKEY_CONTENT_DIR` 可以把构建与全部内容脚本指向另一个内容目录（默认 `website/content`），用于演练与不合格样例；不是密钥。

## 2 信息区

每个 `.md` 文件以 YAML 信息区开头。

| 字段 | 必填 | 译文里 | 说明 |
|---|---|---|---|
| `title` | 是 | 翻译 | 页面的一级标题与 `<title>` 的主体；不超过 70 个字符 |
| `description` | 是 | 翻译 | 50–160 个字符；用于描述、列表摘要、订阅源摘要、分享摘要 |
| `author` | 是 | 相同 | 固定为 `team`，显示为该语言的“RoamKey 团队” |
| `published` | 是 | 相同 | `YYYY-MM-DD`；首次发布后不得改动 |
| `updated` | 是 | 相同 | `YYYY-MM-DD`，不早于 `published`；正文改了而它没改时由发布脚本改为当天 |
| `coverAlt` | 是 | 翻译 | 预览图的说明文字 |
| `product` | 文档、教程、更新日志必填 | 相同 | 写作时核对所依据的公开版本，如 `0.19.0` |
| `order` | 文档必填 | 相同 | 文档栏目里的排序（整数，不重复） |
| `guide` | 文档必填 | 相同 | 对应手册的章节锚点清单，如 `[arranging-computers]` |
| `checked` | 对比必填 | 相同 | `YYYY-MM-DD`，对方事实的核对日期 |
| `outdated` | 否 | 相同 | 为真时页面显示“信息可能已过时” |
| `related` | 否 | 相同 | 相关文章，`<栏目>/<地址名>` 的清单，最多 3 个 |
| `languages` | 否 | 相同 | 只面向个别语言时的语言清单；第一个是原文。省略即 18 种 |
| `topic` | 否 | 相同 | 对应的选题编号 |

不认识的字段是错误。

## 3 正文写法

- 标准 Markdown 加表格与脚注。不写 HTML，不写一级标题（一级标题由 `title` 生成），标题层级从二级开始、不跳级。
- 文档与教程的第一块必须是段落，直接回答标题的问题：英文不超过 60 个词，简体与繁体中文不超过 120 个汉字。
- 站内链接写成不带语言前缀的站点根路径，以 `/` 结尾，可带锚点：`/docs/arranging-computers/`、`/download/`、`/docs/clipboard-sync/#per-pair-gates`。页面生成时加上当前语言的前缀。
- 锚点取自英文原文的标题文字；译文的第 n 个标题用英文第 n 个标题的锚点。
- 图片只用 `/media/` 下已有的演示图，必须有说明文字；译文的图片地址与英文相同。（数量、位置、图注与素材登记的规则自 2026-12-24 起以 `specs/014-article-media/contracts/media-contract.md` 为准。）
- 数字用西文数字。产品界面上的用语按 `roamkey-i18n/locales` 里该语言的写法。
- 提到其他产品的每一块（段落、列表项、表格行）必须带脚注或站外链接；脚注定义里必须有一个 `https://` 链接。对比页的表格每个数据行必须带脚注，或含有 `Not verified`。
- 不写未经实测的性能数字（毫秒、帧率、百分比形式的快慢比较），不用贬低性形容，不暗示与其他产品有合作或隶属关系。
- 不出现内部设备信息、内部对话内容、公司内部名称（FR-019）。

## 4 地址与页面

| 页面 | 地址（英文无前缀，其余加 `/<前缀>`） |
|---|---|
| 栏目列表 | `/docs/`、`/compare/`、`/guides/`、`/blog/`、`/changelog/` |
| 文章 | `/<栏目>/<地址名>/` |
| 订阅源 | `/feed.xml` |
| 跳转页 | `redirects.json` 里的每个旧地址 |

页面标记（供检查与验收）：

- 列表页：`<main>` 内 `[data-section-list="<栏目>"]`；每篇一项 `[data-item]`，内含指向文章的链接、标题、摘要、`<time datetime>`。文档按 `order` 升序，其余按 `published` 降序、同日按地址名。
- 文章页：`<article data-article data-section="<栏目>" data-slug="<地址名>">`。
  - `<h1>` 等于 `title`。
  - `[data-article-meta]` 内有 `[data-author]`、`<time data-published datetime>`、`<time data-updated datetime>`。
  - 有两个及以上二级标题时有 `<nav data-toc>`，每项链接到对应锚点。
  - `[data-article-body]` 是正文；其第一个子元素在文档与教程里是 `<p>`。
  - 对比页有 `[data-checked]`（含 `<time datetime>`）；`outdated` 为真时有 `[data-outdated]`。
  - 脚注区 `[data-sources]`，站外链接带 `rel="noopener"`（来源链接不加 `nofollow`）。
  - 文档有 `a[data-prev]`、`a[data-next]`（首尾各缺一个）。
  - `[data-related]` 列出相关文章（`related` 或同栏目相邻的最多 3 篇）；`a[data-article-cta]` 指向本语言的下载页。
  - `a[data-feedback]` 译文反馈入口（沿用已有页面的做法）。
- 首页：`[data-latest]` 列出除文档外最新的 3 篇（按 `published`）。
- 页头有“资源”菜单，页脚有全部五个栏目与订阅地址的链接；常见问题页每个回答后有指向本站详细页面的链接。
- 全部内容不依赖脚本可读；`<details>` 实现的菜单不需要脚本。
- 文章与列表的样式只进内容页的 `<head>`；原有 108 页的 HTML 只因页头、页脚、订阅源链接、首页“最新文章”与常见问题的改动而变化。

## 5 页面信息

每个内容页满足 `site-contract.md` 对页面的全部要求（唯一的 `<title>` 与描述、规范地址指向本语言本页、18 + 1 个语言版本标注、无站外资源），并且：

- `og:type` 为 `article`；`og:title`、`og:description` 是该语言的标题与描述；`og:image` 是本篇本语言的预览图 `https://roamkey.ai/og/<栏目>/<地址名>.<语言>.png`（1200×630），带 `og:image:alt`；`twitter:card` 为 `summary_large_image`。
- `article:published_time`、`article:modified_time`。
- `<link rel="alternate" type="application/atom+xml">` 指向本语言的订阅源（全站页面都有）。
- 结构化数据：文档与教程用 `TechArticle`，博客与更新日志用 `BlogPosting`，对比用 `Article`；都有 `headline`、`description`、`inLanguage`、`datePublished`、`dateModified`、`author`（组织，名称为该语言的团队名）、`publisher`（与全站相同）、`mainEntityOfPage`、`image`。另有 `BreadcrumbList`（首页、栏目、本篇）。列表页用 `CollectionPage`。
- 声明了 `languages` 的文章只生成所声明语言的页面，语言版本标注只含这些语言，默认版本指向第一个。

## 6 站点地图、llms.txt、订阅源

- `sitemap.xml` 含全部列表页与文章页，`lastmod` 取 `updated`（列表页取其中最新的一篇），各带语言版本标注；不含跳转页。
- `llms.txt` 增加一节，按栏目列出英文版的全部文章（标题、地址、描述）。
- 订阅源是 Atom 1.0：`<feed>` 有该语言的标题、`<id>`、`<updated>`、指向自身与栏目页的链接；条目为该语言博客与更新日志里最近的 20 篇，各有 `<title>`、`<id>`（规范地址）、`<link>`、`<published>`、`<updated>`、`<summary>`（描述）、`<author>`。

## 7 发布检查

`node website/scripts/content-check.mjs` 检查内容源文件；`node website/scripts/check.mjs` 在检查生成结果之前先调用它，所以 `website/scripts/deploy.sh` 绕不过去。任何一条错误都以非零状态结束，并逐条输出：

```text
content-check: <规则> <文件路径>[:<行>] <说明>
```

| 规则 | 内容 | 对应 |
|---|---|---|
| `K01-fields` | 必填字段缺失、格式不对、有不认识的字段、`published` 与已发布状态不同 | US3 场景 2 |
| `K02-languages` | 应有的语言文件不齐，或有多余的文件 | US3 场景 2 |
| `K03-structure` | 译文与原文的块结构、代码、链接、图片、脚注、数字、不翻译的字段不一致；指出语言与第几块 | 边界情况 |
| `K04-links` | 站内链接的目标页面或锚点不存在；链接写了语言前缀或没以 `/` 结尾 | US3 场景 3 |
| `K05-alt` | 图片没有说明文字，或图片不在 `/media/` 下 | US3 场景 3 |
| `K13-pictures` | 画面数量或位置不够、未登记、缺文件或超过体积；规则见 `specs/014-article-media/contracts/media-contract.md` | 014 US4 场景 1 |
| `K06-sources` | 提到其他产品的块没有来源；对比页表格行没有脚注；脚注里没有链接；对比页缺 `checked` | US3 场景 3 |
| `K07-duplicate` | 标题与已有文章相同，或正文 40% 以上与某篇相同；指出是哪一篇 | US3 场景 4 |
| `K08-facts` | 版本号不是已公开版本；受管的数字与清单不符；命中否定清单 | US4 场景 3 |
| `K09-lead` | 文档与教程的首段不是段落或超长 | SC-002 |
| `K10-wording` | 出现毫秒、帧率等性能数字，或禁用词清单里的贬低性用语 | US2 场景 4 |
| `K11-private` | 命中内部信息的检查式样（内网地址、`.local` 主机名、`git config publish.forbidden` 里的式样） | FR-019 |
| `K12-slug` | 地址名不合规、同栏目重复、与 `redirects.json` 的旧地址冲突；已发布文章的地址名变了而没有跳转记录 | 边界情况 |

提示（不中止）：`W01-product` 文档或教程的 `product` 与当前版本不同；`W02-review` 对比页的 `checked` 已满 90 天。

## 8 脚本

| 脚本 | 作用 |
|---|---|
| `website/scripts/content-check.mjs` | 第 7 节的检查。`--json` 输出机器可读结果 |
| `website/scripts/og.mjs` | 画预览图到 `website/public/og/`，只画变化的；由 `sync-media.mjs` 调用。缺浏览器时报错退出 |
| `website/scripts/publish.mjs` | 发布：检查 → 更新 `updated` → `deploy.sh` → 通知 → 写 `published.json` 与 `publish-log.jsonl`。`--dry-run` 只做到检查；检查或上传失败时线上不变且不写“已发布”状态 |
| `website/scripts/notify.mjs` | 向 IndexNow 提交地址；失败的记入 `published.json` 的待补发清单；`--dry-run` 只列出 |
| `website/scripts/review.mjs` | 列出到期复核的对比页、待写选题数、最近的发布记录、自动发文是否启用；`--due` 只输出到期清单 |

脚本的输出与注释用英文；不读取任何密钥。发布目标仍由 `ROAMKEY_DEPLOY_HOST`、`ROAMKEY_DEPLOY_PATH` 等环境变量给出。

## 9 数据文件

- `products.json`：`[{ "id", "names": [..] }]`，`names` 是正文里用来识别该产品的写法。
- `facts.json`：`{ "versions": [..], "numbers": [{ "id", "pattern", "value", "message" }], "deny": [{ "id", "pattern", "message" }] }`。
- `topics.json`：`[{ "id", "question", "section", "evidence", "status", "article" }]`，`status` 为 `pending`、`published`、`dropped`；`evidence` 写研究记录的来源编号或统计数据的出处；已发布的写上 `article`。
- `redirects.json`：`[{ "from", "to", "date" }]`，都是不带语言前缀的路径；每种语言各生成一张跳转页。
- `schedule.json`：`{ "enabled", "perWeek", "days", "failures", "pausedReason" }`。
- `published.json`：`{ "articles": { "<栏目>/<地址名>": { "published", "updated", "hash" } }, "pendingNotify": [..] }`。
- `publish-log.jsonl`：每行一次发布：`{ "time", "release", "commit", "articles": [{ "id", "title", "action" }], "check": { "errors", "warnings" }, "factCheck": [{ "id", "by", "date", "claims", "result" }], "notify": { "endpoint", "status", "submitted", "pending" }, "result", "reason" }`。未通过检查的自动发文也记一行（`result` 为 `rejected`）。

## 10 自动发文

按 `website/content/README.md` 的步骤执行，顺序固定：

1. `schedule.json` 的 `enabled` 为否，或今天不在 `days` 里：结束，不记失败。
2. 取 `topics.json` 里第一个 `pending` 的选题；没有则把 `enabled` 置为否、`pausedReason` 写“选题用完”，通知维护者，结束。
3. 写英文原文，依据只限仓库里的产品文档、官网已有内容与带来源的外部事实。
4. 交给没有参与写作的代理逐条核对事实；有一条核不实就改正或删去，核对结果写进发布记录。
5. 翻成其余 17 种语言。
6. `node website/scripts/publish.mjs`。通过即上线；不通过则不上线，记一行 `rejected`，`failures` 加 1；`failures` 到 2 时把 `enabled` 置为否并通知维护者。成功后 `failures` 归零，选题标为 `published`。
7. 只提交到本地仓库。

## 11 上限

| 项目 | 上限 |
|---|---|
| 文章页手机档 LCP | 2.5 秒 |
| 文章页 CLS | 0.1 |
| 文章页新增的脚本 | 0 |
| 原有 108 页每页的 HTML 增量（gzip 后） | 1.5 KB（首页因“最新文章”为 2.5 KB） |
| 单张预览图 | 60 KB |
| 一次发布（不含写作与翻译，从执行发布脚本到线上可见） | 10 分钟 |

## 12 实施中的调整（2026-12-24，基础部分完成后）

以下各条以实现为准，前文与之不同处按这里理解。

- 第 2 节的长度按“列”计算（中日韩字符算 2 列）：原文的 `title` 不超过 70、`description` 50–160；译文放宽到 90 与 40–200。
- 第 3 节的“不写 HTML、不写一级标题、标题不跳级”由 `K03-structure` 检查。
- `K03-structure` 的数字比较是“原文里的数字译文里都要有”，译文可以多出数字。
- `K06-sources`、`K08-facts`、`K10-wording` 只读英文原文；`K08-facts` 不检查提到其他产品的段落与对比页的表格。
- `K04-links` 对固定页面（如 `/download/`）里的锚点不在源文件阶段检查，由 `check.mjs` 在生成结果里检查。
- `K07-duplicate` 报在较新的那篇上；不足 20 个切片的短文不比较。
- 日期里的“今天”取本机的日历日。
- `facts.json` 另有 `unless`（否定句例外）、`wording`（性能数字、贬低词、隶属表述的式样）、`exampleAddresses`（正文里允许出现的示例地址与主机名）、`versionsSource`。
- `products.json` 不列只作系统或公司名出现的词（Apple、Microsoft），以免误判。
- 译文反馈入口 `a[data-feedback]` 在全部语言（含英文）的文章页都有。
- 目录只列二级标题；来源区 `[data-sources]` 在 `[data-article-body]` 之外。
- 没有文章的栏目列表页照常生成并进入站点地图。
- 跳转页只在目标文章存在的语言里生成；不加 `noindex`，规范地址指向新地址。
- 发布脚本：检查失败或上传失败时不写发布记录，只有成功发布与 `--record-rejected` 各记一行；`--dry-run` 只做内容检查并列出将要发生的事；`--fact-check <文件>` 把独立核对结果写进本次发布记录。设了 `ROAMKEY_DEPLOY_LOCAL` 而内容目录是仓库里的真实目录时，不记录也不通知。
- 通知的地址：新文章是各语言的文章页、所属栏目的列表页与首页（文档栏目不含首页）；修改的文章只提交文章页。
- 包管理器的命令名是 `content:check`、`content:publish`、`content:review`。
- Astro 7.5.3 的 Markdown 处理器不是 remark/rehype：`website/src/markdown/plugins.mjs` 通过一个集成钩子接入，渲染时写标记，页面组件里再按语言填入链接前缀与统一锚点；每次构建开始时丢弃渲染缓存。

### 上线后的补记（2026-12-24）

- 第 11 节“原有 108 页的 HTML 增量”不适用于常见问题页：它按 FR-003 新增了 3 个问题与 16 个指向详细页面的链接，这是正文的增加。实测常见问题页 gzip 后增加 1340 至 1793 B；其余原有页面都在上限内（首页最多 +1301 B，其他最多 +471 B）。
- 页头的紧凑布局用到窗口宽度小于 72rem（1152 像素）为止，原因与实测见 `specs/010-content-publishing/acceptance.md` 第八节第 3 条。
- 站点检查比对标题与描述时只折叠普通空白（空格、制表、换行），不换行空格按原样比较。
- 译文里的界面文字取自已公开版本（0.19.0）的界面文字，不取工作区里尚未公开的改动。
- 发布脚本为自动发文增加了三个选项（演练后补，2026-12-24）：`--auto-next` 读 `schedule.json` 与 `topics.json`，停用时退出状态 3，选题用完时把 `enabled` 置为否（`pausedReason` 为 `no topics left`）并退出 3，否则输出下一个待写选题；`--auto` 用于自动发文的发布步骤，停用时什么都不做并退出 3，不带它的人工发布不受 `schedule.json` 影响；`--record-rejected "<原因>" --article <栏目>/<地址名>` 在记录里写入标题与该文章的检查结果（错误数、提示数、失败的规则编号，不记消息原文）。退出状态：0 完成，1 失败，2 用法错，3 已暂停。
- 只读复核后加固（2026-12-24）：`--auto` 发布前还要求恰好一篇带 `topic` 的新文章、有它的完整核对记录、`website` 与演示图和壁纸目录没有别的未提交改动、上次发布之后没有提交过 `website/content` 以外的网站文件；内容目录不是本仓库的那一个时只许演练。任何一条不满足都以状态 4 结束，不上线、不记失败。为此发布记录每行多一个 `commit`。
- 判断“是不是真实内容目录”按解析后的真实路径比较（带斜杠结尾、符号链接、大小写不同的写法都算同一个目录）。
- `facts.json` 的 `numbers` 规则可以把 `value` 写成 `$release`，表示 `release.json` 的当前版本；新增规则 `current-version`、`clipboard-text-limit-bytes`、`windows-below-10`、`macos-below-15`、`clipboard-text-limit-unit`。它们仍只认得固定写法。
