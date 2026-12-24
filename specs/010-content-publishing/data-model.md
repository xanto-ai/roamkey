# 数据模型：内容栏目与持续发文

本部分没有数据库。持久数据是仓库里 `website/content/` 下的文件；字段级定义的唯一出处是 [contracts/content-contract.md](contracts/content-contract.md) 的第 2 节（信息区）与第 9 节（数据文件），这里只给出实体清单与关系，不重复字段表。

```mermaid
erDiagram
    SECTION ||--o{ ARTICLE : "包含"
    ARTICLE ||--|{ LANGUAGE_VERSION : "有 18 个（或所声明的语言）"
    ARTICLE }o--o{ ARTICLE : "related"
    TOPIC |o--o| ARTICLE : "写成"
    ARTICLE ||--o| PUBLISHED_STATE : "已发布状态"
    PUBLISH_RECORD }o--|{ ARTICLE : "本次发布的文章"
    REDIRECT }o--|| ARTICLE : "旧地址指向"
    PRODUCT ||--o{ ARTICLE : "被对比页提到"
```

## 实体清单

| 编号 | 实体 | 一条记录代表 | 作者文件 | 写入方 | 生命周期与量级 |
|---|---|---|---|---|---|
| E1 | 栏目 | 五个栏目之一 | `website/src/data/content.ts`（常量） | 开发者 | 固定 5 个 |
| E2 | 文章 | 一篇内容（跨语言） | `website/content/<栏目>/<地址名>/` 目录 | 写作者 | 首批 33 篇，每周约加 2 篇；不删除，改地址时留跳转 |
| E3 | 语言版本 | 一篇文章的一种语言 | `website/content/<栏目>/<地址名>/<语言>.md` | 英文由写作者；其余由翻译步骤 | 每篇 18 个 |
| E4 | 其他产品 | 对比页提到的一个产品及其名称写法 | `website/content/products.json` | 写作者 | 9 个左右 |
| E5 | 事实规则 | 一条版本、数值或否定规则 | `website/content/facts.json` | 开发者，随版本更新 | 十几条 |
| E6 | 选题 | 一个待写或已写的主题 | `website/content/topics.json` | 写作者；发布成功时由发文流程改状态 | 30 个以上 |
| E7 | 跳转 | 一个旧地址及其新地址 | `website/content/redirects.json` | 改地址的人 | 起初为空 |
| E8 | 发文设置 | 自动发文的开关与节奏 | `website/content/schedule.json` | 用户或代其操作的代理；连续失败时由发文流程停用 | 1 条 |
| E9 | 已发布状态 | 一篇文章上次发布时的日期与正文校验值，以及待补发的通知地址 | `website/content/published.json` | 只由 `website/scripts/publish.mjs` 写 | 每篇 1 条 |
| E10 | 发布记录 | 一次发布或一次被拒的自动发文 | `website/content/publish-log.jsonl` | 只由 `website/scripts/publish.mjs` 追加 | 每周约 2 行，只增不改 |

## 约束

- E2 的地址名在栏目内唯一；已发布后改地址必须同时在 E7 登记，否则 `K12-slug` 中止。
- E3 的 `published` 一经写入 E9 不得改变；`updated` 不早于 `published`。
- E3 的译文除 `title`、`description`、`coverAlt` 外的字段与原文相同，正文结构与原文一致（`K03-structure`）。
- E6 的 `status` 为 `published` 时必须有 `article`，且该文章存在。
- E9、E10 不手改；回退一次发布时，E9 随仓库的回退一起回到上一状态。
- 任何实体都不含内部设备信息、内部对话内容与公司内部名称（`K11-private`）。
