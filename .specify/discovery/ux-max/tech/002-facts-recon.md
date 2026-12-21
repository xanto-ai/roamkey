# 002 方案所需事实：补充调研

> 调研报告原文，2026-12-21 由只读子代理（Explore）读代码后给出，未改动任何文件。
> 这是技术调研资料，不是需求，也不是已采纳的方案。主 Agent 没有逐条复核；被采纳的决定以 `specs/002-host-home-discovery/research.md` 和 `plan.md` 为准。
> 调研时工作区里有 `specs/001-default-on-sharing` 的未提交改动，文中行号会随代码变化。
> 它补充 `002-003-architecture-recon.md` 与 `gtk-frontend-map.md`，只回答那两份没有说清的 9 个问题。

下面的结论都来自直接读代码。本次读的是工作区当前状态：`service.rs`、`client.rs`、`config.rs`、`roamkey-ipc/src/lib.rs`、`roamkey-gtk/src/lib.rs` 有未提交的改动，正在被其他代理修改，所以这几个文件的行号随时可能变。比如 `service.rs` 里处理发现事件的代码，在调研文档里写的是 1502–1535 行，现在已经在 1513–1546 行。

---

## 1. 局域网发现库

**结论**：用的是 `mdns-sd`，锁定版本 0.19.1。库层面支持一台电脑上多个进程同时收发 mDNS：会设置 SO_REUSEADDR，Unix 上还会设置 SO_REUSEPORT，多播回环默认开启。更新 TXT 记录没有专门的接口，直接对同名服务再调一次 `register` 即可。下线事件是 `ServiceRemoved`。重新查询没有专门的方法，再调一次 `browse` 就会立即发一次查询。

**依据（读到的事实）**
- 版本：`roamkey/Cargo.toml` 写的是 `mdns-sd = "0.19"`；`Cargo.lock:2165-2166` 锁定为 0.19.1。源码位置：`~/.cargo/registry/src/mirrors.ustc.edu.cn-38d0e5eb5da2abae/mdns-sd-0.19.1/`，下文简称 `$M`。
- 本项目怎么用：
  - 创建后台：`ServiceDaemon::new()`（`roamkey/src/discovery.rs:209`），它固定使用 5353 端口（`$M/src/service_daemon.rs:251-253`）。另有 `new_with_port(port)`（`:277`）。
  - 浏览：`daemon.browse(SERVICE_TYPE)` 返回一个 flume Receiver，在 `spawn_local` 里循环 `recv_async`（`discovery.rs:379-454`）。
  - 注册：先 `unregister` 旧的全名，再用 `ServiceInfo::new(type, host, "host.local.", 地址列表, port, Some(props))` 构造并 `register`（`discovery.rs:244-313`）。地址是显式传进去的，没有用 `enable_addr_auto`。
- (a) 同一台电脑多进程：
  - `new_socket` 设置了 `set_reuse_address(true)`；在 `#[cfg(unix)]` 下还会尝试 `set_reuse_port(true)`，失败只记日志（`$M/src/service_daemon.rs:741-766`）。Windows 上只有 SO_REUSEADDR。
  - 主套接字绑定在 `0.0.0.0:port` / `[::]:port`（`:1021-1023, :1046-1048`），代码里没有显式设置 IP_MULTICAST_LOOP。daemon 内部状态默认 `multicast_loop_v4/v6: true`（`:1141-1142`），可以用公开方法 `set_multicast_loop_v4/v6(bool)` 关掉（`:609, :628`）。所以回环开不开取决于操作系统的默认值，库本身不去改。
  - 推断：两个进程各起一个 daemon、注册不同实例名的服务，在 macOS/Linux 上应该能互相发现。但现在实例名固定取主机名（`discovery.rs:253`），同一台电脑上的两个实例名字会相同，触发库的冲突改名（`conflict_handler`，`$M/src/service_daemon.rs:2829-2930`，改名后变成 `name (2)` 这种形式）。`ServiceInfo` 默认 `requires_probe: true`（`$M/src/service_info.rs:228`）。
