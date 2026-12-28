<!-- xanto-handoff:begin task=0ef328a2-4920-4b52-94fc-2712da55a7aa -->
# 交接说明：修复 Windows 11 折叠区 RoamKey 托盘图标空白

- 更新时间：2026-12-26 00:27
- 涉及的仓库与分支：mousehop（fix/macos-stale-modifiers-double-click）
- 尚未说明的改动：0 项
- 改动记录：完整
- 文件名沿用任务最初的名称，与上面的任务名称不同
<!-- xanto-handoff:end -->

# Windows 11 通知区的 RoamKey 图标空白

## 结论与背景

- 现有 0.19.1 安装包未包含托盘所需的 SVG 加载器。旧程序在图像加载失败时仍注册一个没有图形的入口。现已把原标志的透明模板嵌入程序，沿用黑白主题切换，并在创建图标失败时保留主窗口。
- 修复已写入源代码，用户机器上的程序没有更新。现场使用的版本未知。

## 改动范围

- 仓库 `/Volumes/Data/workspace/tool/mousehop`，分支 `fix/macos-stale-modifiers-double-click`，基线 `ce8042d0b98f49b6c59933306ff0ea6caa4d69d7`。
- `@mousehop:roamkey-gtk/src/windows_tray.rs`、`@mousehop:roamkey-gtk/src/windows_tray_icon.rs`、`@mousehop:roamkey-gtk/src/lib.rs` 处理渲染、注册、测试与条件编译。
- `@mousehop:roamkey-gtk/resources/icons/roamkey-tray.png` 是从 `@mousehop:roamkey-gtk/resources/icons/roamkey-tray.svg` 生成的模板，SVG 仅更新了维护说明。缺陷与验证记录在 `@mousehop:specs/001-default-on-sharing/`。
- 没有改动服务器、远程仓库或 Windows 机器。

## 需要你动手的事项

- 配置无需动作。没有新增或修改应用配置、密钥、用户数据或环境变量。旧安装版需升级到含修复的版本才会生效。
- 如要完成桌面验收，需提供可操作的 Windows 11 测试桌面，或在测试设备上按下列步骤核对。

## 上线步骤

1. 未验证。发布人员获授权后在上述仓库根目录按 `@mousehop:RELEASING.md` 的 Windows 流程构建并检查安装包，应得到含修复的安装文件。
2. 未验证。在 Windows 11 测试设备保存工作后退出旧版，运行新安装程序并启动 RoamKey，应能在通知区找到图标。升级期间键鼠共享会中断。

## 怎么验证

- 未验证。在 Windows 11 把 RoamKey 放进隐藏图标区，关闭主窗口后点击任务栏向上箭头，应能看见标志，悬停应显示 RoamKey。
- 未验证。切换 Windows 系统浅色与深色模式，图标应分别为黑色与白色。左键应能恢复或隐藏窗口，右键应出现打开和退出选项。

## 怎么退回去

- 未验证。发布前只撤销本次修复对应的文件改动。发布后可在测试设备退出应用并安装原版，空白问题可能重现。本次没有数据迁移。

## 关键决定

- 嵌入从现有标志生成的 64 像素 PNG，避免依赖设备上额外安装的 SVG 插件。后续改标志时按 `@mousehop:roamkey-gtk/src/windows_tray_icon.rs` 中的命令同步导出。

## 风险与未完成

- 实测环境是 macOS，未连接 Windows 11 桌面，未上线。原生图标和托盘交互的最终表现待验证。

## 证据

- `@mousehop:specs/001-default-on-sharing/acceptance.md` 第 13 节记录了旧包检查、禁用插件的对照实验、双主题六种尺寸的像素测试、无托盘启动判断。
- Windows x64 主程序与测试程序已交叉链接，主程序中完整 PNG 模板匹配 1 次。工作区测试通过 1844 项，忽略 2 项。本机工作区构建、格式与静态检查通过。

## 人工补充
