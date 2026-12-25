# 产品与行业研究：漫键官网（roamkey.ai）与宣传视频

> 本文保存研究与澄清。用户对需求文档的确认以各 feature `spec.md` 的“需求确认”一节为准。文中不记录任何密码或密钥。

## 原始目标与本轮范围

- 用户原始需求（2026-12-23，原文，登录密码已略去）："下面我们进入了推广环节，我已经申请了roamkey.ai域名，域名在www.spaceship.com，通过设计对geo和seo最友好的建站方案，是不是用wordspress，不仅要交互，还要有不断的更新发文，且必须具备最好的seo和geo优化，充分找到行业发展网站的交互动效趋势，设计足够现代化的网站，另外通过从3台-到9台的九宫格设备的操控，结合特性制作一个官网的宣传视频，阿里云轻量国际服务器（地址、账号与密码略）LOOP搞定"
- 研究标识：`website-promo`
- 研究日期与时区：2026-12-23（本机时区 EST；对应 UTC 2026-12-24 凌晨）
- 对应 feature / spec：见下文“交付拆分与 feature 清单”（`specs/008-website-launch`、`specs/009-nine-grid-live-demo`、`specs/010-content-publishing`、`specs/011-promo-video`）
- 已有研究与决定：本轮首次研究。复用的既有约定：`specs/003-screen-arrangement`（排列与自动落位规则）、`README.md` 与 `docs/GUIDE.md`（产品事实）、`docs/tour`（演示动图的生成方法）
- 本轮托管状态：开启。普通澄清由 AI 基于目标与证据作答并标为“托管推导”；真实凭据、账号、授权与需求文档确认仍须用户本人给出
- 目标使用者：有两台以上电脑、想用一套键鼠的个人与小团队（开发者、设计师、多系统办公者），英文与中文读者；以及代表他们检索信息的搜索引擎与 AI 助手
- 预期结果：`roamkey.ai` 成为漫键的官方网站，带来下载；在搜索与 AI 回答中被找到、被正确引用；持续有新内容；有一支可用于各渠道的宣传视频
- 已有约束：域名在 Spaceship；自有一台阿里云轻量服务器（国际区）；按工作区约定在本仓库当前分支上交付；项目文件不写真实设备信息与密钥
- 本轮研究疑问：
  1. 用不用 WordPress，什么建站方式对 SEO 与 GEO 最有利
  2. 2026 年 SEO 与 GEO 的现行做法，哪些有官方或研究依据，哪些只是传言
  3. 同类产品的官网怎么做，用户实际在搜什么、抱怨什么
  4. 产品官网的交互动效趋势与实现条件
  5. 宣传视频怎么做、做成什么规格
  6. 服务器与域名的现状
- 停止条件：足以支持建站方式、内容栏目、演示形态、视频形态的取舍；与范围无关的竞品细节不再扩展

## 现场事实（本轮只读观察）

以下由主会话在 2026-12-23 23:20 EST 前后实际执行命令取得，没有修改任何远端状态。

### L1 域名 roamkey.ai 的解析状态

- 注册信息（`whois`）：注册商 Spaceship, Inc.；创建时间 2026-12-24T03:41:11Z；到期 2028-12-24；状态含 `addPeriod`（刚注册）。
- 域名服务器：`launch1.spaceship.net`、`launch2.spaceship.net`（Spaceship 自带）。
- 根域名 A 记录：`54.149.79.189`、`34.216.117.25`（1.1.1.1 与本地解析一致）。访问 `http://roamkey.ai/` 得到 200，`Server: openresty`，页面最后修改于 2026-12-17，即注册商的占位页，不是用户的服务器。
- 2026-12-24 用户告知“域名加好了”后复查：注册商的两台权威解析服务器与 1.1.1.1、8.8.8.8 都返回根域名与 `www` 各一条 A 记录，指向网站服务器，TTL 1800 秒；原占位记录已不存在；没有 AAAA 与 CAA 记录。服务器当时对该域名的未加密请求返回空白页（`Server: Caddy`），加密请求握手失败（尚无证书），即官网尚未接入。
- `www.roamkey.ai`：没有 A 记录与 CNAME 记录。
- 没有 AAAA、MX、TXT、CAA 记录。
- 结论：域名尚未指向网站服务器；`www` 尚未配置。2026-12-24 复查，结果相同。

### L2 网站服务器（地址见交接说明，不写入本文）

2026-12-23 首次观察时 root 密码登录被拒，只取得外部信息；用户修复后，2026-12-24 登录成功，以下为登录后只读查看的结果（没有修改任何东西）。

- 系统：Ubuntu 24.04.2 LTS，内核 6.8，x86_64；已连续运行 153 天。
- 配置：2 核处理器；内存 3.5 GB（可用约 2.3 GB），交换空间 4 GB（未使用）；系统盘 49 GB，已用 36 GB，剩 12 GB（76%）。
- 位置与归属：新加坡，阿里云国际；不在中国内地，不需要备案（来源 A37）。
- 已有服务：服务器上跑着公司的其他线上服务——一个产品官网、一个应用市场（含管理后台和后端接口）、一个接口网关，以及配套的数据库。它们全部在 Docker 里。
- 网页入口：一个 Caddy 2 容器（主机网络模式，自动重启）独占 80 与 443 端口，按域名把请求分给上述服务。它的配置文件是主机上的单个文件，以只读方式挂进容器；配置目录里留有多份按日期命名的备份，说明这份配置一直是人工维护的。容器另挂有两个只读的站点目录和一个可读写的数据卷；配置里已经有一处从数据卷里引入额外配置文件的写法。
- 已有站点的证书是 Caddy 自签的内部证书（说明它们前面另有一层代理或加速）；全局关闭了“自动把 http 跳到 https”。
- 主机上没有安装 Node、Nginx、证书工具或日志分析工具；有 git、rsync、docker；系统防火墙未启用（由云平台的安全组控制）。
- 对官网的影响：
  - 官网只能作为这个 Caddy 的一个新站点接入，需要在共用配置里加一段并平滑重载（见 Q09）。
  - 不重建容器的前提下，官网的静态文件只能放进它已挂载的数据卷里；这样不影响其他服务。
  - 证书要走公开签发（Let's Encrypt），需要域名先解析到这台服务器。
  - 服务器资源足够放静态网站；磁盘剩余 12 GB，视频与历史版本的保留份数要有限制。
- 不可信的观察：本机出网经过代理隧道，端口探测对任意端口都显示“通”，不作为事实记录。

### L3 本机制作条件

- 已安装 Node、pnpm、ffmpeg、ffprobe、cwebp；`docs/tour` 已有一套“场景是时间的函数、用无界面浏览器逐帧截图”的动图生成方法，含真实漫键窗口的录制、自绘壁纸与示意桌面。

### L5 文章与素材现状（2026-12-24 复查）

- 线上 34 篇文章中 22 篇没有配图，对比栏目 10 篇全部没有；其余 12 篇用 7 种演示动图（桌面与其他程序为自绘）；全站没有视频，文章格式也不支持视频。
- 能录真实画面的设备：三台 Mac 与一台 Windows 电脑，都在日常使用，录制要占用桌面；本机没有虚拟机软件。Unsplash 与 Pexels 的检索页拒绝程序访问（401、403）。

### L4 产品事实（与官网、视频表述相关）

- `README.md` 与 `docs/readme/README.zh-CN.md`：主张、三步上手、特性、系统支持表、安装包与系统要求；公开版本为 0.19.0（仓库内版本号为 0.19.1，尚未公开发布）。
- `specs/003-screen-arrangement`：电脑台数不限；新电脑按圈自动落位，前 8 台依次为右、左、下、上、右下、右上、左下、左上，即 1 台主控端加 8 台被控端正好排成三行三列。
- `specs/003-screen-arrangement/acceptance.md`：8 台的场景用 8 份实例的模拟与截图验收通过；没有 9 台真机同时连接的验收记录。
- 同一工作目录内另有会话在并行修改产品源码（`specs/005-windows-file-transfer` 等）。本轮没有改动 `.specify/feature.json`，以免影响那边。

