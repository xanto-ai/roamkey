---
title: "The RoamKey configuration file: config.toml explained"
description: Where config.toml is, an example to copy, the four sharing switches, Command as Control, crossing with a modifier key, and connection addresses.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this page about the configuration file, next to the RoamKey logo on a dark background
product: 0.19.5
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKey reads the file `$XDG_CONFIG_HOME/roamkey/config.toml` when it starts and loads the computers listed there. `$XDG_CONFIG_HOME` defaults to `~/.config/`; on Windows the settings are in `%LOCALAPPDATA%\RoamKey\`. To create the file, copy the example below. The options of a connection can also be set in the settings window.

## Example config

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

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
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
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position` can be `left`, `right`, `top` or `bottom`.

![In config.toml, position says on which side of the host a computer is: with left instead of right, its tile is on the other side](/media/config-file.webp)

The key symbols in `release_bind` are named as in [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.5/input-event/src/scancode.rs). These names are bound to change.

## Keys that RoamKey writes itself

The arrangement made on the canvas is saved in an `[arrangement]` table with one `[[arrangement.cell]]` per computer (`fp`, `x`, `y`, `name`, `os`). The host is at `x = 0, y = 0`. RoamKey rewrites the table whenever the arrangement changes, and every computer keeps its own version of it, which the host refreshes. Do not edit it while RoamKey runs: such a change does not take effect and is overwritten.

RoamKey also writes a few keys on its own once you use the host and join features:

- at the top level: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved` and the `[arrangement]` table;
- on connections it created: `fingerprint`, `managed`, `entered` and `cell`.

You normally do not write these by hand. They are described in [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md#roles-and-joining-configuration-keys).

## Sharing defaults

Every connection has four sharing switches. Clipboard text and files are separate: each direction has its own switch, per computer.

| Key | Where | Meaning |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | text you copy here goes to this computer |
| `clipboard_receive` | `[[clients]]` | text copied on this computer is applied here |
| `file_send` | `[[clients]]` | files you copy or drag here can go to this computer |
| `file_receive` | `[[clients]]` | files copied or dragged on this computer can arrive here |

The same four keys exist on each `[authorized_fingerprints."<fingerprint>"]` entry. There, `*_send` means "to this peer over its incoming connection" and `*_receive` means "from this peer". How the two ends work together is described in [How clipboard sync works](/docs/clipboard-sync/).

- **New connections.** A connection you add, and a computer you authorize, starts with all four switches on. The settings window shows them as **Share Clipboard With This Peer**, **Accept Clipboard From This Peer**, **Send files** and **Receive files**. Authorizing a computer that is already authorized only updates its name; its switches keep their values.
- **Existing entries.** An entry keeps the values it has in `config.toml`.
- **Files written by hand.** A missing clipboard key counts as off. A missing file key follows the clipboard key of the same entry: `file_send` follows `clipboard_send`, and `file_receive` follows `clipboard_receive`. The first time RoamKey saves the file it writes both file keys out explicitly, true or false, so the file keys are independent from then on. The short `"<fingerprint>" = "name"` form of `authorized_fingerprints` has every switch off.

Turning a switch off takes effect at once and is kept across restarts.

![The four sharing switches of a connection in the Settings window: two for the clipboard and two for files, all turned on](/media/window-sharing.en.webp)

## Command as Control on a Mac

On a Mac, each outgoing client has an optional **Use Command as Control** switch. It is off by default. It is useful when the peer runs Windows or Linux: Command+C, V, A and Z arrive there as Ctrl+C, V, A and Z.

This is a one-way alias, not a swap. The physical Control key continues to act as Control, while Command no longer acts as the peer's Super or Windows key for that client. In the file, set `command_as_ctrl = true` on the `[[clients]]` entry. The key is ignored when the sending computer does not run macOS.

## Require a modifier to cross

Each outgoing client has an optional **Require Modifier to Cross** switch. When it is on, moving into that client's edge does nothing unless the selected modifier key is held. With the key held, crossing behaves exactly like automatic crossing. Either the left or the right key works.

Choose Control, Alt/Option, Shift or Super/Command/Windows in the settings window. In the file, the settings on the `[[clients]]` entry are `require_crossing_modifier = true` and `crossing_modifier = "control"`, `"alt"`, `"shift"` or `"super"`. The default is off, so existing clients keep automatic crossing.

On backends that report which modifier keys are held at the edge, RoamKey checks this before it locks or hides the pointer. A blocked crossing then rests at the edge of the local screen without a short grab and release. This check is skipped entirely while the switch is off.

## Computers with more than one address

A peer with more than one address, for example a laptop that is wired and on Wi-Fi at the same time, advertises the address of every interface over mDNS. RoamKey discovers them all without any setting. Racing them and using whichever connects first can land on a slow Wi-Fi path, so you can choose.

The **Connection Address** dropdown in the settings window lists every candidate with its IP address, the interface kind (Wired or Wi-Fi) and its latency. The interface kind is advertised by the peer; the latency comes from a light background probe. The dropdown offers:

- **Auto**: race all candidates, with a preference for the primary interface advertised over mDNS. It never switches by itself.
- **Fastest** (the default): prefer the reachable candidate with the lowest latency and stay on it. It switches only when the active path dies or another one is much faster for a sustained time. Switching means reconnecting, and a reconnect throws the pointer back to this computer. RoamKey therefore holds off for an hour after the pointer last entered that peer (until the connection is replaced anyway), and switches at most once every five minutes per peer. This mode works on any network with no configuration.
- **A specific address**: pin the connection to that IP address on the current network only. The pin stays (there is no silent failover). It is tied to a fingerprint of the network (the MAC address of the default gateway), so a pin set at home does not break the connection on a different network. There, RoamKey falls back to the base `mode`.

`mode` is stored on the `[[clients]]` entry. The pins per network are stored in a `network_locks` table, keyed by network fingerprint, with numeric IP addresses only. Discovered addresses, latency and interface labels are live state and are not stored.
