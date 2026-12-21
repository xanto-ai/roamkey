# 002 发现与 003 排列：后台架构调研

> 调研报告原文，2026-12-21 由只读子代理（Opus（Plan））读代码后给出，未改动任何文件。
> 这是技术调研资料，不是需求，也不是已采纳的方案。主 Agent 只抽查了其中一部分；被采纳的决定以各 feature 的 `research.md` 和 `plan.md` 为准。
> 文中的行号是调研当时（提交 `122b5ad`）的位置，会随代码变化。

## 结论（先读这里）

1. **多跳建议做法**：被控端只负责报告"光标碰到了哪条边、在边上的比例位置"，由主控端查宫格决定下一台，再把键鼠转发目标从 B 换到 C。这样能沿用现有的交接机制（HandoverEnter、serial、Ack 门控、按比例落点），键鼠始终只来自主控端。需要新增 3 个协议事件和 1 个能力位，PROTOCOL_MAGIC 不用改。
2. **按比例进入已经实现**（主控端→被控端这一段），多跳时只需把被控端那一侧的比例值传上来即可。
3. **与需求冲突最大的地方**：RoamKey 和旧版 Mousehop 协议不兼容，配置也互不相通（详见第三部分"风险"）。002 FR-023"升级后原有连接照常工作"按现状做不到，需要主 Agent 和用户确认是否要导入旧配置。
4. 现有 dummy 后端不能模拟触边。要在一台 Mac 上验证多跳，得先新写一个可脚本化的测试后端，并给 IPC 套接字路径加覆盖参数。

---

## 第一部分 现状（读到的事实）

**1 进程模型**
- macOS/Linux：界面是父进程，后台是子进程 `roamkey daemon`，父进程负责监管，子进程崩溃会重启（`roamkey/src/main.rs:176-182, 209-282`）。Windows 也是两个进程，但没有监管（`main.rs:133-143`）。
- 通信方式是每行一条 JSON。Unix 用固定套接字 `$HOME/Library/Caches/roamkey-socket.sock`（`roamkey-ipc/src/lib.rs:846-853`）；Windows 固定用 `127.0.0.1:5252`（`roamkey-ipc/src/listen.rs:74`）。
- 后台发给界面的事件是 `FrontendEvent`（`roamkey-ipc/src/lib.rs:615-701`），界面发给后台的请求是 `FrontendRequest`（`lib.rs:712-810`）。

**2 连接与信任**
- 证书：自签名，存为 `roamkey.pem`，不存在时自动生成（`roamkey/src/crypto.rs:47-71`）。指纹是 SHA-256 加冒号的十六进制串（`crypto.rs:21-30`）。
- 被控端（listen 一侧）：DTLS 要求对方出示证书，用 `authorized` 表校验指纹；不在表里就拒绝，并把指纹放进连接尝试队列（`roamkey/src/listen.rs:161-189`）。之后会产生 `ConnectionAttempt` 事件（`roamkey/src/emulation.rs:1203-1207`），由界面弹窗，用户确认后发 `AuthorizeKey`（`roamkey/src/service.rs:462, 1690`）。
- 主控端（connect 一侧）设置了 `insecure_skip_verify: true`（`roamkey/src/connect.rs:237`），不校验对方，连上后只记录对方指纹（`connect.rs:829-835`）。
- 键鼠走 UDP/DTLS。同一端口号上的 TCP/TLS 只用于文件传输：服务端校验客户端是否已授权，客户端则钉住 DTLS 会话里看到的指纹（`roamkey/src/file_transfer/tls.rs:1-8, 116-134`）。TCP 连接总是由 DTLS 拨号的那一方发起（`file_transfer/mod.rs:9-16`）。
- 连接是"按需拨号"：第一次发送时才去连（`connect.rs:519-545`）。

**3 发现**
- 广播的服务类型是 `_roamkey._udp.local.`，实例名就是主机名（`roamkey/src/discovery.rs:42, 253`）。
- TXT 记录里只有 `primary=` 和 `if_<ip>=`（`discovery.rs:280-287`）。
- 发现结果只用来给"已配置且主机名匹配"的电脑补充地址（`service.rs:1502-1535`），不会推给界面，不会自动添加，也不会自动连接。
- 对方下线（ServiceRemoved）被忽略（`discovery.rs:440-449`）。

