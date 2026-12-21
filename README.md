<h1>
  <img src="assets/icons/png/roamkey-512.png" alt="RoamKey icon" width="72" height="72" align="middle">
  &nbsp;RoamKey（漫键）
</h1>

[![CI](https://github.com/xanto-ai/roamkey/actions/workflows/rust.yml/badge.svg)](https://github.com/xanto-ai/roamkey/actions/workflows/rust.yml) [![Cachix](https://github.com/xanto-ai/roamkey/actions/workflows/cachix.yml/badge.svg)](https://github.com/xanto-ai/roamkey/actions/workflows/cachix.yml) [![Release](https://github.com/xanto-ai/roamkey/actions/workflows/release.yml/badge.svg)](https://github.com/xanto-ai/roamkey/actions/workflows/release.yml)

[![license: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](./LICENSE)

> RoamKey is a modified version of [Mousehop](https://github.com/jondkinney/mousehop)
> by Jon Kinney and the Mousehop contributors, which is itself a fork of
> [lan-mouse](https://github.com/feschber/lan-mouse) by Ferdinand Schober
> ([feschber](https://github.com/feschber)) and its contributors. Mousehop was
> forked from lan-mouse in April 2026 and rebranded in May 2026; RoamKey was
> forked from Mousehop and rebranded in December 2026. It is distributed under
> the same GNU GPL-3.0-or-later license. Huge thanks to the original authors and
> contributors — see [`NOTICE`](./NOTICE) for attribution details.

**漫键**（RoamKey）是一款跨平台的局域网键鼠共享软件：用一套鼠标和键盘，在多台 Linux、macOS、Windows 电脑之间无缝切换，并同步剪贴板。

RoamKey is a *cross-platform* mouse and keyboard sharing software similar to universal-control on Apple devices.
It allows for using multiple PCs via a single set of mouse and keyboard.
This is also known as a Software KVM switch.

Goal of this project is to be an open-source alternative to proprietary tools like [Synergy 2/3](https://symless.com/synergy), [Share Mouse](https://www.sharemouse.com/de/)
and other open source tools like [Deskflow](https://github.com/deskflow/deskflow) or [Input Leap](https://github.com/input-leap) (Synergy fork).

Focus lies on performance, ease of use and a maintainable implementation that can be expanded to support additional backends for e.g. Android, iOS, ... in the future.

***blazingly fast™*** because it's written in rust.

- _Now with a gtk frontend_

<p align="center">
    <img alt="The RoamKey main window: General settings, Outgoing Auto-Release threshold, paired peers, mDNS discovery, and Clipboard Privacy"
         src="screenshots/roamkey-prefs.png"
         width="420">
</p>


## Encryption

RoamKey encrypts all network traffic using the DTLS implementation provided by [WebRTC.rs](https://github.com/webrtc-rs/webrtc).
There are currently no mitigations in place for timing side-channel attacks.

## OS Support

Most current desktop environments and operating systems are fully supported, this includes
- GNOME >= 45
- KDE Plasma >= 6.1
- Most wlroots based compositors, including Sway (>= 1.8), Hyprland and Wayfire
- Windows
- MacOS


### Caveats / Known Issues

> [!Important]
> - **X11** currently only has support for input emulation, i.e. can only be used on the receiving end.
>
> - **Sway / wlroots**: Wlroots based compositors without libei support on the receiving end currently do not handle modifier events on the client side.
> This results in CTRL / SHIFT / ALT / SUPER keys not working with a sending device that is NOT using the `layer-shell` backend
>
> - **Wayfire**: If you are using [Wayfire](https://github.com/WayfireWM/wayfire), make sure to use a recent version (must be newer than October 23rd) and **add `shortcuts-inhibit` to the list of plugins in your wayfire config!**
> Otherwise input capture will not work.
>
> - **Windows**: The mouse cursor will be invisible when sending input to a Windows system if
> there is no real mouse connected to the machine.

For more detailed information about os support see [Detailed OS Support](#detailed-os-support)

### Android & IOS

A proof of concept for an Android / IOS Application by [rohitsangwan01](https://github.com/rohitsangwan01) can be found [here](https://github.com/rohitsangwan01/lan-mouse-mobile).
It can be used as a remote control for any device supported by RoamKey.

## Installation

> RoamKey is a young fork and is not yet packaged in distribution
> repositories (Arch, Fedora, nixpkgs). Until then, install from a release
> binary, the Nix flake, or build from source.

<details>
    <summary>Nix (flake)</summary>

- flake: [README.md](./nix/README.md)
</details>

<details>
    <summary>MacOS</summary>

- Download the `.dmg` for your Mac (Intel or Apple Silicon) from the releases page
- Open the `.dmg` and drag `RoamKey.app` into `Applications`
- Launch the app — release builds are signed with a Developer ID and notarized by Apple, so it opens with no Gatekeeper prompt
- Use the menu bar item to open the settings window or quit RoamKey. Bundled macOS builds run as a menu bar app and do not keep a Dock icon visible.
- Grant the system permissions RoamKey needs. When Accessibility is not allowed yet, a **Set Up RoamKey** window opens: it lists Accessibility and Input Monitoring with their current status and an **Open Settings** button for each that jumps to the matching System Settings pane. The window refreshes by itself, and once everything is allowed RoamKey restarts on its own. A copy that is not running from an `.app` bundle (a development build) asks you to quit and reopen it instead. If Accessibility is on but Input Monitoring still reads "not allowed" after about ten seconds, the window offers a **Restart RoamKey** button; Accessibility alone is enough for RoamKey to work. Closing the window early is fine: the next launch checks again and shows it again while Accessibility is still missing.
- While this Mac is controlling a peer, RoamKey automatically keeps macOS from starting the idle screen saver or turning off the display. The keep-awake assertion ends as soon as the cursor returns to this Mac.
- If the Mac nevertheless locks after a controlled peer sleeps or disconnects, RoamKey releases capture and shows confirmed recovery status on that peer. Use the keyboard physically attached to the Mac: Shift is a harmless wake key, then wait for the status; type the Mac password only while the peer still reports **locked**. The dialog has no password field, and RoamKey never reads or transports the password. If status becomes **unavailable**, switch the monitor to the Mac or use Touch ID, Apple Watch, or your hardware input switch instead.

</details>

<details>
    <summary>Windows</summary>

- Download `roamkey-windows-x86_64.zip` from the releases page and extract it somewhere permanent — the GTK DLLs next to `roamkey.exe` are required, so keep the folder intact
- Run `roamkey.exe`. No console window appears, and none has to stay open

**Notification area.** Closing the settings window does not quit RoamKey — it
hides to the notification area (the "system tray") and keeps sharing input.

- Left-click the tray icon to show or hide the settings window
- Right-click it for **Open RoamKey** / **Quit RoamKey**
- Quitting from that menu is the only thing that stops input sharing

Windows 11 files new tray icons into the overflow flyout (the `^` chevron) by
default. Drag the RoamKey icon out of the flyout and onto the taskbar to keep
it visible, or find it under Settings → Personalization → Taskbar → Other system
tray icons.

**Start with Windows.** RoamKey registers itself to start when you sign in (see
[Launch at Login](#launch-at-login)); there is nothing to set up by hand.

**Windows Firewall.** When RoamKey starts and the firewall has no rule for this
program yet, it asks once for administrator confirmation and adds an inbound
rule that allows `roamkey.exe` for TCP and UDP. If you decline, RoamKey does not
ask again; run `roamkey firewall` from an elevated prompt to add the rule later
(`roamkey firewall --remove` deletes it, `--dry-run` prints the commands).

**Command line.** `roamkey.exe` is a GUI application, so it prints to the
terminal only when you give it something to do — `roamkey.exe cli list`,
`roamkey.exe --help`, `roamkey.exe daemon`. A plain `roamkey.exe` typed at a
prompt stays silent and detached, so closing that terminal will not take the app
with it; set `ROAMKEY_LOG_LEVEL` (e.g. `debug`) to make a GUI launch log to the
terminal anyway. As with any Windows GUI program, the prompt returns immediately
rather than waiting for the command to finish.

Crashes are recorded either way, at
`%LOCALAPPDATA%\RoamKey\logs\panic.log`.

</details>


<details>
    <summary>Manual Installation</summary>

First make sure to [install the necessary dependencies](#installing-dependencies-for-development--compiling-from-source).

Precompiled release binaries for Windows, MacOS and Linux are available in the [releases section](https://github.com/xanto-ai/roamkey/releases).
For Windows, the depenedencies are included in the .zip file, for other operating systems see [Installing Dependencies](#installing-dependencies-for-development--compiling-from-source).

Alternatively, the `roamkey` binary can be compiled from source (see below).

### Installing desktop file, app icon and firewall rules (optional)
```sh
# install roamkey (replace path/to/ with the correct path)
sudo cp path/to/roamkey /usr/local/bin/

# install app icon
sudo mkdir -p /usr/local/share/icons/hicolor/scalable/apps
sudo cp roamkey-gtk/resources/com.roamkey.RoamKey.svg /usr/local/share/icons/hicolor/scalable/apps

# update icon cache
gtk-update-icon-cache /usr/local/share/icons/hicolor/

# install desktop entry
sudo mkdir -p /usr/local/share/applications
sudo cp com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

Instead of downloading from the releases, the `roamkey` binary
can be easily compiled via cargo or nix:

### Compiling and installing manually:
```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

### Compiling and installing via cargo:
```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey
```

### Compiling and installing via nix:
```sh
# you can find the executable in result/bin/roamkey
nix-build
```
### Conditional compilation
Support for other platforms is omitted automatically based on the active
rust toolchain.

Additionally, available backends and frontends can be configured manually via
[cargo features](https://doc.rust-lang.org/cargo/reference/features.html).

E.g. if only support for sway is needed, the following command produces
an executable with support for only the `layer-shell` capture backend
and `wlroots` emulation backend:
```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```
For a detailed list of available features, checkout the [Cargo.toml](./Cargo.toml)
</details>



## Development

### Git pre-commit hook

This repository includes a local git hooks directory `.githooks/` with a `pre-commit` script that enforces formatting, lints, and tests before allowing a commit.  It is optional to enable it, but it will prevent you from committing code with failing unit tests or that needs clippy/fmt fixes. To enable the hook locally:

1. Make the hook executable:

```sh
chmod +x .githooks/pre-commit
```

2. Point git to the hooks directory (one-time per clone):

```sh
git config core.hooksPath .githooks
```

The `pre-commit` script runs `cargo fmt --all` (and fails if files were modified), `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace --all-features`.

### Dependencies & Compiling from Source
<details>
    <summary>MacOS</summary>

```sh
# Install dependencies
brew install libadwaita pkg-config imagemagick
cargo install cargo-bundle
# Create the macOS icon file
scripts/makeicns.sh
# Create the .app bundle
cargo bundle
# Copy all dynamic libraries into the bundle, and update the bundle to find them there
scripts/copy-macos-dylib.sh
```
</details>

<details>
    <summary>Ubuntu and derivatives</summary>

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev
```
</details>

<details>
    <summary>Arch and derivatives</summary>

```sh
sudo pacman -S libadwaita gtk libx11 libxtst
```
</details>

<details>
    <summary>Fedora and derivatives</summary>

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```
</details>
<details>
    <summary>Nix</summary>

```sh
nix-shell .
```
</details>
<details>
    <summary>Nix (flake)</summary>

```sh
nix develop
```
</details>

<details>
    <summary>Windows</summary>

- First install [Rust](https://www.rust-lang.org/tools/install).

- Then follow the instructions at [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html)

*TLDR:*

Build gtk from source

- The following commands should be run in an **admin power shell** instance:
```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

- The following commands should be run in a **regular power shell** instance:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

- Relaunch your powershell instance so the changes in the environment are reflected.
```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

- **Make sure to add the directory** `C:\gtk-build\gtk\x64\release\bin`
[**to the `PATH` environment variable**]((https://learn.microsoft.com/en-us/previous-versions/office/developer/sharepoint-2010/ee537574(v=office.14))). Otherwise the project will fail to build.

To avoid building GTK from source, it is possible to disable
the gtk frontend (see conditional compilation).
</details>

## Usage
<details>
    <summary>Gtk Frontend</summary>

By default the gtk frontend will open when running `roamkey`.

To connect a device you want to control, simply click the `Add` button and enter the hostname
of the device.

On the *remote* device, authorize your *local* device for incoming traffic using the `Authorize` button
under the "Incoming Connections" section.
The fingerprint for authorization can be found under the general section of your *local* device.
It is of the form "aa:bb:cc:..."

Authorized devices can be persisted using the configuration file (see [Configuration](#configuration)).

If the device still can not be entered, make sure you have UDP port `4252` (or the one selected) opened up in your firewall. Copying files between devices also needs the same port number open for TCP. On Windows RoamKey adds the firewall rule itself (see Windows Firewall); on Linux, `roamkey firewall` adds one for the detected firewall.
</details>

<details>
    <summary>Command Line Interface</summary>

The cli interface can be accessed by passing `cli` as a commandline argument.
Use
```sh
roamkey cli help
```
 to list the available commands and
```sh
roamkey cli <cmd> help
```
for information on how to use a specific command.

</details>

<details>
    <summary>Daemon Mode</summary>

RoamKey can be launched in daemon mode to keep it running in the background (e.g. for use in a systemd-service).

To do so, use the `daemon` subcommand:

```sh
roamkey daemon
```
</details>

## Logs

RoamKey always writes its log to a file as well as to stderr, so there is a record to inspect even when the app was started from the Dock, Finder, a login item or the Start menu (where stderr is discarded):

| OS | Directory |
|---|---|
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (default `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

The background service writes `roamkey.log` and the GUI writes `roamkey-gui.log`. Each file rotates at 20 MiB, keeping three older generations (`roamkey.log.1` is the newest), so the logs never use more than about 160 MiB in total. Crashes still go to `panic.log` in the same directory.

- `ROAMKEY_LOG_LEVEL` sets the filter (`env_logger` syntax). The default is `info`, plus `debug` for the edge-crossing and handover code (`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`).
- `ROAMKEY_LOG_FILE=0` turns the file off and logs to stderr only.

## Launch at Login

RoamKey starts in the background when you sign in, so a machine that is only
controlled is ready after a reboot without anyone opening the app. It starts
with `--hidden`: no main window, only the menu bar or tray icon. On macOS the
**Set Up RoamKey** window still appears if a system permission is
missing.

It is on by default. Turn it off with **Launch at login** in the settings
window's General section, or with `launch_at_login = false` in `config.toml`.
On every start the background service compares the login item with the setting
and the current program path, and corrects the item if the app was moved.

The Flatpak build does not register itself to start at login, because the
sandbox hides its config directory and program path from the desktop; use your
desktop environment's own autostart settings if you want it. If you edit
`launch_at_login` to `false` in `config.toml` by hand, the login item is only
removed the next time RoamKey starts (the switch in the settings window takes
effect immediately). On Windows, when the program path contains non-ASCII
characters (for example a Chinese user name), RoamKey cannot reliably read the
output of `reg` and `netsh`, so it rewrites the login item on every start and
the one-time firewall prompt may appear again even though the rule exists;
everything keeps working.

| OS | Where the login item lives |
|---|---|
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`, which opens the `.app` bundle with `/usr/bin/open -g -a <bundle> --args --hidden` |
| Windows | Value `RoamKey` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, running `"<path>\roamkey.exe" --hidden` |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop` (default `~/.config/autostart/`), running `roamkey --hidden` |

A copy run from a source checkout (a program path below a `target` directory,
or on macOS anywhere outside an `.app` bundle) is never registered.

`--hidden` works on any launch (`roamkey --hidden`), and the environment
variable `ROAMKEY_HIDDEN` still has the same effect. On Windows, if the tray
icon cannot be created the main window is shown anyway, so the app stays
reachable. The background service ignores the flag.

## Upgrading from Mousehop

RoamKey keeps its settings in `$XDG_CONFIG_HOME/roamkey/` (`%LOCALAPPDATA%\RoamKey\`
on Windows), where the previous release, Mousehop, used the `mousehop` directory.
On start, if RoamKey has no configuration of its own yet — there is no
`roamkey.pem`, and `config.toml` is missing or empty — and the Mousehop
directory exists, RoamKey copies Mousehop's `config.toml` and its certificate
(renamed to `roamkey.pem`) over. The Mousehop directory is left untouched. If
the copy fails, the partial files are removed and the import is tried again on
the next start. Nothing is imported when you pass `--config`, or when RoamKey
already has a certificate or a non-empty `config.toml`.

Because the certificate is carried over, the fingerprint stays the same, and
connections and authorizations keep the settings they had (see
[Sharing defaults](#sharing-defaults)).

> [!Important]
> RoamKey and Mousehop use different protocol identifiers and **cannot connect
> to each other**. Replace RoamKey on all of your computers together.

## Systemd Service

In order to start roamkey with a graphical session automatically,
the [systemd-service](service/roamkey.service) can be used:

Copy the file to `~/.config/systemd/user/` and enable the service:

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

Choosing **Quit RoamKey** from the Linux tray stops the running user service
without disabling it. An enabled service therefore starts automatically again
with the next graphical session.

> [!Important]
> Make sure to point `ExecStart=/usr/bin/roamkey daemon` to the actual `roamkey` binary (in case it is not under `/usr/bin`, e.g. when installed manually.


## Configuration
To automatically load clients on startup, the file `$XDG_CONFIG_HOME/roamkey/config.toml` is parsed.
`$XDG_CONFIG_HOME` defaults to `~/.config/`.

To create this file you can copy the following example config:

### Example config
> [!TIP]
> key symbols in the release bind are named according
> to their names in [input-event/src/scancode.rs#L172](input-event/src/scancode.rs#L176).
> This is bound to change

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "iridium"

# define a client on the right side with host name "iridium"
[[clients]]
# position (left | right | top | bottom)
position = "right"
# hostname
hostname = "iridium"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.178.156"]

# define a client on the left side with IP address 192.168.178.189
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "thorium"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "auto" (default) or "fastest"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
```

Where `left` can be either `left`, `right`, `top` or `bottom`.

### Sharing defaults

Every connection has four sharing switches. Clipboard text and files are
separate: each direction has its own switch, per computer.

| Key | Where | Meaning |
|---|---|---|
| `clipboard_send` | `[[clients]]` | text you copy here goes to this computer |
| `clipboard_receive` | `[[clients]]` | text copied on this computer is applied here |
| `file_send` | `[[clients]]` | files you copy or drag here can go to this computer |
| `file_receive` | `[[clients]]` | files copied or dragged on this computer can arrive here |

The same four keys exist on each `[authorized_fingerprints."<fingerprint>"]`
entry, where `*_send` means "to this peer over its incoming connection" and
`*_receive` means "from this peer". See [Clipboard Sync](#clipboard-sync).

- **New connections.** A connection you add, and a computer you authorize, starts
  with all four switches on. The settings window shows them as **Share
  Clipboard With This Peer**, **Accept Clipboard From This Peer**, **Send
  files** and **Receive files**. Authorizing a computer that is already
  authorized only updates its name; its switches keep their values.
- **Existing entries.** An entry keeps the values it has in `config.toml`.
- **Hand-written files.** A missing clipboard key counts as off. A missing
  file key follows the clipboard key of the same entry (`file_send` follows
  `clipboard_send`, `file_receive` follows `clipboard_receive`). The first time
  RoamKey saves the file it writes both file keys out explicitly, true or
  false, so the file keys are independent from then on. The short
  `"<fingerprint>" = "name"` form of `authorized_fingerprints` has every switch off.

Turning a switch off takes effect at once and is kept across restarts.

### macOS Command as Control

On a Mac, each outgoing client has an optional **Use Command as
Control** switch. It is off by default and is useful when the peer runs
Windows or Linux: Command+C/V/A/Z arrives there as Ctrl+C/V/A/Z.

This is a one-way alias, not a swap. Physical Control continues to act
as Control, while Command no longer acts as the peer's Super/Windows
key for that client. The setting can also be enabled with
`command_as_ctrl = true` on the corresponding `[[clients]]` entry and
is ignored when roamkey is running on a non-macOS sender.

### Require a modifier to cross

Each outgoing client has an optional **Require Modifier to Cross** switch. When
enabled, moving into that client's configured edge does nothing unless the
selected modifier is currently held; with the modifier held, crossing behaves
exactly like automatic crossing. Either the left or right key works. On
backends that expose held-modifier state at the boundary, RoamKey checks it
before locking or hiding the pointer, so a blocked crossing rests at the local
OS edge without a grab/release delay. This preflight is skipped entirely while
the switch is off.

Choose Control, Alt/Option, Shift, or Super/Command/Windows in the GUI. The
equivalent `[[clients]]` settings are `require_crossing_modifier = true` and
`crossing_modifier = "control"`, `"alt"`, `"shift"`, or `"super"`. The
default is off, so existing clients retain automatic edge crossing.

### Multi-homed peers (interfaces, latency, locking)

A peer with more than one address — e.g. a laptop wired *and* on Wi-Fi
at the same time — advertises **every interface's** address over mDNS,
so roamkey discovers them all without you pinning anything. By default
it races them and uses whichever connects first, which can flap onto a
slow Wi-Fi path. The GUI's **Connection Address** dropdown lists every
candidate as `<ip> — Wired/Wi-Fi · <latency>` (the interface kind is
advertised by the peer; latency is a lightweight background probe), and
offers:

- **Auto** (default): race all candidates, biased toward the
  mDNS-advertised primary interface.
- **Fastest**: prefer the lowest-latency reachable candidate and stay
  on it (sticky). It only switches when the active path dies or another
  is *sustainedly and substantially* faster, so it never flaps. Fully
  portable — works on any network with no configuration.
- **A specific address**: pin the connection to that IP **on the
  current network only**. The pin is sticky (no silent failover) and is
  scoped by a network fingerprint (the default-gateway MAC), so a pin
  set at home doesn't break connectivity on a different LAN — there,
  roamkey falls back to the base `mode`.

`mode` persists on the `[[clients]]` entry; per-network pins persist
under a `network_locks` table (keyed by network fingerprint, numeric
IPs only). Discovered addresses, latency, and interface labels are live
runtime state and are not persisted.

## Clipboard Sync

Bi-directional clipboard sync between paired peers: text everywhere, and files and folders on macOS (see [Copying files](#copying-files-macos)). New connections have it on; each switch can be turned off per pair from the GUI or in `config.toml`.

### Per-pair gates

Each direction is independently gated. Both ends must allow it for clipboard text to flow that way:

- **Outgoing**: `clipboard_send` on each `[[clients]]` entry — when true, copies on this device propagate to that peer.
- **Incoming**: `clipboard_receive` on each `[authorized_fingerprints]` entry — when true, clipboard text from that peer is applied to this device's clipboard.

Files have their own pair of switches, `file_send` and `file_receive`, in the same two places. Text is judged by the `clipboard_*` keys and files by the `file_*` keys, so turning files off leaves text sync running, and the other way round. Both ends are checked in each direction. A missing key in `config.toml` counts as off for the clipboard keys and follows the clipboard key for the file keys; see [Sharing defaults](#sharing-defaults) for the defaults of new connections.

### Clipboard from a controlled device (no reverse client needed)

A device that is only *controlled* (it has no `[[clients]]` entry for the controller) can still share its clipboard: copies travel back over the controller's existing incoming connection. This keeps a one-controller layout (e.g. a center machine driving left and right machines) instead of configuring every device as a client of every other one. Both ends allow it:

- **Controlled device**: `clipboard_send = true` on the controller's `[authorized_fingerprints]` entry (GUI: **Send Clipboard Back To This Peer**).
- **Controller**: `clipboard_receive = true` on that device's `[[clients]]` entry (GUI: **Accept Clipboard From This Peer**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "right-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

The controller applies the text and forwards it to its other clipboard peers, so all devices converge. Copies on the controlled device are only sent while the controller is connected; a copy made while disconnected is not queued.

### Copying files (macOS)

Files and folders copied in Finder (one or many, any size) can be pasted on another device. File copying and dragging a file across the screen edge are governed by the per-pair **Send files** (`file_send`) and **Receive files** (`file_receive`) switches, which are independent of the clipboard text switches. Files route the same way as text, including through a controller that relays between two controlled devices.

Transfer is lazy: copying only announces the file list. The bytes move when you press **⌘V** on the receiving device:

1. RoamKey holds back the ⌘V and downloads the files into `~/Library/Caches/RoamKey/received/`.
2. It puts them on the pasteboard as regular file URLs, then sends the ⌘V on to the app, so Finder (or any app that accepts pasted files) copies them to the destination.
3. If the download takes longer than 15 seconds, it doesn't paste automatically. Instead it shows a notification; press ⌘V again to paste.

A download over 50 MB shows a notification when it starts. Failures also show a notification and are written to the log.

Details:

- **Shortcut**: only plain ⌘V is held back. ⌘⇧V and Edit → Paste in a menu behave as usual.
- **Transport**: files go over TLS on **TCP**, on the same port number as the UDP input traffic (`4252` by default). The device that dials the input connection also opens the TCP connection, so no extra pairing is needed. The connection is authenticated with the same certificates; the server certificate must match the one seen on the live input session.
- **Relaying**: a device in the middle streams the files straight through without writing them to its disk.
- **Size and performance**: files are streamed in chunks, so their size doesn't affect memory use. Transfers run on their own threads, so input stays responsive during a large copy.
- **Received files**: they stay in the cache until the next download or a restart, so pasting the same files again works without downloading them twice.
- **Availability**: the source device must still be connected and still hold the copied files when you paste.
- **Platforms**: only macOS supports file transfer at the moment. A peer announces this when it connects. Other platforms do not take part in file offers or drags; keyboard, mouse and text clipboard work as usual.
- **Peers without file transfer**: the settings window greys out **Send files** and **Receive files** for such a peer and says "This peer doesn't support file transfer yet" (or "This device doesn't support file transfer yet" when this computer is the one that cannot). Dragging files towards a peer that cannot take them shows a macOS notification, and a file copy announced by a peer to a computer that cannot take files shows a note in the settings window. The switch values are not changed.

### Limitations

- **Text and files only** (files on macOS only; see Platforms above). No images, RTF/HTML, or multi-format pasteboard.
- **4 KiB max text payload** (originator fingerprint + content + length prefixes, conservative against typical UDP MTU). Larger copies are dropped at the sender with a debug log; the local clipboard is unaffected.
- **UTF-8 only**. Invalid byte sequences are rejected.
- Polling-based change detection (no native pasteboard event API exists on macOS), so very rapid recopies within a single poll tick may be coalesced.

### App-source suppression

A per-OS suppression list lets you mark applications whose clipboard contents must never propagate (password managers, sensitive editors, Apple Messages, etc.). The frontmost app at the moment of copy is checked against the host-OS slot of `clipboard_suppress_apps`:

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

Each machine reads/writes only the slot matching its own OS — the others round-trip untouched, so a single config can be shared across machines (dotfiles / Syncthing / etc.) without any one machine bleeding identifiers into the wrong section.

The GUI exposes this via **Clipboard Privacy → Manage**: a searchable picker of the apps currently running on this device (with name + icon), plus a list of currently-suppressed apps with one-click removal.

### Automatic suppression on macOS

In addition to the user list, macOS clipboards stamped with the [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/) UTI (the community convention used by 1Password, Bitwarden, KeePassXC, and most modern password managers) are auto-suppressed without needing a manual entry.

### Loop prevention for 3+ peer fan-out

The wire frame carries the originator's TLS certificate fingerprint. The Service tracks `(originator_fp, content_hash)` for 1 second to prevent rebroadcast cycles in N-peer topologies (A→B→C won't echo back to A).

## Roadmap
- [x] Graphical frontend (gtk + libadwaita)
- [x] respect xdg-config-home for config file location.
- [x] IP Address switching
- [x] Liveness tracking Automatically ungrab mouse when client unreachable
- [x] Liveness tracking: Automatically release keys, when server offline
- [x] MacOS KeyCode Translation
- [x] Libei Input Capture
- [x] MacOS Input Capture
- [x] Windows Input Capture
- [x] Encryption
- [ ] X11 Input Capture
- [ ] Latency measurement and visualization
- [ ] Bandwidth usage measurement and visualization
- [x] Clipboard support (text, per-pair, with app-source suppression)
- [x] Clipboard file copy/paste (macOS, lazy transfer on paste)


## Detailed OS Support

In order to use a device for sending events, an **input-capture** backend is required, while receiving events requires
a supported **input-emulation** *and* **input-capture** backend.

A suitable backend is chosen automatically based on the active desktop environment / compositor.

The following sections detail the emulation and capture backends provided by roamkey and their support in desktop environments / operating systems.

### Input Emulation Support

| Desktop / Backend         | wlroots                  | libei                    | remote-desktop portal    | windows                  |   macos                                | x11                |
|---------------------------|--------------------------|--------------------------|--------------------------|--------------------------|----------------------------------------|--------------------|
| Wayland (wlroots)         | :heavy_check_mark:       |                          |                          |                          |                                        |                    |
| Wayland (KDE)             |                          | :heavy_check_mark:       | :heavy_check_mark:       |                          |                                        |                    |
| Wayland (Gnome)           |                          | :heavy_check_mark:       | :heavy_check_mark:       |                          |                                        |                    |
| Windows                   |                          |                          |                          | :heavy_check_mark:       |                                        |                    |
| MacOS                     |                          |                          |                          |                          |   :heavy_check_mark:                   |                    |
| X11                       |                          |                          |                          |                          |                                        | :heavy_check_mark: |

- `wlroots`: This backend makes use of the [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) and [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1) protocols and is supported by most wlroots based compositors.
- `libei`: This backend uses [libei](https://gitlab.freedesktop.org/libinput/libei) and is supported by GNOME >= 45 or KDE Plasma >= 6.1.
- `xdp`: This backend uses the [freedesktop remote-desktop-portal](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop) and is supported on GNOME and Plasma.
- `x11`: Backend for X11 sessions.
- `windows`: Backend for Windows.
- `macos`: Backend for MacOS.



### Input Capture Support

| Desktop / Backend         | layer-shell              | libei                    | windows                  |   macos                                | x11 |
|---------------------------|--------------------------|--------------------------|--------------------------|----------------------------------------|-----|
| Wayland (wlroots)         | :heavy_check_mark:       |                          |                          |                                        |     |
| Wayland (KDE)             | :heavy_check_mark:       | :heavy_check_mark:       |                          |                                        |     |
| Wayland (Gnome)           |                          | :heavy_check_mark:       |                          |                                        |     |
| Windows                   |                          |                          | :heavy_check_mark:       |                                        |     |
| MacOS                     |                          |                          |                          |   :heavy_check_mark:                   |     |
| X11                       |                          |                          |                          |                                        | WIP |

- `layer-shell`: This backend creates a single pixel wide window on the edges of Displays to capture the cursor using the [layer-shell protocol](https://wayland.app/protocols/wlr-layer-shell-unstable-v1).
- `libei`: This backend uses [libei](https://gitlab.freedesktop.org/libinput/libei) and is supported by GNOME >= 45 or KDE Plasma >= 6.1.
- Hyprland automatically prefers `layer-shell` capture because monitor hotplug can make its input-capture portal publish transient pointer barriers that tear down the EIS keyboard seat. An explicit backend selection still takes precedence.
- Current peers exchange their full logical monitor topology, allowing cross-screen entry, return tracking, and cursor warps to follow exposed edges in stepped or negative-origin multi-monitor layouts. Older peers continue to use rectangular display bounds.
- On layer-shell, local fallback returns explicitly place the cursor at the current display edge after releasing the pointer lock when the compositor supports virtual-pointer input. Other compositors use the pointer-lock position hint.
- `windows`: Backend for input capture on Windows.
- `macos`: Backend for input capture on MacOS.
- `x11`: TODO (not yet supported)
