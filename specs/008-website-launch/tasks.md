# Tasks: 官网上线（roamkey.ai）

**Input**: `specs/008-website-launch/` 下的 `spec.md`、`plan.md`、`research.md`、`data-model.md`、`contracts/site-contract.md`、`quickstart.md`

## 状态记录

- 生成日期：2026-12-24。
- 自检（生成时）：任务共 101 条，编号 T001–T101 连续；其中实现与收尾 63 条、验证 38 条。
- `plan.md` 列出的作者文件共 59 个（`website/` 下），每个恰好对应一条实现任务；另有 1 条服务器接入任务、1 条根目录说明文件任务、1 条交接说明任务、1 条复核任务。
- spec 的验收场景共 37 条，每条恰好对应一条验证任务；另有 1 条 SC-010 的验证任务。
- 没有通配符与多文件行（T098 涉及同一处改动的两个语言版本说明文件，已逐一写出路径）。
- 未单列的生成文件：`website/pnpm-lock.yaml`（安装依赖时生成）、`website/dist/`（构建产物，不入库）、`website/public/media/`（由 T016 复制，不入库）。
- 依赖外部条件的任务：服务器接入与 US4 的全部验证、US1 场景 8、US5 与 US6 的线上部分，须等用户完成域名解析并答复 Q09；US6 场景 4 须用户本人登录谷歌。

- 进度（2026-12-24，官网已上线）：任务共 105 条（原 101 条，加上线上验收后拆出的 T102–T105），已勾选 100 条。59 个作者文件全部落盘；用户同意后完成服务器接入（T079）与正式域名下的验收（T038、T051、T080、T081、T084、T085、T088、T090、T093）；说明文件已加官网链接（T098）；交接说明已更新（T100，文件开头由平台维护的部分含服务器地址，故留在本地未提交）。证据见 `acceptance.md` 的“场景结果”与“线上验收”。
- 未勾选及原因（2026-12-24）：
  - T096：需要用户本人登录谷歌账号，在站长工具里添加并验证 `roamkey.ai`、提交站点地图。
  - T082（汇总）与 T103：证书续期本身要到 2027-02-21 之后才能观察。
  - T083（汇总）与 T105：重启恢复没有实测，是否实测由用户决定。
- T101 已勾选：只读证据复核进行了两轮，第二轮由同一复核者读过修正后的记录与拟交付说明全文，结论为可以交付，见 `acceptance.md` 文末。
- 已勾选但带限定的验证任务（详见 `acceptance.md`）：T032、T034、T035（模拟的浏览器标识与窗口宽度，非真机）；T051（线上只实测了两项指标，每页一次）；T073（17 种语言抽了 5 种）；T075（逐字比对在 13 条原文修正之前，修正后只抽查）；T099（颜色对比度有 176 次工具未能判定，且只在本机测）。
- 实施中的偏差（2026-12-24）：新增 `website/public/first/`（首屏静态图，两个文件，由 `sync-media.mjs --first` 生成，不在原计划的 59 个作者文件之内）；访问日志改为每天滚动；13 条英文原文按公开版 0.19.0 修正；线上验收时补了 `website/public/favicon.ico`。

格式：`[P]` 表示与同阶段其他任务不共用文件、可以并行；`[USn]` 表示所属用户故事。

## Phase 1: 准备

- [x] T001 新建 `website/package.json`：Astro 依赖与 `build`、`preview`、`check` 脚本
- [x] T002 新建 `website/astro.config.mjs`：静态输出、站点地址、地址以 `/` 结尾
- [x] T003 [P] 新建 `website/tsconfig.json`
- [x] T004 [P] 新建 `website/.gitignore`：忽略 `node_modules`、`dist`、`public/media`

## Phase 2: 公共基础（所有故事的前提）