**4 接管与交还**
- 进入：主控端的采集后端触边产生 `Begin`。如果对方支持 CAP_ATOMIC_HANDOVER，就发 `HandoverEnter{serial,pos,cross_fraction}`，否则发旧的 Enter 加 CursorPos（`roamkey/src/capture.rs:1884-1924`）。等到 Ack 之前，输入先排队（`capture.rs:1931-1946`）。
- CAP_TRANSACTIONAL_HANDOVER 表示之后的输入和交还都带着同一个 serial（`roamkey-proto/src/lib.rs:61-84`）。session 指一代 DTLS 连接。
- 被控端收到进入请求时，会先释放自己的采集（`emulation.rs:749-759`，这是防回环的互斥设计），再把光标放到对应边上的比例位置（`emulation.rs:765-769`）。然后通知上层，上层只在进入的那条边上建一个 `EnterOnly` 边界（`service.rs:1599-1609`）。
- 回到主控端：由**被控端**检测。它的采集后端发现回放出来的光标碰到了 EnterOnly 边界（macOS 让本进程注入的事件也参与触边检测，见 `input-capture/src/macos.rs:1035-1048`）。之后 `service.rs:1374-1400` 让 emulation 发出 `HandoverLeave{serial, RELEASE_ONLY}`（`emulation.rs:1218-1268`），主控端收到后释放采集（`capture.rs:1364-1384`）。

**5 位置模型**
- 四个方向的枚举定义了三份：`roamkey-ipc/src/lib.rs:242`、`roamkey-proto/src/lib.rs:152`、`input-capture/src/lib.rs:119`。
- 采集后端都是按"边"注册的：
  - macOS 按显示器轮廓判断（`macos.rs:331-349`）
  - Windows 用低级鼠标钩子判断是否越界（`input-capture/src/windows/event_thread.rs:388-460`）
- 同一条边上如果有多个句柄，事件会广播给全部句柄（`input-capture/src/lib.rs:1219-1252`）。但上层激活时，同一条边只保留一台（`service.rs:1749-1758`）。
- 按比例进入已经实现。但 Windows 和 dummy 的 Begin 里 `normalized_cursor` 是 None（`event_thread.rs:454-457`、`dummy.rs:76`），所以从 Windows 出发时没有比例。

**6 为什么现在不能多跳**（S13 的说法不准确，`service.rs:1374` 只是转发 Leave，并不是"阻止"）
- 实际原因有五条：
  - 被控端只在进入的那条边上有边界（`service.rs:1609`）。
  - EnterOnly 边界触发后，如果同一边没有出站配置就立即释放（`capture.rs:1756-1765`）。
  - 主控端的活动目标必须是已在某条边上注册过的句柄，否则 `get_pos` 会直接崩溃（`capture.rs:759-761`）。
  - 对端的显示器布局和撞墙判断模型是按边存的（`capture.rs:1404-1443`）。
  - 被控端不会再拨号连第三台。
- 防回环有两层：
  - 一台电脑不会同时采集和回放（emulation 先请求释放采集）。
  - 剪贴板帧带原始发送者指纹，并有 1 秒去重（`service.rs:171-186, 1225-1254`）。

**7 剪贴板与文件经主控端中转**
- 主控端是星形结构的中心。被控端发来的剪贴板会被应用到本机，再转发给其他电脑（`service.rs:1092-1140`）。
- 文件粘贴：中转设备边拉边转，不落盘（`file_transfer/mod.rs:18-20, 649-665`）。
- 文件拖拽：有中转来源 `Source::Relay`（`service.rs:1333`）。
- 因为所有被控端都直连主控端，不相邻的电脑之间也天然可用（推断）。