- (b) 更新 TXT：`register` 的文档原话是 "To re-announce a service with an updated `service_info`, just call this `register` function again. No need to call `unregister` first."（`$M/src/service_daemon.rs:420-429`）。内部按小写全名覆盖 `my_services` 并发送一次主动通告（`:1912-1941`）。没有单独的"更新 TXT"接口。
- (c) 下线事件：`ServiceEvent::ServiceRemoved(service_type, fullname)`（`$M/src/service_daemon.rs:3832-3833`）。其他事件还有 `SearchStarted`、`ServiceFound`、`ServiceResolved(Box<ResolvedService>)`、`SearchStopped`（`:3822-3837`）。另外 `verify(fullname, timeout)`（`:644`）可以主动确认某个实例是否还在，超时没回应就清掉记录，必要时发出 `ServiceRemoved`。
- (d) 重新查询：
  - 再调一次 `browse(ty)`：会覆盖该类型已有的 listener，先把缓存里的结果推给新 listener，再立刻发一次 PTR 查询，之后按 1、2、4… 秒退避重发，最长 1 小时（`exec_command_browse`，`:3381-3434`）。
  - `stop_browse(ty)` 会删掉重发计划、**清空该类型的缓存**，并给旧 listener 发 `SearchStopped`（`:3588-3616`）。
  - `browse_cache` 只读缓存，不发查询（`:370-376`）。
  - 推断：不先 `stop_browse` 就直接再 `browse`，旧的重发计划还挂着旧 listener，会多出一条重发链。

## 2. 发现结果的现有用法

**结论**：`discovery.rs` 对外只暴露 4 样东西：
- 只有一个变体的事件枚举 `DiscoveryEvent::Resolved`
- `Discovery` 结构体和它的 4 个方法
- `PrimaryCache` 类型
- `normalize_mdns_name` 函数

事件只在 `service.rs` 的 `handle_discovery_event` 里消费。`primary=` 取的是默认路由网卡的第一个 IPv4。没有专门监视网络地址变化的发现逻辑，只有每 30 秒一次的定时重新注册。

**依据（读到的事实）**
- 对外类型（都是 `pub(crate)`）：
  - `enum DiscoveryEvent { Resolved { instance: String, addresses: Vec<IpAddr>, interfaces: HashMap<IpAddr, IfaceKind> } }`（`discovery.rs:53-65`）。没有"下线"变体。
  - `type PrimaryCache = Rc<RefCell<HashMap<String, IpAddr>>>`（`:166`）。
  - `fn normalize_mdns_name(&str) -> String`（`:153`）。
  - `struct Discovery`（`:168-189`），方法有：
    - `new(port: u16, enabled: bool, primary_cache: PrimaryCache, event_tx: Sender<DiscoveryEvent>) -> Self`（`:199`）
    - `refresh(&mut self)`（`:319`）
    - `set_port(&mut self, u16)`（`:326`）
    - `set_enabled(&mut self, bool)`（`:337`）
- `ServiceResolved` 里**解析出的 SRV 端口只写进日志**（`:432`），不进事件。
- 消费位置：
  - `service.rs` 的 `run()` 里，`select!` 分支 `recv_discovery` 调用 `handle_discovery_event`（`service.rs:423-425`）。
  - `fn handle_discovery_event`（`service.rs:1513-1546`）：按 `normalize_mdns_name(hostname) == instance` 匹配已配置的电脑，再调用 `set_discovered_ips` / `set_interfaces` / `broadcast_client`。
  - 另一个消费者是连接端直接读 `PrimaryCache`（`connect.rs:698-701, 767-770`）。
- `primary=` 的选法：`fn primary_ipv4()` 取 `netdev::get_default_interface()` 的 `ipv4.first()`（`discovery.rs:91-94`）。广播的地址集合来自 `network::local_addresses_with_kind()`：只保留类型为有线或 Wi-Fi、名字不以 docker/br-/virbr/veth/vmnet/vboxnet/tap/tun/utun/zt 开头、且可路由的地址（`network.rs:66-68, 107-125`）。如果 primary 不在这个集合里，就补进去，标为默认网卡的类型（`discovery.rs:268-279`）。
- 网络变化：
  - 发现部分：`discovery_refresh_tick` 每 30 秒调用一次 `on_discovery_refresh`，内容是 `discovery.refresh()` 加 `refresh_network()`（`service.rs:402-406, 427, 1551-1554`）。`refresh_network` 比较 `current_network_id()`（网关 MAC，或退回用子网，`network.rs:32-45`），变了就重新算网络锁并重拨。
  - `if_watch` 只在被控端监听那边用于增删监听套接字（`listen.rs:575-682`），另有 30 秒一次的对账（`listen.rs:594`）。发现部分没有接 `if_watch`。

## 3. 本机名称

**结论**：主机名来自 `hostname` 0.4.2 这个 crate：macOS/Linux 底层调用 `libc::gethostname`，Windows 调用 `GetComputerNameExW(ComputerNamePhysicalDnsHostname)`。没有任何代码读取"友好计算机名"。工作区里间接已有可以取到 macOS ComputerName 的依赖；Windows 需要给 `windows` crate 加 feature。

