---
title: RoamKey compared with Input Leap and Barrier
description: Input Leap is archived and Barrier is no longer maintained. What both programs cover, with a source for each statement, and what RoamKey does differently.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this comparison next to the RoamKey logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier and Input Leap are free, open-source programs from the same family: Barrier was forked from the Synergy 1.9 codebase[^breadme], and Input Leap is a fork of Barrier by the people who maintained Barrier[^ilreadme]. The main difference from RoamKey today is maintenance. The Input Leap repository was archived on Jul 26, 2026 and is read-only[^ilreadme], and the notes of Barrier v2.4.0 say that Barrier is no longer maintained[^b240]. Both remain an option for people who already run them or who have systems that newer programs do not cover. RoamKey is for people who set up something new on current Macs, Windows PCs and Wayland Linux desktops.

![RoamKey: Three computers with three keyboards and three mice; two of the sets leave the desk, and one is enough for all three computers](/media/one-desk.webp)

## Side by side

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| Price and license | Free. GPL-3.0-or-later. | Free and open source. The license file is the GNU GPL version 2 with an exemption that allows OpenSSL[^illicense]. | Free and open source. The license file is the GNU GPL version 2 with an OpenSSL exception[^blicense]. |
| Operating systems | Installers for macOS 15 or later on Apple silicon and for 64-bit Windows 10 or later. Linux is built from source, for Wayland desktops; under X11 a Linux computer can be controlled but cannot control other computers. | Windows 10 and 11; macOS 10.12 and newer; Linux; FreeBSD; OpenBSD. No 32-bit Windows[^ilreadme]. Wayland support came with v3.0.0, with the note that XWayland will not work properly[^il300]. | Windows 7, 8, 8.1, 10 and 11; macOS, where the interface needs 10.12 Sierra or newer; Linux; FreeBSD; OpenBSD. No 32-bit Windows. Wayland is not supported: "As of late 2021, there is no expected completion date for Wayland support"[^breadme]. |
| Account or special hardware | No account. The host is the computer with the keyboard and mouse attached. | Not verified. The pages we read do not mention either. | Not verified. The pages we read do not mention either. |
| Clipboard and files | Plain text, up to 100 MiB per copy. Files and folders on macOS and Windows (new on Windows, needs more testing; not on Linux yet). Images and rich text are not synced. | Clipboard sharing is supported, but not currently on Linux with Wayland. Drag and drop does not work on Linux[^ilreadme]. v3.0.0 added a clipboard size limit and, under X11, conversion when png, tiff, jpg and webp pictures are copied and pasted[^il300]. | Clipboard sharing is supported. Drag and drop does not work on Linux[^breadme]. v2.4.0 added `--drop-target`, which "improves drag and drop support on Windows when Barrier is being run as a portable app"[^b240]. |
| Encryption | Always on: DTLS for keyboard and mouse input, TLS for files. | Not verified. The README and the release notes we read do not say whether encryption is on by default. | Since v2.4.0 encryption is the default on the command line: `--enable-crypto` became the default and `--disable-crypto` turns it off. SSL connections are confirmed with SHA256 fingerprints. Verifying the identity of clients is off by default[^b240]. |
| Setup | Open RoamKey on every computer and click **Make This the Host** on the one with the keyboard and mouse. The others are found by themselves; drag each one into the arrangement, to the place where it stands on your desk. | On the server, drag a new screen onto the grid; screen names must match exactly, including upper and lower case. On the client, enter the IP address of the server, or use Bonjour or auto configuration when prompted. `--config` loads a configuration file[^ilreadme]. | The same steps: screens dragged onto a grid on the server, the IP address of the server or Bonjour auto configuration on the client, and `--config` for a configuration file[^breadme]. |
| Maintenance | Version 0.19.2, released on 2026-12-25. The first public release was 0.19.0, on 2026-12-22. | The repository page says: "This repository was archived by the owner on Jul 26, 2026. It is now read-only."[^ilreadme] Latest release v3.0.3, published on 2025-06-13[^illatest]. Last commit on the default branch: 2025-11-27[^ilcommits]. | The notes of v2.4.0 say: "Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project."[^b240] Latest release v2.4.0, published on 2021-11-01[^blatest]. Last commit on the default branch: 2022-02-04[^bcommits]. The repository itself is not archived[^brepo]. |