## 来源与证据

来源由三路研究子代理在 2026-12-23 读取并回报，主会话汇总；主会话没有逐页复读。阅读范围按子代理回报如实标注。编号前缀：A 为建站与 SEO/GEO，B 为同类产品，M 为动效与视频。

### A 建站方案、SEO 与 GEO

| 编号 | 发布方 / 标题 | 地址 | 阅读范围 |
|---|---|---|---|
| A01 | Google Search Central / Optimizing your website for generative AI features on Google Search | developers.google.com/search/docs/appearance/ai-features | 读了原文 |
| A02 | Google Search Central / Attribution and factuality in Search generative AI features | developers.google.com/search/docs/fundamentals/gen-ai-attribution-factuality | 读了原文 |
| A03 | Search Console Help / Search generative AI control | support.google.com/webmasters/answer/16908024 | 读了原文 |
| A04 | Google Search Central / Guidance on Generative AI Content on Your Website | developers.google.com/search/docs/fundamentals/using-gen-ai-content | 读了原文 |
| A05 | Google Search Central / Spam Policies for Google Web Search | developers.google.com/search/docs/essentials/spam-policies | 读了摘录 |
| A06 | Google Search Central / Creating helpful, reliable, people-first content | developers.google.com/search/docs/fundamentals/creating-helpful-content | 读了原文 |
| A07 | Google Search Central / 结构化数据功能列表 | developers.google.com/search/docs/appearance/structured-data/search-gallery | 读了原文 |
| A08 | Google Search Central / Latest documentation updates | developers.google.com/search/updates | 读了 2026 全年部分 |
| A09 | Google Search Central / Software App Schema | developers.google.com/search/docs/appearance/structured-data/software-app | 读了原文 |
| A10 | Google Search Central Blog / Changes to HowTo and FAQ rich results（2023-08） | developers.google.com/search/blog/2023/08/howto-faq-changes | 读了原文 |
| A11 | Google Search Central / Understanding Core Web Vitals and Google search results | developers.google.com/search/docs/appearance/core-web-vitals | 读了原文 |
| A12 | Google Search Central / Localized Versions of your Pages | developers.google.com/search/docs/specialty/international/localized-versions | 读了原文 |
| A13 | Google Search Central / How to Specify a Canonical | developers.google.com/search/docs/crawling-indexing/consolidate-duplicate-urls | 读了原文 |
| A14 | Google Search Central / Build and submit a sitemap | developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap | 读了原文 |
| A15 | Google Search Central / Managing multi-regional and multilingual sites | developers.google.com/search/docs/specialty/international/managing-multi-regional-sites | 读了原文 |
| A16 | Google Search Central / Understand the JavaScript SEO basics | developers.google.com/search/docs/crawling-indexing/javascript/javascript-seo-basics | 读了原文 |
| A17 | Google Search Central / List of Google's common crawlers | developers.google.com/search/docs/crawling-indexing/google-common-crawlers | 读了原文 |
| A18 | Search Console Help / Verify your site ownership | support.google.com/webmasters/answer/9008080 | 读了原文 |
| A19 | IndexNow / Documentation 与参与引擎列表 | indexnow.org/documentation、indexnow.org/searchengines.json | 读了原文 |
| A20 | OpenAI / 爬虫与用户代理说明 | developers.openai.com/api/docs/bots | 读了原文 |
| A21 | Anthropic 帮助中心 / Does Anthropic crawl data from the web…（2026-11-04 更新） | support.claude.com/en/articles/8896518 | 读了原文 |
| A22 | Perplexity / 爬虫说明 | docs.perplexity.ai/guides/bots | 读了原文 |
| A23 | Apple Support / About Applebot（2026-09-04） | support.apple.com/en-us/119829 | 读了原文 |
| A24 | Vercel 与 MERJ / The rise of the AI crawler（2024-12-17） | vercel.com/blog/the-rise-of-the-ai-crawler | 读了原文；数据较旧 |
| A25 | llmstxt.org / llms.txt 提案 | llmstxt.org | 读了原文 |
| A26 | Ahrefs / We Analyzed 137K Sites: 97% of llms.txt Files Never Get Read（2026-06-15） | ahrefs.com/blog/llmstxt-study/ | 读了原文；厂商研究，有方法说明 |
| A27 | HTTP Archive / Web Almanac 2025，SEO 章 | almanac.httparchive.org/en/2025/seo | 读了前半部分 |
| A28 | Aggarwal 等 / GEO: Generative Engine Optimization（KDD 2024） | arxiv.org/abs/2311.09735 | 读了原文 |
| A29 | Chen 等 / Generative Engine Optimization: How to Dominate AI Search（2025-09） | arxiv.org/abs/2509.08919 | 只读摘要 |
| A30 | Vishwakarma 等 / What Gets Cited: Competitive GEO in AI Answer Engines（2026-05） | arxiv.org/abs/2605.25517 | 只读摘要 |
| A31 | Ahrefs / Update: 38% of AI Overview Citations Pull From The Top 10（2026-03-02） | ahrefs.com/blog/ai-overview-citations-top-10/ | 读了原文；厂商研究 |
| A32 | Semrush / The Most-Cited Domains in AI: A 3-Month Study（2025-11-10） | semrush.com/blog/most-cited-domains-ai/ | 读了原文；厂商研究 |
| A33 | Peec AI / Most cited domains in AI search（2026-03） | docs.peec.ai/research/most-cited-domains-in-ai-search | 读了摘要页；厂商研究 |
| A34 | Bing Webmaster Blog / Introducing AI Performance…（2026-02-10）与 New AI Visibility Insights…（2026-06-16） | blogs.bing.com/webmaster | 读了原文 |
| A35 | Cloudflare / AI 爬虫策略的博客、更新日志与文档（2025-07 至 2026-11） | developers.cloudflare.com/bots/additional-configurations/block-ai-bots/ 等 | 读了原文 |
| A36 | Cloudflare / China Network 概览与 FAQ | developers.cloudflare.com/china-network/ | 读了原文 |
| A37 | 阿里云 / 轻量应用服务器使用须知 | help.aliyun.com/zh/simple-application-server/product-overview/usage-notes | 读了原文；页面无更新日期 |
| A38 | Spaceship / API 文档 | docs.spaceship.dev | 读到 DNS 部分 |
| A39 | HTTP Archive / Web Almanac 2025，CMS 章（2026-01-15） | almanac.httparchive.org/en/2025/cms | 读了原文 |
| A40 | Straffe Sites / Astro vs. Next.js（2026-12-02 更新，转述 HTTP Archive 技术报告） | straffesites.com/en/blog/astro-vs-next-js | 读了原文；二手转述 |
| A41 | Search Engine Roundtable / Google's John Mueller On Best CMSs For SEO（2025-10-28） | seroundtable.com/google-best-cms-for-seo-40329.html | 读了原文；二手转述 |
| A42 | Patchstack / State of WordPress Security in 2026（2026-02-25 更新） | patchstack.com/whitepaper/state-of-wordpress-security-in-2026/ | 读了原文；厂商报告 |
| A43 | Strapi / 部署文档 | docs.strapi.io/cms/deployment | 读了原文 |
| A44 | Astro / i18n 指南与 sitemap 集成 | docs.astro.build/en/guides/internationalization/ | 读了原文 |
| A45 | Keystatic / Introduction | keystatic.com/docs/introduction | 读了原文 |

A 类支持的关键事实：

