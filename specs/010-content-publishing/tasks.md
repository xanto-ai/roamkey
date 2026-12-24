# Tasks: 内容栏目与持续发文

**Input**: `specs/010-content-publishing/` 下的 `spec.md`、`plan.md`、`research.md`、`data-model.md`、`contracts/content-contract.md`

**约定**：下文“约定”指 `specs/010-content-publishing/contracts/content-contract.md`。

## 状态记录

- 生成日期：2026-12-24。
- 自检（生成时）：任务共 143 条，编号 T001–T143 连续；其中实现 92 条、验证 46 条、其他（启用定时任务、事实核对、翻译步骤、线上发布、只读复核）5 条。
- `plan.md` 列出的作者文件共 92 个（新增 56 个、修改 36 个），每个恰好对应一条实现任务。
- spec 的验收场景共 25 条（US1 6 条、US2 5 条、US3 6 条、US4 5 条、US5 3 条），每条恰好对应一条验证任务（US2 场景 3 与 SC-003 是同一件事，合为一条）；另有边界情况 8 条、成功标准 7 条（SC-001、SC-002、SC-004–SC-008）、FR-019 1 条、约定上限 1 条、对前两部分已交付路径的回归 4 条。
- 没有通配符与多文件行。
- 未单列的生成文件：17 种语言的译文 `website/content/<栏目>/<地址名>/<语言>.md`（首批 561 个，由翻译步骤从英文原文生成并入库，见 `research.md` R1）；`website/public/og/`（预览图，不入库）；`website/public/media/`；`website/dist/`。
- 进度（2026-12-24，基础部分完成后）：实施中新增 8 个作者文件（Phase 10 的 T144–T151），任务共 151 条、实现 100 条。基础部分的实现任务已勾选，依据是主会话重跑的结果：没有文章时构建 198 页、`node website/scripts/check.mjs` 输出 `check: OK. 18 languages, 350 text keys each, 198 pages, 18724 links and pictures, 0 articles`、`pnpm --dir website test` 107 项通过；实施者另用 9 篇样例（363 页）自测了各类页面、12 条检查规则与发布演练。17 种语言文件里目前只有基础部分的界面文字；`website/src/i18n/strings/en.json` 与 `website/src/data/site.ts` 还差 3 个新的常见问题，未勾。
- 进度（2026-12-24，自动流程第一篇上线后）：151 条里完成 148 条。未完成 3 条：T130、T132 要等时间与站长工具；T138 产品事实页本机慢约 150 毫秒。
- 受时间限制、交付时不可能完成的两条：SC-006（要等 4 周）、SC-008（要等 8 周且需要谷歌站长工具）。

格式：`[P]` 表示与同阶段其他任务不共用文件、可以并行；`[USn]` 表示所属用户故事。

## Phase 1: 基础（内容集合、路由、页面、页面信息）

**目的**：让一篇 Markdown 文章能生成 18 种语言的页面，并带齐页面信息。完成后用一篇样例文章构建通过。

