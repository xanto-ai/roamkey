# Implementation Plan: 点一下，所有电脑一起升级

**Branch**: `fix/macos-stale-modifiers-double-click`（当前分支） | **Date**: 2026-12-25 | **Spec**: [spec.md](spec.md) | **接口**: [contracts/interfaces.md](contracts/interfaces.md)

## Summary

漫键定时取一份签过名的“新版信息”，在主窗口提示。用户在主控端点一次，主控端按步骤要求每台被控端各自下载、核对，全部准备好后倒数 10 秒一起替换并重启；新版起不来就换回旧版。发版用一个脚本：先把安装包放到各下载点并重新下载核对，最后才替换新版信息。

## Technical Context

**Language/Version**: Rust 1.95（工作区现有工具链），发版脚本 Python 3

**Primary Dependencies**: 新增 `reqwest` 0.12（rustls、系统代理）；`ring`、`base64` 已在依赖树里，改为直接依赖

**Storage**: 本地文件，见 [data-model.md](data-model.md)

**Testing**: cargo test（状态机、签名、下载用本机 HTTP 服务）、界面无头截图与自检、macOS 上用测试包真实替换与恢复

**Target Platform**: 整组升级支持 macOS 15+（Apple 芯片）与 64 位 Windows 10+；Linux 只提示

**Performance Goals**: 倒数结束到重新可用不超过 60 秒（SC-002，待实测）

**Constraints**: 单线程事件循环不得阻塞；与没有升级功能的旧版混用时行为不变；用户正在用的漫键不停、不替换

## Constitution Check

| 原则 | 结论 |
|---|---|
| 只做被要求的事 | 通过。只含 spec 的 FR-001 至 FR-034 |
| 不同系统分别对待 | 通过。macOS、Windows 的替换方式分别设计；Windows 真机未测的如实标注 |
| 数据通路不绕行 | 通过。新事件放在 `roamkey-proto`，追加编号与能力位，旧版本忽略；不碰键鼠数据 |
| 条件编译收紧 | 通过。系统专属代码放 `install/macos.rs`、`install/windows.rs` |
| 异步不阻塞 | 通过。安装检查、解包放 `spawn_blocking`；协调逻辑是不做收发的状态机 |
| 文档同步 | 通过。README、GUIDE、DOC、RELEASING、更新日志一并改 |

设计完成后复查（2026-12-25）：结论不变。

## Project Structure

