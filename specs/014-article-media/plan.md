# Implementation Plan: 文章穿插图片与网页动画（第一期）

**Spec**: [spec.md](spec.md) | **约定**: [contracts/media-contract.md](contracts/media-contract.md)

## 做法

- 窗口截图：取公开标签 v0.19.0 的源码到临时目录，用其中的 `ui_snapshot` 离屏渲染真实窗口。当前工作目录的界面已含未公开的改动，不能用来截图。脚本 `docs/tour/shots.mjs` 负责替换示例电脑名、编译、渲染、裁切、压缩。
- 新动画：沿用 `docs/tour`（场景是时间的函数，Chrome 逐帧截图，编码后逐帧比对）。
- 页面：Markdown 处理增加图注、静态图切换、按语言换图；发布检查增加 `K13-pictures`。
- 文章：只插入图片段落，不改已核对过的正文，因此不影响事实核对的结论；说明文字译成 17 种语言，由脚本按块位置插入。
- 没有持久数据；`website/content/media.json` 是内容文件，字段见约定第 2 节。

## 技术决定

| 决定 | 理由 | 放弃 |
|---|---|---|
| 动画用动态 WebP | 现有流程与四种浏览器都支持；不需要脚本 | 网页脚本动画（每页多一份脚本，订阅源里看不到）；视频（第二期） |
| 新动画不写字 | 18 种语言共用一份 | 逐语言出图（体积 18 倍） |
| 截图按语言出 | 工具本来就支持 18 种语言，读者看到自己的界面 | 只出英文 |
| 截图放 `website/media/windows` | 只给官网用，不混进 README 的素材 | `docs/assets/tour` |

## 作者文件

- `docs/tour/shots.mjs`、`docs/tour/build.mjs`、`docs/tour/README.md`、`docs/tour/desk.js`
- `docs/tour/scenes/`：`grid-nine.js`、`mac-windows.js`、`three-systems.js`、`switch-box.js`、`any-mouse.js`、`one-desk.js`、`local-only.js`、`clipboard-direction.js`、`drag-file.js`、`check-connection.js`、`terminal-commands.js`、`config-file.js`
- `website/media/windows/*.webp`、`docs/assets/tour/*`
- `website/src/markdown/plugins.mjs`、`website/src/data/content.ts`、`website/src/styles/article.css`、`website/src/i18n/strings/*`、`website/scripts/sync-media.mjs`、`website/scripts/content-check.mjs`、`website/scripts/check.mjs`、`website/tests/content-check.test.mjs`
- `website/content/media.json`、`website/content/README.md`、34 篇文章的 18 种语言文件