- **用不用 WordPress 与排名无关。** 谷歌的 John Mueller 表示主流建站系统之间没有根本的 SEO 差别，用 WordPress 没有排名加成（A41，二手转述）。
- **速度上静态生成占优。** WordPress 站点手机端核心体验指标通过率约 45%（A39）；二手转述的 2026-10 数据为 Astro 约 72%、WordPress 约 49%、Next.js 约 37%，转述者自己注明有选择偏差（A40）。
- **WordPress 的维护负担。** 2025 年 WordPress 生态新增漏洞 11,334 个，91% 在插件，被大量利用的漏洞从披露到首次被利用的中位时间约 5 小时（A42，厂商报告）。
- **AI 爬虫大多不执行脚本。** OpenAI、Anthropic、Perplexity 等的爬虫不渲染 JavaScript（A24，2024-12 的数据）；谷歌也说服务端输出仍是好主意（A16）。所以正文必须在初始页面里。
- **各家 AI 爬虫的官方名称与用途**：GPTBot、OAI-SearchBot、ChatGPT-User（A20）；ClaudeBot、Claude-SearchBot、Claude-User（A21）；PerplexityBot、Perplexity-User（A22）；Google-Extended 只是爬虫规则里的控制标记（A17）；Applebot-Extended 只决定能否用于训练（A23）。
- **谷歌对 AI 展示的官方态度**（A01–A03）：不需要专门的 AI 文件或特殊标记；`llms.txt` 谷歌搜索不读；被引用的前提是页面已收录、可显示摘要，且站点在 Search Console 的生成式 AI 控制里处于包含状态（默认包含）；AI 功能接入的是核心排名与质量系统。
- **`llms.txt` 的实际读取情况**：对 13.7 万个域名的日志分析显示 97% 的 `llms.txt` 在一个月内零请求（A26）。
- **常见问题与教程的搜索特殊展示已取消**：FAQ 的特殊展示自 2026-05-07 起不再显示（A08），教程步骤的自 2023-09 起不再显示（A10）；仍在列表里的有文章、面包屑、组织、软件、视频等（A07）。
- **软件信息的特殊展示需要真实评分或评价**（A09）；没有就拿不到，不能编。
- **核心体验指标的“良好”阈值**：主要内容出现不超过 2.5 秒、交互响应低于 200 毫秒、布局偏移低于 0.1（A11）。
- **多语言**：每个语言版本要互相标注并包含自身，使用完整地址，另设默认版本（A12）；规范地址指向同语言页面（A13）；语言放在子目录里易于维护（A15）；`.ai` 被谷歌当作通用顶级域，没有地区定向问题（A15）。
- **站点地图**：谷歌忽略优先级与更新频率字段；最后修改日期只在一贯准确时才有用（A14）。
- **AI 写作的要求**：用生成式 AI 批量产出没有增值的页面可能违反“大规模内容滥用”政策；发布前要由人核查事实（A04、A05）。谷歌没有偏好的字数与发文频率；改日期装新是警示信号（A06）。
- **GEO 的研究依据**：加引用、加引述、加统计数据，在实验引擎里的可见度提升约 30–40%，堆关键词无效（A28，实验引擎为自建，有局限）。后续研究显示 AI 搜索明显偏向第三方来源而非品牌自有内容（A29，只读摘要）；主题相关性与位置影响最大，内容较新有稳定帮助，纯排版改动几乎无用（A30，只读摘要）。厂商数据显示被引用最多的是 Reddit、YouTube、LinkedIn、维基百科等，YouTube 占谷歌 AI 概览引用的约 5.6%（A31–A33，厂商数据，波动大）。
- **效果测量**：Search Console 有生成式 AI 表现报告（A01）；必应站长工具有 AI 表现报告，给出被引用次数与页面（A34）；OpenAI 与 Perplexity 公布了爬虫的地址段，可用来核对日志（A20、A22）。
- **即时通知**：IndexNow 的参与方有必应、Yandex、Naver 等，没有谷歌（A19）。
- **站长工具验证**：Search Console 的域名级资源只能用 DNS 记录验证（A18）。
- **服务器与加速**：非中国内地的轻量应用服务器不需要备案（A37）。Cloudflare 自 2026-09-15 起对新接入域名默认拦截部分 AI 爬虫，需要手动全部放行；它在中国内地的节点是企业版附加服务且要求备案（A35、A36）。
- **域名注册商接口**：Spaceship 提供 DNS 记录的读写接口，凭据是在其后台 API 管理页生成的一对密钥（A38）。

### B 同类产品与搜索需求

| 编号 | 发布方 / 标题 | 地址 | 阅读范围 |
|---|---|---|---|
| B01 | Synergy 官网首页 | symless.com/synergy | 读了源码与正文 |
| B02 | Synergy 爬虫规则、llms.txt、站点地图 | symless.com/robots.txt 等 | 读了源码 |
| B03 | Synergy 购买页 | symless.com/synergy/purchase | 读了源码 |
| B04 | Synergy 功能页 | symless.com/synergy/features | 读了正文 |
| B05 | Synergy / The advantages of a software KVM | symless.com/synergy/software-kvm | 读了正文 |
| B06 | Synergy 博客 | symless.com/synergy/blog | 读了正文 |
| B07 | ShareMouse 官网首页与爬虫规则 | sharemouse.com | 读了源码与正文 |
| B08 | ShareMouse 购买页、更新页、软硬件切换器对比页 | sharemouse.com/shop/ 等 | 读了正文 |
| B09 | Stardock Multiplicity 产品页 | stardock.com/products/multiplicity/ | 无法读取（403）；只读到爬虫规则 |
| B10 | Steam / Multiplicity 4 Pro | store.steampowered.com/app/3751880 | 仅搜索摘要，未核实 |
| B11 | Logitech Flow | logitech.com/en-us/software/flow | 读了源码与正文 |
| B12 | Apple 通用控制支持文档与 Continuity 页 | support.apple.com/en-us/102459 | 读了正文 |
| B13 | Microsoft Learn / Mouse Without Borders | learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders | 读了全文 |
| B14 | Deskflow 仓库与发布信息 | github.com/deskflow/deskflow | 读了源码与正文 |
| B15 | Input Leap 仓库 | github.com/input-leap/input-leap | 读了源码与正文 |
| B16 | Barrier 仓库 | github.com/debauchee/barrier | 读了源码与正文 |
| B17 | Lan Mouse 仓库 | github.com/feschber/lan-mouse | 读了源码与正文 |
| B18 | GitHub 的爬虫规则与 llms.txt | github.com/robots.txt | 读了源码 |
| B19 | Hacker News / Barrier 讨论（2022-03，119 评） | news.ycombinator.com/item?id=30639181 | 读了正文 |
| B20 | Hacker News / LAN Mouse 讨论（2024-01，39 评） | news.ycombinator.com/item?id=38841382 | 读了正文 |
| B21 | Hacker News / Deskflow 讨论（2025-06） | news.ycombinator.com/item?id=44353232 | 读了正文 |
| B22 | Hacker News / Synergy 改为付费下载（2014-10） | news.ycombinator.com/item?id=8403089 | 读了正文 |
| B23 | V2EX / 除了 Synergy，还有更好用的……工具吗（2024-01） | v2ex.com/t/1012438 | 读了正文 |
| B24 | 少数派 / 我花了「8 年」时间来解决一套键鼠控制多台电脑的经历（2020-05） | sspai.com/post/60678 | 读了正文 |
| B25 | 什么值得买 / 一套鼠键如何控制多台电脑（2021-06） | post.smzdm.com/p/aenv37v3/ | 读了正文 |
| B26 | GitHub 议题：Deskflow #4090、#9、#4735、#4768、#4132；Input Leap #109、#1698、#1886；Lan Mouse #105、#79 | github.com 对应议题 | 只读标题与计数 |
| B28 | 谷歌与百度的搜索补全接口 | suggestqueries.google.com、suggestion.baidu.com | 读了返回结果 |
| B29 | 知乎相关文章 | zhihu.com | 无法读取正文 |
| B30 | Reddit | reddit.com | 工具拒绝访问，未核实任何讨论 |

