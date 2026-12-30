# Tasks: 点一下，所有电脑一起升级

**Input**: `spec.md`、`plan.md`、`research.md`、`data-model.md`、`contracts/interfaces.md`

**状态记录**：2026-12-25 生成。自检：实现任务 82 条，与 plan 清单逐一对应；验收条件 32 条各出现一次（V01 至 V32）；没有通配符。T071 至 T082 是实现中补列的文件，按阶段插入，所以编号不连续。阶段 8 是用户提供 Gitee 账号后增加的，编号从 T083、V37 起。完成情况以每行的勾选和“状态”为准，实测经过写在 `acceptance.md`。

路径省略 `roamkey/src/update/` 时写作 `update/`。

实现任务的状态（2026-12-25）：T001 至 T082 都已写好，并通过 V35 的质量门。其中 Windows 专用的 T020、T022、T064 只确认了能编译或通过语法检查，没有在 Windows 上运行。

## 阶段 1：公共部分

- [x] T001 事件 41、42 的编解码与测试 `roamkey-proto/src/update.rs`（U01）
- [x] T002 能力位、事件编号 `roamkey-proto/src/lib.rs`（U01）
- [x] T003 共用取值与快照 `roamkey-ipc/src/update.rs`（U03、U04）
- [x] T004 界面事件与请求 `roamkey-ipc/src/lib.rs`（U04）
- [x] T005 依赖与 `update-test` 开关 `roamkey/Cargo.toml`
- [x] T082 依赖锁定 `Cargo.lock`
- [x] T006 声明模块 `roamkey/src/lib.rs`
- [x] T007 模块入口 `roamkey/src/update.rs`
- [x] T008 版本号 `update/version.rs`
- [x] T009 公钥与地址 `update/keys.rs`
- [x] T010 新事件编解码 `roamkey/src/connect.rs`（U02）
- [x] T011 新事件编解码 `roamkey/src/listen.rs`（U02）
- [x] T012 新事件放行 `roamkey/src/capture.rs`（U02）
- [x] T013 新事件放行 `roamkey/src/emulation.rs`（U02）

## 阶段 2：US1 单台升级、US3 出错恢复（P1）

- [x] T014 [P] [US1] 新版信息的验签与读取 `update/feed.rs`（U05）
- [x] T015 [P] [US1] 取信息与下载 `update/fetch.rs`（U06、U07）
- [x] T016 [P] [US1] 本机状态与升级记录 `update/store.rs`（D03、D04）
- [x] T017 [P] [US3] 安装的公共部分 `update/install.rs`（U08、U09）
- [x] T018 [P] [US3] 安装记录 `update/install/journal.rs`（D05）
- [x] T019 [P] [US3] macOS 替换与恢复 `update/install/macos.rs`（T05）
- [x] T020 [P] [US3] Windows 替换与恢复 `update/install/windows.rs`（T06）
- [x] T072 [US3] Windows 两次改名的步骤，其他系统上也能测 `update/install/folders.rs`（T06）
- [x] T073 [US3] 安装与恢复的测试 `update/install/tests.rs`
- [x] T021 [US3] 替换步骤的入口、界面进程号 `roamkey/src/main.rs`（U08）
- [x] T022 [US3] 安装程序支持 `/STAGE` `scripts/packaging/windows-installer.nsi`（T06）
- [x] T023 [US1] 本机的准备与安装 `update/local.rs`
- [x] T024 [US1] 两个设置键 `roamkey/src/config.rs`（D06）
- [x] T025 [US1] 与服务连接 `update/updater.rs`
- [x] T026 [US1] 服务主循环接线 `roamkey/src/service.rs`
- [x] T071 [US2] 只读查询组里的电脑和所属主控端 `roamkey/src/group.rs`

## 阶段 3：US2 整组升级（P1）

- [x] T027 [US2] 整组协调状态机 `update/group_run.rs`（U10）
- [x] T028 [US2] 是否正在传文件 `roamkey/src/file_transfer/mod.rs`

## 阶段 4：界面与文字（US1、US2、US4）