**8 emulation 能拿到什么**
- 能拿到显示器布局和尺寸：`display_layout`/`display_bounds`（`input-emulation/src/lib.rs:354, 440-465`）。macOS、Windows、X11、wlroots 支持把光标放到边上（`supports_edge_warp`）；libei 和 dummy 不支持。
- **拿不到当前光标位置**。被控端判断触边只能靠它自己的采集后端。

**9 dummy 后端与测试**
- dummy 采集只在 Left 边产生一次 Begin，之后画圆周运动（`input-capture/src/dummy.rs:66-99`）。dummy 回放只打日志，也不提供屏幕尺寸。
- 相关命令行参数：`--port`、`--config`、`--cert-path`、`--capture-backend dummy`、`--emulation-backend dummy`（`roamkey/src/config.rs:141-167`）。
- 一台电脑上起多个实例会撞上固定的 IPC 路径（报 AlreadyRunning）。在 Unix 上可以给每个实例设不同的 `HOME` 绕开；Windows 不行。
- 监听只绑定非回环地址（`listen.rs:208-215`）。
- 没有集成测试目录，测试都写在源文件内（如 `capture.rs:2358+`、`emulation.rs:1998+`、`service.rs:1899+`）。

---

## 第二部分 方案建议（以下均为推断）

**角色与持久化**
- 在 `config.toml` 里新增：
  - `role`：standby / host / member
  - `owner`：主控端的完整指纹
  - `require_join_confirm`
  - `suspended`：被控端点了"断开"
  - `dismissed`：被移除、等下次"发现"前不自动加回的电脑
  - `arrangement`：`[{fp,x,y}]`，主控端自己也在其中
  - `roster`：本组所有成员的指纹
- 没有 `role` 的旧配置按内容推断：有 clients 视为 host，有 authorized 视为 member，否则 standby。旧的手动连接保持原样，不纳入"托管"。
- 托管的电脑：`ClientConfig` 加 `fingerprint` 和 `managed`；`IncomingPeerConfig` 加 `auto`（serde 默认 false）。

**发现协议**
- TXT 新增：`v=1`、`fp=`（64 位十六进制）、`name=`（友好计算机名，UTF-8）、`os=`、`role=`、`owner=`（指纹前 16 位）、`join=auto|ask|off`、`wp=`（壁纸哈希）。端口仍放在 SRV 记录里。
- 实例名仍用主机名，保证旧的匹配逻辑不变；托管的电脑改用 `fp` 识别。另加一个环境变量用来覆盖实例名，方便一台电脑上多实例测试。
- 点"发现"时：清空 `dismissed`，用 `stop_browse` 再 `browse` 强制重新查询，15 秒后发出结束事件。
- 被控端浏览同一个服务类型，筛出 `role=host` 的，就是"局域网里的主控端"列表。

**自动加入与信任**
- 被控端看到第一个主控端后，先等 3 秒看还有没有别的主控端。然后按交互设计第 5 节的信任规则表决定：
  - 应自动加入：把对方指纹写入 authorized（`auto=true`，剪贴板开关按 001 的默认值），记下 `owner`，并把自己的 TXT 改成 `role=member owner=…`。
  - 应询问：发出 JoinPrompt 事件给界面。
- 主控端只给 `owner` 等于自己的电脑建立托管连接并拨号。
- 新增：拨号连上后，校验对方证书指纹是否等于 mDNS 里看到的那个，不一致就断开。这比现状（`connect.rs:237` 完全不校验）更严，加密方式不变，满足 FR-018。
- "断开"：从 authorized 里移除主控端，同时设置 `suspended`。需要给 listener 新增按指纹关闭会话的接口，因为现在移除授权并不会断开已有会话（`service.rs:1707`）。

**二维宫格**
- 宫格的纯函数放在 `roamkey-ipc` 的新模块里，界面做拖动预览和后台用同一套规则：落位（右→左→下→上）、交换、保持连成一片。
- 自动落位在后台做，因为窗口关着也要能自动加入。
- 主控端自身四条边上有在线邻居的，就用现有的 Default 边界（`activate_client`）。不相邻的托管电脑只保持连接（定时 Ping），不建边界。