B 类支持的关键事实：

- **四个开源同类项目都没有独立官网**，仓库说明就是首页，都没有演示视频或动图（B14–B17）。Deskflow 最近版本 2026-10；Input Leap 已于 2026-07 归档；Barrier 自 2021-11 后没有新版本且未标注停更；Lan Mouse 活跃，但 macOS 安装包未公证，文字剪贴板是评论最多的未解决需求（B26）。
- **Synergy**：首屏按钮指向购买页；一次性 49 至 69 美元或每月 5 美元；加密从高一档才有（B01、B03、B04）。站点用 Next.js，只有英文，有 `llms.txt`、软件类结构化数据，博客约 48 篇、今年约每月一篇，没有“与某产品对比”类页面（B01、B02、B06）。
- **ShareMouse**：免费版限 2 台、没有剪贴板与文件拖放、禁止商用，只支持 Windows 与 macOS；没有结构化数据；页面里还留着 2023 年的优惠码（B07、B08）。
- **Logitech Flow** 需要罗技鼠标，页面未提 Linux；**Apple 通用控制**限苹果设备且同一账号；**Mouse Without Borders** 最多 4 台、只有 Windows（B11–B13）。
- **用户实际这样搜**（搜索补全，不代表搜索量，B28）：英文有 "share mouse and keyboard between mac and windows (free)"、"synergy alternative free / open source"、"software kvm free / mac / linux"、"mouse without borders mac alternative"、"apple universal control for windows"、"logitech flow open source alternative"、"deskflow wayland support"；中文有“一套键鼠控制两台电脑”“一套键鼠控制mac和win”“键鼠共享软件”“无界鼠标连不上”。
- **用户的不满点**：收费与加密加价（B19、B21、B22、B25）；Wayland 支持（B26）；修饰键卡住（B26）；剪贴板不稳、图片与文件复制失败（B23、B26）；延迟与无线网络（B19、B24、B26）；连不上、休眠唤醒后不重连（B19、B20）；明文传输的担忧（B20）；分支关系混乱、停更不说明（B21）。

### M 动效趋势与视频制作

限制：各官网首页只读到文本结构，看不到实际动效；视频没有观看，时长与字幕轨来自视频页面的元数据，风格描述来自二手文章。

| 编号 | 发布方 / 标题 | 地址 | 阅读范围 |
|---|---|---|---|
| M01 | Evil Martians / We studied 100 dev tool landing pages（2025-07-08） | evilmartians.com/chronicles/we-studied-100-devtool-landing-pages-here-is-what-actually-works-in-2025 | 读了原文 |
| M02 | SaaSFrame / 10 SaaS Landing Page Trends for 2026（2026-12-18 更新） | saasframe.io/md/blog/10-saas-landing-page-trends-for-2026-with-real-examples | 读了原文 |
| M03 | Rauno / What will you ship?（Vercel 首页设计者自述，2023-12） | rauno.me/craft/vercel | 读了原文 |
| M04 | Stripe 官方博客 / Connect: behind the front-end experience（2017-06） | stripe.com/blog/connect-front-end-experience | 读了原文；较旧 |
| M05 | Awwwards / Case Study: Stripe Dot Dev（2025-02-06） | awwwards.com/case-study-stripe-dot-dev.html | 读了原文 |
| M06 | CSS-Tricks / 苹果产品页滚动动画的做法（2020-05） | css-tricks.com/lets-make-one-of-those-fancy-scrolling-animations-used-on-apple-product-pages/ | 读了原文；较旧 |
| M07 | Linear、Raycast、Zed、Tailscale、Cursor、Warp、Rive 官网首页与 Apple Continuity 页 | linear.app、raycast.com、zed.dev、tailscale.com、cursor.com、warp.dev、rive.app、apple.com/macos/continuity/ | 只读到文本结构 |
| M08 | web-platform-dx / Web Features Explorer | web-platform-dx.github.io/web-features-explorer/ | 读了原文 |
| M09 | MDN / animation-timeline、@starting-style、Popover API、Pointer Lock API、Web video codec guide | developer.mozilla.org | 读了原文 |
| M10 | web.dev / New to the web platform in October（2026-10-29） | web.dev/blog/web-platform-10-2026 | 读了前半部分 |
| M11 | Chrome for Developers / 滚动驱动动画与跨文档页面过渡 | developer.chrome.com/docs/css-ui/scroll-driven-animations | 读了原文 |
| M12 | GSAP / Standard "No Charge" GSAP License | gsap.com/community/standard-license/ | 读了原文 |
| M13 | Motion、Lenis、Rive、Theatre.js、three.js、lottie-web 的说明与许可文件 | 各项目仓库与 rive.app/pricing | 读了原文 |
| M14 | Vercel 与 MERJ / The rise of the AI crawler（同 A24） | vercel.com/blog/the-rise-of-the-ai-crawler | 读了原文 |
| M15 | web.dev / 视频懒加载、优化 LCP、INP、CLS、prefers-reduced-motion | web.dev/articles/optimize-lcp 等 | 读了原文 |
| M16 | Synergy 首页、Logitech Flow 功能页（演示形态） | symless.com/synergy、logitech.com/en-us/software/features/flow.html | 读了文本结构 |
| M17 | YouTube 上的同类与标杆视频页（Synergy、Logitech Flow、Raycast、Linear、Warp、Figma、Arc） | youtube.com 各视频页 | 只取了标题、时长、发布日、字幕轨；未观看 |
| M18 | Moonb / 12 product launch videos, sorted by format（2026-09-22） | moonb.io/blog/product-launch-video | 读了原文；二手风格描述 |
| M19 | Remotion / 定价、许可、常见问题 | remotion.dev/docs/license/pricing | 读了原文 |
| M20 | HyperFrames（HeyGen）/ 仓库说明与官方对比 | github.com/heygen-com/hyperframes | 读了原文 |
| M21 | Motion Canvas、Revideo 仓库 | github.com/motion-canvas/motion-canvas、github.com/redotvideo/revideo | 读了原文 |
| M22 | Playwright / Videos | playwright.dev/docs/videos | 读了原文 |
| M23 | Pixabay 许可摘要、YouTube 音频库说明、Free Music Archive 许可指南、ElevenLabs 发布条款、Apple macOS 许可协议、OpenAI 语音合成指南 | pixabay.com/service/license-summary/ 等 | 读了原文 |
| M24 | Google Search Central / 视频最佳实践、视频结构化数据、视频站点地图 | developers.google.com/search/docs/appearance/video | 读了原文 |
| M25 | YouTube 编码与封面规格、X 开发者文档 | support.google.com/youtube/answer/1722171 等 | 读了原文 |

| M26 | 微软 / 版权内容使用许可 | microsoft.com/en-us/legal/copyright/permissions | 读了原文；页面无日期 |
| M27 | 苹果 / 商标与版权使用指南 | apple.com/legal/intellectual-property/guidelinesfor3rdparties.html | 读了原文；没有提到截图 |
| M28 | Pexels 许可与条款（2026-10-20 更新） | pexels.com/license/、pexels.com/terms-of-service/ | 读了原文 |
| M29 | Unsplash 许可与条款 | unsplash.com/license、unsplash.com/terms | 读了原文；页面无日期 |
| M30 | Google Search Central / 图片最佳实践 | developers.google.com/search/docs/appearance/google-images | 读了原文 |
| M31 | Wistia / 视频长度（2025-07）与 2026 视频现状报告（2026-04-22） | wistia.com/blog/optimal-video-length、wistia.com/state-of-video | 读了原文；只代表该平台的数据 |
| M32 | Storylane、Ngram、Flowjam / 产品演示视频做法 | storylane.io/feeds/blog/product-demo-video 等 | 只看了搜索摘要；厂商文章，仅作参考 |

