# Implementation Plan: 首页九宫格互动演示与全站动效

**Branch**: `009-nine-grid-live-demo`（仅作标识，在当前分支 `fix/macos-stale-modifiers-double-click` 上开发） | **Date**: 2026-12-24 | **Spec**: [spec.md](spec.md)

**Input**: `specs/009-nine-grid-live-demo/spec.md`；研究记录 `.specify/discovery/website-promo/discovery.md`；前序交付 `specs/008-website-launch`（已上线，线上发布名 `20261224T082114Z`）

## Summary

把首页首屏的静态演示图换成一面可以亲手操作的“设备墙”：默认 3 台，可切到 5 台（十字）与 9 台（九宫格）；访客的鼠标、手指或方向键驱动一个演示指针，按产品的规则越过共用边进入相邻电脑，敲的字和复制的内容跟着指针走。不执行脚本、减少动态效果或脚本加载失败时仍是原来的静态图加三步文字。同时给全站加上滚动出现、页面过渡、外观手动切换，特性段落的动图只在可见时播放。全部做法以不损害已上线站点的速度与可读性为前提。

## Technical Context

**Language/Version**: TypeScript 与 Astro 组件（Astro 7.5.3，Node 22.24 由 pnpm 在项目内取用，与 `specs/008-website-launch` 相同）

**Primary Dependencies**: 不新增依赖。不引入界面框架、动画库与网页字体

**Storage**: 无。浏览器 `localStorage` 新增一项 `roamkey.theme`（外观选择）

**Testing**: `node --test website/tests/demo-model.test.mjs`（演示规则的单元测试）；`website/scripts/check.mjs`（生成结果的结构检查，本次加演示区的检查）；无头 Chrome 脚本操作首页演示（鼠标、触摸、键盘、输入法、三种布局）；Lighthouse 手机档；axe

**Target Platform**: 各主流浏览器的当前版本；静态文件由已上线的服务器提供，服务器配置不改动

**Project Type**: 静态网站（`website/`）

**Performance Goals**: 首页手机档 LCP 不超过 2.5 秒且不比加入演示前慢 0.3 秒以上（SC-003）；CLS 不超过 0.1；指针跟随桌面不低于每秒 50 帧、处理器降速 4 倍时不低于每秒 30 帧（SC-004）

**Constraints**: `specs/008-website-launch` 的全部约定继续成立（FR-015）；演示脚本按需加载且 gzip 后不超过 15 KB；动画只改变位移与透明度；不锁定鼠标指针、不拦截浏览器快捷键（FR-006）；不读取访客剪贴板（T10）；不出现第三方界面素材（FR-013）

**Scale/Scope**: 首页 × 18 种语言；新增文字键 29 个、修改 1 个，18 种语言同步；新增 6 张壁纸

## Constitution Check

- 一、只做被要求的事：只做 spec 的演示、动效、页面过渡与外观切换；首页短片与视频页属于 `specs/011-promo-video`，不在本次范围。通过。
- 二至六（系统行为、数据通路、条件编译、异步、Rust 写法）：不改 Rust 代码，不适用。
- 七、文档与代码同步：`website/README.md` 补充演示的结构、测试与壁纸来源。通过。
- 质量门：`pnpm --dir website build`、`node website/scripts/check.mjs`、`node --test website/tests/demo-model.test.mjs`。Rust 的质量门不受影响，不运行。

## 设计要点

详见 [research.md](research.md) 与 [contracts/demo-contract.md](contracts/demo-contract.md)。

- 规则与页面分开：`model.ts` 是不接触页面的纯函数（布局、相邻、换算、路线、便签与剪贴板），有单元测试；`stage.ts` 只做输入与绘制；`autoplay.ts` 是自动示范的时间线。
- 页面生成时写出静态替代与舞台两套结构，叠放在同一块 16:9 的区域；脚本可用时才显示舞台。最大内容元素保持为现有的首屏静态图。
- 演示脚本由演示组件自带的加载脚本按需导入，只有首页加载。
- 全站动效（滚动出现、页面过渡）只用样式；外观切换在增强脚本里加几行，并在 `<head>` 里加一小段内联脚本。

## Project Structure

### Documentation (this feature)

```text
specs/009-nine-grid-live-demo/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/demo-contract.md
├── checklists/requirements.md
├── tasks.md
└── acceptance.md          # 验收时生成
```

### Source Code (repository root)

新增的作者文件（16 个）：