**依据（读到的事实）**
- 在哪里用：`discovery.rs:96-101`（用作 mDNS 实例名）；`roamkey-gtk/src/window/imp.rs:141`（复制主机名按钮）和 `:292`（界面上的主机名标签）。
- 库的实现：`hostname-0.4.2/src/nix.rs:23` 调用 `libc::gethostname`；`hostname-0.4.2/src/windows/mod.rs:20-28` 调用 `GetComputerNameExW(ComputerNamePhysicalDnsHostname)`。
- 搜索 `ComputerName|SCDynamicStore|GetComputerName|LocalHostName|scutil`：项目自己的源码里一处都没有，只在 `hostname` crate 里出现。
- 可用的依赖：
  - `input-capture/Cargo.toml:58-70`（macOS 专用）：
    ```
    core-foundation = "0.10.0"
    core-foundation-sys = "0.8.6"
    objc2 = "0.6"
    objc2-app-kit = { version = "0.3", features = ["NSWorkspace", "NSRunningApplication", "NSPasteboard", "NSPasteboardItem", "NSImage", "NSImageRep", "NSBitmapImageRep", "NSGraphics"] }
    objc2-foundation = { version = "0.3", features = ["NSString", "NSArray", "NSData", "NSDictionary", "NSGeometry", "NSURL"] }
    ```
  - `input-emulation/Cargo.toml:53-55`：`core-foundation`、`core-foundation-sys`、`core-graphics`。`roamkey/Cargo.toml` 只有 `core-graphics`，没有 `core-foundation`。
  - 间接依赖：
    - `system-configuration` 0.7.0（`Cargo.lock:3698`），由 `if-watch` 引入，在 `if-watch-3.2.2/Cargo.toml:93-94`。它依赖的 `system-configuration-sys-0.6.0/src/dynamic_store_copy_specific.rs:18` 声明了 `SCDynamicStoreCopyComputerName`。
    - `objc2-system-configuration` 0.3.2，由 `netdev` 引入，只开了 feature `SCNetworkConfiguration`（`netdev-0.43.0/Cargo.toml:101-103`）。`SCDynamicStoreCopyComputerName` 在它的 `SCDynamicStoreCopySpecific` 模块里（`objc2-system-configuration-0.3.2/src/generated/SCDynamicStoreCopySpecific.rs:366`），需要另开 feature。
  - Windows：`windows = "0.61.2"`（锁定 0.61.3，`Cargo.lock:4482`）。
    - `roamkey` 开的 feature：`Win32_Foundation`、`Win32_Security`、`Win32_Storage_FileSystem`、`Win32_System_Console`（`roamkey/Cargo.toml:83-88`）。
    - `roamkey-gtk` 开的：`Win32_Foundation`、`Win32_Graphics_Gdi`、`Win32_System_LibraryLoader`、`Win32_System_Registry`、`Win32_UI_Input_KeyboardAndMouse`、`Win32_UI_Shell`、`Win32_UI_WindowsAndMessaging`。
    - `input-capture` / `input-emulation` 另外还开了 `Win32_System_Threading`、`Win32_Graphics` 等。
    - **都没有开 `Win32_System_SystemInformation`**。推断：`GetComputerNameExW(ComputerNamePhysicalNetBIOS/DnsHostname)` 需要这个 feature。`windows-sys` 0.52、0.59、0.60、0.61 也都在锁文件里，但都是间接依赖。
- 推断：
  - macOS 最省事的做法是在 `roamkey` 里直接依赖 `system-configuration`（已锁定为 0.7.0，不会增加新的下载），或者 `objc2-system-configuration`（加 feature `SCDynamicStoreCopySpecific`）。
  - Windows 的"计算机名"就是 `hostname::get()` 返回的值（DNS 主机名形式）。如果想要 NetBIOS 形式或保留大小写，要加上面那个 feature 自己调用。

## 4. 被控端校验授权名单的方式

**结论**：握手校验读的是**共享引用**，每次握手现查。运行中通过 `AuthorizeKey` 加一条，下一次握手立刻生效，不用重启监听。从名单里移除后，**已建立的会话不会被断开**，输入照常被回放。没有"按指纹或地址关闭某个会话"的接口。

