# 数据模型：首页设备墙演示

本 feature 没有数据库表，也不保存任何访客数据。这里记录演示在页面里的状态与唯一的浏览器存储项。

## 静态数据（`website/src/data/demo.ts`）

| 实体 | 字段 | 说明 |
|---|---|---|
| 电脑 Computer | `id` | `host`、`r`、`l`、`d`、`u`、`dr`、`ur`、`dl`、`ul` |
| | `col`、`row` | 相对主控端的格子位置，各取 -1、0、1 |
| | `order` | 自动落位顺序 0–8（见约定第 1 节） |
| | `name` | 电脑名字，不翻译 |
| | `wallpaper` | 壁纸文件名（不含扩展名） |
| | `kind` | 屏幕里示意桌面的样式：`mac`、`pc`、`linux` |
| 布局 Layout | `size` | 3、5、9 |
| | 成员 | `order < size` 的电脑 |

## 运行时状态（`website/src/demo/model.ts`，只在内存里）

| 字段 | 取值 | 说明 |
|---|---|---|
| `layout` | 3、5、9 | 当前布局，初始 3 |
| `active` | 电脑标识 | 指针所在电脑，初始 `host` |
| `fx`、`fy` | 0–1 | 指针在该电脑屏幕里的相对位置，初始 0.5、0.5 |
| `notes` | 标识 → 文字 | 每台电脑的便签；`host` 初始为示例文字 |
| `clipboard` | 文字或空 | 演示自己的剪贴板 |
| `mode` | `static`、`idle`、`auto`、`live`、`paused` | 对应页面上的 `data-demo-state` |

规则（纯函数，不接触页面）：

- `members(layout)`：布局里的电脑，按 `order`。
- `neighbor(layout, id, direction)`：某方向上共用边的电脑，没有则为空。
- `locate(layout, x, y)`：舞台里的相对位置（0–1）落在哪台电脑的格子里，以及格子内的相对位置；空格子与舞台外返回空。
- `route(layout, from, to)`：只走共用边的最短路线（含起止），长度相同时按 `order` 取先者。
- `clampToward(layout, active, x, y)`：访客位置不在可到达的电脑上时，指针在当前电脑里朝向该位置的边上的位置。
- `type(state, text)`、`backspace(state)`、`copy(state)`、`paste(state)`：便签与演示剪贴板的变化；便签上限 40 个字。

## 浏览器存储

| 位置 | 键 | 值 | 写入时机 | 说明 |
|---|---|---|---|---|
| `localStorage` | `roamkey.theme` | `light` 或 `dark` | 访客点击外观切换按钮 | 选择与系统当前外观相同时删除；不发送到服务器；隐私页说明 |

演示的状态（布局、便签、剪贴板）不保存，刷新页面即恢复初始值。
