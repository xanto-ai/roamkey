# General Software Architecture

## Events

Each instance of roamkey can emit and receive events, where
an event is either a mouse or keyboard event for now.

The general Architecture is shown in the following flow chart:
```mermaid
graph TD
    A[Wayland Backend] -->|WaylandEvent| D{Input}
    B[X11 Backend] -->|X11Event| D{Input}
    C[Windows Backend] -->|WindowsEvent| D{Input}
    D -->|Abstract Event| E[Emitter]
    E -->|Udp Event| F[Receiver]
    F -->|Abstract Event| G{Dispatcher}
    G -->|Wayland Event| H[Wayland Backend]
    G -->|X11 Event| I[X11 Backend]
    G -->|Windows Event| J[Windows Backend]
```

### Input
The input component is responsible for translating inputs from a given backend
to a standardized format and passing them to the event emitter.

#### macOS 上用远程软件接管本机

跨屏后，远程软件向这台 Mac 注入键鼠事件时，RoamKey 会把识别出的首个事件留在本机，
显示光标，并通过 `AutoRelease` 结束转发、通知对端释放按键。远程指针触边时仍留在本机。
用实体鼠标再次跨屏即可恢复转发。

RoamKey 根据 macOS 提供的事件来源判断，无需配置软件名单。其他进程注入的事件和
未提供进程号的私有事件源都会触发接管，因此自动化工具模拟的输入也会留在本机。
RoamKey 自身回放的鼠标移动仍可触发跨屏返回。

如果远程软件通过虚拟 HID 模拟实体设备，系统可能只提供与本地键鼠相同的来源信息。
这时可先使用 RoamKey 的释放快捷键，默认同时按左 Control、左 Shift、左 Command 和左 Option。

双机复测时，两端各打开一个可编辑的文本窗口，分别用不同远程软件重复以下步骤。

1. 从甲机跨到乙机，不移回。远程控制甲机，单击定位、按住拖选、松开后再移动。
   甲机应停止拖选，乙机的插入点和选区应保持不变。甲机日志应出现一次“外部输入接管本机”。
2. 再次跨屏，先用远程键盘输入文字，再滚动页面并将指针移到边缘。
   确认只有甲机响应。用实体鼠标从两端分别跨屏、输入文字并移回。
3. 在跨屏转发期间按住 Shift 或鼠标左键，断开连接后松开，重新连接。
   检查两端都能正常单击、输入小写字母和再次跨屏。

#### macOS 跨机拖放文件

参与拖放的 Mac 都要运行支持文件拖拽的版本。权限看每条连接的文件发送和文件接收开关（`file_send`、`file_receive`），与文字剪贴板开关无关。
要双向拖放，每台机器都要允许向对应设备发送文件、从对应设备接收文件。文件通过与键鼠服务同端口号的 TCP 连接传输。

1. 在 Finder 或桌面选中一个或多个本地文件、文件夹，按住鼠标左键，拖过配置好的屏幕边缘。
2. 跨屏后，光标旁会显示访达列表样式的小图标和圆角文件名标签。多选时会显示堆叠图标和总数。
   继续按住左键，移到目标目录或应用的文件接收区。
   由中间一台 Mac 控制左右两台时，也可以从一侧拖回中间，再拖到另一侧。
3. 松开左键开始复制。松开前按 Esc 取消。源文件保留，普通剪贴板不变。

能识别目录时，RoamKey 先在目标目录下暂存数据，收完再放入文件。同名文件保留原件，
新文件名加序号。Finder 没有返回目录时，以及拖到网页、聊天窗口时，RoamKey 会在文件到齐后
在松手位置发起原生文件拖放。松手后可以移开鼠标。请保持原窗口和对话内容不变，
传输期间再次点击、按键、滚动或切换目标窗口会取消投递，避免误发。
**拖入应用为实验性功能。** 实际接收行为由目标应用决定，包括 Finder 的重名提示和聊天软件是否直接发送文件。
如果应用未确认接收且鼠标仍在原落点，RoamKey 会在 Finder 中显示临时副本。先确认应用里没有附件，再从 Finder
拖入。RoamKey 不会自动重发。
仅支持已有本地文件的拖拽。纯文本、网页链接、符号链接及包含符号链接的文件夹不受支持。
应用拖放缓存位于
`~/Library/Caches/RoamKey/drops/`，后续应用拖放会清理一天前的缓存。