M 类支持的关键事实：

- **真实画面的许可**（M26–M29）：微软允许截图用于广告、视频与网站，但只能缩放、不能截取局部，要附 “Used with permission from Microsoft”，不得暗示代言；苹果的指南没有专门规定截图，要求不暗示认可；图库照片可商用，但图中的商标与可识别人物不在许可内，用于推广需另行取得许可。
- **图片与视频对搜索的作用**（M24、M30）：图片要用普通图片标签、靠近相关文字、有描述性的替代文字；文章里嵌入的视频通常不进视频结果，要进视频结果仍需专属视频页。
- **吸引人的片子**（M31，M32 仅参考）：越短互动率越高，1 分钟以内平均约 52%；行动号召放在结尾；先讲观众的麻烦，再讲产品。

- **开发者工具官网的共性**（M01，对 100 多个落地页的归纳）：首屏多为居中标题配静态或动态产品图；可以现场操作的内嵌演示被称为“杀手锏”，适合功能单一的工具；视频多放在首屏下方；特性区常用拼格布局。趋势文（M02）列出“有目的的微动效”“沉浸式产品预览”“用真实界面替代抽象插画”。
- **一线站点的做法**：Vercel 首屏用样式与矢量图叠层，重效果渐进加载、低性能设备跳过，减少动效时暂停循环动画，原则是“性能不好的动效就不做”（M03）；Stripe 只对位移与透明度做动画，减少动效时关闭全部装饰动画，stripe.dev 有可操作的终端（M04、M05）；Warp 有可拖拽探索的图，Rive 把可玩的演示放在页面顶部（M07）。
- **同类产品没有可操作演示**：Synergy 首页是静态图加视频，Logitech Flow 与 Apple 都是静态图（M16、M07）。“指针穿过模拟屏幕边缘”的网页演示没有搜到先例（搜索不充分，不等于不存在）。
- **新的页面能力已可用**（M08–M11）：滚动驱动动画自 2026-10 起三大浏览器内核都支持；同页面的过渡自 2025-10 起、跨页面的过渡自 2026-12 起都支持；容器查询已广泛可用。锁定鼠标指针的接口需要用户手势且按 Esc 才能退出，不适合用在首页演示（M09）。
- **动效库的许可**（M12、M13）：GSAP 免费可商用但不是开源许可；Motion、Lenis、lottie-web、three.js 为 MIT；Rive 免费版上线带启动画面；Theatre.js 自 2024-04 后无提交。
- **动效与速度、可读性**（M14、M15）：最大内容元素不要懒加载，也不要等脚本才显示；交互响应指标只统计点击、触摸、按键；用位移做动画不产生布局偏移；循环短片用自动、静音、循环、行内播放并带封面，非首屏的延迟加载；减少动效时去掉自动播放与装饰动画。
- **标杆视频的长度**（M17，未观看）：Synergy 官方 1 分 23 秒；Logitech Flow 30 秒；Raycast 53 秒与 39 秒；Arc 34 秒；Figma 1 分 09 秒；讲解型的 2 至 4 分钟。
- **程序生成视频的工具**（M19–M22）：HyperFrames 为 Apache 2.0，用网页技术逐帧生成、输出确定；Remotion 不是开源许可，3 名员工以内的营利组织免费，超过需购买；Motion Canvas 与 Revideo 为 MIT 但活跃度偏低；直接录屏是实时录制，不适合成片。本仓库的 `docs/tour` 用的是同一类方法（L3）。
- **配乐与配音的许可**（M23）：Pixabay 的音乐免费、无需署名、可商用；Free Music Archive 只有 CC BY、BY-SA、CC0 可商用配视频；macOS 系统语音的许可禁止公开发布，不能用于宣传片；ElevenLabs 付费版才可商用。
- **视频的收录条件**（M24）：要有以单个视频为主要内容的专属观看页，只嵌在首页不算；视频信息标记的必填项是名称、封面地址、上传日期；封面与视频地址要稳定可抓取；标记不保证特殊展示。
- **编码与平台规格**（M09、M25）：网页上先给新编码、再给通用编码兜底；YouTube 推荐 H.264 加 AAC、1080p 约 8 Mbps，封面 16:9。哔哩哔哩的官方规格没有找到官方页面，未核实。

## 候选需求与取舍

| 编号 | 期望结果 | 来源性质 | 依据 | 决定 | 对应 spec |
|---|---|---|---|---|---|
| C01 | 页面预先生成为静态文件、内容以文件保存在仓库的建站方式 | 外部核实 + AI 建议 | A16、A24、A39–A42；用户要求由 AI 代理持续发文 | 采纳（托管推导 T01） | `specs/008-website-launch` 假设 T01 |
| C02 | 首页一屏看懂、按系统直达下载、三步上手、特性、支持表、免费说明、常见问题、致谢 | 外部核实 + AI 建议 | B01、B07、B11、B14–B17、B28；`README.md` | 采纳 | `specs/008-website-launch` US1 |
| C03 | 英文与简体中文双语，互相标注 | 外部核实 + AI 建议 | A12、A15、B01、B07、B28 | 采纳（T02） | `specs/008-website-launch` US3 |
| C04 | 搜索引擎基础：唯一标题与描述、规范地址、站点地图、结构化数据、速度达标 | 外部核实 | A07、A09、A11–A14 | 采纳 | `specs/008-website-launch` US2 |
| C05 | AI 可读：无脚本可读全文、放行 AI 爬虫、`llms.txt`、产品事实页 | 外部核实 + AI 建议 | A01、A16、A20–A26、A28 | 采纳；`llms.txt` 不作效果承诺 | `specs/008-website-launch` US2 |
| C06 | 正式域名、HTTPS、与服务器上已有服务共存 | 用户明确 + 现场事实 | 用户原话；L1、L2 | 采纳；依赖 Q01、Q02、Q07 | `specs/008-website-launch` US4 |
| C07 | 效果测量：无 cookie 统计、AI 爬虫与 AI 来源访问、站长工具 | 外部核实 + AI 建议 | A01、A18、A20、A22、A34 | 采纳（T03）；站长工具依赖 Q06 | `specs/008-website-launch` US6 |
| C08 | 一次发布更新全站，检查不过不上线，可退回 | AI 建议 | 持续发文的前提 | 采纳 | `specs/008-website-launch` US5 |
| C09 | 首页可操作的设备墙演示（3 台、5 台、9 台） | 用户明确 + AI 建议 | 用户原话“九宫格设备的操控”“交互”；B14–B17 无演示；`specs/003-screen-arrangement` | 采纳（T07、T10） | `specs/009-nine-grid-live-demo` US1–US3 |
| C10 | 全站滚动动效、页面过渡、浅色深色外观，且不损害速度与可读性 | 用户明确 + 外部核实 | 用户原话“交互动效趋势”“足够现代化”；M 类来源 | 采纳 | `specs/009-nine-grid-live-demo` US3、US4 |
| C11 | 内容栏目：使用文档、对比、教程、博客、更新日志、常见问题 | 外部核实 + AI 建议 | B02、B05、B06、B08、B13、B28 | 采纳 | `specs/010-content-publishing` US1、US2 |
| C12 | 发文只需新增内容文件；发布前自动检查质量与事实 | 外部核实 + AI 建议 | A04–A06 | 采纳 | `specs/010-content-publishing` US3 |
| C13 | 按节奏持续发文 | 用户明确 | 用户原话“不断的更新发文” | 采纳（T08）；上线方式待 Q08 | `specs/010-content-publishing` US4 |
| C14 | 首批内容：文档全部主题、9 页对比、6 篇教程、3 篇博客、更新日志、常见问题 15 问 | AI 建议 | B 类关键事实 | 采纳（T15） | `specs/010-content-publishing` FR-003 |
| C15 | 订阅源、社交分享卡片、向支持的搜索引擎即时通知 | 外部核实 | A19 | 采纳 | `specs/010-content-publishing` US3、US5 |
| C16 | 60 至 90 秒宣传片，从 3 台讲到 9 台九宫格并带出特性 | 用户明确 | 用户原话 | 采纳（T04、T06、T07、T11） | `specs/011-promo-video` US1 |
| C17 | 首屏无声循环短片 | AI 建议 | M 类来源 | 采纳 | `specs/011-promo-video` US2 |
| C18 | 字幕、文字稿、视频页与视频信息标记 | 外部核实 | A07；M 类来源 | 采纳 | `specs/011-promo-video` US3 |
| C19 | 竖版短片、封面、上传到视频平台 | 外部核实 + AI 建议 | A31–A33（YouTube 是 AI 引用的主要来源之一） | 采纳制作部分；上传依赖 Q05 | `specs/011-promo-video` US4 |
| C20 | 到第三方社区与目录站推广（Reddit、Hacker News、Product Hunt、AlternativeTo、V2EX、少数派等） | 外部核实 + AI 建议 | A29、A31–A33：AI 搜索明显偏向第三方来源 | 后置：需要用户本人的账号与决定；对 GEO 很重要，建议官网上线后尽早安排 | 未进入本批 |
| C21 | 接入 Cloudflare 做加速 | AI 建议 | A35、A36 | 后置（T13）：先直连，实测速度不达标再评估；接入时须放行全部 AI 爬虫 | 未进入本批 |
| C22 | 官网提供产品支持的全部 18 种语言 | 用户明确 | 用户决定 D01；`README.md` 的 18 种界面语言 | 采纳（2026-12-24 由后置改为采纳） | `specs/008-website-launch` US3；其余三份的语言要求 |
| C23 | 使用 WordPress | 用户询问 | A39–A42；用户问“是不是用wordspress” | 否决（托管推导 T01）：与排名无关、速度与安全负担更重、不适合由 AI 代理通过文件发文 | 不适用 |
| C24 | 每篇文章穿插真实图片 | 用户明确 | 用户原话“真实图片和视频 接下来要穿插着进文章”；M30 | 采纳，待确认需求文档 | `specs/014-article-media` US1、US3 |
| C25 | 操作类与对比类文章带真实操作视频 | 用户明确 | 同上 | 采纳，待确认需求文档 | `specs/014-article-media` US2 |
| C26 | 自动写的文章也必须带真实画面 | AI 建议 | 不改则以后仍是纯文字 | 采纳，待确认需求文档 | `specs/014-article-media` US4 |
| C27 | 宣传片改为以吸引客户、促成下载为目标 | 用户明确 | 用户原话“3–9是一个点 我需要的目标就是一个能销售出去 吸引客户的宣传视频”；M31 | 采纳，修订 C16；待确认需求文档 | `specs/011-promo-video` US1 |