## When Input Leap or Barrier is the better choice

- **They already work for you.** If your setup runs today, nothing forces a change. Before you rely on either for years to come, read the archive notice of Input Leap[^ilreadme] and the maintenance note of Barrier[^b240] quoted in the table.
- **You have an older system.** Barrier lists Windows 7, 8 and 8.1[^breadme], and Input Leap lists macOS 10.12 and newer[^ilreadme]. The RoamKey installers need 64-bit Windows 10 or later, or macOS 15 or later on Apple silicon.
- **You use FreeBSD or OpenBSD.** Both programs list them[^ilreadme][^breadme]. RoamKey covers macOS, Windows and Linux.
- **You want a package from your distribution.** The Barrier README points to a list of packages in many distributions[^breadme]. RoamKey has no Linux package yet and is built from source.
- **You copy pictures under X11.** Input Leap v3.0.0 added conversion for png, tiff, jpg and webp pictures in the clipboard under X11[^il300]. RoamKey syncs plain text and files, not images.

## When RoamKey is the better choice

- **You want a program with a current release.** RoamKey 0.19.2 was released on 2026-12-25. For the state of Input Leap and Barrier, see the maintenance row above[^ilreadme][^b240].
- **Your Linux desktop runs Wayland.** RoamKey can control and be controlled under Wayland on GNOME 45 or later, KDE Plasma 6.1 or later and most wlroots-based compositors, and clipboard text works on Linux. Barrier does not support Wayland[^breadme], and Input Leap does not currently share the clipboard on Linux with Wayland[^ilreadme].
- **You do not want to type screen names and addresses.** In RoamKey the host finds the other computers on the local network by itself. A new computer gets nothing until you drag it into the arrangement.
- **You copy files between a Mac and a Windows PC.** RoamKey copies files and folders between macOS and Windows; on Windows this is new and needs more testing. See [Copying files](/docs/copying-files/).
- **You want encryption without a switch.** RoamKey always encrypts keyboard and mouse input with DTLS and files with TLS. [Encryption](/docs/encryption/) describes what this protects against.

## How to switch

If you want to stay close to what you have, look at Deskflow first: its README states that Deskflow from v1.17.0.96 is network compatible with Input Leap and Barrier[^dreadme]. See [RoamKey and Deskflow compared](/compare/deskflow/).

With RoamKey, every computer has to run RoamKey, so all computers change together:

1. Install RoamKey on every computer from the [download page](/download/).
2. Click **Make This the Host** on the computer with the keyboard and mouse, then drag each of the others into the arrangement. [Getting started](/docs/getting-started/) has the details.

Screen names are not needed: each computer appears under its own name. All programs are in the [overview](/compare/software-kvm-overview/).

![RoamKey: Three computers side by side on the canvas, each under its own name, with the host in the middle](/media/window-three.en.webp)

[^ilreadme]: Input Leap repository, README and archive notice, <https://github.com/input-leap/input-leap>.
[^illicense]: Input Leap repository, license file, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^il300]: Input Leap, release notes of v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^illatest]: GitHub interface, latest release of Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^ilcommits]: GitHub interface, commits of Input Leap, <https://api.github.com/repos/input-leap/input-leap/commits>.
[^breadme]: Barrier repository, README, <https://github.com/debauchee/barrier>.
[^blicense]: Barrier repository, license file, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, release notes of v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: GitHub interface, latest release of Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^bcommits]: GitHub interface, commits of Barrier, <https://api.github.com/repos/debauchee/barrier/commits>.
[^brepo]: GitHub interface, Barrier repository, <https://api.github.com/repos/debauchee/barrier>.
[^dreadme]: Deskflow repository, README, <https://github.com/deskflow/deskflow>.
