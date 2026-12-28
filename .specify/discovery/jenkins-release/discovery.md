# 产品与行业研究：用 Jenkins 完成漫键的整套发布

> 用户对需求的确认以 `specs/016-jenkins-release/spec.md` 的“需求确认”为准，目前尚未确认。

## 原始目标与本轮范围

- 用户原始需求（2026-12-26）：
  1. 「/Users/liuhonglei/workspace/ai/xanto-ai看下这个项目的发布逻辑 为啥不要手动密钥」
  2. 「漫键 也通过 jenkons做完整发布流水线 密钥也放过去」
- 研究标识：jenkins-release；日期：2026-12-26（美东时间）
- 对应 spec：`specs/016-jenkins-release/spec.md`
- 已有决定：`.specify/discovery/group-auto-update/discovery.md`（015 的 D06 原定密钥放钥匙串加离线备用，由本记录的 D02 取代）
- 本轮托管状态：开启
- 研究疑问：Xanto 怎么保管密钥和发布；现有 Jenkins 能否直接给漫键用；备用密钥放哪；发布前要不要人确认

## 来源与证据

### S01 Xanto 的发布流水线

- 类别：用户提供的项目，`/Users/liuhonglei/workspace/ai/xanto-ai`，提交 `8eba1f7968`，只读
- 事实：
  - 更新签名私钥及密码存在 Jenkins 凭据库，流水线 `ci/jenkins/Jenkinsfile.xanto-packaging-test-release` 自动取用；公钥在 `packages/desktop-electron/package.json`。
  - 先发“测试候选”，再由单独的任务提升为正式版，不重新打包。
  - Windows 签名依赖打包机桌面上已登录的签名软件，开始前会检查。
  - 官方源是两处对象存储，GitHub 只作备份。

### S02 现有的 Jenkins

- 类别：用户的线上环境，2026-12-26 只读查询，没有做任何改动
- 事实：
  - 版本 2.541.3；Mac（Apple 芯片）和 Windows 打包机在线且空闲；查询期间多次连接超时，网络不稳定。
  - 权限策略是“登录后可以做任何事”，使用 Jenkins 自己的账号。
  - 同一套 Jenkins 还为 Xanto、首茂办公等产品打包，并连着十多台员工电脑。
  - 首茂办公已有先例：独立文件夹，文件夹内有自己的签名密钥，另有 Mac 签名身份、公证配置名和 Windows 证书选择等凭据，与其他产品共用两台打包机。
- 限制：没有读取任何凭据的明文，也没有登录打包机。漫键需要的编译软件是否齐全还不知道，开发时先查。

### S03 Using credentials（Jenkins 官方文档）

- URL：https://www.jenkins.io/doc/book/using/using-credentials/ ，2026-12-26 读取
- 事实：凭据“stored in an encrypted form on the controller”，流水线只按编号引用。
- 限制：该页没有讲文件夹级别的范围；文件夹做法的依据是 S02 的先例。

### S04 Sparkle 文档（Mac 常用的开源升级组件）

- URL：https://sparkle-project.org/documentation/ ，2026-12-26 读取
- 事实：私钥默认放在登录钥匙串，可以导出到另一台机器；钥匙串或系统被抹掉时会丢失；有开发者证书的应用丢了密钥还能换钥。

### S05 Tauri 升级组件文档

- URL：https://v2.tauri.app/plugin/updater/ ，2026-12-26 读取
- 事实：签名“cannot be disabled”；私钥由环境变量提供给流水线；丢失后“you will NOT be able to publish new updates to the users that have the app already installed”。

### S06 Pipeline: Input Step（Jenkins 官方文档）

- URL：https://www.jenkins.io/doc/pipeline/steps/pipeline-input-step/ ，2026-12-26 只读到部分内容
- 事实：“pauses Pipeline execution and allows the user to interact”，可用于发布前确认。限制确认人的用法没有读到，未核实。

### S07 漫键现有的发布做法