- [x] T005 [P] 新建 `website/src/data/site.ts`：站点常量（contracts 第 6 节）
- [x] T006 [P] 新建 `website/src/data/release.json`：当前公开版本（contracts 第 5 节；日期以 GitHub 发布页为准）
- [x] T007 [P] 新建 `website/src/data/support.ts`：各系统支持表，与 `README.md` 一致
- [x] T008 [P] 新建 `website/src/i18n/locales.ts`：18 种语言表（contracts 第 1 节）
- [x] T009 新建 `website/src/i18n/index.ts`：取文案、占位符替换、拼地址、列出各语言版本（依赖 T008）
- [x] T010 新建 `website/src/i18n/strings/en.json`：全部页面的英文原文（contracts 第 4 节；内容依据 `README.md`、`docs/GUIDE.md`）
- [x] T011 [P] 新建 `website/src/styles/global.css`：配色取自图标（#17466B、#FFB020、#0B2A43），浅色深色跟随系统，只用逻辑方向属性
- [x] T012 新建 `website/src/components/Head.astro`：页面信息与结构化数据（contracts 第 3 节）
- [x] T013 新建 `website/src/components/Header.astro`：导航
- [x] T014 新建 `website/src/components/Footer.astro`：发布者、邮箱、仓库、许可证、隐私说明、译文反馈入口（FR-021、FR-024）
- [x] T015 新建 `website/src/layouts/Base.astro`：页面骨架（依赖 T012–T014）
- [x] T016 [P] 新建 `website/scripts/sync-media.mjs`：把 `docs/assets/tour` 的图与 `assets/icons/png/roamkey-512.png` 复制到 `website/public/media`
- [x] T017 [P] 新建 `website/public/favicon.svg`：由 `roamkey-gtk/resources/com.roamkey.RoamKey.svg` 复制
- [x] T018 [P] 新建 `website/public/og.png`：1200×630 的品牌预览图（图标、产品名、站点地址）

## Phase 3: User Story 1 - 三十秒内看懂并下载 (P1)

**目标**：首页与下载页可用，按系统给出安装包。**独立验收**：用三种系统与手机打开首页完成“看懂—下载”。

- [x] T019 [P] [US1] 新建 `website/src/components/DownloadButton.astro`：三种系统入口都在 HTML 里
- [x] T020 [P] [US1] 新建 `website/src/components/FeatureRow.astro`：图文特性行
- [x] T021 [P] [US1] 新建 `website/src/components/SupportTable.astro`：系统支持表
- [x] T022 [P] [US1] 新建 `website/src/components/FaqList.astro`：问答列表
- [x] T023 [US1] 新建 `website/src/components/PageHome.astro`：首页各区块（US1 场景 1、6）
- [x] T024 [US1] 新建 `website/src/components/PageDownload.astro`：下载页（FR-004）
- [x] T025 [US1] 新建 `website/src/components/PageFaq.astro`：常见问题页（FR-023 的 8 类问题）
- [x] T026 [US1] 新建 `website/src/components/PagePrivacy.astro`：隐私说明页（FR-018）
- [x] T027 [US1] 新建 `website/src/components/PageNotFound.astro`：页面不存在
- [x] T028 [US1] 新建 `website/src/pages/[...slug].astro`：生成 18 种语言 × 5 个页面与各语言的“页面不存在”页
- [x] T029 [US1] 新建 `website/src/pages/404.astro`：根目录的“页面不存在”页
- [x] T030 [US1] 新建 `website/src/scripts/enhance.ts`：系统识别、语言提示、下载点击记录、首屏动图替换
- [x] T031 [US1] 验证 US1 场景 1：桌面首屏不滚动可见产品名、主张、演示画面、下载按钮与说明（截图），记入 `specs/008-website-launch/acceptance.md`
- [x] T032 [US1] 验证 US1 场景 2：macOS 与 Windows 下主按钮指向对应安装包并写明版本与系统要求，记入 `specs/008-website-launch/acceptance.md`
- [x] T033 [US1] 验证 US1 场景 3：下载地址可达，文件名与版本和页面一致，记入 `specs/008-website-launch/acceptance.md`
- [x] T034 [US1] 验证 US1 场景 4：Linux 下显示从源码构建的命令，记入 `specs/008-website-launch/acceptance.md`
- [x] T035 [US1] 验证 US1 场景 5：手机版面无横向滚动，下载区说明是桌面软件，记入 `specs/008-website-launch/acceptance.md`
- [x] T036 [US1] 验证 US1 场景 6：首页各区块齐全且顺序正确，记入 `specs/008-website-launch/acceptance.md`
- [x] T037 [US1] 验证 US1 场景 7：支持表、版本、限制与 `README.md`、`docs/GUIDE.md` 逐项一致，记入 `specs/008-website-launch/acceptance.md`
- [x] T038 [US1] 验证 US1 场景 8：不存在的地址返回带导航的页面与 404 状态（线上），记入 `specs/008-website-launch/acceptance.md`

