# 界面前端（roamkey-gtk）结构地图

> 调研报告原文，2026-12-21 由只读子代理（Sonnet（Explore））读代码后给出，未改动任何文件。
> 这是技术调研资料，不是需求，也不是已采纳的方案。主 Agent 只抽查了其中一部分；被采纳的决定以各 feature 的 `research.md` 和 `plan.md` 为准。
> 文中的行号是调研当时（提交 `122b5ad`）的位置，会随代码变化。

以下是 `roamkey-gtk` 的结构地图。全程只读，没有启动应用，也没有运行 cargo build。

**1. 文件与资源**
- `src/`
  - `lib.rs`：入口 `run`、`gtk_main`、`build_ui`、IPC 事件分发、`setup_menu`。
  - `window.rs` 与 `window/imp.rs`：主窗口，包含请求发送和状态更新。
  - `client_row.rs` 与 `client_row/imp.rs`：电脑行。
  - `client_object.rs`、`key_object.rs`、`running_app_object.rs`：列表数据对象。
  - `key_row.rs`：已授权设备行。
  - `authorization_window.rs`：连接授权弹窗。
  - `fingerprint_window.rs`：指纹弹窗。
  - `clipboard_privacy_window.rs`：剪贴板屏蔽应用弹窗。
  - `lock_recovery_window.rs`：对端锁屏恢复弹窗。
  - `release_shortcut.rs`：释放快捷键录制。
  - `glyph_font.rs`：注册内置字体。
  - `modal_keys.rs`：弹窗按键处理。
  - `single_instance.rs`：GUI 单实例锁，并通知已有窗口前置。
  - `linux_tray.rs`、`windows_tray.rs`、`macos_status_item.rs`：三个系统各自的托盘。
  - `macos_privacy.rs`：辅助功能权限。
- `resources/`
  - `window.ui`：主窗口。
  - `client_row.ui`：电脑行。
  - `key_row.ui`：授权设备行。
  - `authorization_window.ui`、`fingerprint_window.ui`、`clipboard_privacy_window.ui`、`lock_recovery_window.ui`：对应四个弹窗。
  - `com.roamkey.RoamKey.svg`：应用图标。
  - `icons/roamkey-tray.svg`：托盘图标。
  - `icons/scalable/**`：13 个内置符号图标。
- 编译方式：`build.rs:3` 调用 `glib_build_tools::compile_resources`，输入是 `resources.gresource.xml`，前缀 `/com/roamkey/RoamKey`，产物是 `roamkey.gresource`。`lib.rs:~176` 用 `resources_register_include!` 注册，`load_icons` 再把图标路径加入图标主题。

**2. 主窗口**
- 窗口类是 `RoamKeyWindow`，继承 `AdwApplicationWindow`（`window.ui:5`）。实现在 `window/imp.rs`，包装在 `window.rs`。
- 默认尺寸 600×1400（`window.ui:6-7`）。
- 窗口结构：`AdwHeaderBar` 加 `AdwToastOverlay`，里面是滚动区的 `AdwStatusPage` 和 `AdwClamp`。`Clamp` 中依次是这些 `AdwPreferencesGroup`：
  - 捕获/模拟状态（`window.ui:44`）。
  - 通用：总开关、主机名与端口、证书指纹（`:103`）。
  - 自动释放：滑块（`:198`）。
  - 出站连接：`client_list`（`:247`）。
  - 入站连接：`authorized_list`（`:280`）。
  - 网络发现：mDNS 开关（`:313`）。
  - 剪贴板隐私（`:330`）。
  - 释放快捷键（`:351`）。
  - 关于（`:379`）。
- `client_row.ui:3` 是 `AdwExpanderRow`。标题行有启用开关 `enable_switch`、DNS 解析按钮和转圈图标。展开后的设置项有：
  - 主机名、端口。
  - 位置（下拉）。
  - 需修饰键才能跨屏（开关）和跨屏修饰键（下拉）。
  - 连接地址（下拉）。
  - Command 当 Control（开关）。
  - 剪贴板发送、接收（开关）。
  - 删除。