## 澄清与真实决定

### 需要用户本人给出的事实与决定

| 编号 | 事项 | 为何需要 | 选项或待填内容 | 答案 |
|---|---|---|---|---|
| Q01 | 服务器的登录方式 | 提供的 root 密码登录被拒，无法查看与部署 | 重新给出正确密码，或在服务器上加入一把登录公钥 | 已答（2026-12-24）：用户修复了登录，原密码可用；登录成功 |
| Q02 | 域名解析怎么改 | 域名还停在注册商占位页，需要把根域名与 `www` 指到服务器 | A. 用户在 Spaceship 后台加两条 A 记录（`@` 与 `www` 指向服务器地址）；B. 用户在 Spaceship 后台生成 API 密钥，由代理代为修改（之后的站长工具验证记录也能自动加） | 已答：“我来处理”——用户本人在注册商后台修改 |
| Q03 | 上线授权 | 决定能否把内容发布到正式域名 | 是否同意发布到 `roamkey.ai` 正式环境；是否每个 feature 验收通过即上线 | 已答：“同意”——发布到 `roamkey.ai` 正式环境，每个 feature 验收通过即上线 |
| Q04 | 官网的发布者名称与联系邮箱 | 页脚、隐私说明与结构化数据要写发布者；仓库历史里的公司名不能公开 | 发布者写什么（例如 “RoamKey” 或某个组织名）；公开的联系邮箱 | 已答：发布者“小联科技”，邮箱 `open@suconnect.com`，其他语言自行翻译 |
| Q05 | 视频平台账号 | 视频平台是 AI 引用与搜索的重要来源；上传需要账号 | 是否有 YouTube、哔哩哔哩账号；由用户上传还是提供授权 | 已答：“先之类放服务器”（理解为“先直接放服务器”）——视频由官网服务器提供，暂不上传平台 |
| Q06 | 搜索引擎站长工具账号 | 提交站点地图、查看收录与 AI 表现报告需要账号 | 用哪个谷歌账号与微软账号；验证需加 DNS 记录（见 Q02） | 已答：“用google”——只开通谷歌站长工具 |
| Q07 | 服务器上已有的 Caddy 是做什么的 | 官网要和它共用 80 与 443 端口，可能要在它的配置里加一段 | 已有服务是什么；是否允许在它的配置里新增官网站点（先备份） | 已答：“去查一下”——已查，见现场事实 L2；是否允许改共用配置另见 Q09 |
| Q08 | 自动写好的文章怎么上线 | 谷歌要求 AI 内容发布前由人核查事实（A04）；全自动省事但没人看过 | A. 先给用户看，同意后上线（推荐前 4 周用这种）；B. 检查通过即自动上线 | 已答：“检查通过就上”——选 B，自动上线 |
| Q09 | 是否同意改动服务器上共用的网页入口配置 | 这台服务器上的 Caddy 同时服务公司的其他线上产品；按 `specs/008-website-launch` FR-014，改动已有服务的配置要先取得同意 | 做法：先备份配置，在末尾新增 `roamkey.ai` 站点（或一行引入），先校验再平滑重载，不重启容器；出错即恢复备份 | 待答（2026-12-24 提出） |
| Q10 | 真实画面怎么取得 | 录屏要占用用户正在用的电脑；实景只有用户能拍 | A（推荐）：给一段约 2 小时的时间录屏，并用手机按清单拍约 30 分钟；B：只录屏，不拍实景；C：不动用户的电脑，另装虚拟机录制 | 已答（2026-12-24）：“真实画面等我准备好环境”——先不录，等用户准备 |
| Q11 | “销售出去”具体指什么 | 决定片尾让观众做什么 | 默认：免费下载；如有收费版、企业服务或收集客户线索的计划，请说明 | 待答（2026-12-24 提出） |

### 用户决定（真实答复）

用户 2026-12-24 答复原文：“首发也18种语言，1、其他按需求 2、先处理修正为 3、我来处理 4、同意 5、去查一下 6、发布者名称写 小联科技 邮箱是open@suconnect.com，对应其他国家情况下自行翻译 7、检查通过就上 8、用google 9、先之类放服务器”