协议通过 `CAP_FILE_DRAG_V1` 协商。双方支持 `CAP_DRAG_PREVIEW_V1` 时，经过已授权屏幕会传递首项文件名、
目录标记和总数，接收机用系统图标重建拖影。自定义图标、照片缩略图和源应用的精确排列不会跨机传输。
旧版只显示通用提示。松开时才向当前交接的目标发出文件请求。
从受控端返回时传递一次性标识，跨第三台时由控制端中转。协议不传递源机绝对路径。
单次跨屏拖拽最长 120 秒。文件传输失败时可查看 `~/Library/Logs/RoamKey/roamkey.log`。

三机复测时，先用包含中文名和嵌套目录的测试文件验证去程、回程以及左右两端互传。
对比文件内容，确认中间电脑没有额外副本。再验证同名落点、Esc 取消、断网重连、
拖动普通窗口、剪贴板粘贴和远程接管。应用测试应使用本地上传测试页或不对外发送的聊天草稿。

使用 `electron scripts/test-macos-file-drop.cjs` 可对构建后的调试程序做本地回归。
测试会短暂显示隔离的 Electron 输入框，检查指针偏移 80 点仍能在原位置读到一份完整附件，
并验证新操作和错误窗口会阻止投递。测试期间请让鼠标停在屏幕中间，不操作键鼠。

在 macOS 上可用以下命令离屏检查拖影尺寸、文件名截断、多选角标与屏幕边界。

```sh
clang -fobjc-arc -fblocks -framework AppKit -framework CoreText -framework ApplicationServices \
  -framework QuartzCore -framework UniformTypeIdentifiers scripts/test-macos-drag-preview.m -o target/test-drag-preview
target/test-drag-preview
```

### Emitter
The event emitter serializes events and sends them over the network
to the correct client.

### Receiver
The receiver receives events over the network and deserializes them into
the standardized event format.

### Dispatcher
The dispatcher component takes events from the event receiver and passes them
to the correct backend corresponding to the type of client.


## Requests

// TODO this currently works differently

Aside from events, requests can be sent via a simple protocol.
For this, a simple tcp server is listening on the same port as the udp
event receiver and accepts requests for connecting to a device or to
request the keymap of a device.

```mermaid
sequenceDiagram
    Alice->>+Bob: Request Connection (secret)
    Bob-->>-Alice: Ack (Keyboard Layout)
```

## Frontend and daemon messages

The GUI and the daemon talk over the local IPC socket using the types in
`roamkey-ipc/src/lib.rs`. The sharing, file-transfer and login settings use these
messages.

Requests (`FrontendRequest`), frontend to daemon:

| Request | Effect |
|---|---|
| `SetClientFileSend(handle, bool)` | `file_send` of an outgoing client |
| `SetClientFileReceive(handle, bool)` | `file_receive` of an outgoing client |
| `SetIncomingPeerFileSend(fingerprint, bool)` | `file_send` of an authorized incoming peer |
| `SetIncomingPeerFileReceive(fingerprint, bool)` | `file_receive` of an authorized incoming peer |
| `SetLaunchAtLogin(bool)` | Setting `launch_at_login`; the daemon updates the login item and answers with `LaunchAtLogin` |

Each change takes effect at once, is written to `config.toml`, and is echoed back
as the client's state or the authorized-peers table. The text switches keep
their own requests (`SetClientClipboardSend` and friends).

Events (`FrontendEvent`), daemon to frontend:

| Event | Meaning |
|---|---|
| `LaunchAtLogin(bool)` | Whether RoamKey is registered to start at login. Sent on sync and after `SetLaunchAtLogin` |
| `LocalFileTransfer(bool)` | Whether this device supports file transfer. Sent on sync |
| `IncomingPeerFileTransfer { fingerprint, supported }` | Whether an incoming peer supports file transfer. `Some` after its handshake, `None` once when it disconnects |
| `FileTransferNotice(FileTransferNotice)` | `PeerUnsupported { peer }`: files were dragged towards a peer without file transfer. `LocalUnsupported { source }`: a peer copied files that this device cannot take, sent once per offer |

