# 文章画面约定（第一期）

本文取代 `specs/010-content-publishing/contracts/content-contract.md` 中“图片只用 `/media/` 下已有的演示图”一条；其余规则不变。

## 1 素材与文件

| 类别 | `kind` | 源文件 | 文章里写的地址 | 语言 |
|---|---|---|---|---|
| 窗口截图 | `window` | `website/media/windows/<name>.<语言>.webp`，`<name>` 以 `window-` 开头，18 种语言代码各一个（`en`、`zh-hans`、`pt-br`…） | `/media/<name>.en.webp` | `all` |
| 窗口录制动画 | `window` | `docs/assets/tour/<name>.<en 或 zh>.webp` 与同名 `.jpg` | `/media/<name>.en.webp` | `en-zh` |
| 不分语言的动画 | `window` 或 `drawing` | `docs/assets/tour/<name>.webp` 与同名 `.jpg` | `/media/<name>.webp` | `none` |

`hero`、`clipboard`、`files` 是 `drawing`、`en-zh`；`setup`、`arrange`、`handover` 是 `window`、`en-zh`；`languages` 是 `window`、`none`。

译文写与英文相同的地址；页面按自己的语言换成对应文件：`all` 换成本语言，`en-zh` 只有简体中文页换成 `zh`。

## 2 登记表 `website/content/media.json`

```json
{ "pictures": [
  { "name": "window-allow", "address": "/media/window-allow.en.webp", "kind": "window",
    "animated": false, "languages": "all", "scale": 2,
    "shows": "The host window with one connected computer and two new ones waiting, each with Ignore and Allow",
    "topics": ["adding a computer", "security"],
    "product": "0.19.0", "made": "2026-12-24",
    "source": "docs/tour/shots.mjs, screen host-approval-two", "license": "own work" }
] }
```

- `scale`：文件像素与显示像素之比；截图为 2，动画为 1。页面上的宽高是文件宽高除以 `scale`。
- `shows`、`topics` 用英文写，给写文章的人或代理挑选用。
- 内容目录由 `ROAMKEY_CONTENT_DIR` 指定且其中没有 `media.json` 时，用仓库的那一份。

## 3 页面输出

一个只含图片的段落输出为：

```html
<figure data-picture="<name>" data-kind="window|drawing">
  <a href="<本语言的图片地址>"><picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="<同名静态图 .jpg>">   <!-- 只有动画才有 -->
    <img src width height alt loading="lazy" decoding="async">
  </picture></a>
  <figcaption aria-hidden="true"><span>说明文字（与 alt 相同）</span> <small>示意</small></figcaption>   <!-- small 只有 drawing 才有，用本语言 -->
</figure>
```

不用脚本。图片不超出正文宽度，窄图居中，不放大到超过显示尺寸。订阅源与 `llms.txt` 里不得出现内部标记。

## 4 发布检查 `K13-pictures`

逐篇、只看英文原稿（译文的地址由 `K03` 保证一致）：

1. 地址必须在登记表里。
2. 至少 1 处画面；正文超过 1000 词至少 2 处，且在不同小节。
3. 第一处画面之前的正文不超过全文的三分之一。
4. `compare` 栏目至少 1 张 `window` 类画面和 1 段 `animated` 画面。
5. 同一篇里同一画面只用一次。
6. 登记表自身：字段齐全、名称不重复、需要的语言文件与静态图齐全；窗口截图每张不超过 120 KB，动画每段不超过 1.4 MB。

正文词数：标题、段落、列表、表格的可见文字，不含代码块、脚注定义和图片说明。

## 5 新动画的规格

- 960×540，15 帧，6–10 秒，首尾衔接；单个文件不超过 1.4 MB（争取 800 KB 以内），另有同名静态图。
- **画面里不出现任何语言的文字**。允许：键帽上的字母与通用符号、图标、数字、命令行与配置文件的原文（只用于讲命令行与配置的动画）。
- 与 `hero`、`clipboard` 同一套配色、指针、屏幕与壁纸；不画任何公司的标志或仿制其系统界面。
- 画面不得表现产品做不到的事（以公开版 0.19.0 的说明为准）。