- [x] T001 修改 `website/package.json`：新增内容检查、发布、复核的脚本命令；加入解析 YAML 信息区的开发依赖并锁定版本
- [x] T002 新建 `website/src/content.config.ts`：五个栏目的内容集合与信息区字段定义（约定第 1、2 节），支持 `ROAMKEY_CONTENT_DIR`
- [x] T003 新建 `website/src/data/content.ts`：栏目常量、文章地址、排序、上下篇、相关文章、语言版本与修改日期（约定第 4、5 节）
- [x] T004 新建 `website/src/markdown/plugins.mjs`：站内链接加语言前缀、以英文标题生成统一锚点、站外链接属性、表格外框（约定第 3、4 节）
- [x] T005 修改 `website/astro.config.mjs`：接入 `website/src/markdown/plugins.mjs`
- [x] T006 修改 `website/src/i18n/index.ts`：内容页的地址、规范地址、语言版本标注与修改日期
- [x] T007 修改 `website/src/i18n/strings/en.json`：栏目名与简介、文章页与列表页的界面文字、“资源”菜单、“最新文章”、订阅源、3 个新的常见问题
- [x] T008 新建 `website/src/styles/article.css`：文章与列表的样式，只进内容页的 `<head>`
- [x] T009 新建 `website/src/components/ArticleList.astro`：列表条目（约定第 4 节的 `[data-item]`）
- [x] T010 新建 `website/src/components/PageSection.astro`：栏目列表页（约定第 4 节）
- [x] T011 新建 `website/src/components/PageArticle.astro`：文章页的标题、署名与日期、目录、正文、来源、上下篇、相关文章、下载入口、译文反馈（约定第 4 节）
- [x] T012 修改 `website/src/layouts/Base.astro`：把内容页的页面信息传给页头，并放入文章样式
- [x] T013 修改 `website/src/components/Head.astro`：文章的分享信息、发布与修改时间、结构化数据、订阅源链接（约定第 5 节）
- [x] T014 修改 `website/src/pages/[...slug].astro`：生成列表页、文章页与跳转页（约定第 4 节；`research.md` R3、R12）
- [x] T015 修改 `website/src/pages/sitemap.xml.ts`：加入列表页与文章页（约定第 6 节）
- [x] T016 修改 `website/src/pages/llms.txt.ts`：按栏目列出英文版文章（约定第 6 节）
- [x] T017 修改 `website/src/components/Header.astro`：“资源”展开菜单，五个栏目（`research.md` R16）
- [x] T018 修改 `website/src/components/Footer.astro`：五个栏目与订阅地址的链接
- [x] T019 [P] 修改 `website/src/i18n/strings/zh-hans.json`：翻译 `en.json` 新增的界面文字
- [x] T020 [P] 修改 `website/src/i18n/strings/zh-hant.json`：翻译 `en.json` 新增的界面文字
- [x] T021 [P] 修改 `website/src/i18n/strings/ja.json`：翻译 `en.json` 新增的界面文字
- [x] T022 [P] 修改 `website/src/i18n/strings/ko.json`：翻译 `en.json` 新增的界面文字
- [x] T023 [P] 修改 `website/src/i18n/strings/de.json`：翻译 `en.json` 新增的界面文字
- [x] T024 [P] 修改 `website/src/i18n/strings/fr.json`：翻译 `en.json` 新增的界面文字
- [x] T025 [P] 修改 `website/src/i18n/strings/es.json`：翻译 `en.json` 新增的界面文字
- [x] T026 [P] 修改 `website/src/i18n/strings/pt-br.json`：翻译 `en.json` 新增的界面文字
- [x] T027 [P] 修改 `website/src/i18n/strings/it.json`：翻译 `en.json` 新增的界面文字
- [x] T028 [P] 修改 `website/src/i18n/strings/nl.json`：翻译 `en.json` 新增的界面文字
- [x] T029 [P] 修改 `website/src/i18n/strings/pl.json`：翻译 `en.json` 新增的界面文字
- [x] T030 [P] 修改 `website/src/i18n/strings/ru.json`：翻译 `en.json` 新增的界面文字
- [x] T031 [P] 修改 `website/src/i18n/strings/tr.json`：翻译 `en.json` 新增的界面文字
- [x] T032 [P] 修改 `website/src/i18n/strings/ar.json`：翻译 `en.json` 新增的界面文字
- [x] T033 [P] 修改 `website/src/i18n/strings/hi.json`：翻译 `en.json` 新增的界面文字
- [x] T034 [P] 修改 `website/src/i18n/strings/id.json`：翻译 `en.json` 新增的界面文字
- [x] T035 [P] 修改 `website/src/i18n/strings/vi.json`：翻译 `en.json` 新增的界面文字

## Phase 2: User Story 1 - 带着问题来的人，搜到一页讲清楚的内容 (P1)

**目标**：使用文档、教程、博客三个栏目的首批内容与扩充后的常见问题。**独立验收**：逐页打开，核对每页开头是否回答了标题的问题。