## Phase 4: User Story 2 - 搜索引擎和 AI 助手读得懂、引得对 (P1)

**目标**：全部正文不靠脚本可读，页面信息、站点地图、结构化数据齐全。**独立验收**：不执行脚本抓取并用校验器检查。

- [x] T039 [US2] 新建 `website/src/components/PageFacts.astro`：产品事实页（US2 场景 7）
- [x] T040 [P] [US2] 新建 `website/src/pages/sitemap.xml.ts`（contracts 第 7 节）
- [x] T041 [P] [US2] 新建 `website/src/pages/robots.txt.ts`（contracts 第 7 节）
- [x] T042 [P] [US2] 新建 `website/src/pages/llms.txt.ts`（contracts 第 7 节）
- [x] T043 [US2] 新建 `website/scripts/check.mjs`：页面齐全、键齐全、未翻译、占位符与标签一致、标题描述唯一、规范地址、语言标注、站点地图覆盖、站内链接、结构化数据可解析且不含评分
- [x] T044 [US2] 验证 US2 场景 1：不执行脚本抓取，正文、链接、图片说明、下载入口都在，记入 `specs/008-website-launch/acceptance.md`
- [x] T045 [US2] 验证 US2 场景 2：每个可收录页面的标题、描述、规范地址、分享信息齐全且不重复，记入 `specs/008-website-launch/acceptance.md`
- [x] T046 [US2] 验证 US2 场景 3：站点地图列出 90 条并带修改日期与语言对应，爬虫规则指向它，记入 `specs/008-website-launch/acceptance.md`
- [x] T047 [US2] 验证 US2 场景 4：爬虫规则允许 contracts 列出的全部爬虫，记入 `specs/008-website-launch/acceptance.md`
- [x] T048 [US2] 验证 US2 场景 5：首页与下载页的结构化数据通过 schema.org 校验器，无评分，记入 `specs/008-website-launch/acceptance.md`
- [x] T049 [US2] 验证 US2 场景 6：`/llms.txt` 内容正确，记入 `specs/008-website-launch/acceptance.md`
- [x] T050 [US2] 验证 US2 场景 7：产品事实页一页内要点齐全并带最后更新日期，记入 `specs/008-website-launch/acceptance.md`
- [x] T051 [US2] 验证 US2 场景 8：手机档三项核心指标为“良好”（Lighthouse，三个页面），记入 `specs/008-website-launch/acceptance.md`

## Phase 5: User Story 3 - 用自己的语言阅读 (P1)

**目标**：18 种语言完整可用、可切换、互相标注。**独立验收**：逐一访问 18 种语言的每个页面并切换。

