# 约定：首页设备墙演示与全站动效

本文件是 `specs/009-nine-grid-live-demo` 的实现约定：演示的规则、页面结构里供脚本与验收使用的标记、文字键、体积与性能上限。实现与验收都以本文件为准；规则的业务来源是 `spec.md`，自动落位与穿越规则的来源是 `specs/003-screen-arrangement`。

## 1. 电脑与布局

坐标：主控端在 `(0, 0)`，`col` 向右为正，`row` 向下为正。

| 顺序 | 标识 | 位置 (col, row) | 说明 |
|---|---|---|---|
| 0 | `host` | (0, 0) | 主控端，带“主控端”标记 |
| 1 | `r` | (1, 0) | 右 |
| 2 | `l` | (-1, 0) | 左 |
| 3 | `d` | (0, 1) | 下 |
| 4 | `u` | (0, -1) | 上 |
| 5 | `dr` | (1, 1) | 右下 |
| 6 | `ur` | (1, -1) | 右上 |
| 7 | `dl` | (-1, 1) | 左下 |
| 8 | `ul` | (-1, -1) | 左上 |

- 布局 `3` 含顺序 0–2（一行三台）；布局 `5` 含顺序 0–4（十字）；布局 `9` 含全部（三行三列）。
- 从较少的布局切到较多的布局时，新出现的电脑按上表顺序依次出现；切回较少的布局时按相反顺序消失。
- 电脑的名字是数据（不翻译）：`host` 为 Studio Mac，`r` 为 Office PC，`l` 为 MacBook（与现有首屏演示图一致）；其余 6 台用不含他人商标的通用名字，写在 `website/src/data/demo.ts`。
- 每台电脑有一张本项目自绘的壁纸（`docs/tour/wallpapers/*.svg`，共 9 张，其中 3 张已有）。

### 电脑方块的样式

- 平时显示清晰的壁纸；指针所在的那台（鼠标悬停、手指按住或键盘移到）壁纸平滑变成毛玻璃，名字、便签窗口保持清晰，并带高亮边框；指针离开后恢复清晰。与产品排列界面里方块的效果一致（`specs/003-screen-arrangement`）。
- 屏幕里的桌面与便签窗口是本项目自绘的示意画面，不出现苹果、微软的界面截图、图标或壁纸。演示区不出现漫键自己的窗口（漫键窗口只出现在下方各特性段落的真实录制画面里）。

## 2. 指针规则

- 舞台按当前布局的包围盒分成大小相同的格子（布局 3 是 3×1，布局 5 与 9 是 3×3）；格子恰好铺满 `[data-demo-stage]` 元素的外框（舞台元素自身不留内边距）；一台电脑的屏幕画在它的格子里，并在格子里居中。
- 访客的位置（鼠标或手指）在格子里的相对位置（0–1）就是指针在这台电脑屏幕里的相对位置。因此越过共用边时，进入的高度（或左右位置）与离开时按比例对应。
- 指针只能在**共用一条边**的两台电脑之间移动（格子上下左右相邻且两格都有电脑）。斜对角的两台不直接相通。
- 访客的位置落在空格子里，或落在舞台之外：指针留在原来那台电脑上，停在朝向访客位置的那条边。
- 访客的位置落在另一台不相邻的电脑的格子里（例如移动太快，或十字布局里绕过了空角）：指针沿“每一步都越过一条共用边”的最短路线依次经过中间的电脑到达那一台，路线相同长度时按上表顺序取先者。
- 键盘：舞台获得焦点后，方向键把指针移到该方向上相邻的电脑的屏幕中心；那一侧没有电脑时指针不动，状态行给出提示。

## 3. 键盘输入与剪贴板

- 每台电脑有一行便签文字。主控端初始带一句示例文字（`home.demo.sample`），其余为空。
- 访客敲的可见字符追加到指针所在电脑的便签；退格删除末尾一个字；便签超过 40 个字时丢掉最前面的字。
- 用输入法时只追加最终上屏的文字。
- “复制”把指针所在电脑的便签内容放进演示自己的剪贴板（便签为空时不可用）；“粘贴”把演示剪贴板的内容追加到指针所在电脑的便签（演示剪贴板为空时不可用），并在状态行给出 `home.demo.status.pasted`。
- 演示不读取也不写入访客系统的剪贴板。

## 4. 操作方式与让出

| 方式 | 进入 | 移动 | 打字 | 复制、粘贴 | 让出 |
|---|---|---|---|---|---|
| 鼠标 | 鼠标移进舞台 | 移动鼠标 | 直接敲键盘 | 指针移到屏幕里的按钮上点击，或点舞台下方的按钮 | 移出舞台，或按 Esc |
| 触屏 | 手指按在舞台上 | 拖动 | 轻点屏幕后用系统键盘 | 轻点按钮 | 手指离开 |
| 键盘 | Tab 聚焦舞台 | 方向键 | 直接敲 | Tab 到舞台下方的按钮 | Esc 或 Tab 离开 |