**依据（读到的事实）**
- 名单类型是 `Arc<RwLock<HashMap<String, IncomingPeerConfig>>>`：`service.rs:266` 创建，`:272` 传给 `RoamKeyListener::new`。
- 校验闭包里每次握手都执行 `authorized.read().contains_key(&fp)`（`listen.rs:157-183`）。闭包放在 `Config.verify_peer_certificate` 里。监听重建（网卡上下线、改端口）时，`try_bind_listener(.., &cfg)` 用的是同一个 `cfg.clone()`（`listen.rs:214, 462, 629, 660, 727`），所以仍然是同一个闭包、同一份共享表。
- `add_authorized_key`：先 `authorized_keys.write().insert`，再 `emulation.set_incoming_peers(...)`，再发 `AuthorizedUpdated`（`service.rs:1701-1716`）。
- `remove_authorized_key`：只是 `write().remove` 之后同样调用 `set_incoming_peers` 并发 `AuthorizedUpdated`（`service.rs:1718-1723`），没有任何关闭连接的调用。emulation 收到 `SetIncomingPeers` 后只更新回放的后处理参数（`emulation.rs:1276-1285`）。处理 `Enter` 等消息时只查 `remote_input_allowed(locked_hosts)` 和 `get_certificate_fingerprint`（`emulation.rs:614-617`），不查是否还在授权表里。剪贴板、拖放这些路径会按授权表过滤（`emulation.rs:1013-1018`；`service.rs:983-988, 1391`）。
- `RoamKeyListener` 的公开方法只有：
  - `new`、`request_port_change`、`port_changed`、`current_session`
  - `terminate`（关闭全部连接）
  - `reply`、`get_certificate_fingerprint`

  见 `listen.rs:147-371`。关闭单个连接只出现在内部：同一地址被新会话替换时（`:504`）、收不到数据超时时（`:802`）、Hello 超时时（`:922`）、macOS 唤醒后关闭全部连接时（`:684-717`）。`conns: Rc<AsyncMutex<HashMap<SocketAddr, AcceptedConnection>>>`（`:108`）可以按地址查到连接，但没有对外的方法。
- 推断：新增按指纹关闭的接口，最直接的写法是遍历 `conns`，对每个连接用 `get_certificate_fingerprint` 同样的取法算指纹，匹配的就 `conn.close()`。read_loop 结束后会自己发 `Disconnected`。文件传输的 TLS 服务端也持有同一份 `authorized_keys`（`service.rs:347`），已建立的 TLS 连接是否会被断开，**没查到**。

## 5. 主控端拨号

**结论**：
- 指纹存放：拨号成功后，对方证书指纹存进 `ClientManager.peer_fingerprints`。这一步**不发任何事件**，上层要用时主动调用 `peer_fingerprint(handle)` 去取。
- 校验插入点：最合适的是 `connect()` 里构造 DTLS `Config` 的地方，在那里加 `verify_peer_certificate`。webrtc-dtls 即使设置了 `insecure_skip_verify` 也会调用这个回调。另一个可选位置是 `connect_to_handle` 里握手成功之后、登记连接之前。
- 目标地址：候选集合 = 配置里的 `ips` ∪ 按 `hostname` 做 DNS 解析得到的地址 ∪ mDNS 按 `hostname` 匹配实例得到的地址。端口只取配置里的 `port`。

