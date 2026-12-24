# Quickstart: 构建、检查与验收官网

全部命令从仓库根目录执行。

```sh
pnpm --dir website install
node website/scripts/sync-media.mjs        # 复制演示图与图标
pnpm --dir website build                   # 生成到 website/dist
node website/scripts/check.mjs             # 结构检查，失败时列出位置并以非零退出
pnpm --dir website preview --port 4321     # 本地预览（Astro 7 的预览在后台运行）
pnpm --dir website exec astro preview stop # 停止预览
```

首次安装时 pnpm 会按 `website/package.json` 的 `devEngines` 下载项目专用的 Node，需要联网。

## 验收方法与场景的对应

| 方法 | 覆盖的场景 |
|---|---|
| `check.mjs`：108 个页面齐全、键齐全、未翻译、标题描述、规范地址、语言标注、站点地图、站内链接、结构化数据可解析 | US2 场景 2、3、5；US3 场景 1、4、5；SC-004、SC-009 |
| `curl` 取 `dist` 预览页并去掉脚本后核对正文 | US2 场景 1；SC-003 |
| 无头浏览器截图（桌面、手机；英文、简体中文、阿拉伯语、日语、德语） | US1 场景 1、5、6；US3 场景 2、3、6、7 |
| 无头浏览器分别伪装 macOS、Windows、Linux | US1 场景 2、4 |
| 对 `release.json` 里的安装包地址发 HEAD 请求 | US1 场景 3 |
| 逐项对照 `README.md`、`docs/GUIDE.md` | US1 场景 7 |
| Lighthouse 手机档，首页、下载页、产品事实页 | US2 场景 8；SC-002 |
| axe 无障碍检查 | SC-010 |
| `ROAMKEY_DEPLOY_LOCAL` 演练发布、故意失败、退回 | US5 场景 1–3（本机演练部分） |
| 修改 `release.json` 的版本后重新构建并全文搜索旧版本号 | US5 场景 4 |
| `stats.mjs` 读样例日志 | US6 场景 1、2（样例部分） |
| 上线后：`curl -I` 各种地址形式、证书检查、三个地区的外部访问、服务器已有服务前后对比、真实日志统计 | US1 场景 8；US2 场景 4、6、7（线上复核）；US4 全部；US5 场景 1、3（线上）；US6 场景 1–3（线上） |
| 用户登录谷歌站长工具后 | US6 场景 4 |