- 类别：本仓库 `RELEASING.md`、`scripts/release-update.py`、`scripts/package-macos.sh`、`scripts/package-windows.sh`、`scripts/publish-public.py`、`website/scripts/deploy.sh`、`website/deploy/roamkey.caddy`
- 事实：
  - 两个安装包都在 Mac 上构建，Windows 包的签名要送到 Windows 打包机。
  - 公开源码由脚本从内部提交重建，会去掉内部文档。
  - 官网每次整站替换，新版信息跟着整站走；官网源码不公开，Jenkins 拿不到。

## 候选需求与取舍

| 编号 | 期望结果 | 来源 | 决定 | spec 对应 |
| --- | --- | --- | --- | --- |
| C01 | Jenkins 自动测试、打包、签名、公证 | 用户明确 | 采纳 | US1 |
| C02 | Jenkins 自动发到 GitHub、Gitee、官网并核对 | 用户明确 | 采纳 | US2 |
| C03 | 主密钥放进 Jenkins | 用户明确 | 采纳 | US3 |
| C04 | 备用密钥另存一处 | AI 建议，依据 S04、S05 | 采纳（D02） | US3 |
| C05 | 发布前人工确认一次 | AI 建议，依据 S01 | 采纳（D01） | US2 |
| C06 | 断点续做、撤回、演练 | AI 建议，依据 S01、S02 | 采纳 | US4、FR-021 |
| C07 | 自动发布、测试版通道 | AI 建议 | 否决，本期没有需要 | 不涉及 |
| C08 | 收紧 Jenkins 全局权限 | AI 建议，依据 S02 | 不做，会影响其他产品；如实告知（D06） | Assumptions |

## 澄清与真实决定

以下答案除注明外都是**托管推导**，不是用户答复，确认需求时已逐条向用户说明。

- **D01 发布前要不要人确认**：要，只点一次。依据：发布后全球用户都能看到，且不能收回版本号；S01 也分成候选和正式两步。
- **D02 密钥放哪**：主密钥放 Jenkins（用户明确）；备用密钥放发版人这台 Mac 的钥匙串，不用 U 盘。依据：S04、S05，两把放在一处会一起丢或一起泄露。
- **D03 源码从哪来**：候选阶段放私有仓库，确认后原样推到公开仓库。依据：直接用公开仓库，会在确认前就公开未发布的代码。
- **D04 官网的新版信息**：从整站部署里独立出来，Jenkins 只能替换这一个文件。依据：S07；整站部署需要不公开的官网源码和更大的服务器权限。
- **D05 令牌**：漫键单独用自己的 GitHub 和 Gitee 令牌。依据：Xanto 的令牌权限范围不明，混用会互相影响。令牌要由用户创建，见“缺口”。
- **D06 Jenkins 的权限**：不改全局设置，把风险告诉用户。
- **D07 本次是否发布正式版本**：不发布。做到真实签名的候选版和对测试地址的完整演练为止。

## 交付拆分与 feature 清单

- 拆分判断：单 feature。打包、发布和密钥缺一项就不能完成一次发布。
- 上线授权：未授权。确认需求时一并授权 spec“需求确认”列出的对外操作；正式发版另行授权。
- 起草核对：不适用（单 feature）

### specs/016-jenkins-release 用 Jenkins 完成漫键的整套发布

- 交付顺序：1
- 承载：User Story 1 至 4
- 依赖：`specs/015-group-auto-update`（升级功能与发版脚本，代码已完成）
- 状态：待确认

## 覆盖、缺口与下一步

- 需要用户提供：一个只限漫键仓库的 GitHub 令牌、一个新的 Gitee 令牌，直接填进 Jenkins，不经过聊天。可以在开发期间补，不挡开发和演练前的部分。
- 未核实：Mac 打包机上漫键所需软件是否齐全；流水线总耗时；官网服务器改动的具体方式。
- 下一步：等用户确认需求，再写技术方案并开发。