**依据（读到的事实）**
- 指纹：`connect.rs:827-836` 调用 `client_manager.set_peer_fingerprint(handle, ...)`；存储字段是 `client.rs:23` 的 `peer_fingerprints`，存取方法在 `client.rs:323-333`。`RoamKeyConnectionEvent` 只有 `Received{handle,addr,session,event}` 和 `Disconnected{handle,session}` 两种（`connect.rs:100-111`），不带指纹。使用方是 `service.rs:1133, 1161, 1170, 1331, 1356`（文件传输、剪贴板相关）。
- 插入点 A：`async fn connect(addr, cert)`，`connect.rs:216-250`，其中 `Config{ insecure_skip_verify: true, .. }` 在 `:235-241`。`webrtc-dtls-0.12.0/src/flight/flight5.rs:731-760` 显示：`insecure_skip_verify` 只跳过证书链校验，紧接着的 `if let Some(verify_peer_certificate)` 仍然会执行，失败就发 BadCertificate 警报。但 `connect()` 目前只收 `addr` 和 `cert` 两个参数，要把"期望指纹"传进来，得经过 `connect_any`（`:259`）和 `connect_to_handle`（`:739`）一路传。
- 插入点 B：`connect_to_handle` 在 `connect_any` 成功（`:807-815`）之后、`set_active_addr` 和 `conns_guard.insert`（`:842-850`）之前，也就是 `:827-836` 现在取指纹的位置。不匹配就 `conn.close()` 并调用 `finish_failed_dial`。推断：A 在握手阶段就拒绝，比 B 更干净；B 的改动更小。
- 地址与端口：
  - `ips`：配置里的 `ips` → `ClientConfig.fix_ips`（`client.rs:39`）。
  - `hostname`：
    1. 交给 DNS 解析，结果写进 `dns_ips`（`service.rs:1435-1447` 调用 `set_dns_ips`）。
    2. 经 `normalize_mdns_name` 后与 mDNS 实例名匹配：匹配上的地址写进 `discovered_ips`（`service.rs:1519-1532`，`client.rs:649-661`）；匹配上的 `primary` 作为抢先拨号的地址（`connect.rs:767-771`）。
  - 合并：`update_ips` 求三者的并集，存为 `s.ips`（`client.rs:207-221`）。
  - 端口：`client_manager.get_port(handle).unwrap_or(DEFAULT_PORT)`（`connect.rs:756`），来自配置。**mDNS SRV 里的端口不用**（`discovery.rs:432` 只写日志）。
  - 策略：如果有网络锁，只拨锁定的那一个地址；否则 `Auto` 模式以 mDNS primary 为首选，`Fastest` 模式以延迟最低的地址为首选（`connect.rs:782-796`）。首选地址先单独拨 200ms，然后其余地址一起竞速（`connect.rs:257-301`）。

## 6. 界面库版本的上限

**结论**：
- 当前启用的 feature：`gtk4` 0.9（`v4_6`）、`libadwaita` 0.7（`v1_1`）。
- 绑定 crate 本身支持提到 `v1_4` / `v1_5`：libadwaita 0.7.2 提供到 `v1_7`，gtk4 0.9.7 提供到 `v4_18`。
- 构建环境：
  - **Linux 发布构建用的是 ubuntu-22.04**，提到 `v1_4` 或 `v1_5` **很可能直接编译失败**（推断，理由见下）。
  - macOS（brew）、Flatpak（GNOME 48）、nix（unstable）满足。
  - Windows 的 gvsbuild 版本从仓库里读不到。

**依据**
- 读到的事实：
  - `roamkey-gtk/Cargo.toml`：`gtk = { package = "gtk4", version = "0.9.0", features = ["v4_6"] }`，`adw = { package = "libadwaita", version = "0.7.0", features = ["v1_1"] }`。锁定 gtk4 0.9.7（`Cargo.lock:1543-1544`）、libadwaita 0.7.2（`:2045-2046`）。
  - `libadwaita-0.7.2/Cargo.toml:58-79` 有 `v1_1` 到 `v1_7`；`src/auto/mod.rs:204-206` `navigation_view` 和 `:355-357` `toolbar_view` 受 `v1_4` 控制，`:112-114` `dialog` 和 `:25-27` `alert_dialog` 受 `v1_5` 控制。`gtk4-0.9.7/Cargo.toml` 有 `v4_2` 到 `v4_18`。
- 各构建环境：
  - **Linux 发布**：`release.yml:28`、`:61` 是 `runs-on: ubuntu-22.04` / `ubuntu-22.04-arm`，通过 `apt-get install libadwaita-1-dev libgtk-4-dev` 安装（`:33-35, :66-68`），没有指定版本号。
  - **Linux CI**：`ci.yml:37` `ubuntu-latest`，apt 同样不指定版本（`:64-65`）。`release-plz.yml:17` `ubuntu-24.04`，apt 不指定版本（`:26-29`）。
  - **macOS**：`ci.yml:39-40` `macos-latest`、`macos-15-intel`，`brew install gtk4 libadwaita imagemagick`（`:69`）；`release.yml:149` `macos-15-intel`、`:218` `macos-15`，都是 `brew install gtk4 libadwaita …`（`:160, :229`），不固定版本。gtk 前端地图里记录的本机版本是 gtk4 4.24.2、libadwaita 1.10.0。
  - **Windows**：`gvsbuild build --vs-ver vs2026 --msys-dir=C:\msys64 gtk4 libadwaita`（`ci.yml:103`；`release.yml:129` 多一个 `librsvg`），gvsbuild 固定在提交 `6e67071890322a58d4d14ccd9fc4a61cc8494006`（`ci.yml:98`），注释里提到 "gvsbuild 2026.8.0"（`ci.yml:95`）。**这个提交对应的 GTK4 和 libadwaita 版本号，仓库里读不到。** 注意缓存键是常量 `gtk-windows-build`（`ci.yml:82`、`release.yml:103`）：只要缓存命中就不会重新构建，实际使用的可能是更早缓存下来的旧版本。
  - **Flatpak**：`build-aux/com.roamkey.RoamKey.yml:2-4` `org.gnome.Platform` `runtime-version: "48"`；CI 镜像是 `gnome-48`（`release-flatpak.yml:47`）。
  - **nix**：`flake.nix:4` `nixos-unstable`，锁定在 `flake.lock` rev `9dcb002ca1690658be4a04645215baea8b95f31d`（lastModified 1772963539）。具体包版本读不到。
  - **AUR**：`packaging/aur*/PKGBUILD` 里 `depends=('libadwaita' 'gtk4' …)`，不指定版本，跟随 Arch 滚动更新。