- [x] T052 [P] [US3] 新建 `website/src/components/LangSwitcher.astro`：切换后停在同一页面
- [x] T053 [P] [US3] 新建 `website/src/components/LangHint.astro`：可关闭的本语言版本提示
- [x] T054 [P] [US3] 新建 `website/src/i18n/strings/zh-hans.json`：简体中文译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T055 [P] [US3] 新建 `website/src/i18n/strings/zh-hant.json`：繁体中文译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T056 [P] [US3] 新建 `website/src/i18n/strings/ja.json`：日语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T057 [P] [US3] 新建 `website/src/i18n/strings/ko.json`：韩语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T058 [P] [US3] 新建 `website/src/i18n/strings/de.json`：德语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T059 [P] [US3] 新建 `website/src/i18n/strings/fr.json`：法语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T060 [P] [US3] 新建 `website/src/i18n/strings/es.json`：西班牙语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T061 [P] [US3] 新建 `website/src/i18n/strings/pt-br.json`：葡萄牙语（巴西）译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T062 [P] [US3] 新建 `website/src/i18n/strings/it.json`：意大利语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T063 [P] [US3] 新建 `website/src/i18n/strings/nl.json`：荷兰语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T064 [P] [US3] 新建 `website/src/i18n/strings/pl.json`：波兰语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T065 [P] [US3] 新建 `website/src/i18n/strings/ru.json`：俄语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T066 [P] [US3] 新建 `website/src/i18n/strings/tr.json`：土耳其语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T067 [P] [US3] 新建 `website/src/i18n/strings/ar.json`：阿拉伯语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T068 [P] [US3] 新建 `website/src/i18n/strings/hi.json`：印地语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T069 [P] [US3] 新建 `website/src/i18n/strings/id.json`：印度尼西亚语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T070 [P] [US3] 新建 `website/src/i18n/strings/vi.json`：越南语译文，产品用语对照 `roamkey-i18n/locales`（依赖 T010）
- [x] T071 [US3] 验证 US3 场景 1：英文在根路径，其余 17 种各有前缀，108 个页面齐全，记入 `specs/008-website-launch/acceptance.md`
- [x] T072 [US3] 验证 US3 场景 2：语言切换停在同一页面，记入 `specs/008-website-launch/acceptance.md`
- [x] T073 [US3] 验证 US3 场景 3：非英语浏览器看到本语言的可关闭提示，不强制跳转，记入 `specs/008-website-launch/acceptance.md`
- [x] T074 [US3] 验证 US3 场景 4：每页列出 18 个语言版本加默认版本，记入 `specs/008-website-launch/acceptance.md`
- [x] T075 [US3] 验证 US3 场景 5：非英语页面无遗漏的英文界面文字，产品用语与产品译文一致，记入 `specs/008-website-launch/acceptance.md`
- [x] T076 [US3] 验证 US3 场景 6：阿拉伯语整页从右到左，代码与文件名从左到右（截图），记入 `specs/008-website-launch/acceptance.md`
- [x] T077 [US3] 验证 US3 场景 7：非英语页脚有译文反馈入口并注明以英文为准，记入 `specs/008-website-launch/acceptance.md`

## Phase 6: User Story 4 - 正式域名安全可达，原有服务不受影响 (P1)

**目标**：`https://roamkey.ai` 可达，其他服务不变。**前提**：用户完成域名解析（D03）并同意 Q09。

- [x] T078 [US4] 新建 `website/deploy/roamkey.caddy`：站点配置片段（contracts 第 8 节）
- [x] T079 [US4] 在服务器上接入：记录已有服务的清单与状态；备份共用配置；放入站点配置并引入；先校验再平滑重载；首次发布（**须先得到 Q09 的同意，且域名已解析**；操作逐项记入交接说明）
- [x] T080 [US4] 验证 US4 场景 1：证书受信任、域名匹配、未过期，记入 `specs/008-website-launch/acceptance.md`
- [x] T081 [US4] 验证 US4 场景 2：三种非规范地址永久跳转到 `https://roamkey.ai` 的对应页面，记入 `specs/008-website-launch/acceptance.md`
- [ ] T082 [US4] 验证 US4 场景 3：证书自动续期已配置（查看入口服务的证书管理记录；到期续期本身无法在验收期内观察，如实注明），记入 `specs/008-website-launch/acceptance.md`
  - 状态（2026-12-24）：汇总项，拆为 T102、T103；T103 完成后勾选。证据见 `acceptance.md` 的“线上验收”。
  - [x] T102 [US4] 核对证书自动续期的配置：两个域名在入口服务的自动管理名单里，证书已存入数据目录，日志里已取得续期窗口（来源：T082）
  - [ ] T103 [US4] 续期窗口（2027-02-21 至 02-23）过后，用公开请求复查两张证书的新到期日，记入 `specs/008-website-launch/acceptance.md`（来源：T082）