```text
website/
├── src/
│   ├── data/demo.ts                    # 9 台电脑的标识、位置、顺序、名字、壁纸、样式
│   ├── demo/
│   │   ├── model.ts                    # 演示规则（纯函数）
│   │   ├── stage.ts                    # 输入（鼠标、触摸、键盘、输入法）与绘制、状态行、暂停
│   │   └── autoplay.ts                 # 自动示范的时间线
│   ├── components/
│   │   ├── DemoWall.astro              # 静态替代 + 舞台结构 + 控制区 + 加载脚本
│   │   └── ThemeToggle.astro           # 页头的外观切换按钮
│   └── styles/
│       ├── demo.css                    # 演示区样式（只进首页）
│       └── motion.css                  # 滚动出现、页面过渡、按钮与卡片的反馈
└── tests/
    ├── demo-model.test.mjs             # 规则的单元测试
    └── demo-autoplay.test.mjs          # 自动示范步骤表的单元测试（实施中新增）
docs/tour/wallpapers/
├── forest.svg                          # d  Build Box
├── harbor.svg                          # u  Lab PC
├── dunes.svg                           # dr Render Mac
├── night.svg                           # ur Mix Desk
├── meadow.svg                          # dl Test Bench
└── dawn.svg                            # ul Front Desk
```

修改的作者文件（31 个）：

```text
website/
├── package.json                        # 加 test 脚本
├── README.md                           # 演示的结构、测试、壁纸来源
├── scripts/
│   ├── sync-media.mjs                  # 把 9 张壁纸复制到 public/media/wallpapers/
│   └── check.mjs                       # 演示区的结构检查；{name} 占位符
├── src/
│   ├── i18n/index.ts                   # 运行时占位符 {name} 原样保留
│   ├── i18n/strings/en.json            # 新增 29 个键，修改 privacy.storage.text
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
│   ├── components/PageHome.astro       # 首屏改用 DemoWall
│   ├── components/Header.astro         # 放入 ThemeToggle
│   ├── components/Head.astro           # 首次绘制前套用外观选择的内联脚本
│   ├── layouts/Base.astro              # 引入 motion.css；`<head>` 里加一个插槽
│   ├── pages/[...slug].astro           # 只在首页把演示区样式放进 `<head>`（实施中新增）
│   ├── scripts/enhance.ts              # 外观切换；动图只在可见时播放
│   └── styles/global.css               # 外观可由 data-theme 覆盖
docs/handoff/下面我们进入了推广环节，我已经申请了 roamkey.ai域名.md   # 交接说明（不提交）
```

不改动：`website/deploy/roamkey.caddy`（服务器配置不变）、`website/scripts/deploy.sh`、`website/scripts/rollback.sh`、`website/scripts/stats.mjs`、Rust 代码、`docs/GUIDE.md`、根目录 `README.md`。

未单列的生成文件：`website/dist/`（构建产物，不入库）、`website/public/media/`（由 `sync-media.mjs` 复制，不入库）。

**Structure Decision**: 沿用 `website/` 单项目结构；演示的三个脚本文件放在新目录 `website/src/demo/`，与全站的增强脚本分开，便于按需加载。

## 实施编排

- 实施中的调整（2026-12-24）：自动示范改为从 3 台长到 9 台（`research.md` R12）；滚动出现时文字不淡入（R13）；演示区样式只进首页的 `<head>`（R14），因此多改了 `website/src/pages/[...slug].astro`，并新增 `website/tests/demo-autoplay.test.mjs`。
- 只读复核后的补做（2026-12-24）：补上“低性能设备上自动降低复杂度”（约定第 11 节），改了 `website/src/scripts/enhance.ts`、`website/src/components/DemoWall.astro`、`website/src/demo/autoplay.ts`、`website/src/demo/stage.ts`、`website/tests/demo-autoplay.test.mjs`、`website/README.md`，都是清单里已有的文件。
- 文字键与约定由主会话先写好（英文原文是其他工作的输入）。
- 工作包 A（演示本体）：`data/demo.ts`、`demo/model.ts`、`tests/demo-model.test.mjs`、`package.json`、6 张壁纸、`sync-media.mjs`、`i18n/index.ts`、`DemoWall.astro`、`demo.css`、`demo/stage.ts`、`demo/autoplay.ts`、`PageHome.astro`、`check.mjs`、`website/README.md`。
- 工作包 B（全站动效与外观）：`motion.css`、`Base.astro`、`enhance.ts`、`global.css`、`ThemeToggle.astro`、`Header.astro`、`Head.astro`。
- 两个工作包的文件互不重叠，但都要整站构建来自测，同一目录里不能同时有一方的半成品。顺序：A 先做不被页面引用的部分（规则、测试、数据、壁纸），与 B 并行；B 完成并通过构建后，A 再做接入页面的部分。
- 工作包 C（17 种语言的翻译）：英文原文在 A、B 完成并由主会话核对后定稿，再分给三个翻译子代理，各改自己名下的语言文件。
- 主会话保留：全部文档、英文文字键、验收脚本与实测、发布上线、交接说明、任务勾选。子代理不登录服务器。

## Complexity Tracking

无需说明的偏离。