- [x] T036 [P] [US1] 新建 `website/content/docs/getting-started/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 Getting Started、Roles
- [x] T037 [P] [US1] 新建 `website/content/docs/adding-a-computer/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 Allowing a new computer、Discover、Adding a computer by IP address
- [x] T038 [P] [US1] 新建 `website/content/docs/who-may-control/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 Who may control a computer
- [x] T039 [P] [US1] 新建 `website/content/docs/arranging-computers/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 Arranging computers
- [x] T040 [P] [US1] 新建 `website/content/docs/changing-the-host/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 Changing the host
- [x] T041 [P] [US1] 新建 `website/content/docs/clipboard-sync/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 Clipboard Sync 及其小节（不含复制文件）
- [x] T042 [P] [US1] 新建 `website/content/docs/copying-files/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 Copying files、Windows、Windows limitations、Limitations
- [x] T043 [P] [US1] 新建 `website/content/docs/settings-and-language/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 Settings、Language
- [x] T044 [P] [US1] 新建 `website/content/docs/encryption/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 Encryption、Security of automatic joining
- [x] T045 [P] [US1] 新建 `website/content/docs/os-support/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 OS Support、Caveats、Android & IOS、Detailed OS Support
- [x] T046 [P] [US1] 新建 `website/content/docs/installation/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 Installation、Launch at Login、两节 Upgrading
- [x] T047 [P] [US1] 新建 `website/content/docs/configuration/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 Configuration、Sharing defaults、Command as Control、Require a modifier、Multi-homed peers
- [x] T048 [P] [US1] 新建 `website/content/docs/command-line/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 Usage、Logs、Systemd Service
- [x] T049 [P] [US1] 新建 `website/content/docs/building-from-source/en.md`：依据 0.19.0 手册（`git show e6d6eee:docs/GUIDE.md`）的 三种编译安装方式、Conditional compilation、Dependencies & Compiling from Source
- [x] T050 [P] [US1] 新建 `website/content/guides/what-is-a-software-kvm/en.md`：软件 KVM 是什么，和硬件切换器的区别
- [x] T051 [P] [US1] 新建 `website/content/guides/computers-cannot-connect/en.md`：电脑找不到对方、连不上怎么办
- [x] T052 [P] [US1] 新建 `website/content/guides/share-keyboard-and-mouse-between-mac-and-windows/en.md`：一套键鼠控制 Mac 与 Windows
- [x] T053 [P] [US1] 新建 `website/content/guides/copy-and-paste-between-computers/en.md`：在电脑之间复制粘贴
- [x] T054 [P] [US1] 新建 `website/content/guides/roamkey-on-linux/en.md`：Linux 的 Wayland 与 X11 下能做什么、不能做什么
- [x] T055 [P] [US1] 新建 `website/content/guides/three-or-more-computers/en.md`：三台及以上怎样排列
- [x] T056 [P] [US1] 新建 `website/content/blog/introducing-roamkey/en.md`：漫键是什么、从哪里来
- [x] T057 [P] [US1] 新建 `website/content/blog/encryption-by-default/en.md`：为什么加密默认开启且不加价
- [x] T058 [P] [US1] 新建 `website/content/blog/eighteen-languages/en.md`：界面与官网的 18 种语言
- [x] T059 [US1] 修改 `website/src/data/site.ts`：常见问题增加 3 问（与同类软件的区别、最多几台、能否复制文件），每问指向站内的详细页面
- [x] T060 [US1] 修改 `website/src/components/FaqList.astro`：回答后链接到站内详细页面
- [x] T061 [US1] 验证US1 场景 1：导航能进入五个栏目，各有列表页，按主题或时间排列，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US1 场景 1。
- [x] T062 [US1] 验证US1 场景 2：使用文档每个主题一页，内容与 0.19.0 手册对应章节一致，有页内目录与上一篇、下一篇，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US1 场景 2。
- [x] T063 [US1] 验证US1 场景 3：教程与文档的首段直接回答标题的问题；页面有署名、发布日期与最后更新日期，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US1 场景 3。
- [x] T064 [US1] 验证US1 场景 4：涉及产品限制处如实写出，与系统支持表一致，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US1 场景 4。
- [x] T065 [US1] 验证US1 场景 5：内容页符合 `specs/008-website-launch` 对页面的全部要求，并带文章类结构化数据与语言版本标注，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US1 场景 5。
- [x] T066 [US1] 验证US1 场景 6：常见问题不少于 15 问，回答两三句话内给出结论并链接到详细页面，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US1 场景 6。

## Phase 3: User Story 2 - 对比页诚实、可核对 (P1)

**目标**：9 页对比，每条关于对方的事实带来源与核对日期。**独立验收**：逐页检查来源与核对日期。

- [x] T067 [US2] 新建 `website/content/products.json`：其他产品的名称清单（约定第 9 节）
- [x] T068 [P] [US2] 新建 `website/content/compare/synergy/en.md`：逐项对比表、各自适合谁、“什么情况下选对方更合适”，每条对方事实带来源脚注
- [x] T069 [P] [US2] 新建 `website/content/compare/deskflow/en.md`：逐项对比表、各自适合谁、“什么情况下选对方更合适”，每条对方事实带来源脚注
- [x] T070 [P] [US2] 新建 `website/content/compare/input-leap-and-barrier/en.md`：逐项对比表、各自适合谁、“什么情况下选对方更合适”，每条对方事实带来源脚注
- [x] T071 [P] [US2] 新建 `website/content/compare/lan-mouse/en.md`：逐项对比表、各自适合谁、“什么情况下选对方更合适”，每条对方事实带来源脚注
- [x] T072 [P] [US2] 新建 `website/content/compare/mouse-without-borders/en.md`：逐项对比表、各自适合谁、“什么情况下选对方更合适”，每条对方事实带来源脚注
- [x] T073 [P] [US2] 新建 `website/content/compare/logitech-flow/en.md`：逐项对比表、各自适合谁、“什么情况下选对方更合适”，每条对方事实带来源脚注
- [x] T074 [P] [US2] 新建 `website/content/compare/apple-universal-control/en.md`：逐项对比表、各自适合谁、“什么情况下选对方更合适”，每条对方事实带来源脚注
- [x] T075 [P] [US2] 新建 `website/content/compare/sharemouse/en.md`：逐项对比表、各自适合谁、“什么情况下选对方更合适”，每条对方事实带来源脚注
- [x] T076 [US2] 新建 `website/content/compare/software-kvm-overview/en.md`：同类软件总览
- [x] T077 [US2] 新建 `website/scripts/review.mjs`：到期复核的对比页、待写选题数、最近的发布记录、自动发文状态（约定第 8 节）
- [x] T078 [US2] 验证US2 场景 1：首批有 8 个对象各一页与一页总览，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US2 场景 1；之后又加 1 篇，共 10 篇（第十一节）。
- [x] T079 [US2] 验证US2 场景 2：每页有逐项对比表（价格与许可证、支持的系统、是否需要账号、剪贴板与文件、加密、配置方式、维护状况）与“何时选对方更合适”，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US2 场景 2。
- [x] T080 [US2] 验证US2 场景 3、SC-003：关于其他产品的每条事实都带来源链接与核对日期，核实不了的写“未核实”，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第一节、第十一节。
- [x] T081 [US2] 验证US2 场景 4：没有贬低性形容、未实测的性能数字与暗示隶属关系的表述，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US2 场景 4。
- [x] T082 [US2] 验证US2 场景 5：核对日期满 90 天的对比页进入复核清单（用改早日期的副本演练）；`outdated` 时页面标注可能过时，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US2 场景 5，副本演练；90 天从核对日期起算。

## Phase 4: User Story 3 - 发一篇文章只需要提交一个文件 (P1)

**目标**：发布检查、发布脚本、即时通知与发布记录。**独立验收**：新增一篇合格的测试文章并发布，再新增故意不合格的文章。

- [x] T083 [US3] 新建 `website/content/facts.json`：版本清单、受管的数字、否定清单（约定第 9 节；`research.md` R6）
- [x] T084 [US3] 新建 `website/scripts/content-check.mjs`：规则 K01–K12 与提示 W01、W02（约定第 7 节）
- [x] T085 [US3] 新建 `website/tests/content-check.test.mjs`：每条规则的合格与不合格样例（样例在测试里临时生成）
- [x] T086 [US3] 修改 `website/scripts/check.mjs`：先调用内容检查；检查内容页的标记、列表、站点地图、订阅源、跳转页、结构化数据
- [x] T087 [US3] 新建 `website/content/redirects.json`：旧地址到新地址的清单（起初为空）
- [x] T088 [US3] 新建 `website/content/published.json`：已发布状态（起初为空，由发布脚本维护）
- [x] T089 [US3] 新建 `website/content/publish-log.jsonl`：发布记录（由发布脚本追加）
- [x] T090 [US3] 新建 `website/public/indexnow-key.txt`：IndexNow 的公开密钥文件
- [x] T091 [US3] 新建 `website/scripts/notify.mjs`：向 IndexNow 提交地址、记录结果、失败的记入待补发（约定第 8 节；`research.md` R11）
- [x] T092 [US3] 新建 `website/scripts/publish.mjs`：检查、更新 `updated`、调用 `website/scripts/deploy.sh`、通知、写已发布状态与发布记录（约定第 8 节）
- [x] T093 [US3] 修改 `website/src/components/PageHome.astro`：“最新文章”（约定第 4 节的 `[data-latest]`）
- [x] T094 [US3] 验证US3 场景 1：新增一篇合格的英文文章并发布后，18 种语言版本出现在栏目列表、首页“最新文章”、站点地图与订阅源，没有手工改其他文件，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US3 场景 1，副本演练；线上新增一篇时 18 种语言进入列表与站点地图，因与首批同一天发布没有出现在首页“最新文章”（限定 11）。
- [x] T095 [US3] 验证US3 场景 2：缺必填信息或语言版本不齐时发布中止并指出缺哪一项，线上不变，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US3 场景 2。
- [x] T096 [US3] 验证US3 场景 3：含失效站内链接、无来源的对比性表述或无说明文字的图片时发布中止并指出位置，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US3 场景 3。
- [x] T097 [US3] 验证US3 场景 4：与已有文章标题相同或正文大段相同时发布中止并指出与哪一篇重复，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US3 场景 4。
- [x] T098 [US3] 验证US3 场景 5：发布成功后向 IndexNow 提交了文章地址，结果写入发布记录，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第二节、第十一节，线上真实提交。
- [x] T099 [US3] 验证US3 场景 6：修改已发布的文章再发布，最后更新日期与站点地图的修改日期更新，发布日期不变，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US3 场景 6。

## Phase 5: User Story 4 - 网站持续有新内容 (P2)

**目标**：选题清单、更新日志、自动发文。**独立验收**：查看选题清单与发布记录。

- [x] T100 [US4] 新建 `website/content/topics.json`：不少于 30 个待写选题，各有要回答的问题、栏目与依据；首批已写的标为已发布
- [x] T101 [US4] 新建 `website/content/schedule.json`：自动发文的开关与节奏（每周 2 篇，周二、周五；起初停用，启用见后）
- [x] T102 [US4] 新建 `website/content/README.md`：写作格式、发布步骤、自动发文的固定流程、暂停与调频（约定第 10 节）
- [x] T103 [US4] 新建 `website/content/changelog/0-19-0/en.md`：0.19.0 的更新日志页，与 `roamkey/CHANGELOG.md` 的 0.19.0 一节对应并链接到下载页
- [x] T104 [US4] 向用户说明自动发文在哪里运行、每次做什么、怎样暂停，然后在平台上建立每周二、周五的定时任务并把 `website/content/schedule.json` 置为启用；记下定时任务的名称与取消办法
  状态（2026-12-24）：已向用户说明；定时任务“官网自动发文”已建立（每周二、周五 15:07 UTC，下次 2026-12-25），`enabled` 为 `true`。取消办法：平台的定时任务列表里取消，或把 `enabled` 改为 `false`。平台“主动服务”总开关关着，打开之前到点不会执行。
- [x] T105 [US4] 验证US4 场景 1：选题清单不少于 30 个待写选题，各有问题、栏目与依据，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US4 场景 1；首批上线时 36 条，发出一篇后剩 35 条，又补 3 条，现为 38 条。
- [x] T106 [US4] 验证US4 场景 2：按自动发文的流程实际走一遍（取题、写作、核对、翻译、发布），上线并留下发布记录；另演练一篇未通过检查的不上线并记录原因，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第十一节；由主会话手动触发，不是定时任务到点触发。
- [x] T107 [US4] 验证US4 场景 3：文中的版本号、系统支持或限制与官网不一致时发布中止，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US4 场景 3，补规则后通过。
- [x] T108 [US4] 验证US4 场景 4：0.19.0 的更新日志页有 18 种语言，内容与 `roamkey/CHANGELOG.md` 对应并链接到下载页，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US4 场景 4。
- [x] T109 [US4] 验证US4 场景 5：把 `website/content/schedule.json` 置为停用后触发一次，不发文；恢复后照常；已发布内容不受影响，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第十一节，在真实仓库上做。

## Phase 6: User Story 5 - 读者可以订阅和分享 (P2)

**目标**：订阅源与每篇自己的分享预览。**独立验收**：解析订阅源，用无头浏览器读取分享信息。

- [x] T110 [US5] 新建 `website/src/pages/[...lang]/feed.xml.ts`：每种语言一份 Atom 订阅源（约定第 6 节）
- [x] T111 [US5] 新建 `website/scripts/og.mjs`：每篇每种语言一张 1200×630 的预览图，只画变化的（`research.md` R9）
- [x] T112 [US5] 修改 `website/scripts/sync-media.mjs`：调用 `website/scripts/og.mjs`
- [x] T113 [US5] 验证US5 场景 1：18 种语言各有独立的订阅地址，条目带标题、摘要、日期与链接，能被订阅源解析器解析，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US5 场景 1。
- [x] T114 [US5] 验证US5 场景 2：文章的分享信息是它自己的标题、摘要与预览图（逐语言抽查图片存在、尺寸与文字），记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US5 场景 2。
- [x] T115 [US5] 验证US5 场景 3：文章结尾有相关文章的链接与下载入口，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第三节 US5 场景 3。

## Phase 7: 内容定稿、核对与翻译

- [x] T116 独立事实核对（FR-014）：由没有参与写作的代理逐篇对照来源核对 33 篇英文原文，核对结果写入发布记录；核不实的改正或删去
  状态（2026-12-24）：33 条核对记录在 `website/content/publish-log.jsonl` 第一行。
- [x] T117 执行翻译步骤：为 33 篇英文原文生成其余 17 种语言的版本（生成文件，`plan.md` 未单列），`node website/scripts/content-check.mjs` 无错误
  状态（2026-12-24）：561 个译文文件，检查 0 错误。

## Phase 8: 边界情况、成功标准与回归

- [x] T118 验证边界情况：声明了 `languages` 的文章只生成所声明语言的页面，只进入这些语言的列表与订阅源（副本演练），记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第四节。
- [x] T119 验证边界情况：某种语言的译文缺段、链接或数字与原文不符时整篇不上线，指出是哪种语言的哪一处，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第四节。
- [x] T120 验证边界情况：文章改了地址名后旧地址跳转到新地址，不留失效链接；没有登记跳转时检查中止，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第四节；旧地址是立即跳转的页面，不是 301（限定 6）。
- [x] T121 验证边界情况：对方产品改名、停更或改变收费后，对比页在复核时更新并注明变化日期（核对手册里有这一步，并用一页演练），记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第十一节，副本演练。
- [x] T122 验证边界情况：自动发文连续两次未通过检查时停用并通知维护者，检查标准不降低（副本演练），记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第四节。
- [x] T123 验证边界情况：选题清单用完时自动发文暂停并通知维护者（副本演练），记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第四节，补程序后通过。
- [x] T124 验证边界情况：IndexNow 接口不可用时记录失败，下次发布时补发，不影响上线（指向不可用地址演练），记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第二节、第四节。
- [x] T125 验证边界情况：文档的 `product` 与当前版本不一致时发布检查给出提示，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第四节。
- [x] T126 验证SC-001：按 FR-003 的清单逐项清点首批内容，每篇都有 18 种语言，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第五节。
- [x] T127 验证SC-002：全部教程与文档页的首段在 60 个英文词（120 个汉字）以内回答标题的问题，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第五节。
- [x] T128 验证SC-004：新增一篇合格文章，从执行发布到出现在线上列表、站点地图与订阅源不超过 10 分钟，且只新增了内容文件，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第五节、第十一节（线上新增一篇 54.9 秒）。
- [x] T129 验证SC-005：发布检查拦住全部 7 类不合格情况，每类一篇故意不合格的样例，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第五节。
- [ ] T130 验证SC-006：自动发文开始后的连续 4 周每周上线不少于 2 篇或有记录说明原因（2027-01-22 之后才能核实），记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：未核实：定时任务刚建立，满 4 周后才能核实。
- [x] T131 验证SC-007：全部内容页不执行脚本时正文可读；每种页面类型的结构化数据在 schema.org 校验器中错误数为 0，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第五节。
- [ ] T132 验证SC-008：上线 8 周后被收录的页面数不少于可收录页面数的 80%（需要谷歌站长工具，见 `specs/008-website-launch` 的 T096；没有账号时保持未核实），记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：未核实：需要谷歌站长工具，且要到上线 8 周后。
- [x] T133 验证FR-019：仓库里的文章、选题清单与发布记录不含内部设备信息、内部对话内容与公司内部名称（扫描），记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第五节。
- [x] T134 验证约定第 11 节的上限：文章页手机档 LCP 与 CLS、文章页不新增脚本、原有页面的 HTML 增量、预览图大小，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第六节、第十一节；常见问题页增量超出 1.5 KB，已写入约定第 12 节。
- [x] T135 验证回归 `specs/008-website-launch` 的 T043–T047、T049：构建与检查通过，原有 108 页不执行脚本可读、页面信息、站点地图、爬虫规则、`llms.txt`，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第七节。
- [x] T136 验证回归 `specs/008-website-launch` 的 T031、T035、T074、T076、T095、T099：首屏元素、四种宽度无横向溢出（含新页面）、语言菜单、阿拉伯语方向、无 cookie、axe 零严重问题，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第七节、第十一节。
- [x] T137 验证回归 `specs/009-nine-grid-live-demo` 的 T018–T025、T073、T075：首页设备墙演示仍可操作，三种布局全部方向可达，18 种语言首页 axe 零严重问题，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第十一节；演示回归分两次跑完。
- [ ] T138 验证回归 `specs/008-website-launch` 的 T051 与 `specs/009-nine-grid-live-demo` 的 T034：首页、下载页、产品事实页手机档指标不变差，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：部分通过：首页、下载页没有变慢；产品事实页本机同条件慢约 150 毫秒，仍远低于上限（`acceptance.md` 第十一节）。

## Phase 9: 收尾

- [x] T139 修改 `website/README.md`：内容栏目的结构、写作与发布、预览图的条件、自动发文
- [x] T140 发布到 `https://roamkey.ai` 并做线上验证：各栏目与文章的状态码、订阅源、站点地图、预览图、跳转页、IndexNow 的应答、线上手机档测速，记入 `specs/010-content-publishing/acceptance.md`
  状态（2026-12-24）：`acceptance.md` 第二、三、十一节。