```text
roamkey-proto/src/lib.rs                     能力位、事件编号（U01）
roamkey-proto/src/update.rs                  新增：事件 41、42 的编解码（U01）
roamkey-ipc/src/lib.rs                       界面事件与请求（U04）
roamkey-ipc/src/update.rs                    新增：共用取值与快照（U03、U04）
roamkey/Cargo.toml                           依赖与 update-test 开关
roamkey/src/lib.rs                           声明模块
roamkey/src/main.rs                          替换步骤的入口、把界面进程号交给后台（U08）
roamkey/src/config.rs                        两个设置键（D06）
roamkey/src/capture.rs                       新事件放行（U02）
roamkey/src/emulation.rs                     新事件放行（U02）
roamkey/src/connect.rs                       新事件编解码（U02）
roamkey/src/listen.rs                        新事件编解码（U02）
roamkey/src/service.rs                       接线（U02、U04）
roamkey/src/notify.rs                        系统通知（U12）
roamkey/src/group.rs                         只读查询：组里的电脑、所属主控端
roamkey/src/file_transfer/mod.rs             是否正在传文件（U10）
roamkey/src/update.rs                        新增：模块入口
roamkey/src/update/version.rs                新增：版本号
roamkey/src/update/keys.rs                   新增：公钥与地址
roamkey/src/update/feed.rs                   新增：新版信息（U05）
roamkey/src/update/fetch.rs                  新增：取信息与下载（U06、U07）
roamkey/src/update/store.rs                  新增：D03、D04
roamkey/src/update/install.rs                新增：安装的公共部分（U08、U09）
roamkey/src/update/install/journal.rs        新增：D05
roamkey/src/update/install/macos.rs          新增：macOS 替换（T05）
roamkey/src/update/install/windows.rs        新增：Windows 替换（T06）
roamkey/src/update/install/folders.rs        新增：Windows 两次改名的步骤，在其他系统上也能测（T06）
roamkey/src/update/install/tests.rs          新增：安装与恢复的测试
roamkey/src/update/local.rs                  新增：本机的准备与安装
roamkey/src/update/group_run.rs              新增：整组协调（U10）
roamkey/src/update/updater.rs                新增：把以上各项与服务连起来
roamkey/examples/update_feed.rs              新增：生成密钥、签名、验签（U11）
roamkey-gtk/src/lib.rs                       收到事件后的处理
roamkey-gtk/src/main_window.rs               放置升级卡片
roamkey-gtk/src/update_card.rs               新增：升级卡片（U12）
roamkey-gtk/src/update_card/model.rs         新增：卡片显示什么、按钮请求什么，不含控件
roamkey-gtk/src/update_card/wrap_box.rs      新增：按钮放不下时换行
roamkey-gtk/src/main_window/imp.rs           同上
roamkey-gtk/src/window.rs                    设置里的开关与按钮
roamkey-gtk/src/window/imp.rs                同上
roamkey-gtk/src/macos_privacy.rs             测试构建不查、不申请系统权限
roamkey-gtk/Cargo.toml                       update-test 开关
roamkey-gtk/resources/window.ui              同上
roamkey-gtk/resources/main_window.ui         卡片的位置
roamkey-gtk/resources/style.css              卡片样式
roamkey-gtk/examples/ui_snapshot.rs          各状态截图
roamkey-gtk/examples/ui_selftest.rs          按钮发出的请求
roamkey-i18n/src/lib.rs                      新语言文件
roamkey-i18n/src/checks.rs                   同上
roamkey-i18n/locales/<18 种语言>/update.ftl   新增文字，每种语言一个文件
scripts/release-update.py                    新增：发版脚本（U11）
scripts/test-release-update.py               新增：发版脚本的测试
scripts/test-update-macos.py                 新增：在 Mac 上真实演练升级与恢复
scripts/dev-instance.sh                      透传四个测试用环境变量
scripts/packaging/update-channels.json       新增：下载点
scripts/packaging/windows-installer.nsi      新增 /STAGE
scripts/package-macos.sh                     没有公钥时拒绝正式打包
scripts/package-windows.sh                   同上
README.md  docs/readme/README.zh-CN.md  docs/GUIDE.md  DOC.md  RELEASING.md  roamkey/CHANGELOG.md
```

**Structure Decision**: 升级逻辑集中在 `roamkey/src/update/`，服务主循环只做转发；安装步骤与网络、界面互不依赖，便于分开测试。

## 实施编排

共用类型和函数签名由主会话先写好，之后按文件归属分给子代理，互不改对方的文件：

| 工作包 | 文件 | 依赖 |
|---|---|---|
| A 新版信息与下载 | `update/feed.rs`、`fetch.rs`、`store.rs`、`examples/update_feed.rs` | 骨架 |
| B 安装与恢复 | `update/install*`、`main.rs` 入口、安装程序与打包脚本 | 骨架 |
| C 协调与接线 | `update/local.rs`、`group_run.rs`、`updater.rs`、`service.rs`、`config.rs` 等 | 骨架；完成后与 A、B 汇合 |
| D 界面 | `roamkey-gtk`、英文与简体中文 | 骨架 |
| E 其余 16 种语言 | `roamkey-i18n/locales` | D |
| F 发版脚本与文档 | `scripts/release-update.py` 等、说明文档 | A 的签名工具 |

官网文案（FR-034）按需求随新版一起上线，不在本次改动里，留到发版时做，位置列在交接说明。

主会话负责审查、集成、实测、验收记录和提交。完成后由没有参与开发的子代理只读复核。同目录其他任务未提交的改动（`input-emulation`、012 号文档、`docs/handoff` 里已有的改动）一律不动。编译使用独立目录 `target/rk015*`。