- 推断（凭外部发行版知识，仓库里读不到）：
  - Ubuntu 22.04 的 libadwaita 是 1.1.x、GTK 是 4.6.x，所以现在的 `v4_6` / `v1_1` 正好卡在这个下限上。提到 `v1_4` 或 `v1_5`，发布用的 Linux x86_64 和 arm 两个任务在 pkg-config 检查阶段就会失败，必须把 runner 换成 ubuntu-24.04 或更新。
  - Ubuntu 24.04 带 libadwaita 1.5 / GTK 4.14，满足 `v1_5`。
  - GNOME 48 运行时带 libadwaita 1.7，满足。
  - Homebrew 和 nixos-unstable 当前都高于 1.5，满足。
  - Windows 的 gvsbuild 2026.x 按理是近期版本，但没法从仓库确认。

## 7. dummy 采集后端

**结论**：`DummyInputCapture` 没有任何配置：不读环境变量，也不收参数。`Capture` trait 的 5 个必需方法全是空实现，直接返回 `Ok(())`。它只在第一次被轮询时发一次 `Begin`，并且**固定在 Left 边**，与 `create` 时注册了哪条边无关。之后每 1ms 发一个画"8"字轨迹的相对移动。后端创建入口只拿得到 `Backend` 这个枚举值，没有别的参数。

**依据（读到的事实）**
- 结构：`input-capture/src/dummy.rs:14-18` 有三个字段：`start: Option<Instant>`、`interval: Interval`（1ms，`:24`）、`offset`。`new()` 不带参数（`:21`）。
- trait 实现（`:36-61`）：`create(pos)`、`destroy(pos)`、`release(warp_target)`、`set_crossing_modifier(pos, modifier)`、`terminate()` 全部返回 `Ok(())`。没有覆盖 `display_bounds` / `display_origin` / `display_layout`，用的是 trait 默认值 `None` / `(0,0)`（`lib.rs:1290-1318`）。
- `Begin`：`poll_next` 里 `start` 为 None 时发一次 `CaptureEvent::Begin{cursor: None, normalized_cursor: None, returning_files: None(macOS)}`，之后一直发 `PointerEvent::Motion`。每个事件都带 `Position::Left`（`dummy.rs:69-99`）。`release` 是空实现，不会让它再发一次 `Begin`，所以一个进程只会出现一次。
- 入口：
  - 公开入口 `InputCapture::new(backend: Option<Backend>)`（`input-capture/src/lib.rs:1105`）调用私有的 `async fn create(backend: Option<Backend>)`（`:1391-1416`），再调用 `async fn create_backend(backend: Backend)`（`:1321-1340`），其中 `Backend::Dummy => Ok(Box::new(dummy::DummyInputCapture::new()))`（`:1338`）。
  - 上层调用点是 `roamkey/src/capture.rs:1013` `InputCapture::new(self.backend)`，以及 `capture_test.rs:15`。
  - 唯一读环境变量的地方是自动选择后端时读 `XDG_CURRENT_DESKTOP`（`lib.rs:1406`），与 dummy 无关。
- 推断（最小改动）：
  - 只改 `dummy.rs`：在 `DummyInputCapture::new()` 里读一个环境变量，比如脚本文件或 FIFO 的路径，或者"边、比例、位移"这样的序列。再把 `poll_next` 从固定"一次 Begin + 画圈"改成按脚本发事件。`create_backend` 和 `InputCapture::new` 的签名都不用动。
  - 如果要按 `create` 注册过的边发 `Begin`，就在 `create` / `destroy` 里记下这些边。
  - dev-instance 脚本用 `env -i` 启动后台，只保留了几个变量（`scripts/dev-instance.sh:126-128`）。新增的环境变量要加进这份白名单。