**3. 界面与后台**
- 它们是同一个可执行文件里的两个进程。GUI 进程用 `start_service` 把自己以 `daemon` 参数再启动一份（`roamkey/src/main.rs:~168`），两者通过 Unix socket 的 `roamkey-ipc` 通信。
- 收事件：`lib.rs:~263 spawn_ipc_reader` 读取 `FrontendEvent`，`lib.rs:~576-640` 的循环分发给窗口。
- 发请求：`window.rs:788 request()` 写入 `FrontendRequest`。断线时 `lib.rs:~290 reconnect_ipc` 会重连。
- 例子是 mDNS 开关：
  - `window/imp.rs:368` 的 `connect_state_set` 调用 `request_mdns_discovery`（`window.rs:641`）。
  - 它发送 `SetMdnsDiscovery`，后台在 `roamkey/src/service.rs:528` 处理：改配置、开关发现、回发 `MdnsDiscovery` 事件、保存配置。
  - GUI 收到事件后调用 `set_mdns_discovery` 同步开关。

**4. 菜单与托盘**
- 菜单栏只在 macOS 上有（`setup_menu`，`lib.rs:~290`），只有 File 菜单，含 Close Window 和 Quit。
- Linux 用 ksni 托盘（`linux_tray.rs:146,155`），Windows 用 Win32 的 `Shell_NotifyIcon`（`windows_tray.rs:369-371`），菜单项都是 Open RoamKey 和 Quit RoamKey。
- macOS 用 NSStatusItem，菜单项同样是 Open 和 Quit（`macos_status_item.rs:56-58`）。
- 关闭窗口只是隐藏，进程继续运行，并有 hold 保活。依据是 Linux 的 `lib.rs:~416`、Windows 的 `~438`、macOS 的 `~500`。Windows 只有托盘创建成功才这么做，否则关窗即退出。
- 能不显示窗口启动：macOS 上设环境变量 `ROAMKEY_HIDDEN=1`（`lib.rs:648-654`）。Linux 和 Windows 没找到对应开关，启动时会直接 `present`。

**5. macOS 专属**
- `macos_privacy.rs`（365 行）：
  - 检测辅助功能权限（`AXIsProcessTrusted`），每秒轮询。
  - 触发系统授权提示，并强制登记输入监控。
  - 打开系统设置，重启 .app。
  - 用 osascript 弹出「Relaunch Required」对话框。
  - 授权被撤销时进程自行退出。
- 没有 `.m` 文件。`macos_status_item.rs` 通过 `objc_msgSend` 和 `objc_allocateClassPair` 的 FFI 手工调用 AppKit，链接 AppKit 与 objc，用来创建 NSStatusItem、NSMenu，并设置激活策略。
- `build-aux/macos-lsui-element.plist` 加入 `LSUIElement`（无 Dock 图标）、`NSAppSleepDisabled`、输入监控的权限说明文字，以及 AppleEvents 的权限说明文字。
- 打包：`roamkey/Cargo.toml:128` 的 `osx_info_plist_exts` 引用它。流程是 `release.yml:176-215` 的 `cargo bundle --release`（必须在 `roamkey/` 下运行），然后 `scripts/copy-macos-dylib.sh`，再 `scripts/sign-and-notarize.sh` 签名、公证并制作 dmg。

**6. 文字**
- `.ui` 里有 `translatable="yes"` 的约 87 处（window 37、client_row 24、key_row 12、clipboard_privacy 7、authorization 3、fingerprint 2、lock_recovery 2）。
- `.ui` 里还有约 29 处用户可见字符串没有标 translatable，如 `window.ui:48`、`:120`、`:184`、`:268`、`:301`。
- Rust 里大约有 60 到 70 条用户可见字符串（粗略估计，没有精确统计）。它们都是直接写死的英文，没有经过任何函数，例如：
  - `window.rs:910-916` 的状态行文字。
  - `lib.rs:605-615` 的 toast，用 `format!` 拼接。
  - `window.rs:1059`。
  - `macos_privacy.rs:213`。
  - 托盘和菜单标签。
  - `lock_recovery_window` 的 content。