| 编号 | 决定 | 对应 |
|---|---|---|
| D01 | 官网首发即提供 18 种语言（取代托管推导 T02） | 开头一句“首发也18种语言” |
| D02 | 服务器登录已修复 | 第 2 条（原文“先处理修正为”，后面没有给出新值；实测原密码已可登录） |
| D03 | 域名解析由用户本人处理（已于 2026-12-24 完成，见现场事实 L1） | 第 3 条 |
| D04 | 同意上线到 `roamkey.ai` 正式环境，每个 feature 验收通过即上线 | 第 4 条 |
| D05 | 发布者“小联科技”，邮箱 `open@suconnect.com`，其他语言自行翻译 | 第 6 条 |
| D06 | 站长工具用谷歌的 | 第 8 条 |
| D07 | 自动写好的文章检查通过就上线 | 第 7 条 |
| D08 | 视频先直接放官网服务器 | 第 9 条 |
| D09 | 四份需求除语言数量外按文档执行 | 第 1 条“其他按需求” |
| D10 | 文章要穿插真实图片和视频；宣传片的目标是吸引客户，从 3 台到 9 台只是一个点 | 2026-12-24 追加：“现在的文章全是文字 这样是不行的 真实图片和视频 接下来要穿插着进文章宣传视频 3–9是一个点 我需要的目标就是一个能销售出去 吸引客户的宣传视频” |
| D11 | 真实画面等用户准备好环境；先做图文，配网页上的动画图片 | 2026-12-24：“真实画面等我准备好环境 你先处理图文的事宜 是图文 加个网页上的动画图片 都可以” |
| D12 | 素材与正文按最新源码更新：新电脑改为拖卡片接入、文件共享体验、复制文字上限 | 2026-12-24：“现在 主控端的新设备交互已经换成了卡片提示拖拽……所以你要更新下相关的素材”；“另外对文件共享体验，复制文字大小，都有变化，都根据最新源码更新一下” |
| D13 | 顺序：更新后的官网先上线，随后打包并正式发布新版 | 2026-12-24：“线上先官网，然后再开始打包发正式服” |

### 托管推导（AI 基于目标与证据作答，不等于用户确认）

| 编号 | 事项 | 推导结论 | 依据与假设 |
|---|---|---|---|
| T01 | 用不用 WordPress | 不用；采用静态生成、内容以文件存于仓库 | A16、A24、A39–A42；假设内容主要由 AI 代理提交，用户不需要后台写作界面。若用户希望自己在网页后台写文章，应重新评估 |
| T02 | 首发语言（**已被用户决定 D01 取代**） | 原推导：英文（默认）加简体中文；其余 16 种后置 | 现有说明只有这两种语言的完整版本；B28 显示中文搜索需求存在 |
| T03 | 访问统计 | 不用 cookie、不接第三方广告分析 | 面向开发者受众；避免 cookie 弹窗；AI 爬虫统计本来就要看服务器日志 |
| T04 | 视频是否配旁白 | 不配，用画面文字加免版税配乐 | 社交平台默认静音；双语只需换文字 |
| T05 | 官网给出的下载版本 | GitHub 上已公开发布的最新版（起草时为 0.19.0） | `README.md`；0.19.1 尚未公开 |
| T06 | 演示与视频里的画面 | 桌面与其他应用为自绘示意，漫键窗口为真实界面，并注明 | 沿用 `README.md` 动图的做法；避免使用他人商标与界面 |
| T07 | “从 3 台到 9 台的九宫格” | 1 台主控端加 2 至 8 台被控端；9 台为三行三列、主控端居中；网页演示提供 3、5、9 三档 | `specs/003-screen-arrangement` 的自动落位顺序 |
| T08 | 发文节奏 | 每周 2 篇，可随时暂停或调整 | A06 未规定频率；研究建议每周 1–2 篇有实质内容的文章 |
| T09 | 官网源文件放哪 | 本仓库内的独立目录；是否随公开仓库发布在计划阶段决定 | 工作区约定在当前目录交付；`scripts/publish-public.py` 的排除规则有约束 |
| T10 | 网页演示的性质 | 页面内的模拟，不连接访客电脑、不读取访客剪贴板 | 安全与隐私 |
| T11 | 视频的制作方式 | 程序生成，不做真机实拍；不宣称“9 台真机实测” | L3、L4；只有 4 台真实设备 |
| T12 | 语言跳转 | 不按浏览器语言强制跳转，只给可关闭的提示 | A12、A15 的建议方向 |
| T13 | 加速服务 | 首发不接，直连服务器 | A35、A36；先保证 AI 爬虫不被拦截 |
| T14 | 文章署名 | “RoamKey 团队”/“漫键团队”，不虚构个人作者 | A06 鼓励准确署名；正式名称待 Q04 |
| T16 | 17 种非英语版本怎么来 | AI 依据产品术语表与产品界面译文翻译，以英文为准，无母语者审校；每页给译文反馈入口；演示画面除英文、简体中文外先用英文版 | D01；`roamkey-i18n/locales` 已有 18 种语言的产品用语；`docs/tour` 只能出英文与简体中文两套画面 |
| T17 | 发布者名称在各语言的写法 | 中文写“小联科技”，其他语言写 “Xiaolian Technology” 并在首次出现处附中文原名 | D05“自行翻译”；公司的正式外文名未知，有的话以用户告知为准 |
| T18 | 18 种语言是否包括文章 | 包括：文档、对比、教程、博客、更新日志都出 18 种；英文为原文，其余翻译生成 | D01 的字面范围是整个官网；每周 2 篇即每周 36 页，翻译质量无人审校是风险 |
| T19 | 视频的语言 | 成片画面文字只做英文与简体中文；18 种语言靠字幕、文字稿与视频页覆盖 | 片中的漫键窗口只有两种语言的录制画面；逐语言出片成本与体积大 |
| T20 | 服务器上怎么放官网 | 只放静态文件，不装新的常驻程序；统计从入口服务的访问日志离线生成 | L2：服务器与其他线上服务共用 |
| T21 | 首页演示没人操作时演示什么 | 自动从 3 台长到 5 台再到 9 台，再回到 3 台循环；访客一操作立即让位并停在当前台数 | 用户原话“从3台-到9台的九宫格设备的操控”与 2026-12-24 的追问“我看官网没有慢慢变多到9连屏的宣传视频？”；`specs/009-nine-grid-live-demo/research.md` R12 |
| T22 | 什么算“真实图片和视频” | 真实系统上的录屏截图，或实景拍摄；自绘示意与 AI 生成的照片不算 | D10 |
| T29 | 第一期的素材 | 公开版本真实窗口的截图（18 种语言）加不写字的示意动画（18 种语言共用），示意的标明 | D11；公开版本自带的截图工具能离屏渲染真实窗口，不占用屏幕 |
| T23 | 素材来源 | 自己录、自己拍为主，图库只作补充 | M26–M29；L5 |
| T24 | 文章的写作目标 | 不变，仍以回答读者问题为主，不为数量凑图 | D10；A06 |
| T25 | 画面里漫键界面的语言 | 简体中文页用中文画面，其余用英文画面，说明文字用各自语言 | 与 T19 一致 |
| T26 | 宣传片的画面 | 真实录屏与实景为主，5 台与 9 台用动画并注明；取代 T06、T11 在宣传片上的结论 | D10；只有 4 台真实电脑 |
| T27 | “销售”怎么落实 | 促成免费下载 | 产品免费开源、没有付费版；待 Q11 |
| T28 | 宣传片时长 | 45–75 秒 | M17、M31 |
| T15 | 首批对比对象 | Synergy、Deskflow、Input Leap 与 Barrier、Lan Mouse、Mouse Without Borders、Logitech Flow、Apple 通用控制、ShareMouse | B01–B17、B28 |

## 交付拆分与 feature 清单

