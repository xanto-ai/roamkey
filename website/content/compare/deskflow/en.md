---
title: RoamKey and Deskflow compared
description: RoamKey and Deskflow are both free and open source. This page compares systems, clipboard, encryption, setup and maintenance, with sources for Deskflow.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this comparison next to the RoamKey logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

RoamKey and Deskflow are both free, open-source programs that share one keyboard and mouse, and Deskflow, like RoamKey, encrypts the connection by default[^dreadme]. The main difference is reach against setup. Deskflow lists more systems, including FreeBSD and Intel Macs, and states network compatibility with Input Leap, Barrier and Synergy 1[^dreadme]. RoamKey finds the other computers by itself and has signed installers for macOS and Windows. Deskflow is for people who need those systems or that compatibility. RoamKey is for people with Macs, Windows PCs and Wayland Linux desktops who do not want to type addresses.

![RoamKey: The pointer moves from a Mac to a Windows computer, text is typed there on the same keyboard, and the pointer goes back](/media/mac-windows.webp)

## Side by side

| | RoamKey | Deskflow |
| --- | --- | --- |
| Price and license | Free. GPL-3.0-or-later. No paid tier. | Free and open source, under GPL-2.0 with an OpenSSL exception[^dreadme]. |
| Operating systems | Installers for macOS 15 or later on Apple silicon and for 64-bit Windows 10 or later. Linux is built from source: GNOME 45 or later, KDE Plasma 6.1 or later and most wlroots-based compositors. Under X11 a Linux computer can be controlled but cannot control other computers. | Windows 10 v1809 or higher. macOS 13 or higher for the project's builds for Apple silicon; macOS 12 or higher for Intel Macs or local builds. Linux needs libei 1.3+ and libportal 0.8+ for the server and client, and Qt 6.7+ for the interface; for systems that do not meet this, the README suggests Flatpak. FreeBSD is officially supported. Wayland is supported, with the note "Some features may be unavailable or broken on Wayland"[^dreadme]. |
| Account or special hardware | No account. The host is the computer with the keyboard and mouse attached. | Not verified. The pages we read mention neither an account nor special hardware. |
| Clipboard and files | Plain text, up to 100 MiB per copy. Files and folders on macOS and Windows (new on Windows, needs more testing; not on Linux yet). Images and rich text are not synced. | Clipboard sharing is supported[^dreadme]. A setting limits the clipboard size, in megabytes, and another turns clipboard sharing off[^dconfig]. The notes of v1.27.0 list clipboard support for Wayland[^d127]. Which formats, such as text and images: Not verified. Copying or dragging files: Not verified. |
| Encryption | Always on: DTLS for keyboard and mouse input, TLS for files. Every computer has its own certificate. | TLS encryption is enabled by default[^dreadme]. The setting `tlsEnabled` has the default `true`[^dconfig]. |
| Setup | Open RoamKey on every computer and click **Make This the Host** on the one with the keyboard and mouse. The others are found by themselves; drag each one into the arrangement. The installers are signed, and the macOS app is notarized by Apple. | An interface and a plain-text configuration file; the client is given the IP address or host name of the server[^dconfig]. No automatic discovery, and the project does not intend to develop one, according to a wiki page marked accurate as of October 2024[^forks]. It can run from the command line without the interface[^dwiki]. The README says that macOS reports unsigned apps as damaged, because the project does not use an Apple certificate for notarization, and that Windows needs the Microsoft Visual C++ Redistributable installed separately[^dreadme]. Arranging the computers by dragging: Not verified. |
| Maintenance | Version 0.19.2, released on 2026-12-25. The first public release was 0.19.0, on 2026-12-22. RoamKey does not update itself. | Latest release v1.27.0, published on 2026-10-01[^dlatest]. A continuous pre-release build, "Continuous v1.27.0.38", is dated 2026-12-23[^dreleases]. The repository is not archived, and its last push is from 2026-12-23[^drepo]. |

## When Deskflow is the better choice

- **You need a system that RoamKey does not cover.** Deskflow names Windows, macOS, Linux and BSD-derived systems, officially supports FreeBSD, and supports Intel Macs from macOS 12[^dreadme]. RoamKey has installers only for Apple silicon Macs and 64-bit Windows.
- **Some of your computers already run a related program.** Deskflow from v1.17.0.96 is network compatible with Input Leap, Barrier and Synergy 1; Synergy 3 is not compatible yet[^dreadme]. With RoamKey, every computer has to run RoamKey.
- **You do not want to build from source on Linux.** For Linux systems that do not meet its library requirements, the Deskflow README suggests the Flatpak[^dreadme]. RoamKey has no Linux package yet.
- **You want to set the clipboard limit yourself.** Deskflow has a setting for the clipboard size limit, counted in megabytes[^dconfig]. In RoamKey the limit for text is fixed at 100 MiB per copy, and longer text is not sent.
- **You value a long history.** Deskflow was first created as Synergy in 2001 by Chris Schoeneman[^dreadme]. It is the official upstream project of Synergy, which sponsors it by contributing code and providing financial support[^drel].

## When RoamKey is the better choice

- **You do not want to type addresses.** In RoamKey the host finds the other computers on the local network by itself, and a new computer gets nothing until you drag it into the arrangement. According to its wiki, Deskflow has no automatic discovery[^forks].
- **You want installers that open without extra steps.** The RoamKey app for macOS is signed with a Developer ID and notarized by Apple, and the Windows installer is signed and needs no administrator rights. For Deskflow, see the notes on notarization and on the Visual C++ Redistributable in its README[^dreadme].
- **Your Linux desktops run Wayland.** RoamKey can control and be controlled under Wayland on GNOME 45 or later, KDE Plasma 6.1 or later and most wlroots-based compositors, and clipboard text works there. The Deskflow README says that Wayland is supported and that some features may be unavailable or broken on Wayland[^dreadme]. RoamKey has its own limits on Linux: no file copying yet, and neither long text nor arranging several computers has been tested there.

![RoamKey: The host window with one connected computer on the canvas and the cards of two new ones below it, waiting to be added](/media/window-allow.en.webp)

## How to switch

Deskflow is set up with a server and clients, and each client is given the address of the server[^dconfig]. RoamKey has no addresses to enter: you choose the host, which is the computer with the keyboard and mouse, and it finds the others.

1. Install RoamKey on every computer, from the [download page](/download/) or, on Linux, by [building from source](/docs/building-from-source/).
2. Follow [Getting started](/docs/getting-started/): **Make This the Host**, then drag in the others.

If a computer is not found, RoamKey can also add it by IP address; see [Adding a computer](/docs/adding-a-computer/). The other programs are in the [overview](/compare/software-kvm-overview/).

[^dreadme]: Deskflow repository, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Deskflow repository, configuration documentation, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^d127]: Deskflow, release notes of v1.27.0, <https://github.com/deskflow/deskflow/releases/tag/v1.27.0>.
[^forks]: Deskflow wiki, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dwiki]: Deskflow wiki, home page, <https://github.com/deskflow/deskflow/wiki>.
[^drel]: Deskflow wiki, "Relationship with Synergy", <https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>.
[^dlatest]: GitHub interface, latest release of Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^dreleases]: GitHub interface, releases of Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases>.
[^drepo]: GitHub interface, Deskflow repository, <https://api.github.com/repos/deskflow/deskflow>.
