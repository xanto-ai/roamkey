# Data Model: 新电脑拖进排列面板即接入

**Feature**: `specs/013-drag-in-to-allow` | **Date**: 2026-12-24

## 结论：没有持久数据变化

本 feature 只改变“允许一台新电脑”这个动作在界面上的做法，以及允许时它落在哪个格子。不新增表、文件、配置键或字段，不改已有字段的含义，也没有迁移。

## 只读引用的既有实体

```mermaid
erDiagram
    ARRANGEMENT ||--|{ PLACED_COMPUTER : "每台一个格子"
    HOST_CONFIG ||--o{ ALLOWED_COMPUTER : "允许过的电脑"
    HOST_CONFIG ||--o{ DISMISSED_COMPUTER : "忽略或移除过的电脑"
    ALLOWED_COMPUTER ||--|| PLACED_COMPUTER : "同一台（按证书指纹）"
```

| 实体 | 定义在哪 | 本 feature 怎样用它 |
| --- | --- | --- |
| 排列（每台电脑一个格子） | `specs/003-screen-arrangement/data-model.md` 的 E01 | 允许时写入这台电脑的格子：拖入的按松手处的落法，菜单“接入”的按自动落位。写入的途径与格式不变 |
| 允许过的电脑 | `specs/002-host-home-discovery/spec.md` 的 Key Entities 与托管推导 T16（配置里那条带证书指纹的自动连接） | 拖入或菜单“接入”之后产生，与原来点“允许”产生的记录完全相同 |
| 忽略过的电脑 | `specs/003-screen-arrangement/spec.md` 的托管推导 T16（`dismissed`） | 关闭卡片时写入，与原来点“忽略”相同 |
| 等待允许的电脑 | 不落盘；由局域网广播与上面两份记录推出 | 界面上从一行提示改为一张卡片 |

## 仅在内存里的新状态（不落盘）

| 状态 | 位置 | 生命周期 |
| --- | --- | --- |
| 正在被拖的卡片与当前落法 | 主窗口与排列面板（`roamkey-gtk`） | 从按下到松手或取消 |
| 已发出请求、等待后台答复的卡片（置灰） | 主窗口，沿用原来的 `answered` | 到设备列表变化，或 5 秒后恢复 |

## 自检记录

- 2026-12-24：核对 `contracts/interfaces.md` 第 6 节“不变的接口”与本文一致；新增持久实体 0、修改字段 0、迁移 0；待定项 0。