- 拆分判断：需拆分。范围跨四个可独立交付的部分（站点与上线、互动演示与动效、内容与持续发文、宣传视频），合在一个 feature 里作者文件与任务会远超一个增量的规模；每部分都能在前一部分已交付的基础上独立验收。
- 适用于全部 feature 的决定：用户决定 D01–D09；托管推导 T01、T03–T20（T02 已被 D01 取代）；Q09 已于 2026-12-24 答复（原文“统一”，按同音的“同意”理解），服务器接入已完成。
- 上线授权：已授权（D04，2026-12-24）——发布到 `roamkey.ai` 正式环境，每个 feature 验收通过即上线。改动服务器上共用的网页入口配置另需 Q09 的同意。
- 起草核对（2026-12-23）：
  - 已采纳候选需求 19 条（C01–C19），各由一个 feature 承载：C01–C08 归 `specs/008-website-launch`，C09–C10 归 `specs/009-nine-grid-live-demo`，C11–C15 归 `specs/010-content-publishing`，C16–C19 归 `specs/011-promo-video`；遗漏 0，重复 0。后置 3 条（C20–C22）与否决 1 条（C23）不进入任何 feature。
  - 同一条规则只定义一次：页面的可读、页面信息、站点地图、结构化数据、速度等要求只在 `specs/008-website-launch` 定义，其余三份引用；指针穿越与自动落位规则以 `specs/003-screen-arrangement` 为准，`specs/009-nine-grid-live-demo` 与 `specs/011-promo-video` 引用；“示意画面加真实窗口”的约定（T06）在网页演示与视频两份需求里各针对自己的交付物陈述一次。
  - 依赖无循环：008 无依赖；009、010 依赖 008；011 依赖 008 与 009；交付顺序 008、009、010、011 不早于各自的依赖。
  - 编号不重复（`specify-feature list --json` 报告 11 个 feature、重号为空）；清单与磁盘一致；四个目录都有 `spec.md` 与 `checklists/requirements.md`。
  - 各 feature 的数量（脚本清点）：`008` 用户故事 6 个、验收场景 35 条、功能需求 23 条、成功标准 10 条；`009` 为 4、21、16、6；`010` 为 5、25、19、8；`011` 为 5、19、15、7。合计用户故事 20 个、验收场景 100 条。
  - 未通过项（2026-12-23）：`specs/010-content-publishing` 还有 1 处待用户决定（Q08）；服务器配置未能核实（Q01）。两项均已在 2026-12-24 解决。
  - 2026-12-24 修订后复点：见各 `checklists/requirements.md`。
- 关于 `.specify/feature.json`：本轮未改写（仍指向 `specs/005-windows-file-transfer`），因为同一工作目录有其他会话在并行工作；本批 feature 的后续操作一律显式指定目录。

### specs/008-website-launch 官网上线

- 交付顺序：1
- 承载的故事与验收条件：US1–US6
- 依赖的前序 feature 与已交付资源：无
- 状态：已上线并通过线上验收（2026-12-24，`https://roamkey.ai`）；剩余一项需用户本人操作：谷歌站长工具（任务 T096）
- 确认依据：`specs/008-website-launch/spec.md` 的“需求确认”一节（用户 2026-12-24 答复）

### specs/009-nine-grid-live-demo 首页九宫格互动演示与全站动效

- 交付顺序：2
- 承载的故事与验收条件：US1–US4
- 依赖的前序 feature 与已交付资源：`specs/008-website-launch`
- 状态：已上线并通过验收与两轮只读复核（2026-12-24，线上发布名 `20261224T132725Z`）；限定见该目录的 `acceptance.md`
- 确认依据：`specs/009-nine-grid-live-demo/spec.md` 的“需求确认”一节（用户 2026-12-24 答复）

### specs/010-content-publishing 内容栏目与持续发文

- 交付顺序：3
- 承载的故事与验收条件：US1–US5
- 依赖的前序 feature 与已交付资源：`specs/008-website-launch`
- 状态：首批内容已上线（2026-12-24，33 篇 × 18 种语言，发布名 `20261224T185055Z`），自动流程第一篇已上线（发布名 `20261224T193054Z`）；定时任务已建立，等用户打开平台的“主动服务”总开关；限定见该目录的 `acceptance.md`
- 确认依据：`specs/010-content-publishing/spec.md` 的“需求确认”一节（用户 2026-12-24 答复）

### specs/011-promo-video 官网宣传视频

- 交付顺序：4
- 承载的故事与验收条件：US1–US5
- 依赖的前序 feature 与已交付资源：`specs/008-website-launch`、`specs/009-nine-grid-live-demo`
- 状态：第一版已确认；2026-12-24 按 D10 第二次修订，待用户确认
- 确认依据：`specs/011-promo-video/spec.md` 的“需求确认”一节（用户 2026-12-24 答复）

### specs/014-article-media 文章穿插真实图片和视频

- 交付顺序：在 `specs/011-promo-video` 之前，两者共用一次录制与拍摄
- 承载的故事与验收条件：US1–US4
- 依赖的前序 feature 与已交付资源：`specs/010-content-publishing`
- 状态：第一期（图片与网页动画）已于 2026-12-25 01:27 UTC 上线；按 D12 更新为 0.19.2 的画面与正文，2026-12-25 上线，0.19.2 同日正式发布（`specs/014-article-media/next-version.md`）；第二期等用户准备好环境（D11）

## 定向补研与续接

- 2026-12-24 第二次触发：用户要求文章带真实图片和视频、宣传片以吸引客户为目标（D10）。新增 L5、M26–M32、C24–C27、Q10–Q11、T22–T28；新建 `specs/014-article-media`，修订 `specs/011-promo-video`。`specs/010-content-publishing` 关于“图片只用演示图”的约定在 014 确认后由它取代。

- 2026-12-24 触发信息：用户答复（D01–D09）。
- 受影响的候选与决定：C22 由后置改为采纳；T02 被 D01 取代；新增 T16–T20、Q09；四份 spec 的语言相关条目与“需求确认”。
- 新证据：服务器登录后的现场事实已补入 L2。18 种语言对搜索的要求沿用已有来源：每个语言版本互相标注并包含自身、设默认版本（A12），规范地址指向同语言页面（A13），语言放在子目录（A15），无需补研。
- 继续沿用：否决 C23（WordPress）；后置 C20（社区推广）、C21（第三方加速）。

## 覆盖、缺口与下一步

- 已研究的代表性商业产品：Synergy、ShareMouse、Logitech Flow、Apple 通用控制、Mouse Without Borders（B01–B13）。
- 已研究的开源项目：Deskflow、Input Leap、Barrier、Lan Mouse（B14–B17）。
- 已研究的行业实践：谷歌搜索官方文档、各 AI 厂商爬虫文档、GEO 论文与后续研究、建站技术的实测数据（A01–A45）；动效与视频见 M 类。
- 无法取得的资料：Stardock Multiplicity 产品页（403）；Reddit 全部讨论（工具拒绝访问）；知乎正文；HTTP Archive 技术报告原始数据（只有二手转述）；必应站长工具验证帮助页；OpenAI 发布者常见问题页。
- 未核实事实与影响：
  - 服务器的配置与已有服务：已于 2026-12-24 核实，见 L2。
  - AI 爬虫不执行脚本的一手数据是 2024-12 的（A24）：结论偏保守，按“必须无脚本可读”设计没有风险。
  - 各建站技术的速度通过率是二手数字（A40）：方向与 A39 一致，不单独作为依据。
  - 9 台真机同时连接没有验收记录（L4）：官网与视频不作“9 台实测”的表述。
- 本期采纳：C01–C19、C22（C19 的上传到视频平台部分按 D08 暂不进行）。后置：C20、C21。否决：C23。
- 下一步：按清单顺序连续交付，先做 `specs/008-website-launch`；上线前需要用户完成域名解析（D03）并答复 Q09。
- 2026-12-24 进展：`specs/008-website-launch` 的站点本体与本机验收已完成；域名解析已完成；用户答复 Q09（原文“统一”，按同音的“同意”理解）后，官网已接入服务器并通过线上验收，`https://roamkey.ai` 可访问（见该目录的 `acceptance.md`）。剩余：谷歌站长工具需用户本人操作。下一个交付的是 `specs/009-nine-grid-live-demo`。
- 需求确认记录引用：四份 `spec.md` 的“需求确认”一节，均记录了用户 2026-12-24 的答复原文。
