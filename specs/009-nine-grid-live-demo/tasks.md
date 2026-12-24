# Tasks: 首页九宫格互动演示与全站动效

**Input**: `specs/009-nine-grid-live-demo/` 下的 `spec.md`、`plan.md`、`research.md`、`data-model.md`、`contracts/demo-contract.md`、`quickstart.md`

**约定**：下文“约定”指 `specs/009-nine-grid-live-demo/contracts/demo-contract.md`；“验收记录”指 `specs/009-nine-grid-live-demo/acceptance.md`。

## 状态记录

- 生成日期：2026-12-24。
- 自检（生成时）：任务共 84 条，编号 T001–T084 连续；其中实现与收尾 45 条、验证 39 条。
- `plan.md` 列出的作者文件共 45 个（新增 15 个、修改 30 个），每个恰好对应一条实现任务；另有 1 条线上发布任务、1 条只读复核任务。
- spec 的验收场景共 21 条（US1 8 条、US2 4 条、US3 4 条、US4 5 条），每条恰好对应一条验证任务；另有边界情况 5 条、成功标准 4 条（SC-001、SC-002、SC-004、SC-006；SC-003 由 US3 场景 3 承担，SC-005 由 US3 场景 1、2 与“脚本加载失败”一条承担）、FR-016 1 条、约定上限 1 条、对 `specs/008-website-launch` 已交付路径的回归 4 条、线上验证 1 条。
- 没有通配符与多文件行。
- 未单列的生成文件：`website/dist/`（构建产物，不入库）、`website/public/media/`（由 `website/scripts/sync-media.mjs` 复制，不入库）。
- 进度（2026-12-24，本机验收后）：任务共 86 条（原 84 条，加实施中新增的 T085、T086）。实现类 46 条已全部落盘并勾选，依据是：`pnpm --dir website build` 生成 108 页、`node website/scripts/check.mjs` 通过、`pnpm --dir website test` 52 项通过、对 `website/src/demo/` 与 `website/src/scripts/enhance.ts` 的严格类型检查通过。验证类任务待验收记录写入后按证据勾选。
- 实施中的偏差（2026-12-24）：自动示范改为从 3 台长到 5 台再到 9 台（`research.md` R12，托管推导 T21）；滚动出现时文字不淡入（R13）；演示区样式只进首页的 `<head>`（R14）；外观切换按钮在 864 像素以下放在菜单里（约定第 5 节）。

格式：`[P]` 表示与同阶段其他任务不共用文件、可以并行；`[USn]` 表示所属用户故事。

## Phase 1: 基础（规则、数据、素材、文字）

- [x] T001 修改 `website/src/i18n/strings/en.json`：新增约定第 8 节的 29 个键，修改 `privacy.storage.text`
- [x] T002 [P] 新建 `website/src/data/demo.ts`：9 台电脑的标识、位置、顺序、名字、壁纸、样式（约定第 1 节，`data-model.md`）
- [x] T003 新建 `website/src/demo/model.ts`：布局、相邻、位置换算、路线、便签与演示剪贴板的纯函数（约定第 1–3 节）
- [x] T004 新建 `website/tests/demo-model.test.mjs`：规则的单元测试，含三种布局下全部相邻方向可达、非相邻方向被挡
- [x] T005 修改 `website/package.json`：加 `test` 脚本
- [x] T006 [P] 新建 `docs/tour/wallpapers/forest.svg`：Build Box 的壁纸，自绘矢量图，不超过 3 KB
- [x] T007 [P] 新建 `docs/tour/wallpapers/harbor.svg`：Lab PC 的壁纸，自绘矢量图，不超过 3 KB
- [x] T008 [P] 新建 `docs/tour/wallpapers/dunes.svg`：Render Mac 的壁纸，自绘矢量图，不超过 3 KB
- [x] T009 [P] 新建 `docs/tour/wallpapers/night.svg`：Mix Desk 的壁纸，自绘矢量图，不超过 3 KB
- [x] T010 [P] 新建 `docs/tour/wallpapers/meadow.svg`：Test Bench 的壁纸，自绘矢量图，不超过 3 KB
- [x] T011 [P] 新建 `docs/tour/wallpapers/dawn.svg`：Front Desk 的壁纸，自绘矢量图，不超过 3 KB
- [x] T012 修改 `website/scripts/sync-media.mjs`：把 `docs/tour/wallpapers/` 的 9 张壁纸复制到 `website/public/media/wallpapers/`
- [x] T013 修改 `website/src/i18n/index.ts`：运行时占位符 `{name}` 构建时原样保留（约定第 8 节）