- [x] T141 修改 `.specify/discovery/website-promo/discovery.md`：清单里本部分的状态与新增的托管推导
  状态（2026-12-24）：已更新。
- [x] T142 修改 `docs/handoff/下面我们进入了推广环节，我已经申请了 roamkey.ai域名.md`：补充本部分的改动、配置项、定时任务、验证与退回办法（该文件不提交）
  状态（2026-12-24）：已更新；该文件按约定不提交。
- [X] T143 只读证据复核：由未参与实施的子代理核对 `specs/010-content-publishing/acceptance.md`、检查输出与拟交付说明
  状态（2026-12-24）：两轮，结论“可以交付”，见 `acceptance.md` 第十二节。

## Phase 10: 实施中新增的作者文件（2026-12-24）

- [x] T144 新建 `website/src/data/content-dir.mjs`：构建与各脚本共用的内容目录定位与语言清单
- [x] T145 新建 `website/src/components/PageRedirect.astro`：跳转页（独立文档）
- [x] T146 修改 `website/src/i18n/locales.ts`：内容页的地址类型
- [x] T147 修改 `website/src/components/LangSwitcher.astro`：语言菜单认内容页的地址
- [x] T148 修改 `website/src/components/LangHint.astro`：语言提示认内容页的地址
- [x] T149 修改 `website/src/styles/global.css`：“资源”菜单与页脚栏目的样式
- [x] T150 修改 `website/.gitignore`：忽略 `website/public/og/`
- [x] T151 修改 `website/pnpm-lock.yaml`：加入 YAML 解析依赖后的锁定文件
