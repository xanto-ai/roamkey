# 产品与行业研究：大段文字的跨电脑剪贴板

## 原始目标与本轮范围

- 用户原始需求（2026-12-22）：
  - 「在主设备中的剪贴版，复制了大段字符串，到当前机器，却复制不过来查明原因」
  - 看过原因说明与修复方案后：「彻底修，但是大文字也要很大才行，全网搜索下最佳实践，来决策」
- 研究标识：large-clipboard-text
- 研究日期与时区：2026-12-22，America/New_York
- 对应 feature / spec：`specs/006-large-clipboard-text/spec.md`
- 已有研究与决定：`.specify/discovery/ux-max/discovery.md`（001–005；共享默认全开、文件传输通道、隐私名单仍有效）
- 本轮托管状态：开启
- 本轮疑问：同类产品的文字上限是多少；大段文字用什么通道传；复制时就传还是粘贴时才传；超限与失败怎么告诉用户
- 停止条件：能支撑通道、时机、上限、提示四项取舍即停

## 来源与证据

开源项目均直接读取源码（访问日期 2026-12-22），以下行号以所列提交为准。

### S1 Deskflow（Synergy 的开源上游，v1.27.0，提交 `60385b8`）

- 类别：开源项目。[Settings.cpp](https://github.com/deskflow/deskflow/blob/master/src/lib/common/Settings.cpp)、[Server.cpp](https://github.com/deskflow/deskflow/blob/master/src/lib/server/Server.cpp)、[StreamChunker.cpp](https://github.com/deskflow/deskflow/blob/master/src/lib/deskflow/StreamChunker.cpp)
- 默认上限 3 MiB，可由用户调；走可靠的 TCP 连接，按 512 KiB 分块。
- 超限只写一行日志 `not sending clipboard data, exceeds limit`，没有界面提示。这正是本次用户遇到的那类"静默失败"。

### S2 PowerToys Mouse Without Borders（v0.103，提交 `acdc2a8`）

- 类别：微软产品，开源。[Clipboard.cs](https://github.com/microsoft/PowerToys/blob/main/src/modules/MouseWithoutBorders/App/Core/Clipboard.cs)、[官方文档](https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders)
- 文字先压缩；不超过 1 MiB 立即经 TCP 发出；更大的只发一个"我有大剪贴板"的信号，由对方来取。
- 文件上限 100 MB（文档与源码一致）。传输、出错时用托盘图标和气泡提示用户。
- 文字本身的上限，文档没有写。

### S3 RustDesk（1.5.5；hbb_common 提交 `4aa4ed2`）

- 类别：开源项目。[clipboard.rs](https://github.com/rustdesk/rustdesk/blob/master/src/clipboard.rs)、[compress.rs](https://github.com/rustdesk/hbb_common/blob/main/src/compress.rs)、[bytes_codec.rs](https://github.com/rustdesk/hbb_common/blob/main/src/bytes_codec.rs)
- 复制时就整段发送（zstd 压缩后更小才用压缩）；没有单独的文字上限，受限于解压上限 256 MiB 与单帧约 1 GiB。
- 解压有上限，防止小包膨胀成巨量内存。

### S4 远程桌面剪贴板协议 MS-RDPECLIP

- 类别：行业协议。[Delayed Rendering of Clipboard Data](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-rdpeclip/fa309d1b-8034-44bf-b927-adfc753e69c1)
- 复制时只通告格式，粘贴时才取数据，目的是省带宽。没有大小规定。

### S5 Windows 剪贴板的大小

- 类别：平台方。[The Old New Thing, 2022-06-08](https://devblogs.microsoft.com/oldnewthing/20220608-00/?p=106727)
- "there is no pre-set maximum size for clipboard data"，只受内存限制。
- 延迟提供数据时，系统最多等 30 秒，超时则粘贴失败。这是"粘贴时才取"的实际风险。

### S6 Apple 通用剪贴板

- 类别：商业产品。[支持文档 102430](https://support.apple.com/en-us/102430)
- 内容只短暂保留，或被新的复制替换。没有写大小上限。

### S7 nspasteboard.org

- 类别：社区约定。[nspasteboard.org](https://nspasteboard.org/)
- `ConcealedType` 标记的内容应当作机密。漫键已经遵守，长文字必须走同一判断。

### 覆盖缺口

- Synergy 论坛（HTTP 403）和 Citrix 的大小限制页（正文被截断，只拿到摘要）没有读到原文，不作依据。
- KDE Connect、ShareMouse 等没有找到写明文字上限的可信资料，未核实。

## 对照：漫键现状

- 文字与键鼠走同一条 UDP（DTLS）连接，整包上限 4 KiB，超过即丢弃，只写日志。
- 已有一条与 S1、S2 同类的可靠通道：文件与壁纸用的 TLS/TCP（同端口、同证书互认），支持由任一方发起、经主控转发。

## 候选需求与取舍

### C1 长文字走可靠通道

- 来源性质：外部核实（S1、S2、S3 全部用可靠连接传大内容）
- 可选方案：把 UDP 上限直接调大（大包靠 IP 分片，丢一片就整段丢）；在 UDP 上自己做分块重传（重复造轮子，还与键鼠争用）；用现有 TLS/TCP 通道
- 决定：**采纳现有 TLS/TCP 通道**（Q1）

### C2 复制时就取，还是粘贴时才取

- S4 是粘贴时取，S3 是复制时发，S2 按大小折中
- 粘贴时取的代价：漫键只能截住 ⌘V / Ctrl+V，菜单、右键、脚本粘贴都会贴出旧内容；Linux 没有截取；Windows 有 30 秒上限（S5）
- 决定：**采纳"通告 + 对方立刻来取"**（Q2）。通告小，不挤占键鼠；对方自己决定要不要取（开关关着、已经有同样内容、已被更新的复制取代时就不取）

### C3 单次文字上限

- 参照：S1 3 MiB；S2 整套方案的大内容上限 100 MB；S3 约 256 MiB；S5、系统本身不设限
- 决定：**100 MiB**（Q3），约 3500 万个汉字

### C4 不再静默

- S1 的静默丢弃与本次用户遇到的一致；S2 会提示
- 决定：**采纳**。超限、对方版本太旧、取回失败都弹系统通知；传得久的时候提示"正在接收"和"可以粘贴了"

### C5 压缩

- S2、S3 都压缩，因为要照顾互联网或老旧网络
- 决定：**后置**。局域网下 100 MiB 在千兆网约 1 秒；压缩要多防一层解压膨胀（S3 为此专设上限），收益不抵复杂度

### C6 上限做成可调设置

- S1 可调
- 决定：**后置**。100 MiB 已远超日常；多一个开关增加理解成本

### C7 富文本、图片

- 决定：**不在本次范围**，用户只提了文字

## 澄清与真实决定

用户把选型交给我决定（原话「全网搜索下最佳实践，来决策」）。以下是据此作的推导，不是用户逐条答复。

- **Q1 走哪条通道**：现有文件通道。依据 C1。用户事先看过并同意的方案就是"长文字自动改走现有的文件传输通道"。
- **Q2 何时传**：复制后立即。依据 C2。
- **Q3 上限多大**：100 MiB。依据 C3 与用户「大文字也要很大才行」。一份内容会同时存在于系统剪贴板、监听副本和待发副本，100 MiB 对应峰值约几百 MiB 内存，再大就会明显影响小内存电脑。
- **Q4 新旧版本混用**：短文字照旧；长文字发给旧版本时提示用户那台需要升级。
- **Q5 长文字归哪个开关管**：剪贴板开关（不是文件开关），隐私名单同样生效。

## 交付拆分与 feature 清单

- 拆分判断：单 feature 可独立交付
- 上线授权：未授权。用户本轮要求的是修好；给四台电脑出包、升级需另行确认
- 起草核对：单 feature，不适用

### specs/006-large-clipboard-text 大段文字剪贴板同步

- 交付顺序：1
- 状态：已实现并在单台 macOS 上验收（`specs/006-large-clipboard-text/acceptance.md`）；真实多机、Windows、Linux 实机未验证
- 确认依据：`specs/006-large-clipboard-text/spec.md` 的"需求确认"

## 覆盖、缺口与下一步

- 本期采纳：C1–C4；后置：C5、C6；否决：C7
- 下一步：按已确认范围进入设计与实施