## Phase 2: User Story 1 - 在首页亲手把鼠标“推”到旁边的电脑上 (P1)

**目标**：首屏的设备墙可以用鼠标操作，三种布局、打字、复制粘贴、让出都成立。**独立验收**：用桌面浏览器打开首页，在演示区移动鼠标。

- [x] T014 [US1] 新建 `website/src/components/DemoWall.astro`：静态替代、舞台结构、控制区、状态行、跳过入口与按需加载脚本（约定第 5、6 节）
- [x] T015 [US1] 新建 `website/src/styles/demo.css`：演示区样式，含毛玻璃、高亮、布局切换的过渡（约定第 1、9 节）
- [x] T016 [US1] 新建 `website/src/demo/stage.ts`：鼠标、触摸、键盘、输入法的输入，绘制，状态行，不可见时暂停（约定第 2–4 节）
- [x] T017 [US1] 修改 `website/src/components/PageHome.astro`：首屏改用 `DemoWall`
- [ ] T018 [US1] 验证 US1 场景 1：默认显示三台并排的电脑，主控端有标记，各有壁纸与名字，不用点击就能开始，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T019 [US1] 验证 US1 场景 2：向右越过中间电脑的右边缘后指针进入右边电脑，高度按比例对应，当前电脑高亮，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T020 [US1] 验证 US1 场景 3：在最右边电脑继续向右，演示指针停在边缘；鼠标移出舞台后回到普通网页，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T021 [US1] 验证 US1 场景 4：选 9 台后平滑变成九宫格，其余电脑按右、左、下、上、四个斜角的顺序出现，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T022 [US1] 验证 US1 场景 5：九宫格里从主控端向上再向右，依次进入正上方与右上角，并能原路返回，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T023 [US1] 验证 US1 场景 6：敲的字只出现在指针所在电脑的便签里，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T024 [US1] 验证 US1 场景 7：一台上复制、另一台上粘贴，文字相同并出现“剪贴板跟着走”的说明，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T025 [US1] 验证 US1 场景 8：移出演示区或按 Esc 后，页面可正常滚动、点击与输入，记入 `specs/009-nine-grid-live-demo/acceptance.md`

## Phase 3: User Story 2 - 没有鼠标也能体验 (P1)

**目标**：触屏、纯键盘与读屏软件都能体验；无人操作时自动示范。**独立验收**：用触摸模拟与纯键盘分别操作演示区。

- [x] T026 [US2] 新建 `website/src/demo/autoplay.ts`：自动示范的时间线，6 秒无操作开始，一有操作立即让位（约定第 4 节）
- [ ] T027 [US2] 验证 US2 场景 1：手指在演示区拖动时指针跟随并能越过边缘；演示区外上下滑动仍滚动页面，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T028 [US2] 验证 US2 场景 2：Tab 聚焦演示区后方向键移到相邻电脑；Esc 或再按 Tab 离开，焦点不被困住，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T029 [US2] 验证 US2 场景 3：6 秒无操作且演示区可见时自动示范；一有操作立即让位，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T030 [US2] 验证 US2 场景 4：读屏软件读到演示的说明文字与跳过入口，后面的正文不受影响，记入 `specs/009-nine-grid-live-demo/acceptance.md`

## Phase 4: User Story 3 - 动效不拖慢页面，也不强加给不想要的人 (P1)

**目标**：减少动态效果、不执行脚本、弱网三种条件下首页都体面可用。**独立验收**：三种条件下分别打开首页。

