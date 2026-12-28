<!-- xanto-handoff:begin task=3581db84-8728-4014-996e-2fd7f9d18efd -->
# 交接说明：同步 RoamKey 项目名称与 GitHub 仓库并提交代码

- 更新时间：2026-12-27
- 涉及的仓库与分支：`/Volumes/Data/workspace/tool/mousehop`，`fix/macos-stale-modifiers-double-click`
- GitHub 远程：`https://xanto-ai@github.com/xanto-ai/roamkey.git`

## 结论与背景

- 目标项目名确认为 `roamkey`，代码内已有的 `roamkey` 包名、目录和应用标识保持不变。
- Git 远程 `fork` 已切换到 `xanto-ai/roamkey`。
- 工作区根目录由平台固定为 `/Volumes/Data/workspace/tool/mousehop`，本轮未改动物理路径。
- 当前分支已有的最新代码改动会一并提交。

## 改动范围

- 仓库 `/Volumes/Data/workspace/tool/mousehop` 的未提交源代码、测试、规格文档和交接文档。
- Git 远程配置中的 `fork` 地址改为 `xanto-ai/roamkey`。
- 未纳入 `.xanto/` 本地平台元数据。

## 需要你动手的事项

- 若要把本机工作区物理目录从 `mousehop` 改成 `roamkey`，需要在平台外关闭当前工作区后移动目录，再重新打开。当前执行环境未执行此操作。
- 若远程推送提示认证失败，请在 GitHub 凭据管理器中为 `xanto-ai/roamkey` 配置已有访问凭据。

## 上线步骤

1. 在 `/Volumes/Data/workspace/tool/mousehop` 检查提交记录和工作区状态。
2. 执行 `git push -u fork fix/macos-stale-modifiers-double-click`，将提交推送到 `xanto-ai/roamkey`。
3. 在 GitHub 仓库确认分支和最新提交可见。

## 怎么验证

- `git remote -v` 应显示 `fork` 指向 `https://xanto-ai@github.com/xanto-ai/roamkey.git`。
- `cargo metadata --no-deps --format-version 1` 应列出 `roamkey` 系列包。
- `git status --short --branch` 应显示工作区干净。

## 怎么退回去

- 本地远程地址可执行 `git remote set-url fork https://xanto-ai@github.com/xanto-ai/mousehop.git` 恢复。
- 代码提交可用 `git revert <提交号>` 回退。已经推送到远程的提交仍会保留历史记录。
- 物理目录移动属于工作区外操作，移动前应保留完整备份。

## 关键决定

- 采用 `roamkey` 作为项目和远程仓库名称，因为用户已明确补充该名称。
- 保留平台固定的工作区路径，避免切换工作区或创建额外 worktree。
- 不提交 `.xanto/`，因为它是本地平台元数据，不是项目源码。

## 风险与未完成

- 本轮尚未验证远程推送是否成功，推送需要当前环境具备 GitHub 写入凭据。
- 工作区物理目录仍名为 `mousehop`，代码仓库内部项目目录和包名为 `roamkey`。

## 证据

- `cargo metadata --no-deps --format-version 1` 已成功返回 9 个 `roamkey` 系列包。
- `git diff --check` 已通过。
- `git remote -v` 已显示 `fork` 指向 `xanto-ai/roamkey`。
<!-- xanto-handoff:end -->