- [x] T029 [US1] 升级卡片 `roamkey-gtk/src/update_card.rs`（U12）
- [x] T030 [US1] 放置卡片 `roamkey-gtk/src/main_window.rs`
- [x] T031 [US1] 卡片位置 `roamkey-gtk/resources/main_window.ui`
- [x] T032 [US1] 卡片样式 `roamkey-gtk/resources/style.css`
- [x] T033 [US1] 事件处理与退出 `roamkey-gtk/src/lib.rs`
- [x] T034 [US4] 设置里的开关与按钮 `roamkey-gtk/src/window.rs`
- [x] T035 [US4] 同上的布局 `roamkey-gtk/resources/window.ui`
- [x] T036 [US4] 系统通知 `roamkey/src/notify.rs`
- [x] T037 [US1] 各状态截图 `roamkey-gtk/examples/ui_snapshot.rs`
- [x] T038 [US1] 按钮与请求的自检 `roamkey-gtk/examples/ui_selftest.rs`
- [x] T074 [US1] 卡片显示什么、给哪些按钮 `roamkey-gtk/src/update_card/model.rs`（U12）
- [x] T075 [US1] 按钮放不下时换行 `roamkey-gtk/src/update_card/wrap_box.rs`
- [x] T076 [US1] 界面字段 `roamkey-gtk/src/main_window/imp.rs`
- [x] T077 [US4] 界面字段 `roamkey-gtk/src/window/imp.rs`
- [x] T078 `update-test` 开关传到界面 `roamkey-gtk/Cargo.toml`
- [x] T079 测试构建不申请系统权限 `roamkey-gtk/src/macos_privacy.rs`
- [x] T039 新语言文件接入 `roamkey-i18n/src/lib.rs`
- [x] T040 语言检查 `roamkey-i18n/src/checks.rs`
- [x] T041 [P] `roamkey-i18n/locales/en/update.ftl`
- [x] T042 [P] `roamkey-i18n/locales/zh-Hans/update.ftl`
- [x] T043 [P] `roamkey-i18n/locales/zh-Hant/update.ftl`
- [x] T044 [P] `roamkey-i18n/locales/es/update.ftl`
- [x] T045 [P] `roamkey-i18n/locales/ar/update.ftl`
- [x] T046 [P] `roamkey-i18n/locales/id/update.ftl`
- [x] T047 [P] `roamkey-i18n/locales/pt-BR/update.ftl`
- [x] T048 [P] `roamkey-i18n/locales/fr/update.ftl`
- [x] T049 [P] `roamkey-i18n/locales/ja/update.ftl`
- [x] T050 [P] `roamkey-i18n/locales/ru/update.ftl`
- [x] T051 [P] `roamkey-i18n/locales/de/update.ftl`
- [x] T052 [P] `roamkey-i18n/locales/it/update.ftl`
- [x] T053 [P] `roamkey-i18n/locales/nl/update.ftl`
- [x] T054 [P] `roamkey-i18n/locales/pl/update.ftl`
- [x] T055 [P] `roamkey-i18n/locales/tr/update.ftl`
- [x] T056 [P] `roamkey-i18n/locales/vi/update.ftl`
- [x] T057 [P] `roamkey-i18n/locales/ko/update.ftl`
- [x] T058 [P] `roamkey-i18n/locales/hi/update.ftl`

## 阶段 5：US5 发版、US6 多个下载点

- [x] T059 [US5] 生成密钥、签名、验签 `roamkey/examples/update_feed.rs`（U11）
- [x] T060 [US5] 发版脚本 `scripts/release-update.py`（U11）
- [x] T061 [US5] 发版脚本的测试 `scripts/test-release-update.py`
- [x] T062 [US6] 下载点 `scripts/packaging/update-channels.json`
- [x] T063 [US5] 正式打包前检查公钥 `scripts/package-macos.sh`
- [x] T064 [US5] 正式打包前检查公钥 `scripts/package-windows.sh`
- [x] T080 本机真实演练 `scripts/test-update-macos.py`
- [x] T081 测试实例可带演练用的变量 `scripts/dev-instance.sh`

## 阶段 6：文档

- [x] T065 [P] `README.md`
- [x] T066 [P] `docs/readme/README.zh-CN.md`
- [x] T067 [P] `docs/GUIDE.md`
- [x] T068 [P] `DOC.md`
- [x] T069 [P] `RELEASING.md`
- [x] T070 [P] `roamkey/CHANGELOG.md`