- [ ] T083 [US4] 验证 US4 场景 4：服务器重启后自动恢复（**不重启共用服务器**，改为核对容器的自动重启设置并如实注明未实测），记入 `specs/008-website-launch/acceptance.md`
  - 状态（2026-12-24）：汇总项，拆为 T104、T105；T105 完成后勾选。
  - [x] T104 [US4] 核对入口容器的自动重启策略与 Docker 服务的开机自启（来源：T083）
  - [ ] T105 [US4] 服务器重启后官网自动恢复的实测（**不主动重启共用服务器**；是否实测由用户决定，建议在下次计划内重启后观察），记入 `specs/008-website-launch/acceptance.md`（来源：T083）
- [x] T084 [US4] 验证 US4 场景 5：上线前后服务器已有服务的清单、状态、端口逐项一致，记入 `specs/008-website-launch/acceptance.md`
- [x] T085 [US4] 验证 US4 场景 6：响应带压缩、缓存与安全响应头，记入 `specs/008-website-launch/acceptance.md`

## Phase 7: User Story 5 - 一次发布更新全站，出错能退回 (P2)

- [x] T086 [US5] 新建 `website/scripts/deploy.sh`（contracts 第 9 节）
- [x] T087 [US5] 新建 `website/scripts/rollback.sh`（contracts 第 9 节）
- [x] T088 [US5] 验证 US5 场景 1：改一处文字后发布，10 分钟内可见且过程中站点不中断（本机演练与线上各一次），记入 `specs/008-website-launch/acceptance.md`
- [x] T089 [US5] 验证 US5 场景 2：有错误的内容发布被中止，`current` 不变，记入 `specs/008-website-launch/acceptance.md`
- [x] T090 [US5] 验证 US5 场景 3：退回到上一份发布不超过 5 分钟（本机演练与线上各一次），记入 `specs/008-website-launch/acceptance.md`
- [x] T091 [US5] 验证 US5 场景 4：改版本信息后全站版本号与下载地址同步，无旧链接残留，记入 `specs/008-website-launch/acceptance.md`

## Phase 8: User Story 6 - 看得到来了多少人、从哪来 (P2)

- [x] T092 [US6] 新建 `website/scripts/stats.mjs`：从 JSON 访问日志汇总访问量、来源、热门页面、系统与语言、下载点击、各 AI 爬虫、来自 AI 助手的访问
- [x] T093 [US6] 验证 US6 场景 1：统计含访问量、来源、热门页面、系统与语言分布、下载点击（样例日志与线上日志各一次），记入 `specs/008-website-launch/acceptance.md`
- [x] T094 [US6] 验证 US6 场景 2：统计分别列出各 AI 爬虫的抓取与来自 AI 助手的访问，记入 `specs/008-website-launch/acceptance.md`
- [x] T095 [US6] 验证 US6 场景 3：站点不写跟踪 cookie、不加载第三方脚本，记入 `specs/008-website-launch/acceptance.md`
- [ ] T096 [US6] 验证 US6 场景 4：谷歌站长工具已验证并读取站点地图（**需要用户本人登录谷歌账号**），记入 `specs/008-website-launch/acceptance.md`

## Phase 9: 收尾

- [x] T097 新建 `website/README.md`：构建、检查、发布、退回、统计的用法；需要的环境变量名（不含值）
- [x] T098 修改根目录 `README.md` 与 `docs/readme/README.zh-CN.md`：加入官网链接（官网可访问后再做）
- [x] T099 验证 SC-010：axe 无障碍检查全部页面零严重问题，记入 `specs/008-website-launch/acceptance.md`
- [x] T100 更新交接说明 `docs/handoff/下面我们进入了推广环节，我已经申请了 roamkey.ai域名.md`
- [x] T101 只读证据复核：由未参与实施的子代理核对 `acceptance.md`、检查输出与拟交付说明