- 没找到 gettext、po 目录、LINGUAS 或任何翻译机制。

**7. 版本**
- `Cargo.toml` 里是 `gtk4 0.9.0`（feature `v4_6`）、`libadwaita 0.7.0`（feature `v1_1`）、`glib-build-tools 0.20.0`。没有直接依赖 glib，由 gtk4 带入。
- `Cargo.lock` 锁定 gtk4 0.9.7、gdk4 0.9.6、gsk4 0.9.6、libadwaita 0.7.2、glib 0.20.12。
- 本机安装 gtk4 4.24.2、libadwaita 1.10.0。

**8. 运行**
- 从源码启动：`cargo run -p roamkey`。默认开启 `gtk` feature，无子命令时就启动 GUI 并拉起 daemon（`roamkey/Cargo.toml:96,105`）。
- 全局参数（`roamkey/src/config.rs:141-168`）：
  - `-p/--port`：监听端口。
  - `-c/--config`：配置文件路径。
  - `--capture-backend`、`--emulation-backend`。
  - `--cert-path`：证书路径。
- 子命令（同文件 `:171-190`）：`test-emulation`（`--mouse --keyboard --scroll`）、`test-capture`、`cli`（roamkey-cli 的子命令）、`daemon`、`firewall`（`--remove --dry-run`）、macOS 专用的 `ax-probe`。
- 环境变量：`ROAMKEY_LOG_LEVEL`、`ROAMKEY_LOG_FILE`、`ROAMKEY_HIDDEN`、`ROAMKEY_DISABLE_TCC_WATCH`。
- 与已运行实例隔离：可以用 `-c` 和 `-p`，但 IPC socket 路径写死，`roamkey-ipc/src/lib.rs:840-852` 在 Linux 用 `$XDG_RUNTIME_DIR/roamkey-socket.sock`，在 macOS 用 `~/Library/Caches/`。GUI 单实例的 `roamkey-gui.sock` 也一样。
- 结论：只加 `-c` 和 `-p` 隔离不彻底，会和已运行的那份冲突。要隔离需要改代码，或者换一个 `HOME`（macOS）或 `XDG_RUNTIME_DIR`（Linux）。

**9. 测试**
- 只有 `lock_recovery_window.rs:68` 的 2 个单元测试。没找到任何渲染成 PNG 的代码。
- 离屏渲染在 gtk4 0.9.7、gsk4 0.9.6、gdk4 0.9.6 下可行，各个 API 都存在：
  - `gtk::WidgetPaintable::new`（`widget_paintable.rs:24`）。
  - `Snapshot::to_node`（`snapshot.rs:305`）。
  - `gsk::CairoRenderer::new`（`cairo_renderer.rs:19`）。
  - `Renderer::realize_for_display`、`render_texture`（`renderer.rs:80,109`）。
  - `gdk::Texture::save_to_png`（`texture.rs:138`）。
- 前提：这些 API 需要一个 `gdk::Display`，也就是需要窗口系统。在没有显示器的 Linux 上要用 xvfb 或 broadway；macOS 上有登录会话时可行。
- 控件需要先 `measure` 和 `allocate`，不 present 也可以。没有实际验证过。

**10. 自定义绘制与拖拽**
- 没找到 `DrawingArea`、`Fixed`、`GestureDrag`、`DragSource`。
- 自定义 Widget 子类有 7 个，都是模板子类：Window、ClientRow、KeyRow 和 4 个弹窗。它们的 `impl WidgetImpl` 都是空实现，没有自定义 snapshot。
- 没有 CSS 文件，也没有 `CssProvider`。样式全部用内置类（`boxed-list`、`pill`、`flat`、`success`、`warning`、`error`），在 `.ui` 和 Rust 里通过 `add_css_class` 或 `set_css_classes` 切换。
- 字体用 `glyph_font.rs` 注册 `assets/` 下的 `AdwaitaSans-Regular.ttf` 和 `omarchy.ttf`，用于快捷键芯片。