For outgoing clients the same answer travels in `ClientState::file_transfer_supported`
(`Option<bool>`, `None` until the handshake). Support is decided by the daemon from
the peer's capability bits (`CAP_FILE_DRAG_V1`, see `file_transfer::peer_supports_file_transfer`);
a platform gains file transfer by advertising that bit in
`roamkey_proto::PROTOCOL_CAPABILITIES`, which currently happens on macOS only.
The frontend never looks at capability bits. A `PeerUnsupported` notice also
produces a system notification on macOS (`roamkey/src/notify.rs`).

`ClientConfig::new_connection()` and `IncomingPeerConfig::new_authorized(description)`
build the initial value of a new connection or authorization with all four sharing
switches on. The `Default` implementations stay all-off, because older stored
formats deserialize through them. Authorizing a fingerprint that already exists only
updates its description.

## Sharing permissions

Text and files are checked against different switches, and each direction is
checked on its own side:

| Content | Outgoing (we send) | Incoming (we accept) |
|---|---|---|
| Clipboard text | `clipboard_send` | `clipboard_receive` |
| File offers, file pulls, file drags | `file_send` | `file_receive` |

Both switches exist per outgoing client (`ClientConfig`) and per authorized incoming
peer (`IncomingPeerConfig`). For an incoming peer, `*_send` governs what is sent back
over its inbound connection and `*_receive` what is accepted from it. The checks are
in `roamkey/src/emulation.rs` (`incoming_may_send`, `incoming_may_receive`, which
pick the key from the `ClipboardPayload` variant) and `roamkey/src/service.rs`
(`handle_clipboard_received` for frames from outgoing clients, `handle_file_pull`,
the drop handling), plus `RoamKeyConnection::may_send_drag` / `may_receive_drag` for
drags. A pull for files we offered is allowed only while `file_send` is on.

`config.toml` serialization: the file keys are always written; a stored entry without
them takes the clipboard value of the same entry once on load (`TomlClient` to
`ClientConfig` in `roamkey/src/config.rs`, and the `Deserialize` implementation of
`IncomingPeerConfig`). Top-level `launch_at_login` (absent means true, only `false`
is written) and `firewall_prompted` (absent means false, only `true` is written)
live in the same file.

## macOS permissions guide

The "Set Up RoamKey" window (`roamkey-gtk/src/permissions_window.rs`, UI in
`roamkey-gtk/resources/permissions_window.ui`) is a separate window, not part of the
main window. It is compiled on macOS only.

The logic is split so that the window can be rendered from fake data:

- `macos_privacy::PermissionStatus { accessibility, input_monitoring }` is plain data.
  `PermissionStatus::current()` reads the real state (`AXIsProcessTrusted`,
  `CGPreflightListenEventAccess`); `missing()` lists what is not granted, in display
  order. `Permission::open_settings()` opens the matching System Settings pane.
- `macos_privacy::relaunch_decision(at_launch, now)` is a pure function returning
  `RelaunchDecision::{NotNeeded, Wait { missing }, RelaunchNow}`. It is keyed on the
  state at launch: a process that started with everything granted never restarts, so
  the restarted process cannot loop.
- `macos_privacy::should_show_guide_at_launch(at_launch)` opens the guide only when
  Accessibility is missing; a false Input Monitoring preflight alone does not.
- `macos_privacy::offer_manual_restart(at_launch, now, since_accessibility_granted)`
  turns on the "Restart RoamKey" button when Accessibility was missing at launch, is
  granted now, Input Monitoring still reads not granted, and at least
  `MANUAL_RESTART_AFTER` (10 s) have passed.
- `PermissionsWindow::show_state(status, GuidePhase)` only renders. `GuidePhase` is
  `Waiting`, `Relaunching` or `ReopenManually` (the build is not inside an `.app`
  bundle, see `can_relaunch()`).

`permissions_window::show_guide` re-checks every second, registers Input Monitoring in
the same process once Accessibility is on (`register_after_accessibility_granted`),
and restarts via `relaunch_bundle()` when `relaunch_decision` says `RelaunchNow`.
Nothing is persisted: every launch re-checks. `watch_accessibility_state` still quits
the process when Accessibility is revoked while running.

## Launch at login and hidden start

