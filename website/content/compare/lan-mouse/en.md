---
title: RoamKey and Lan Mouse compared
description: RoamKey is a modified version of Mousehop, a fork of Lan Mouse. What the two programs share, where they differ, and which one fits which desk.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this comparison next to the RoamKey logo
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

RoamKey and Lan Mouse share their roots: RoamKey is a modified version of Mousehop, which is itself a fork of lan-mouse[^roamkey]. RoamKey is not affiliated with or endorsed by either project and cannot connect to them. The main difference is what was added on top. RoamKey finds computers by itself, arranges any number of them on a canvas, and syncs clipboard text and files; Lan Mouse has packages in several Linux distributions and does not support the clipboard yet[^lmreadme]. Lan Mouse is for people who want the original project, above all on Linux. RoamKey is for mixed desks of Macs and Windows PCs that also need copy and paste.

## What the two have in common

Both are free software under the GPL, version 3[^lmlicense]. Both encrypt keyboard and mouse input with DTLS, and the Lan Mouse README carries the same note as the RoamKey guide: there are currently no mitigations against timing side-channel attacks[^lmreadme]. Both list the same Linux desktops, and in both a Linux computer under X11 can only be on the receiving end[^lmreadme]. Both have a command line interface and a background mode[^lmreadme].

## Side by side

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| Price and license | Free. GPL-3.0-or-later. | Free and open source. The license file is the GNU GPL version 3[^lmlicense], and `Cargo.toml` states `GPL-3.0-or-later`[^lmcargo]. |
| Operating systems | Installers for macOS 15 or later on Apple silicon and for 64-bit Windows 10 or later. Linux is built from source: GNOME 45 or later, KDE Plasma 6.1 or later and most wlroots-based compositors. Under X11 a Linux computer can be controlled but cannot control other computers. | GNOME >= 45; KDE Plasma >= 6.1; most wlroots-based compositors, including Sway (>= 1.8), Hyprland and Wayfire; Windows; macOS. X11 has input emulation only, so it can only be on the receiving end. The README says the macOS app is not notarized by Apple. It also names a proof-of-concept app for Android and iOS by another author, which can be used as a remote control[^lmreadme]. Lowest Windows and macOS versions: Not verified. |
| Account or special hardware | No account. The host is the computer with the keyboard and mouse attached. | Whether an account is needed: Not verified. A connection is set up by authorizing the certificate fingerprint of the other computer, with **Authorize** in the interface[^lmreadme]. |
| Clipboard and files | Plain text, up to 4 KiB per copy. Files and folders on macOS and Windows (new on Windows, needs more testing; not on Linux yet). Images and rich text are not synced. | The clipboard is not supported yet: "Clipboard support" is an open item on the roadmap in the README[^lmreadme]. File transfer: Not verified; the README does not mention it. |
| Encryption | Always on: DTLS for keyboard and mouse input, TLS for files. | All network traffic is encrypted, with the DTLS implementation of WebRTC.rs[^lmreadme]. |
| Setup | Click **Make This the Host** on the computer with the keyboard and mouse. The others are found by themselves; click **Allow** on each. Drag the tiles to any side, any number of them. Adding a computer by IP address is the fallback. | In the interface, click **Add** and enter the host name of the other computer; the receiving computer authorizes the fingerprint. A configuration file, `$XDG_CONFIG_HOME/lan-mouse/config.toml`, has the positions left, right, top and bottom. There is a command line interface and a background mode, `lan-mouse daemon`. UDP port 4242, or the port you choose, has to be open in the firewall[^lmreadme]. Automatic discovery: Not verified. |
| Maintenance | Version 0.19.0, released on 2026-12-22, is the first public release. | On 2026-12-24 at 15:23 UTC, the latest release on GitHub was v0.11.0, published on 2026-06-12[^lmlatest]; the one before, v0.10.0, is from 2024-11-07[^lmreleases]. The repository also has a tag v0.12.0[^lmtags], on a commit from 2026-12-24, 12:48 UTC, with the message "chore: Release"[^lmcommits], and crates.io showed 0.12.0 as the newest stable version[^lmcrates]. At that time the list of releases on GitHub did not contain v0.12.0[^lmreleases]. The repository is not archived, and its last push is from 2026-12-24[^lmrepo]. |

## When Lan Mouse is the better choice

- **You want a package for Linux.** Lan Mouse is in the official Arch repository, in nixpkgs and in the Terra repository for Fedora, and on Windows it can be installed with winget[^lmreadme]. RoamKey has no Linux package yet and is built from source.
- **Linux is your main system.** Lan Mouse covers many Linux desktops, in particular wlroots-based compositors such as Sway and Hyprland, and its README describes a systemd service[^lmreadme]. RoamKey lists the same desktops, but its newer parts have limits there: copying files is not supported on Linux yet, and arranging several computers has not been tested on Linux.
- **You want the original project.** Lan Mouse is where this code began, and its repository has a new tag, v0.12.0, on a commit from the day we checked[^lmtags][^lmcommits]. RoamKey exists because of that work.
- **You do not need a shared clipboard.** If moving the pointer and typing is all you want, Lan Mouse does that with encryption for all traffic[^lmreadme].

## When RoamKey is the better choice

- **You want copy and paste between computers.** RoamKey syncs clipboard text, up to 4 KiB per copy, and copies files and folders between macOS and Windows. In Lan Mouse, clipboard support is still an open roadmap item[^lmreadme].
- **You do not want to type host names.** In RoamKey the host finds the other computers on the local network by itself, and a new computer gets nothing until you click **Allow**.
- **You want to place the computers freely.** RoamKey has a canvas where you drag tiles to any side, and the pointer can cross several computers in a row. The Lan Mouse configuration file has four positions: left, right, top and bottom[^lmreadme].
- **You use a Mac.** The RoamKey app for macOS is signed with a Developer ID and notarized by Apple. The Lan Mouse README says its macOS app is not notarized[^lmreadme].
- **You want the interface in your language.** RoamKey comes in 18 languages and switches between them without a restart.

## How to switch

RoamKey cannot connect to lan-mouse, so every computer changes at the same time[^roamkey].

1. Install RoamKey on all computers: the [download page](/download/) has the installers, and [Building from source](/docs/building-from-source/) covers Linux.
2. Click **Make This the Host** on the computer with the keyboard and mouse, then **Allow** on each of the others; see [Getting started](/docs/getting-started/).

RoamKey uses its own port, 4252 by default: UDP for input, and the same number over TCP for files. Check the firewall rule if you made one by hand. [RoamKey on Linux](/guides/roamkey-on-linux/) covers Linux in more detail, and the [overview](/compare/software-kvm-overview/) has the other programs.

[^roamkey]: RoamKey README for version 0.19.0, section "Credits and license", <https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>.
[^lmreadme]: Lan Mouse repository, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Lan Mouse repository, license file, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmcargo]: Lan Mouse repository, `Cargo.toml`, <https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>.
[^lmlatest]: GitHub interface, latest release of Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^lmreleases]: GitHub interface, releases of Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases>.
[^lmtags]: GitHub interface, tags of Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/tags>.
[^lmcommits]: GitHub interface, commits of Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/commits>.
[^lmcrates]: crates.io interface, the crate lan-mouse, <https://crates.io/api/v1/crates/lan-mouse>.
[^lmrepo]: GitHub interface, Lan Mouse repository, <https://api.github.com/repos/feschber/lan-mouse>.