**多跳（核心）**

- **方案乙（推荐）**：
  - 主控端在交接时告诉 B："你的哪几条边外有在线邻居"。
  - B 在这些边上建只报告、不接管的边界。碰到时发 `EdgeExit{serial, side, fraction}`，但不自行交出控制权。
  - 主控端查宫格：
    - 邻居是自己：释放采集，并把本机光标放到边上对应的比例位置。
    - 邻居是 C：保持本机采集不放，给 B 发 HandoverLeave（新模式 RETARGET）并补发按键抬起；给 C 发 HandoverEnter，比例用 B 报上来的值；然后走现有的 Ack 门控。
    - 邻居离线或不存在：忽略，B 的光标停在边内。
  - 优点：复用了现在"被控端检测回程边"的机制，各系统都已在用。
- **方案甲**：主控端用已有的光标模型（DisplayLayout 加 sensitivity）自己推算 B 何时碰边。缺点是 Windows 的指针加速、B 本地鼠标的移动都会让模型漂移；现有代码也只把这个模型当撞墙判断的兜底，所以不推荐。
- **方案丙**：B 自己采集后再转发给 C。延迟逐跳增加，C 还得信任 B，违背"键鼠只来自主控端"，不推荐。
- **协议改动**：新增能力位 `CAP_GRID_V1 = 1<<4`；新增事件 `ExitEdges{serial,mask}`、`EdgeExit{serial,side,fraction}`、`Arrangement{rev,cells,roster}`，后两个可选走 TLS。新事件类型追加在 `EventType` 末尾（`roamkey-proto/src/lib.rs:458`）。MAGIC 不变。
- **主控端采集任务要改的地方**：允许活动目标是没有注册边界的句柄；跨多跳时关闭撞墙模型（默认阈值本来就是 0，见 `config.rs:641-646`）。

**换主控端**
- 主控端把 `Arrangement` 和 `roster` 推给所有成员。
- B 点"接管"时，通过入站会话向 A 发 `TakeoverRequest`。A 给所有成员广播 `OwnerChange{fp_B}`，然后自己变成 B 的成员。
- 成员只认 roster 里的指纹做主控端；当时离线的成员，回来后看到 B 在 roster 里，也会自动接受。

**识别与壁纸**
- 识别：主控端发 DTLS 消息 `Identify`，被控端后台发 `ShowIdentify` 事件给它的界面，由界面显示覆盖窗口。
- 取壁纸：
  - macOS：NSWorkspace `desktopImageURLForScreen`（`objc2-app-kit` 已在依赖里）
  - Windows：`IDesktopWallpaper` 或 `SPI_GETDESKWALLPAPER`
  - Linux：gsettings
- 缩小成 48×30 的 PNG，不超过 8 KB，界面再放大加模糊；这么小本身就看不清文字和人脸。
- 通道：在 TLS 文件通道里新增请求类型 `REQ_WALLPAPER=4`（`file_transfer/mod.rs:51-55, 737`），由主控端拉取。TXT 里的 `wp` 变了就重新拉，满足"1 分钟内更新"。

**需要新增的 IPC**
- 请求：BecomeHost、ExitHost、Discover、JoinHost(fp)、DeclineHost(fp)、DisconnectFromHost、SetRequireJoinConfirm、SetArrangement(cells)、RemoveDevice(fp)、TakeOverHost、Identify(fp)、AddByAddress(ip,port)。
- 事件：LocalIdentity{name,ip,fp,os}、RoleChanged{role,owner}、NearbyHosts、JoinPrompt{host,reason}、Devices{tiles,state,cell,online}、Wallpaper{fp,png}、DiscoveryStarted、DiscoveryFinished{new}、HostStatus、ShowIdentify。

---

## 第三部分 交付信息