`roamkey/src/autostart.rs` registers the login item: a LaunchAgent plist on macOS, the
`HKCU\...\Run` value `RoamKey` via `reg.exe` on Windows, and
`autostart/com.roamkey.RoamKey.desktop` on Linux. All three launch with `--hidden`.
Paths are derived from `HOME` / `XDG_CONFIG_HOME`, so an instance with its own `HOME`
never touches the real login items. `is_dev_build` skips registration for programs
below a `target` directory and, on macOS, outside an `.app` bundle. The service calls
`autostart::sync(config.launch_at_login())` at each start and after
`SetLaunchAtLogin`.

`--hidden` is a global argument. The GUI passes it to `roamkey_gtk::RunOptions`; the
daemon child receives the same arguments and ignores it. `ROAMKEY_HIDDEN` has the same
effect. `show_main_window_at_startup(hidden, has_tray)` still shows the window when
there is no tray icon (Windows tray creation failed).

On Windows, `ensure_firewall_rule` in `roamkey/src/main.rs` runs before the daemon is
started: unless `firewall_prompted` is set, it checks the rule with
`netsh advfirewall firewall show rule name=RoamKey verbose`, and if the program is not
allowed for both TCP and UDP it runs `roamkey firewall` elevated through PowerShell
`Start-Process -Verb RunAs`, then records `firewall_prompted = true`. The rule commands
and output parsing in `roamkey/src/firewall.rs` are pure functions tested on every OS.

## Importing the Mousehop configuration

`config::import_legacy_config(new_dir, legacy_dir)` runs from `Config::new()` when
`--config` is not given. It copies `config.toml` and `mousehop.pem` (as `roamkey.pem`)
from the `mousehop` directory next to RoamKey's own when RoamKey has no configuration yet
(no `roamkey.pem`, and `config.toml` missing or blank). The source is only read; on
failure the files written so far are removed so the next start retries.

## Development tools

**Isolated daemon instances.** `scripts/dev-instance.sh` runs background instances that
each have their own `HOME`, config, log and pid file, with the dummy capture and
emulation backends, so they cannot disturb an installed RoamKey (it refuses port 4252).

```sh
export ROAMKEY_DEV_BASE="$(mktemp -d /tmp/rk.XXXXXX)"   # keep it short
cargo build -p roamkey
scripts/dev-instance.sh start a 4301
scripts/dev-instance.sh status
scripts/dev-instance.sh events a 2                      # print events for 2 s
scripts/dev-instance.sh ipc a '<one-line JSON request>' 2
scripts/dev-instance.sh path a config                   # home | config | socket | log | pid
scripts/dev-instance.sh stop a
```

`ROAMKEY_DEV_BASE` must be a short path: the IPC socket lives under the instance `HOME`
and the total path is limited to about 104 characters (the default macOS `mktemp -d`
directory is too long). `ROAMKEY_BIN` selects the binary (default `target/debug/roamkey`).
With `ROAMKEY_DEV_DEFAULT_CONFIG=1` no `--config` is passed, so the program looks in the
instance's default location, which is how the Mousehop import is exercised.

**UI snapshots.** `roamkey-gtk/examples/ui_snapshot.rs` renders a screen with fake data
to a PNG without showing a window and without touching the daemon, the IPC socket, the
single-instance lock or the config:

```sh
cargo run -p roamkey-gtk --example ui_snapshot -- list
cargo run -p roamkey-gtk --example ui_snapshot -- <screen> <out.png> [width height] [--dark] [--scale N]
```

`--dark` selects the dark style, `--scale` sets the pixel density (default 2). To add a
screen, write a function returning the `gtk::Window` and add one line to `SCREENS`;
widgets that are private to the crate are reached through `roamkey_gtk::dev_snapshot`.

## Problems
The general Idea is to have a bidirectional connection by default, meaning
any connected device can not only receive events but also send events back.

This way when connecting e.g. a PC to a Laptop, either device can be used
to control the other.

It needs to be ensured, that whenever a device is controlled the controlled
device does not transmit the events back to the original sender.
Otherwise events are multiplied and either one of the instances crashes.

To keep the implementation of input backends simple this needs to be handled
on the server level.

## Device State - Active and Inactive
To solve this problem, each device can be in exactly two states:

Either events are sent or received.

This ensures that
- a) Events can never result in a feedback loop.
- b) As soon as a virtual input enters another client, roamkey will stop receiving events,
which ensures clients can only be controlled directly and not indirectly through other clients.