- 演示不使用锁定鼠标指针的接口。舞台内隐藏系统指针、显示演示指针；让出后系统指针恢复。
- 带 Ctrl、Meta（Command）、Alt 的按键组合一律不处理、不阻止；Tab、F 键、翻页键不处理。方向键只在舞台有焦点时处理。
- 按住鼠标拖出舞台再松开：演示回到未操作状态，不残留“按下”。
- 触屏：布局 3 只需要左右移动，舞台允许页面上下滚动（`touch-action: pan-y`）；布局 5 与 9 在舞台内不滚动页面，舞台外照常滚动。
- 自动示范：舞台在可见范围内且 6 秒无操作时开始，路线只越过共用边，包含一次打字；访客一有鼠标移动、触摸或按键立即停止并让位。
- 舞台不在可见范围内或页面在后台时，演示暂停，不安排逐帧回调。

## 5. 页面结构里的标记

验收脚本与样式只依赖下列标记，不依赖类名。

| 标记 | 位置 | 含义 |
|---|---|---|
| `[data-demo]` | 演示区最外层 | 带 `data-demo-state`、`data-layout`、`data-active` |
| `data-demo-state` | 同上 | `static`（静态替代，初始值）、`idle`（可操作、无人操作）、`auto`（自动示范）、`live`（访客在操作）、`paused`（不可见或页面在后台） |
| `data-layout` | 同上 | `3`、`5`、`9` |
| `data-active` | 同上 | 指针所在电脑的标识 |
| `[data-demo-fallback]` | 演示区内 | 静态演示图与三步文字；状态为 `static` 时可见 |
| `[data-demo-stage]` | 演示区内 | 舞台；`tabindex="0"`，带说明文字的 `aria-label` 与 `aria-describedby` |
| `[data-computer="<标识>"]` | 舞台内，9 个 | 带 `data-col`、`data-row`；主控端带 `data-host`；不在当前布局里的带 `data-absent` |
| `[data-screen]` | 每台电脑内 | 屏幕区域（用于换算指针的相对位置） |
| `[data-name]` | 每台电脑内 | 电脑名字 |
| `[data-note]` | 每台电脑内 | 便签文字 |
| `[data-act="copy"]`、`[data-act="paste"]` | 每台电脑的屏幕内 | 屏幕里的按钮（装饰性，`aria-hidden`，由演示指针点击） |
| `[data-demo-pointer]` | 舞台内 | 演示指针；它的外框左上角是指针尖 |
| `[data-demo-input]` | 舞台内 | 接收键盘与输入法的隐藏输入框 |
| `input[name="demo-layout"]` | 演示区内，3 个单选项 | 值为 `3`、`5`、`9` |
| `button[data-demo-copy]`、`button[data-demo-paste]` | 舞台下方 | 对指针所在电脑复制、粘贴 |
| `[data-demo-status]` | 演示区内 | 状态行，`aria-live="polite"` |
| `a[data-demo-skip]` | 演示区最前 | “跳过演示”，指向演示区之后的锚点 |
| `[data-demo-note]` | 演示区内 | “演示为示意画面”的说明 |

不执行脚本时，页面里只有静态替代可见；舞台、单选项、按钮都带 `hidden`，由脚本在可用时显示。静态替代与舞台占用同一块固定比例（16:9）的区域，舞台下方的控制区与三步文字叠放在同一格里，切换时不产生布局偏移。

### 验收脚本据以断言的可观察行为

- 舞台可操作后 `data-demo-state` 由 `static` 变为 `idle`；鼠标在舞台内移动、手指按住、舞台有焦点且按了方向键或打了字时为 `live`；鼠标移出、手指离开、按 Esc 后回到 `idle`（Esc 之后状态行为 `home.demo.status.released`，焦点离开隐藏输入框与舞台，直到鼠标再次移入或再次聚焦才重新接管）。
- `live` 时舞台内的系统指针隐藏（`cursor: none`），其余状态下不隐藏。
- 状态行的文字与文字键逐字相同：指针换到另一台电脑后为 `home.demo.status.on`（`{name}` 换成电脑名字），复制后为 `…copied`，粘贴后为 `…pasted`，键盘方向上没有电脑时为 `…edge`，自动示范时为 `…auto`。
- 指针经过中间电脑的路线上，`data-active` 依次取经过的每一台的标识（验收脚本用它核对“每一步都越过共用边”）。
- `[data-computer]` 元素自身带过渡（`transition-duration` 大于 0）；不在当前布局里的带 `data-absent` 且不可见；出现时其自身的 `opacity` 由 0 过渡到 1，新出现的电脑依次开始（相邻两台至少间隔 60 毫秒）。
- 毛玻璃是 `[data-computer]` 内的一个带 `filter: blur(…)`（或 `backdrop-filter`）的层，平时 `opacity: 0`，指针所在时过渡到 `opacity: 1`；`[data-name]` 及其祖先（到 `[data-computer]` 为止）不带模糊。
- 触屏：`[data-demo-stage]` 的 `touch-action` 在布局 3 为 `pan-y`，布局 5、9 为 `none`。
- 布局单选项各有 `<label>`，并在带 `<legend>` 的 `<fieldset>` 里（图例为 `home.demo.layout.label`）。
- `[data-demo-note]` 的文字为 `home.demo.note`；`a[data-demo-skip]` 是演示区内第一个可聚焦元素，文字为 `home.demo.skip`；舞台的 `aria-label` 为 `home.demo.label`，`aria-describedby` 指向含 `home.demo.intro` 的元素。
- 视口宽度小于 360 像素且布局为 9 时，`home.demo.narrow` 这句话可见；其他情况下不可见。
- 静态替代里的三步文字是 `<ol>` 的三个 `<li>`，依次为 `home.demo.steps.s1`–`s3`。
- 页头的外观切换按钮带 `data-theme-toggle`，`aria-label` 为将要切换到的外观（`theme.toDark` 或 `theme.toLight`）。

