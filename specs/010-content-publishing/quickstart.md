# 快速上手：内容栏目与持续发文

都在仓库根目录执行。

## 写一篇并在本机查看

1. 新建 `website/content/<栏目>/<地址名>/en.md`，按 [contracts/content-contract.md](contracts/content-contract.md) 第 2、3 节填写信息区与正文。
2. `node website/scripts/content-check.mjs`：此时会报其余 17 种语言的文件不齐（`K02-languages`）；翻译生成后应无错误。
3. `node website/scripts/sync-media.mjs`（会画新的预览图）、`pnpm --dir website build`、`node website/scripts/check.mjs`。
4. `pnpm --dir website preview`，打开 `/<栏目>/<地址名>/` 与任意语言前缀下的同一地址。

## 发布

- 设置 `ROAMKEY_DEPLOY_HOST`、`ROAMKEY_DEPLOY_PATH`（见交接说明），执行 `node website/scripts/publish.mjs`。
- 只想看检查结果：`node website/scripts/publish.mjs --dry-run`。
- 做完应看到新的发布名、提交给 IndexNow 的地址数与结果，`website/content/publish-log.jsonl` 多一行。

## 演练不合格样例

把内容目录复制到自建的临时目录，在副本里改出不合格的文章，然后：

```sh
ROAMKEY_CONTENT_DIR=<临时目录> node website/scripts/content-check.mjs
```

应以非零状态结束，并指出规则编号、文件与位置；线上与仓库里的内容不受影响。

## 例行维护

- `node website/scripts/review.mjs`：到期复核的对比页、待写选题数、最近的发布记录、自动发文是否启用。
- 暂停自动发文：把 `website/content/schedule.json` 的 `enabled` 改为 `false` 并提交；或取消平台上的定时任务。
- 调整节奏：改 `schedule.json` 的 `days`（星期几）与 `perWeek`，并同步修改平台上的定时任务。
- 产品发布新版本：按 `website/README.md` 更新版本信息，新增 `website/content/changelog/<版本>/en.md`，更新 `website/content/facts.json` 的版本清单，复查 `W01-product` 列出的页面。

## 单元测试

`pnpm --dir website test`