## 阶段 7：验证

“编号”是用户故事与验收条件，如 US1-2 是 User Story 1 第 2 条。测试代码随所在文件编写，这里只记验收。

- [ ] V01 US1-1 旧版启动后出现提示。状态（2026-12-25）：部分通过，后台与窗口分别通过；还差真实后台加真实窗口一起出现提示的画面
- [ ] V02 US1-2 点升级，看到进度，自动重新打开且版本是新版。状态（2026-12-25）：部分通过，演练通过；还差从正式版升级
- [ ] V03 US1-3 设置、接入关系、排列不变。状态（2026-12-25）：部分通过，配置、证书、排列通过；还差真实的旧版本和开机启动
- [x] V04 US1-4 不点就不下载、不安装。状态（2026-12-25）：通过
- [x] V05 US1-5 已是最新或没有网络时不打扰。状态（2026-12-25）：通过
- [ ] V06 US2-1 主控端点一次，两台都升好并重新连接。状态（2026-12-25）：部分通过，在一台 Mac 上通过；还差两台真实电脑和 Windows 被控端
- [ ] V07 US2-2 准备期间键鼠、剪贴板、文件照常。状态（2026-12-25）：部分通过，键鼠通过；还差升级时的剪贴板和文件传输
- [x] V08 US2-3 倒数 10 秒，可以取消。状态（2026-12-25）：通过
- [ ] V09 US2-4 传文件时等待。状态（2026-12-25）：部分通过，自动测试通过；还差真实传文件时升级
- [x] V10 US2-5 有一台失败时停下并给三个选择。状态（2026-12-25）：通过
- [x] V11 US2-6 不在线的点击前可见，回来后可补升。状态（2026-12-25）：通过
- [ ] V12 US2-7 需要手动升级的点击前可见。状态（2026-12-25）：部分通过，自动测试通过；还差真实的 Linux 电脑和 0.19.2
- [x] V13 US2-8 被控端引导到主控端。状态（2026-12-25）：通过
- [ ] V14 US2-9 主控端不在线时可单独升级。状态（2026-12-25）：部分通过，自动测试通过；还差单独演练
- [x] V15 US2-10 不是自己主控端的要求不执行。状态（2026-12-25）：通过
- [ ] V16 US3-1 安装包或新版信息被改过时拒绝。状态（2026-12-25）：部分通过，在 Mac 上通过；Windows 的签名核对没有运行过
- [x] V17 US3-2 旧版伪装成新版时不提示、不安装。状态（2026-12-25）：通过
- [ ] V18 US3-3 空间或权限不足时提前停下。状态（2026-12-25）：部分通过，自动测试通过；还差真的占满磁盘再升级
- [ ] V19 US3-4 新版打不开时恢复旧版。状态（2026-12-25）：部分通过，在 Mac 上通过；Windows 没有运行过
- [x] V20 US3-5 一台恢复旧版时主控端写明并可重试。状态（2026-12-25）：通过
- [x] V21 US4-1 关闭自动检查后不再请求。状态（2026-12-25）：通过
- [x] V22 US4-2 手动检查的三种结果。状态（2026-12-25）：通过
- [x] V23 US4-3 不再提醒某个版本。状态（2026-12-25）：通过
- [ ] V24 US4-4 窗口没打开时每个版本最多一次系统通知。状态（2026-12-25）：部分通过，通知程序用替身，每个版本一次；还差真实的系统通知
- [ ] V25 US5-1 各下载点核对一致后才生效。状态（2026-12-25）：部分通过，安装包的上传与核对已对真实的 GitHub（只读）和 Gitee 通过；还差真实发布新版信息
- [ ] V26 US5-2 不一致时停下并指明是哪一处。状态（2026-12-25）：部分通过，对假服务器通过；还差真实地址
- [ ] V27 US5-3 撤下后不再提示、不能开始安装。状态（2026-12-25）：部分通过，对假服务器通过；还差真实地址
- [ ] V28 US5-4 没有 Gitee 也能发布。状态（2026-12-25）：部分通过，对假服务器通过；还差真实的 GitHub 和 roamkey.ai
- [ ] V29 US6-1 试速后选较快的下载点。状态（2026-12-25）：部分通过，对假服务器通过，两个真实地址都能下载；还差国内直连
- [ ] V30 US6-2 中断后换另一个继续。状态（2026-12-25）：部分通过，下载中途断开对假服务器通过；真实地址只试过其中一个一开始就不可用
- [ ] V31 US6-3 GitHub 打不开时用 roamkey.ai。状态（2026-12-25）：部分通过，对假服务器通过；还差真实屏蔽 GitHub
- [x] V32 US6-4 每天检查时不访问 Gitee。状态（2026-12-25）：通过；2026-12-30 需求改了，由 V42 代替
- [ ] V33 SC-002 倒数结束到恢复可用的耗时实测。状态（2026-12-25）：部分通过，同一台 Mac 上 13.4 至 21.0 秒；还差两台真实电脑和 Windows
- [ ] V34 SC-007 与 FR-034：18 种语言齐全，说明文档一致。状态（2026-12-25）：部分通过，18 种语言和仓库内文档通过；还差官网文案，按需求随新版一起改
- [x] V35 质量门：`cargo fmt`、`cargo clippy --workspace --all-targets --all-features`、`cargo test --workspace`。状态（2026-12-25）：通过
- [x] V36 没有参与开发的子代理只读复核。状态（2026-12-25）：已完成，结论见 `acceptance.md` 第 7 节

