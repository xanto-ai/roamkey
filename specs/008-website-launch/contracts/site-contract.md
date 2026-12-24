# Contract: 官网的地址、语言与文件约定

实现与检查都以本文为准；与 `spec.md` 冲突时以 `spec.md` 为准并修订本文。

## 1. 语言表

站点地址 `https://roamkey.ai`。`code` 用于文件名，`prefix` 是地址前缀，`hreflang` 写进页面信息，`dir` 是书写方向，`app` 是 `roamkey-i18n/locales/` 下对应的目录（产品用语的来源）。

| code | prefix | hreflang | dir | 本语言名称 | app |
|---|---|---|---|---|---|
| en | （无，根路径） | en | ltr | English | en |
| zh-hans | /zh-hans/ | zh-Hans | ltr | 简体中文 | zh-Hans |
| zh-hant | /zh-hant/ | zh-Hant | ltr | 繁體中文 | zh-Hant |
| ja | /ja/ | ja | ltr | 日本語 | ja |
| ko | /ko/ | ko | ltr | 한국어 | ko |
| de | /de/ | de | ltr | Deutsch | de |
| fr | /fr/ | fr | ltr | Français | fr |
| es | /es/ | es | ltr | Español | es |
| pt-br | /pt-br/ | pt-BR | ltr | Português (Brasil) | pt-BR |
| it | /it/ | it | ltr | Italiano | it |
| nl | /nl/ | nl | ltr | Nederlands | nl |
| pl | /pl/ | pl | ltr | Polski | pl |
| ru | /ru/ | ru | ltr | Русский | ru |
| tr | /tr/ | tr | ltr | Türkçe | tr |
| ar | /ar/ | ar | rtl | العربية | ar |
| hi | /hi/ | hi | ltr | हिन्दी | hi |
| id | /id/ | id | ltr | Bahasa Indonesia | id |
| vi | /vi/ | vi | ltr | Tiếng Việt | vi |

默认版本（`x-default`）指向英文。

## 2. 页面表

| 页面 | 英文地址 | 其他语言地址 | 可收录 |
|---|---|---|---|
| 首页 | `/` | `/<prefix>/` | 是 |
| 下载页 | `/download/` | `/<prefix>/download/` | 是 |
| 产品事实页 | `/facts/` | `/<prefix>/facts/` | 是 |
| 常见问题页 | `/faq/` | `/<prefix>/faq/` | 是 |
| 隐私说明页 | `/privacy/` | `/<prefix>/privacy/` | 是 |
| 页面不存在 | `/404.html` | `/<prefix>/404/` | 否（`noindex`，服务器返回 404 状态） |

其他地址：`/sitemap.xml`、`/robots.txt`、`/llms.txt`、`/favicon.svg`、`/favicon.ico`、`/og.png`、`/media/*`（演示图）、`/first/*`（首屏静态图，较小的 WebP，随仓库保存，由 `sync-media.mjs --first` 生成）、`/b/*`（下载点击记录，服务器返回 204，无文件）。

## 3. 每个可收录页面的 `<head>`

- `<html lang="<hreflang>" dir="<dir>">`
- `<title>` 与 `<meta name="description">`：同一语言内各页不重复
- `<link rel="canonical">`：本语言本页的完整地址
- `<link rel="alternate" hreflang="…">`：18 条（含自身）加 1 条 `x-default`，全部是完整地址
- 分享信息：`og:title`、`og:description`、`og:url`、`og:image`（`https://roamkey.ai/og.png`）、`og:locale`、`og:type`、`twitter:card`
- 结构化数据（JSON-LD）：
  - 全部页面：`Organization`（发布者，名称按语言写法）、`WebSite`
  - 首页与下载页：`SoftwareApplication`（名称、`applicationCategory`、`operatingSystem`、`softwareVersion`、`offers.price` 为 0、`license`、`downloadUrl`、`url`）；**不含** `aggregateRating`、`review`
  - 除首页外：`BreadcrumbList`
  - 常见问题页：`FAQPage`
- 不可收录页面：`<meta name="robots" content="noindex">`，不写 `canonical` 与 `alternate`

## 4. 文字文件 `website/src/i18n/strings/<code>.json`

- 18 个文件的键完全相同；`en.json` 是原文。
- 顶层分组：`meta`（各页标题与描述）、`nav`、`footer`、`hint`、`home`、`download`、`facts`、`faq`、`privacy`、`notfound`、`a11y`，另有 `_keep`。
- `_keep`：字符串数组，列出本语言里允许与英文完全相同的键（品牌名、文件名、命令、缩写）。不在其中而与英文相同的值，检查判为“未翻译”。`en.json` 的 `_keep` 为空数组。
- 值里可以用 `{version}`、`{date}`、`{publisher}`、`{email}` 等占位符，由构建时替换；翻译时占位符与其中的 HTML 标签（只允许 `<a>`、`<strong>`、`<code>`、`<kbd>`）必须原样保留、数量一致。
- 产品里的固定用语必须与 `roamkey-i18n/locales/<app>/` 下的译文一致（例如 `main.ftl` 里的“设为主控端”“允许”“忽略”等按钮文字）。

## 5. 版本信息 `website/src/data/release.json`

```json
{
  "version": "0.19.0",
  "date": "2026-12-22",
  "releasesUrl": "https://github.com/xanto-ai/roamkey/releases",
  "assets": {
    "macos": { "url": "https://github.com/xanto-ai/roamkey/releases/download/v0.19.0/RoamKey-0.19.0-macos-arm64.dmg", "file": "RoamKey-0.19.0-macos-arm64.dmg" },
    "windows": { "url": "https://github.com/xanto-ai/roamkey/releases/download/v0.19.0/RoamKey-0.19.0-windows-x64-setup.exe", "file": "RoamKey-0.19.0-windows-x64-setup.exe" }
  }
}
```