## 6. 何时显示静态替代

状态保持 `static`、不加载演示脚本的情形：

- 浏览器不执行脚本，或演示脚本加载失败；
- 系统设置了“减少动态效果”；
- 浏览器开启了省流量模式（`navigator.connection.saveData`）。

## 7. 全站动效与外观

- 滚动出现：首页各段的标题、行与卡片随滚动出现，只用位移与透明度；写在 `@supports (animation-timeline: view())` 与 `prefers-reduced-motion: no-preference` 之内，不支持的浏览器直接显示内容。首屏不参与。
- 特性段落的动图：进入可见范围时播放，离开后换回静态图（下次进入从头播放）。
- 页面过渡：用跨页面的视图过渡（`@view-transition { navigation: auto; }`），页头保持不动；只在 `prefers-reduced-motion: no-preference` 下启用。
- 外观：默认跟随系统。页头有一个切换按钮；选择存入 `localStorage` 的 `roamkey.theme`（`light` 或 `dark`）；选择与系统当前外观相同时删除该项（回到跟随系统）。页面在 `<head>` 里用一小段内联脚本在首次绘制前套用已存的选择，写在 `<html data-theme>` 上。不执行脚本时按钮不显示，页面跟随系统。
- “减少动态效果”时：没有滚动出现、没有页面过渡、动图不播放、演示为静态替代。

## 8. 文字键

新增的键（英文原文在 `website/src/i18n/strings/en.json`，18 种语言各一份）：

- `home.demo.label`、`home.demo.intro`、`home.demo.skip`
- `home.demo.hintMouse`、`home.demo.hintTouch`、`home.demo.hintKeys`
- `home.demo.layout.label`、`home.demo.layout.l3`、`home.demo.layout.l5`、`home.demo.layout.l9`
- `home.demo.host`、`home.demo.sample`、`home.demo.typed`、`home.demo.copy`、`home.demo.paste`
- `home.demo.status.on`、`home.demo.status.copied`、`home.demo.status.pasted`、`home.demo.status.edge`、`home.demo.status.released`、`home.demo.status.auto`
- `home.demo.steps.title`、`home.demo.steps.s1`、`home.demo.steps.s2`、`home.demo.steps.s3`
- `home.demo.note`、`home.demo.narrow`
- `theme.toDark`、`theme.toLight`

修改的键：`privacy.storage.text`（补充“外观选择”也存在浏览器里）。

`{name}` 是运行时占位符（电脑名字），只出现在 `home.demo.status.on`、`home.demo.status.copied`、`home.demo.status.pasted` 里；构建时原样保留，由演示脚本替换。

阿拉伯语页面：演示区的说明、按钮与状态行从右到左排版；舞台本身（电脑的左右位置、指针的移动方向）不翻转，舞台元素写明 `dir="ltr"`。

## 9. 上限

| 项目 | 上限 |
|---|---|
| 演示脚本（按需加载的那一块，gzip 后） | 15 KB |
| 所有页面都加载的脚本增量（gzip 后） | 1.5 KB |
| 首页 HTML 增量（每种语言，gzip 后） | 8 KB |
| 单张壁纸 SVG | 3 KB |
| 首页手机档 LCP | 不超过 2.5 秒，且不比加入演示前的同条件测量值慢 0.3 秒以上 |
| CLS | 不超过 0.1 |
| 指针跟随 | 桌面连续移动时不低于每秒 50 帧；处理器降速 4 倍时不低于每秒 30 帧 |

动画只改变位移（`transform`）与透明度（`opacity`）；毛玻璃用预先模糊的一层做透明度过渡，不对模糊半径做动画。

## 10. 不变的部分

`specs/008-website-launch/contracts/site-contract.md` 的全部约定继续成立：全部正文不执行脚本可读、页面信息、站点地图、无 cookie、无站外资源、`check.mjs` 的检查。服务器上的站点配置片段不需要改动（壁纸放在已有的 `/media/` 下）。