## 8. 界面单实例与多实例

**结论**：
- 单实例锁：GUI 单实例锁的路径 = `roamkey_ipc::default_socket_path()` 换成文件名 `roamkey-gui.sock`。
- 套接字路径：后台 IPC 套接字路径只依赖一个环境变量，macOS 是 `HOME`，其他 Unix 是 `XDG_RUNTIME_DIR`。
- Windows：两者都用固定的回环 TCP 端口，环境变量绕不开。
- 其他依赖 `HOME` 的代码：配置目录、证书（默认在配置目录里）、日志目录、macOS 文件传输缓存、字形字体缓存、Linux 桌面文件安装/查找、libei 令牌。

**依据（读到的事实）**
- 后台 IPC 套接字：`roamkey-ipc/src/lib.rs:952-956`，Linux 上是 `$XDG_RUNTIME_DIR/roamkey-socket.sock`；`:959-966`，macOS 上是 `$HOME/Library/Caches/roamkey-socket.sock`（函数 `default_socket_path`，常量在 `:941`）。Windows 是 `127.0.0.1:5252`（`roamkey-ipc/src/listen.rs:74`、`connect.rs:134`、`connect_async.rs:100`）。
- GUI 锁：`roamkey-gtk/src/single_instance.rs:46` `GUI_SOCKET_NAME = "roamkey-gui.sock"`，`:81` `default_socket_path()?.with_file_name(GUI_SOCKET_NAME)`。Windows 用 `TcpListener::bind(("127.0.0.1", GUI_LOCK_PORT))`（`:123-135`）。
- 其他依赖 `HOME` 的地方：
  - 配置目录：Unix 上是 `$XDG_CONFIG_HOME`，没有就用 `$HOME/.config` 拼上 `roamkey/`；Windows 上是 `LOCALAPPDATA` 或 `USERPROFILE`（`roamkey/src/config.rs:63-78`）。证书文件名 `roamkey.pem`（`config.rs:46`）。路径优先取 `--cert-path`，其次取配置文件里的 `cert_path`（`config.rs:639-642`），缺省值的拼法没读完，推断在配置目录里。
  - 日志与崩溃日志：macOS `$HOME/Library/Logs/RoamKey`；Linux `$XDG_STATE_HOME/roamkey`，没有就用 `$HOME/.local/state/roamkey`；Windows `%LOCALAPPDATA%\RoamKey\logs`（`roamkey/src/panic_log.rs:71-100`），`file_log.rs:42` 也用这个目录。
  - macOS 文件传输缓存：`$HOME/Library/Caches/RoamKey`（`roamkey/src/file_transfer/mod.rs:509`）。
  - 字形字体缓存：`$XDG_CACHE_HOME`，没有就用 `$HOME/.cache`（`roamkey-gtk/src/glyph_font.rs:75-78`）。
  - Linux 首次启动安装桌面文件：`roamkey/src/desktop_install.rs:43, 57`。
  - 查找应用桌面文件：`input-capture/src/desktop_entries.rs:216, 228, 244`。
  - libei 令牌：`input-emulation/src/libei.rs:57-65`。
- 界面拉起后台时把自己的命令行参数原样转给子进程（`roamkey/src/main.rs:177-179` `.args(std::env::args().skip(1)).arg("daemon")`）；环境变量按子进程默认继承（推断，代码里没看到 `env_clear`）。所以给界面设一个不同的 `HOME`，后台、配置、证书、日志都会一起换到新位置。
- GTK 本身会不会因 `HOME` 不同找不到主题或字体配置：这一点是 GTK 和 fontconfig 的行为，代码里没有相关处理，**仓库内没查到**。

## 9. 主窗口状态的来源

**结论**：
- 全量状态：后台每接受一个新的 IPC 连接，就自动生成一次 `Sync`。界面断线重连后也会主动发一次 `Sync`。`Sync` 会回 10 类事件（不同步入站会话，见下）。
- 关闭只隐藏：没有统一的入口函数，三个平台各写了一段 `connect_close_request`。
- 窗口尺寸：主窗口尺寸写死在 `.ui` 里。