## 阶段 8：接通 Gitee

- [x] T083 [US5] Gitee 上没有该仓库或该版本的标签时在上传前停下 `scripts/release-update.py`
- [x] T084 [US5] 假服务器按真实 Gitee 的行为处理标签，并补测试 `scripts/test-release-update.py`
- [x] T085 [US6] 填写仓库并启用 `scripts/packaging/update-channels.json`
- [x] T086 [US5] 每次发版怎样同步到 Gitee `RELEASING.md`
- [x] T087 [US6] 写明会从 gitee.com 下载 `docs/GUIDE.md`
- [x] V37 公开仓库建好，不登录能访问，源码与 GitHub 公开版一致。状态（2026-12-25）：通过
- [x] V38 0.19.2 的两个安装包已在 Gitee，与 GitHub 上的逐个一致。状态（2026-12-25）：通过
- [x] V39 FR-032 清理只删旧版的安装包，读不到新版信息时不删。状态（2026-12-25）：通过，在临时的私有仓库里真实删除过
- [x] V40 漫键的下载代码能从真实 Gitee 下载。状态（2026-12-25）：通过，不含国内直连
- [x] V41 没有参与开发的子代理只读复核。状态（2026-12-25）：已完成，结论见 `acceptance.md` 第 8 节末尾

## 阶段 9：检查新版也按网络选 GitHub 或 Gitee（2026-12-30）

- [x] T088 [US6] 检查新版时也问 Gitee，并补测试 `roamkey/src/update/keys.rs`、`roamkey/src/update/fetch.rs`
- [x] T089 [US5] 发布和撤下时也替换 Gitee 上的新版信息，并补测试 `scripts/release-update.py`、`scripts/packaging/update-channels.json`、`scripts/test-release-update.py`
- [x] T090 [US6] 界面里写明会访问 Gitee，18 种语言 `roamkey-i18n/locales/*/update.ftl`、`roamkey-i18n/src/checks.rs`、`roamkey-gtk/examples/ui_selftest.rs`
- [x] T091 [US6] 说明文档 `docs/GUIDE.md`、`DOC.md`、`RELEASING.md`、`roamkey/CHANGELOG.md`
- [x] V42 US6-3、US6-4 只有一个网站能访问时也能查到并下载。状态（2026-12-30）：通过，对假服务器屏蔽任意一个，对真实网站逐个单独试；没有在真的屏蔽了 GitHub 的网络里装过
- [x] V43 US5-1 新版信息发布到真实的 Gitee 并读回核对。状态（2026-12-30）：通过，内容是已发布的第 3 号

## 依赖与顺序

- 阶段 1 先完成。阶段 2 的 T014 至 T022 可并行；T023 至 T028 依赖它们的函数签名，集成时才依赖实现。
- 阶段 4 只依赖 T003、T004；T043 至 T058 依赖 T041。
- 阶段 5 的 T060 依赖 T059；阶段 7 依赖全部实现。
