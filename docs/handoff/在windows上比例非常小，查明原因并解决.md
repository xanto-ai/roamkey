<!-- xanto-handoff:begin task=37b5ec9d-cd44-4611-9b99-92a45d789e84 -->
# 交接说明：修复漫键在 Windows 上界面过小的问题

- 更新时间：2026-12-27 01:25
- 涉及的仓库与分支：mousehop（fix/macos-stale-modifiers-double-click）
- 尚未说明的改动：1 项
- 改动记录：完整
- 文件名沿用任务最初的名称，与上面的任务名称不同

## 尚未说明的改动（1 项）

以下改动在正文里还没有提到：写明它们，或列为「无需动作」并写明理由。

- 配置项：`target.cfg(windows).dependencies.windows.features`（`roamkey-gtk/Cargo.toml`）（mousehop）
<!-- xanto-handoff:end -->

# 漫键 Windows 界面比例修复

## 结论与背景

- 旧版 0.19.1 的 GTK 4.24.2 在 Windows 上将 150% 缩放按 1 倍处理。截图比例与之吻合，现场版本和系统设置未知。已修正界面启动逻辑，未发布，Windows 桌面效果未验证。

## 改动范围

- 仓库 `/Volumes/Data/workspace/tool/mousehop`，分支 `fix/macos-stale-modifiers-double-click`，基线 `ce8042d0b98f49b6c59933306ff0ea6caa4d69d7`。改动留在工作区。
- `@mousehop:roamkey-gtk/Cargo.toml`、`@mousehop:roamkey-gtk/src/lib.rs`、`@mousehop:roamkey-gtk/src/windows_dpi.rs` 处理 Windows 图形界面的缩放。保留原有托盘改动。
- `@mousehop:specs/002-host-home-discovery/` 记录 D03、R22、T116–T120 和验收结果。交叉构建和日志使用本机临时目录，没有修改 Windows 设备或服务器。

## 需要你动手的事项

- 无需额外配置。界面进程仅在适用时临时设置非密钥环境变量 `GDK_WIN32_DISABLE_HIDPI=1`，让系统缩放整窗，初始化返回时清除。默认缺省，各环境均无需填写。已有缩放覆盖保持原样。
- 完成实机验收需在可操作的 Windows 测试桌面运行含修复的构建。未实测前无法确认清晰度及点击位置。

## 上线步骤

1. 未验证。获得发布授权后，在上述仓库按 `@mousehop:RELEASING.md` 的 Windows 流程生成并核对签名安装包。
2. 未验证。先在 Windows 测试机退出旧版、安装新版，启动后核对界面。退出会短暂中断共享，验收通过后再按授权发布。

## 怎么验证

- 未验证。在 Windows 重新启动应用，分别检查 100%、125%、150%、175%、200% 缩放。150% 时被控页正常宽度约 600 物理像素，壁纸约 294 物理像素。逐项操作参见 `@mousehop:specs/002-host-home-discovery/acceptance.md` 第 17 节。

## 怎么退回去

- 未验证。仅撤回上述三个代码文件中的 D03 改动，保留同一文件内已有的托盘模块，重新构建。无持久数据迁移，回退后分数缩放问题可能再次出现。

## 关键决定

- 仅对 GTK 4.24 及更早的 GTK 4 版本在系统分数缩放下使用 Windows 整窗缩放。保留原有逻辑尺寸、整数倍绘制和独立后台服务。

## 风险与未完成

- Windows 位图缩放可能使小字稍模糊。多屏和运行中切换缩放未实测。截图设备的版本、兼容性设置及系统倍率未知。

## 证据

- 本机工作区测试 1846 项通过、2 项忽略，中文三页布局通过。Windows x64 主程序与测试程序交叉链接通过，未在 Windows 运行。完整检查记录见 `@mousehop:specs/002-host-home-discovery/acceptance.md` 第 17 节。

## 人工补充