**依据（读到的事实）**
- 自动 `Sync`：`roamkey-ipc/src/listen.rs:131-143` 在 `poll_accept` 拿到新连接后返回 `FrontendRequest::Sync`。界面重连路径：`roamkey-gtk/src/window.rs:799-806` `rebind_frontend` 发 `FrontendRequest::Sync`。后台处理：`service.rs:498` 调用 `sync_frontend`（`service.rs:1577-1606`），依次发出：
  1. `Enumerate(Vec<(handle, ClientConfig, ClientState)>)`（经 `enumerate()`，`:1725-1728`）
  2. `EmulationStatus`
  3. `CaptureStatus`
  4. `PortChanged(port, None)`
  5. `PublicKeyFingerprint`
  6. `ReleaseThreshold`
  7. `ReleaseBind`
  8. `MdnsDiscovery`
  9. `AuthorizedUpdated(HashMap<fp, IncomingPeerConfig>)`
  10. `SuppressedAppsUpdated`
  11. 若干条 `RemoteHostState{fingerprint, addr, state}`（每台远端主机一条）

  **不包含** `DeviceConnected` / `IncomingDisconnected`（定义在 `roamkey-ipc/src/lib.rs:712, 723`），也就是说当前有哪些入站会话不会被重新同步。
- 关闭只隐藏：`roamkey-gtk/src/lib.rs` 的 `build_ui` 里有三个按平台的 cfg 块：
  - Linux `:516-519`
  - Windows `:545-548`，只在 `windows_tray::setup` 返回 Some 时才挂上
  - macOS `:556-559`

  三处都是 `window.set_visible(false); Propagation::Stop`，没有抽成函数。这个文件正在被其他代理修改，行号可能变。
- 尺寸：`roamkey-gtk/resources/window.ui:6-7` `default-width 600`、`default-height 1400`。代码里只有弹窗会 `set_default_width`（`window.rs:686, 763, 1017, 1079`），主窗口没有在代码里设置尺寸。

---

## 对方案有影响的意外发现

1. **每 30 秒的"刷新"会让对方看到一次下线再上线**。`Discovery::register()` 每次都先 `unregister` 再 `register`（`discovery.rs:250-252`），而 `refresh()` 不判断 primary 有没有变化就直接调用它（`:319-323`）。`service.rs:399-400` 的注释说"primary 没变时是空操作"，但代码里没有这个判断。`mdns-sd` 的 `unregister` 会发 goodbye 包，120ms 后还会重发一次（`$M/src/service_daemon.rs:3495-3530`）。推断：做"在线/下线"判断，或者把 `ServiceRemoved` 接进状态机之前，必须先把它改成"TXT 有变化才重新 `register`，并且不先 `unregister`"。否则每 30 秒所有设备都会闪一次"离线"。
2. **mDNS 发现的端口没有用上**。连接用的端口只来自配置（`connect.rs:756`），SRV 里的端口只写日志（`discovery.rs:432`）。要做自动发现并加入，或者在一台电脑上用不同端口跑多个实例，都得把 SRV 端口传进事件和拨号流程。
3. **主控端加指纹校验的成本很低**。webrtc-dtls 0.12 在 `insecure_skip_verify: true` 时仍会调用 `verify_peer_certificate`（`flight5.rs:750-759`），不用改加密配置，只要在 `connect()` 的 `Config` 上加一个闭包。
4. **从名单移除后，入站会话还会继续回放键鼠**（见第 4 条）。"断开"这个功能光改授权名单不够，必须新增关闭会话的接口。
5. **`Sync` 不同步入站会话**（见第 9 条）。新首屏要显示"已被谁连接"，界面重连后会丢失这个状态，需要把它补进 `sync_frontend`。
6. **工作区已经有 `scripts/dev-instance.sh`（未跟踪的新文件）**。它用 `env -i` 加独立的 `HOME` 和 `XDG_RUNTIME_DIR`、dummy 后端、不同端口，在一台电脑上起多个后台实例（`:125-131`），并提示套接字路径不能超过约 104 字符（`:118-119`）。但它**没有覆盖 mDNS 实例名**（实例名仍取 `gethostname`），所以本机多实例会触发 mDNS 冲突改名。
7. **`config.rs` 里已经出现 `legacy_default_path` 和 `LEGACY_CERT_FILE_NAME = "mousehop.pem"`、`import_legacy_config`**（`config.rs:50-61` 附近，这个文件有未提交改动）。调研文档里"FR-023 按现状无法兑现"的结论可能已经被另一个代理的改动改变了，以最终代码为准。
8. **Linux 发布构建固定在 ubuntu-22.04**（`release.yml:28, 61`），这是提高 libadwaita feature 的硬约束（见第 6 条）。Windows 的 GTK 缓存键是常量，升级 feature 之后 CI 可能还在用旧缓存的构建产物。
