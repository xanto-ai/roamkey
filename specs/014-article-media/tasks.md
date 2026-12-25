# Tasks: 文章穿插图片与网页动画（第一期）

状态记录（2026-12-24）：第一期 30 条，完成 29 条；按最新源码更新 6 条进行中；第二期 3 条等用户准备环境。

## 素材

- [X] T001 `docs/tour/shots.mjs`：从公开版源码渲染窗口截图
  - 状态（2026-12-24）：从公开标签 v0.19.0 渲染，21 种 × 18 语言共 378 张
- [X] T002 `website/media/windows/`：窗口截图 18 种语言，逐张看过，无泄露
  - 状态（2026-12-24）：主会话与核对者各看一遍，无泄露
- [X] T003 `docs/tour/scenes/grid-nine.js`：3 台到 5 台到 9 台
  - 状态（2026-12-24）：成品逐帧比对通过（最差 0.91%，上限 1.2%），主会话逐段看过多帧
- [X] T004 `docs/tour/scenes/mac-windows.js`：Mac 与 Windows 之间穿行、打字
  - 状态（2026-12-24）：成品逐帧比对通过（最差 0.91%，上限 1.2%），主会话逐段看过多帧
- [X] T005 `docs/tour/scenes/three-systems.js`：三种系统一套键鼠
  - 状态（2026-12-24）：成品逐帧比对通过（最差 0.91%，上限 1.2%），主会话逐段看过多帧
- [X] T006 `docs/tour/scenes/switch-box.js`：切换器与软件的差别
  - 状态（2026-12-24）：成品逐帧比对通过（最差 0.91%，上限 1.2%），主会话逐段看过多帧
- [X] T007 `docs/tour/scenes/any-mouse.js`：换哪只鼠标都能用
  - 状态（2026-12-24）：成品逐帧比对通过（最差 0.91%，上限 1.2%），主会话逐段看过多帧
- [X] T008 `docs/tour/scenes/one-desk.js`：三套键鼠变一套
  - 状态（2026-12-24）：成品逐帧比对通过（最差 0.91%，上限 1.2%），主会话逐段看过多帧
- [X] T009 `docs/tour/scenes/local-only.js`：加密连接只在自己的网络里
  - 状态（2026-12-24）：成品逐帧比对通过（最差 0.91%，上限 1.2%），主会话逐段看过多帧
- [X] T010 `docs/tour/scenes/clipboard-direction.js`：两个方向各有开关
  - 状态（2026-12-24）：成品逐帧比对通过（最差 0.91%，上限 1.2%），主会话逐段看过多帧
- [X] T011 `docs/tour/scenes/drag-file.js`：把文件拖过屏幕边缘
  - 状态（2026-12-24）：成品逐帧比对通过（最差 0.91%，上限 1.2%），主会话逐段看过多帧
- [X] T012 `docs/tour/scenes/check-connection.js`：连不上时逐项检查
  - 状态（2026-12-24）：成品逐帧比对通过（最差 0.91%，上限 1.2%），主会话逐段看过多帧
- [X] T013 `docs/tour/scenes/terminal-commands.js`：命令行
  - 状态（2026-12-24）：成品逐帧比对通过（最差 0.91%，上限 1.2%），主会话逐段看过多帧
- [X] T014 `docs/tour/scenes/config-file.js`：配置文件与排列对应
  - 状态（2026-12-24）：成品逐帧比对通过（最差 0.91%，上限 1.2%），主会话逐段看过多帧
- [X] T015 `docs/tour/build.mjs`：登记新场景
  - 状态（2026-12-24）：12 个场景已登记，全部可重出
- [X] T016 `docs/tour/README.md`：说明新场景与截图脚本
  - 状态（2026-12-24）：已补 12 行动画表与截图脚本说明
- [X] T017 `website/content/media.json`：登记全部素材
  - 状态（2026-12-24）：40 条，`content-check` 通过

## 网站

- [X] T018 `website/src/markdown/plugins.mjs`：图注、静态图切换、按语言换图
  - 状态（2026-12-24）：612 页图注、语言、静态替代核对通过
- [X] T019 `website/src/data/content.ts`：把页面语言与登记表交给处理步骤
  - 状态（2026-12-24）：同 T018
- [X] T020 `website/src/styles/article.css`：图注与窄图样式
  - 状态（2026-12-24）：360 至 1280 像素无横向溢出
- [X] T021 `website/src/i18n/strings/`：“示意”的 18 种语言
  - 状态（2026-12-24）：18 个语言文件都有
- [X] T022 `website/scripts/sync-media.mjs`：复制窗口截图
  - 状态（2026-12-24）：428 份素材（34.2 MB）同步，构建后逐个核对地址
- [X] T023 `website/scripts/content-check.mjs`：`K13-pictures`
  - 状态（2026-12-24）：单元测试 148 项通过
- [X] T024 `website/scripts/check.mjs`：检查生成页面里的图片与图注
  - 状态（2026-12-24）：810 页检查通过；故意弄坏 9 种都被拦
- [X] T025 `website/tests/content-check.test.mjs`：新规则的合格与不合格样例
  - 状态（2026-12-24）：同 T023

## 文章

- [X] T026 34 篇英文原稿插入画面与说明（逐篇清单见 `placement.json`）
  - 状态（2026-12-24）：82 处画面，位置见 `placement.json`
- [X] T027 17 种语言的说明文字与插入
  - 状态（2026-12-24）：17 种语言，经核对者复看两轮
- [X] T028 `website/content/README.md`：写作与自动发文怎样选画面
  - 状态（2026-12-24）：写作与自动发文各一节

## 验收与上线

- [X] T029 本机验收：US1 场景 1–8、US3 场景 1–2、US4 场景 1–3，SC-001 至 SC-005
  - 状态（2026-12-24）：见 `acceptance.md`
- [ ] T030 上线、线上回读、只读复核，结果写入 `acceptance.md`
  - 状态（2026-12-25 UTC）：已上线并线上回读通过；最后一次只读复核与更新稿一起做

## 按最新源码更新（D12，清单见 `next-version.md`）

- [X] T034 `docs/tour/shots.mjs`、`website/media/windows/`：窗口截图改为最新界面，新增拖卡片与传输小窗，18 种语言
  - 状态（2026-12-25 UTC）：18 种语言重出；见 `acceptance.md` 第三节
- [X] T035 `docs/assets/tour/`：`setup` 改为拖卡片；文件在后台到达的动画；其余真实窗口动画核对后按需重出
  - 状态（2026-12-25 UTC）：`setup`、`languages`、`check-connection` 重出，新增 `files-background`
- [X] T036 英文正文、`website/src/i18n/strings/en.json`、`website/content/facts.json` 按新版本改写
  - 状态（2026-12-25 UTC）：31 篇英文、`en.json`、`facts.json` 已改；另加更新日志 `changelog/0-19-2`
- [X] T037 独立事实核对（对照源码与使用说明）
  - 状态（2026-12-25 UTC）：核对者指出 12 条，全部改好；`docs/GUIDE.md` 里同类错误一并更正
- [X] T038 17 种语言译文与图注
  - 状态（2026-12-25 UTC）：17 种语言各 31 篇与图注，另加更新日志
- [ ] T039 检查、本机验收、上线与线上回读（时机：新版本公开时，待用户决定）

## 第二期（等用户准备好环境）

- [ ] T031 真实桌面录屏与操作视频 7 段
- [ ] T032 实景照片 6 张
- [ ] T033 文章支持视频，操作类与对比类文章换上真实视频
