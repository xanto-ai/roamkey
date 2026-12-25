# Implementation Plan: 大段文字剪贴板同步

**Branch**: `fix/macos-stale-modifiers-double-click`（当前分支） | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)

## Summary

短文字不变。超过单包上限的文字先发一张小通告，对方立即经现有 TLS/TCP 文件通道取回，校验后写入剪贴板并按原规则转发。上限 100 MiB；所有送不到的情况都有通知。

## Technical Context

**Language/Version**: Rust（工作区现有工具链） | **Primary Dependencies**: tokio、tokio-rustls、sha2、arboard（均已有，不新增）

**Storage**: 无 | **Testing**: cargo test，外加本机多实例联测 | **Target Platform**: macOS、Windows、Linux

**Performance Goals / Constraints**: spec SC-001–SC-003；服务主循环是单线程，不得扫描或复制大段正文

## Constitution Check

项目没有单独的宪章；按 `AGENTS.md`：范围只限本次、不为新平台加空桩、公共行为变化同步使用手册。通过。

## Project Structure

```text
roamkey-proto/src/lib.rs                     L6-01 L6-02 L6-03
input-capture/src/clipboard.rs               变化标记；写入登记可在主循环之外进行
input-emulation/src/clipboard.rs             锁内核对后写入（L6-06）
roamkey/src/file_transfer/text.rs            新增：当前长文字、取回、服务端应答、写入
roamkey/src/file_transfer/mod.rs             接线：请求号、推送、事件、撤销
roamkey/src/file_transfer/drag.rs            测试接线
roamkey/src/file_transfer/failure.rs         大小格式化函数共用
roamkey-ipc/src/lib.rs                       DesktopNotice 注释
roamkey/src/client.rs                        发送开关按内容类型
roamkey/src/emulation.rs                     收发开关、按能力位筛选入站对端
roamkey/src/service.rs                       通告、转发、补发、作废、通知
roamkey/src/notify.rs                        测试日志类别；Linux 通知交给界面
roamkey-gtk/src/lib.rs                       Linux 显示 DesktopNotice
roamkey-i18n/locales/<18 种语言>/notify.ftl   L6-08 文案
docs/GUIDE.md                                剪贴板说明与限制（使用手册，2026-12-22 由另一任务从 README.md 拆出）
roamkey/CHANGELOG.md                         变更记录
```

## 实施编排

- 核心代码（上面除文案与文档外的全部）相互咬合，由一个子代理串行完成。
- 18 种语言文案与 docs/GUIDE.md、CHANGELOG 文件独立，由另一个子代理并行完成。
- 主会话：审查、联测、验收、文档状态。
- 同一目录里另有任务在改壁纸相关文件（`roamkey/src/wallpaper*`、`specs/003*`、图标等），一律不碰；`README.md` 不再改动；`docs/GUIDE.md`、`CHANGELOG.md` 只加自己的段落。