**002**
- 修改：
  - `roamkey/src/discovery.rs`：新 TXT 字段、主控端列表、下线事件
  - `roamkey/src/service.rs`：角色状态机、自动加入、托管连接
  - `roamkey/src/config.rs`：新配置键、旧配置推断
  - `roamkey-ipc/src/lib.rs`：新请求与事件
  - `roamkey/src/listen.rs`：按指纹关闭会话
  - `roamkey/src/connect.rs`：钉住对方指纹
  - `roamkey/src/client.rs`：fingerprint、managed 字段
  - `roamkey-ipc/src/listen.rs`、`roamkey-ipc/src/connect.rs`、`roamkey-ipc/src/connect_async.rs`：IPC 路径和端口可覆盖
- 新增：
  - `roamkey/src/roles.rs`：信任决策的纯函数
  - `roamkey/src/identity.rs`：友好计算机名和主地址

**003**
- 新增：
  - `roamkey-ipc/src/arrangement.rs`：宫格规则
  - `roamkey/src/wallpaper.rs`：各系统取壁纸并缩小
- 修改：
  - `roamkey-proto/src/lib.rs`：新事件、能力位
  - `roamkey/src/capture.rs`：换目标、非边界目标
  - `roamkey/src/emulation.rs`：多条退出边、EdgeExit
  - `roamkey/src/service.rs`：退出边推送、换主控、识别
  - `roamkey/src/file_transfer/mod.rs`：壁纸请求
  - `input-capture/src/windows/event_thread.rs`：补上 normalized_cursor
  - `input-capture/src/dummy.rs`、`input-emulation/src/dummy.rs`：可脚本化

**测试**
- 一台 Mac 上用 dummy 加不同 HOME、不同端口（避开 4252）可以验证：信任规则、自动加入、宫格算法、EdgeExit 换目标的状态机、换主控、剪贴板中转。宫格算法、信任规则和换目标逻辑应先写纯函数单元测试。
- 必须真机、并在凌晨 3 点停掉 Mousehop 才能验证：真实触边、跨屏比例、多跳的跟手程度（SC-005）、壁纸、识别窗口、真实局域网 mDNS。原因是两个应用的事件监听会互相冲突，而且端口都是 4252。

**工作包**（文件互不重叠）

| 包 | 内容 | 难度 | 依赖 |
|---|---|---|---|
| W1 | ipc 新类型 + arrangement 纯函数 | Sonnet | 无 |
| W2 | discovery、identity | Sonnet | W1 |
| W3 | config、roles、listen、connect（信任） | Opus | W1 |
| W4 | service 的 002 部分 | Opus | W2、W3 |
| W5 | proto、capture、emulation 多跳 | Opus（最难） | W1 |
| W6 | wallpaper、file_transfer | Sonnet | W1 |
| W7 | Windows 比例、dummy 可脚本化 | Sonnet | 无 |
| W8 | service 的 003 部分 | Opus | W4、W5、W6 |

**风险与未确认事项**
- **最大冲突**：RoamKey 和 Mousehop 互不相通。
  - 协议标识不同：旧版是 `MOUSEHOP`，新版是 `ROAMKEY1`（由 `git show 7474ce3^` 查到）。
  - 配置目录不同（`~/.config/mousehop` 对 `~/.config/roamkey`），证书文件名不同（`mousehop.pem` 对 `roamkey.pem`），发现服务类型也不同。
  - 结果是 FR-023 按现状无法兑现。要么导入旧配置和证书，要么改写需求。
- Windows 上两个应用的界面通信端口都是 5252，无法同时运行。
- 方案乙依赖被控端的采集后端能检测到回放光标碰边。macOS 已证实可以；Windows、libei 只是从"回程现在能用"推断出来的。
- 自动加入之前拿不到壁纸（双方还没建立信任）。
- 非 macOS 电脑收不到文件（现状如此）。

### Critical Files for Implementation
- /Volumes/Data/workspace/tool/mousehop/roamkey/src/service.rs
- /Volumes/Data/workspace/tool/mousehop/roamkey/src/capture.rs
- /Volumes/Data/workspace/tool/mousehop/roamkey/src/emulation.rs
- /Volumes/Data/workspace/tool/mousehop/roamkey/src/discovery.rs
- /Volumes/Data/workspace/tool/mousehop/roamkey-ipc/src/lib.rs