- [x] T031 [US3] 修改 `website/scripts/check.mjs`：每个语言的首页都有演示区的静态替代、三步文字、舞台结构与 9 台电脑；`{name}` 占位符只出现在约定的键里
- [ ] T032 [US3] 验证 US3 场景 1：减少动态效果时演示区是静态图与三步文字，没有自动播放与位移动画，其他页面的滚动动效也不播放，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T033 [US3] 验证 US3 场景 2：不执行脚本时演示区是静态图与文字，首屏主张、下载按钮与全部正文可见可用，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T034 [US3] 验证 US3 场景 3：手机档条件下首页三项核心指标仍为“良好”，LCP 不比加入演示前慢 0.3 秒以上（SC-003；前后各测 3 次取中位数），记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T035 [US3] 验证 US3 场景 4：演示区不可见或页面在后台时演示暂停，不安排逐帧回调，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T036 [US3] 验证 SC-005 的第三种条件：演示脚本加载失败时首页全部正文与下载入口可见可用，演示区停在静态替代，记入 `specs/009-nine-grid-live-demo/acceptance.md`

## Phase 5: User Story 4 - 往下读时，每个特性自己动起来 (P2)

**目标**：滚动出现、动图只在可见时播放、页面过渡、外观手动切换。**独立验收**：从首页顶部滚到底，并在几个页面之间来回切换。

- [x] T037 [P] [US4] 新建 `website/src/styles/motion.css`：滚动出现、跨页面视图过渡、按钮与卡片的反馈（约定第 7 节）
- [x] T038 [US4] 修改 `website/src/layouts/Base.astro`：引入 `motion.css`
- [x] T039 [US4] 修改 `website/src/scripts/enhance.ts`：外观切换；特性段落的动图进入可见范围播放、离开后换回静态图
- [x] T040 [US4] 修改 `website/src/styles/global.css`：浅色与深色可由 `<html data-theme>` 覆盖系统设置
- [x] T041 [P] [US4] 新建 `website/src/components/ThemeToggle.astro`：页头的外观切换按钮（不执行脚本时不显示）
- [x] T042 [US4] 修改 `website/src/components/Header.astro`：放入 `ThemeToggle`
- [x] T043 [US4] 修改 `website/src/components/Head.astro`：首次绘制前套用已存外观选择的内联脚本
- [ ] T044 [US4] 验证 US4 场景 1：“排列电脑”段落进入屏幕时旁边的画面播放拖动方块的演示，离开屏幕后停止，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T045 [US4] 验证 US4 场景 2：悬停电脑方块时壁纸平滑变成毛玻璃、名字清晰，移开后恢复，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T046 [US4] 验证 US4 场景 3：首页、下载页、产品事实页之间切换有平滑过渡；前进、后退与地址栏行为正常，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T047 [US4] 验证 US4 场景 4：页面跟随系统外观，演示与动效在两种外观下清晰可辨，可手动切换并记住，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T048 [US4] 验证 US4 场景 5：各特性段落演示的内容与文字一致，不出现系统支持表之外的能力，记入 `specs/009-nine-grid-live-demo/acceptance.md`

## Phase 6: 18 种语言