`date` 以 GitHub 发布页上 v0.19.0 的实际发布日期为准（已核对为 2026-12-22）。实现另加了三个字段：`checksumsUrl`（校验值文件的地址）以及每个安装包的 `size` 与 `sha256`，用于在下载页直接显示校验值（GitHub 打不开时仍可核对）。Linux 没有安装包，页面给出从源码构建的命令（与 `README.md` 一致）。首页、下载页、产品事实页、结构化数据与 `llms.txt` 里的版本与地址都只从这里取。

## 6. 站点常量 `website/src/data/site.ts`

- 站点地址 `https://roamkey.ai`；公开仓库 `https://github.com/xanto-ai/roamkey`
- 发布者：中文（`zh-hans`、`zh-hant`）写“小联科技”，其余语言写 “Xiaolian Technology”，并在页脚与隐私说明页首次出现处附“（小联科技）”
- 联系邮箱 `open@suconnect.com`
- 许可证 GPL-3.0-or-later

## 7. 爬虫规则、站点地图、`llms.txt`

- `/robots.txt`：对所有爬虫允许全部公开路径，只禁止 `/b/`；另为下列名称各写一段明确允许的规则：`Googlebot`、`Bingbot`、`GPTBot`、`OAI-SearchBot`、`ChatGPT-User`、`ClaudeBot`、`Claude-SearchBot`、`Claude-User`、`PerplexityBot`、`Perplexity-User`、`Google-Extended`、`Applebot`、`Applebot-Extended`；末尾写站点地图地址。
- `/sitemap.xml`：列出 5 个可收录页面 × 18 种语言共 90 条；每条带 `lastmod`（取对应文字文件与页面组件在 git 里的最后修改日期，取不到时用构建日期）和 18 加 1 条 `xhtml:link` 语言对应关系。
- `/llms.txt`：英文纯文本，按 llmstxt.org 的格式：一级标题为产品名，引用块是一句话简介，随后分节列出主要页面的地址与一句话说明、当前版本、许可证、各语言首页地址。

## 8. 服务器上的布局与站点配置

- 静态文件在入口服务容器内的路径为 `/data/roamkey-site/current/`（主机上位于该容器数据卷内的 `roamkey-site/` 目录）。
- `roamkey-site/releases/<UTC 时间戳>/`：每次发布一份；其中 `RELEASE` 文件记提交号、时间与检查结果。
- `roamkey-site/current`：相对软链接，指向 `releases/<某一份>`。
- `roamkey-site/logs/access.log`：本站的 JSON 访问日志，按大小滚动、保留 90 天。
- `website/deploy/roamkey.caddy` 的行为：
  - `roamkey.ai`：公开签发的证书（联系邮箱用站点常量里的邮箱）；提供静态文件；压缩；HTML 不长期缓存，带内容指纹的静态资源长期缓存；安全响应头（HSTS、`X-Content-Type-Options`、`Referrer-Policy`、`X-Frame-Options`）；找不到文件时按地址前缀返回对应语言的“页面不存在”页并保持 404 状态；`/b/*` 返回 204。
  - `www.roamkey.ai`（http 与 https）与 `http://roamkey.ai`：永久跳转到 `https://roamkey.ai` 的同一路径。
  - 用服务器地址或其他主机名访问时不返回本站内容（由入口服务按域名匹配保证）。
  - 访问日志记录的字段：时间、请求方法、主机、地址（含查询串）、状态码、响应大小、耗时、访客网络地址、浏览器标识、来源地址、浏览器首选语言；不记录 cookie 与其他请求头。隐私说明页的表述与此一致。
  - 接入后对其他站点的一处可见影响：入口服务上只要有站点开了访问日志，主机名不属于任何站点的请求会被记到入口服务的默认日志里；接入前要先看主配置是否已经如此，并告知用户（见 `tasks.md` 的服务器接入任务）。

## 9. 发布与退回脚本

- `website/scripts/deploy.sh`：依次执行构建、`check.mjs`、同步到新的发布目录、写 `RELEASE`、切换 `current`、删除多于 5 份的旧发布。任何一步失败即停，`current` 不变。
- `website/scripts/rollback.sh`：把 `current` 切回上一份发布（按时间紧邻当前的前一份）；可指定某一份；`--list` 列出现有发布。先退回、又发布了新版之后再退回时，应先 `--list` 再指定名称。
- 两个脚本从环境变量读目标：`ROAMKEY_DEPLOY_HOST`（如 `root@<服务器>`）、`ROAMKEY_DEPLOY_PATH`（服务器上 `roamkey-site` 的主机路径）；设置 `ROAMKEY_DEPLOY_LOCAL=<本机目录>` 时改为发布到本机目录，用于演练。脚本与仓库文件里不写服务器地址与密码；登录用 SSH 密钥。
- 实现中补充的行为（2026-12-24）：发布与退回共用一把锁（目标目录下的 `.deploy-lock`），防止同时进行；先传到 `releases/.incoming-<时间戳>/` 再改名，保证以时间戳命名的目录一定是完整的；发布名取目标机器的 UTC 时间；目标目录必须事先存在；`RELEASE` 文件不对外提供（站点配置里隐藏）。另有仅供演练用的环境变量 `ROAMKEY_DIST_DIR`、`ROAMKEY_CHECK_CMD`、`ROAMKEY_BUILD_CMD`、`ROAMKEY_SYNC_MEDIA_CMD`、`ROAMKEY_DEPLOY_SSH_OPTS`。
