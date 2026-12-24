# Quickstart：首页设备墙演示与全站动效

都在仓库根目录执行。

## 构建与检查

```sh
node website/scripts/sync-media.mjs          # 复制演示图与 9 张壁纸到 website/public/media/
pnpm --dir website build                     # 生成 website/dist/
node website/scripts/check.mjs               # 结构检查（含演示区）
node --test website/tests/demo-model.test.mjs  # 演示规则的单元测试
```

## 在本机看

```sh
pnpm --dir website preview                   # 默认 http://localhost:4321/
```

打开首页：

1. 鼠标移到首屏的三台电脑上，向右移过中间那台的右边缘，指针进入右边那台。
2. 敲几个字，字出现在指针所在的电脑上。
3. 点屏幕里的“复制”，把指针移到另一台点“粘贴”。
4. 在舞台下方选 9 台，其余 6 台按右下、右上、左下、左上的顺序出现（5 台时先出现下、上）。
5. 按 Esc 或把鼠标移出舞台，页面恢复普通行为。
6. 在系统设置里打开“减少动态效果”后刷新：只显示静态图与三步文字。

## 改动演示

- 电脑的名字、壁纸与位置：`website/src/data/demo.ts`。
- 穿越、路线、便签与剪贴板的规则：`website/src/demo/model.ts`，改后跑单元测试。
- 演示区的文字：`website/src/i18n/strings/<语言>.json` 的 `home.demo.*`，18 种语言都要有。
- 壁纸：`docs/tour/wallpapers/*.svg`，只用本项目自己画的图形。

## 发布

与 `specs/008-website-launch` 相同：设置 `ROAMKEY_DEPLOY_HOST` 与 `ROAMKEY_DEPLOY_PATH` 后执行 `website/scripts/deploy.sh`；退回用 `website/scripts/rollback.sh`。服务器配置不需要改动。
