# Implementation Plan: 按键不丢失

**Branch**: `fix/macos-stale-modifiers-double-click`（当前分支） | **Date**: 2026-12-24 | **Spec**: [spec.md](spec.md) | **Design**: [design.md](design.md)

## Summary

控制期间的全部输入进入一条有编号的队列，目标端执行后才确认，未确认的随每个包重发并由定时器补发。进入、离开、跨到第三台、断线 5 秒内重连都沿用同一条队列；确实送不到时把控制权还给主控机，并提示几次按键没有送到。

## Technical Context

**Language/Version**: Rust（工作区现有工具链） | **Primary Dependencies**: tokio、webrtc-dtls（均已有，不新增）

**Storage**: 无 | **Testing**: cargo test（含可设种子的模拟链路）、本机多实例与两台真机的隔离联测

**Target Platform**: macOS、Windows、Linux

**Performance Goals**: spec SC-001–SC-005

**Constraints**: 单包不超过 1200 字节；单线程事件循环，不得阻塞；与 0.19.1 及更早版本混用时行为不变

## Constitution Check

| 原则 | 结论 |
|---|---|
| 只做被要求的事 | 通过。只含 FR-001–FR-012；无线网络优先级（design 第 9 节第 3 步）是可选项，不做 |
| 不同系统分别对待 | 通过。连发控制、监听收尾、按键状态核对按系统分别写明，未实测的如实标注 |
| 数据通路不绕行 | 通过。协议只追加事件与能力位，主版本不变，旧版本不受影响 |
| 条件编译收紧 | 通过。平台代码留在现有后端模块 |
| 异步不阻塞 | 通过。状态机不做收发，由现有事件循环驱动 |
| 文档同步 | 通过。`docs/GUIDE.md`、`DOC.md`、CHANGELOG 同步 |

设计完成后复查（2026-12-24）：结论不变。

## Project Structure

```text
roamkey-proto/src/lib.rs                     能力位 1<<8，事件 38–40 与编解码（L7-01、L7-02）
roamkey/src/reliable_input.rs                新增：发送与接收状态机、模拟链路测试（L7-03、L7-04）
roamkey/src/lib.rs                           声明新模块
roamkey/src/capture.rs                       主控端接线：入队、补发、断线续接、离开收尾、交还与计数
roamkey/src/emulation.rs                     目标端接线：按序执行、确认、续接、排空
roamkey/src/connect.rs                       变长帧解码、断线后立即重拨、确认事件放行
roamkey/src/listen.rs                        变长帧解码
roamkey/src/service.rs                       未送达通知、续接后恢复返回边
roamkey/src/notify.rs                        通知文字（L7-08）
input-emulation/src/lib.rs                   按键租约、执行结果如实返回、日志去键名（L7-05）
input-emulation/src/macos.rs                 连发受租约控制
input-emulation/src/windows.rs               连发受租约控制
input-capture/src/lib.rs                     停止标记、系统连发过滤、按键状态核对（L7-06、L7-07）
input-capture/src/macos.rs                   停止标记、按键状态查询
input-capture/src/windows/event_thread.rs    停止标记
roamkey-i18n/locales/<18 种语言>/notify.ftl   L7-08 文案
docs/GUIDE.md  DOC.md  roamkey/CHANGELOG.md  说明与变更记录
```

## 实施编排

- `input-emulation` 由同一目录里的另一会话（mousehop-1a，任务“按一次删除却连续删除”）按 L7-05 完成并先行提交；本任务只调用它的接口。
- 协议与状态机一个子代理；`input-capture` 一个子代理；两者文件独立，可并行。
- 主控端与目标端接线相互咬合，在前两者完成后由一个子代理串行完成。
- 18 种语言文案与文档由另一个子代理并行完成。
- 主会话：审查、联测、验收、提交；完成后由未参与实施的子代理复核。
- 同目录其他任务的未提交改动一律不动；提交时只暂存本任务的改动块。编译使用独立的 `target/rk007`。

## 2026-12-26 临时诊断

在接收端单独运行 `scripts/diagnose-macos-focus.swift`，只读观察已安装的两个应用。单文件包含自检，由主会话独立完成，不并行修改同一文件。独立日志不经过原有汇总，应用、输入协议、配置及打包均保持原状。

## 2026-12-27 主控机临时诊断

- 托管推导：复用已有调试日志过滤和轮转，主控端按约 100 毫秒观察安全输入，变化即报，约每秒汇总。回调只更新计数，发送统计按现有可靠队列编号计算。过渡窗口标明前后交接。编排由主会话串行完成，避免改动同一条输入路径时口径不一致。
- `input-capture/src/lib.rs` 声明仅 macOS 可用的诊断模块。
- `input-capture/src/macos_diagnostics.rs` 提供回调计数、采样与变化判断。
- `input-capture/src/macos.rs` 记录回调分支与交给通道的结果。
- `roamkey/src/reliable_input.rs` 只读计算可靠按下的累计进度。
- `roamkey/src/capture.rs` 在现有定时器汇总当前交接。
- `scripts/diagnose-macos-routing.py` 供旧版旁路观察，定时读取系统安全输入、监听状态和现有交接日志，不另设键盘监听。
- `DOC.md` 说明启动、停止、字段与局限。两种方式独立使用。主控机实际启动与应用升级分别核对授权。