- [x] T049 [P] 修改 `website/src/i18n/strings/zh-hans.json`：简体中文译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T050 [P] 修改 `website/src/i18n/strings/zh-hant.json`：繁体中文译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T051 [P] 修改 `website/src/i18n/strings/ja.json`：日语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T052 [P] 修改 `website/src/i18n/strings/ko.json`：韩语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T053 [P] 修改 `website/src/i18n/strings/de.json`：德语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T054 [P] 修改 `website/src/i18n/strings/fr.json`：法语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T055 [P] 修改 `website/src/i18n/strings/es.json`：西班牙语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T056 [P] 修改 `website/src/i18n/strings/pt-br.json`：巴西葡萄牙语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T057 [P] 修改 `website/src/i18n/strings/it.json`：意大利语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T058 [P] 修改 `website/src/i18n/strings/nl.json`：荷兰语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T059 [P] 修改 `website/src/i18n/strings/pl.json`：波兰语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T060 [P] 修改 `website/src/i18n/strings/ru.json`：俄语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T061 [P] 修改 `website/src/i18n/strings/tr.json`：土耳其语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T062 [P] 修改 `website/src/i18n/strings/ar.json`：阿拉伯语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T063 [P] 修改 `website/src/i18n/strings/hi.json`：印地语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T064 [P] 修改 `website/src/i18n/strings/id.json`：印度尼西亚语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [x] T065 [P] 修改 `website/src/i18n/strings/vi.json`：越南语译文，新增 29 个键并同步 `privacy.storage.text`，产品用语对照 `roamkey-i18n/locales`
- [ ] T066 验证 FR-016：18 种语言的首页演示区文字齐全且随页面语言切换；阿拉伯语页面说明文字从右到左、舞台左右方位不翻转，记入 `specs/009-nine-grid-live-demo/acceptance.md`

## Phase 7: 边界情况、成功标准与上限

- [ ] T067 验证边界情况：宽度小于 360 像素时默认 3 台，选 9 台时给出提示且无横向溢出，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T068 验证边界情况：按住鼠标拖出演示区再松开，演示不停在“按下”状态，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T069 验证边界情况：演示区聚焦时浏览器快捷键（带 Ctrl、Meta、Alt 的组合键，Tab，F5）不被拦截，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T070 验证边界情况：用输入法打字只显示最终上屏的文字，不重复、不乱码，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T071 验证边界情况：多个动图同时在页面上时只播放可见的，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T072 验证SC-001：不读说明，脚本化路径从打开首页到第一次越过边缘不超过 15 秒且不需要任何点击，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T073 验证SC-002：浏览器里 3 台、5 台、9 台三种布局的全部相邻方向可达（9 台 24 个方向），没有邻居的方向被挡住，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T074 验证SC-004：指针跟随的帧率，桌面不低于每秒 50 帧、处理器降速 4 倍时不低于每秒 30 帧，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T075 验证SC-006：axe 检查 18 种语言的首页零严重问题，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T076 验证约定第 9 节的体积上限：演示脚本、全站脚本增量、首页 HTML 增量、壁纸大小，记入 `specs/009-nine-grid-live-demo/acceptance.md`

## Phase 8: 回归、文档与上线

- [ ] T077 回归 `specs/008-website-launch` 的 T043：构建 108 页、`check.mjs` 通过，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T078 回归 `specs/008-website-launch` 的 T044–T047、T049：不执行脚本可读、页面信息、站点地图、爬虫规则、`llms.txt`（静态回读脚本），记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T079 回归 `specs/008-website-launch` 的 T031、T035、T074、T076、T095、T099：首屏元素、四种宽度无横向溢出、语言菜单、阿拉伯语方向、无 cookie、全部页面 axe 零严重问题，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T080 回归 `specs/008-website-launch` 的 T051：下载页与产品事实页手机档指标不变差，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [x] T081 修改 `website/README.md`：演示的结构、单元测试、壁纸来源与改动方法
- [x] T085 修改 `website/src/pages/[...slug].astro`：只在首页把演示区样式放进 `<head>`（来源：T015；`research.md` R14）
- [x] T086 新建 `website/tests/demo-autoplay.test.mjs`：自动示范步骤表的单元测试（来源：T026；`research.md` R12）
- [ ] T082 发布到 `https://roamkey.ai` 并做线上验证：状态码、演示在线上可操作（三种布局各一次穿越）、线上手机档测速，记入 `specs/009-nine-grid-live-demo/acceptance.md`
- [ ] T083 修改 `docs/handoff/下面我们进入了推广环节，我已经申请了 roamkey.ai域名.md`：补充本部分的改动、验证与退回办法（该文件不提交）
- [ ] T084 只读证据复核：由未参与实施的子代理核对 `specs/009-nine-grid-live-demo/acceptance.md`、检查输出与拟交付说明
