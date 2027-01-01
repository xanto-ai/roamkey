<!-- xanto-handoff:begin task=01a2d1ca-acd1-71a1-883e-bc05846c1a43 -->
# 交接说明：roamkey.ai 定时发文与版本更新

- 更新时间：2027-01-01
- 仓库：`/Volumes/Data/workspace/tool/roamkey`
- 分支：`fix/macos-stale-modifiers-double-click`
- 本次提交：`92d8a4b`、`1dcb652`、`8312e03`
<!-- xanto-handoff:end -->

## 结论与背景

- 官网公开版本已从 0.19.2 更新到 GitHub `v0.19.5`。
- 新增 0.19.5 更新日志，覆盖 18 种语言，内容依据 GitHub 官方发布页与该版本源码更新日志。
- 官网已部署到线上。版本更新修复了 macOS 显示服务重启后无法再次控制，以及指针落到不可见虚拟显示器的问题。

## 成果在哪

- 下载版本配置：`/Volumes/Data/workspace/tool/roamkey/website/src/data/release.json`
- 0.19.5 更新日志：`/Volumes/Data/workspace/tool/roamkey/website/content/changelog/0-19-5/`
- 公开版本事实列表：`/Volumes/Data/workspace/tool/roamkey/website/content/facts.json`
- 现有文档、教程和对比文章中的公开版本元数据与源码链接已同步到 `v0.19.5`。
- 版本更新说明：`/Volumes/Data/workspace/tool/roamkey/website/README.md`

## 参数与开关与权限

- `website/src/data/release.json` 的 `version` 为 `0.19.5`，`date` 为 `2026-12-30`。它控制下载页、结构化数据和当前版本显示。
- `website/src/data/release.json` 的 `checksumsUrl`、macOS 安装包地址、Windows 安装包地址、文件名、字节数和 SHA-256 校验值均来自 GitHub `v0.19.5` 发布页。密钥未写入文件。
- 本机 Git 私有配置中的 `roamkey.deployHost`、`roamkey.deployPath` 和 `roamkey.deploySshOpts` 继续用于部署。具体值未写入仓库，缺失时部署脚本会停止。
- 本次没有修改服务器配置、反向代理配置或服务进程。远端文件由 `website/scripts/deploy.sh` 创建新发布目录并切换 `current`，旧发布按脚本规则保留。
- `website/content/facts.json` 的版本列表加入 `0.19.5`，用于内容事实检查。

## 怎么用与怎么生效

1. 在 `/Volumes/Data/workspace/tool/roamkey` 读取 `website/src/data/release.json`，确认版本和下载校验值。
2. 修改内容后运行 `node website/scripts/content-check.mjs`。
3. 运行 `node website/scripts/sync-media.mjs`，再运行 `pnpm --dir website build` 和 `node website/scripts/check.mjs`。
4. 从本机 Git 私有配置读取部署参数，执行 `website/scripts/deploy.sh`。
5. 部署脚本完成后，新的版本目录会成为线上 `current`，下载页和更新日志页随之生效。

## 怎么验证

- `node website/scripts/content-check.mjs --json` 通过，38 篇文章、684 个内容文件无错误。
- `node website/scripts/check.mjs` 通过，18 种语言、882 个页面、108880 个链接和图片检查通过。
- 线上 `changelog/0-19-5` 的 18 种语言页面均返回 HTTP 200。
- 线上下载页包含 0.19.5，未再显示 0.19.2 安装包地址。
- 线上站点地图包含 0.19.5 更新日志地址。
- 部署脚本切换到发布 `20270101T153753Z` 并正常结束。

## 怎样恢复到之前的版本

- 线上回退使用仓库中的 `website/scripts/rollback.sh`，具体回退目标由脚本提示选择。
- 本地内容回退可使用提交 `92d8a4b` 之前的版本。回退会移除 0.19.5 下载链接、更新日志和已同步的公开版本元数据。
- 已完成的线上访问和搜索引擎提交无法通过 Git 回退撤销，只能重新部署旧版本并再次提交新的地址状态。

## 关键决定

- 官网按 GitHub 官方 `v0.19.5` 更新，而没有使用当前工作区的开发版本号。
- 旧版 0.19.2 更新日志保留原版本信息，当前文档和教程的公开版本元数据改为 0.19.5。
- 只提交官网相关文件，保留其他会话已有的源码和文档改动。

## 风险与未完成

- 18 种语言译文已通过结构检查，但没有逐一经过母语人工审校。
- 当前工作区仍有其他会话留下的未提交改动，不能把整个工作区视为干净。
- GitHub `v0.19.5` 的安装包来自官方发布页，未在本机重新下载整包做签名验证。

## 证据

- GitHub 官方发布页：`https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5`
- GitHub `v0.19.5` 更新日志：`https://raw.githubusercontent.com/xanto-ai/roamkey/v0.19.5/roamkey/CHANGELOG.md`
- 本地构建与检查结果见上述命令输出。
- 线上 18 种更新日志页面与下载页已实际回读并通过。

## 人工补充
