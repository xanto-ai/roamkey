---
title: RoamKey and Synergy compared
description: How RoamKey and Synergy differ in price, license, systems, clipboard, files, encryption and setup, with a source for every statement about Synergy.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: The title of this comparison next to the RoamKey logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergy is a commercial program that shares one keyboard and mouse between computers. It is sold as three products, Synergy 1, Synergy 3 and Synergy 4 Dragon, and each has tiers that set the number of computers and some of the features[^features]. RoamKey is free software with one download and no tiers. Synergy is for people who want a company that tests each release and offers customer support, or who run a long-term-support Linux distribution[^sdeskflow]. RoamKey is for people who want a free, open-source program for Macs, Windows PCs and Wayland Linux desktops, with encryption that is always on.

A note on names: the company was called Symless for some years and changed its name back to Synergy in July 2026[^about]. The website is still at symless.com, and its footer names Synergy App Ltd[^shome]. The download page labels the third product "Synergy 4 Dragon Beta"[^sdownload].

![RoamKey: Three computers with three keyboards and three mice; two of the sets leave the desk, and one is enough for all three computers](/media/one-desk.webp)

## Side by side

| | RoamKey | Synergy |
| --- | --- | --- |
| Price and license | Free. GPL-3.0-or-later. No paid tier and no limit on the number of computers. | Paid. A personal license is a one-time payment[^purchase]. Prices as shown on 2026-12-24 to a visitor from the United States, in US dollars: Synergy 3 Lite $49, Plus $59, Max $69; Synergy 1 Basic $29, Pro $39[^purchase]. On 2026-12-25 the page also offered some visitors a subscription for $5 a month that covers every Synergy product[^purchase]. Synergy 4 Dragon prices: Not verified. The page picks the currency from the visitor's country, so prices differ by region[^purchase]. The tier sets the number of computers: Synergy 1 Basic 3, Pro 15; Synergy 3 Lite 3, Plus 5, Max 15; Synergy 4 Dragon Lite 2, Plus 5, Max 15[^features]. License: Synergy states that Synergy 1, and the Core inside Synergy 3 and Synergy 4, are under the GPL 2.0[^sdeskflow]; the Deskflow wiki, in a list marked accurate as of October 2024, gives Synergy 3 as proprietary[^forks]. |
| Operating systems | Installers for macOS 15 or later on Apple silicon and for 64-bit Windows 10 or later. Linux is built from source: GNOME 45 or later, KDE Plasma 6.1 or later and most wlroots-based compositors. Under X11 a Linux computer can be controlled but cannot control other computers. | Windows 10 and later: x64 and Arm for Synergy 1, x64 for Synergy 3 and Synergy 4 Dragon. macOS 12 and later on Apple silicon and Intel for all three. Linux: Synergy 1 lists the widest range, including Rocky 8 and Ubuntu 22.04, on x64 and Arm; Synergy 3 lists deb, rpm, Arch and Flatpak, on x64 and Arm; Synergy 4 Dragon lists Debian 13, Fedora 43 and later, Ubuntu 26.04 and Arch, on x64[^features]. All three work on Wayland and on X11[^sdeskflow]. The purchase page also names Raspberry Pi OS[^purchase]. |
| Account or special hardware | No account and no license key. The host is the computer with the keyboard and mouse attached, and the computers are on the same local network. | The system requirements on the purchase page: the computers are on the same network, and each has its own screen. An internet connection is not required for use. A personal license is activated the first time the program starts as a server or as a client; for offline networks the account offers an offline serial key[^purchase]. Synergy 4 Dragon is in early access and has no activation during that time[^features]. The download page has a log-in for finding out which product you own[^sdownload]. Whether you must be signed in to run the program: Not verified. |
| Clipboard and files | Plain text, up to 100 MiB per copy. Files and folders on macOS and Windows (new on Windows, needs more testing; not on Linux yet). Images and rich text are not synced. | Text and images are copied and pasted in every tier of all three products. File transfer: none in Synergy 1 and Synergy 3; in Synergy 4 Dragon only in the Plus and Max tiers[^features]. |
| Encryption | Always on: DTLS for keyboard and mouse input, TLS for files. Every computer has its own certificate. | Depends on the product and the tier. TLS is in Synergy 1 Pro, in Synergy 3 Plus and Max, and in every tier of Synergy 4 Dragon, where it is on by default. Synergy 1 Basic and Synergy 3 Lite do not include it[^features]. |
| Setup | Open RoamKey on every computer and click **Make This the Host** on the one with the keyboard and mouse. The others are found by themselves; drag each one into the arrangement, to the place where it stands on your desk. | Synergy 1 has no automatic discovery: you enter an IP address. Synergy 3 and Synergy 4 Dragon find the computers automatically[^features]. Whether the computers are arranged by dragging in the interface: Not verified. |
| Maintenance | Version 0.19.2, released on 2026-12-25. The first public release was 0.19.0, on 2026-12-22. RoamKey does not update itself: new versions are installed by hand. | The download page showed on 2026-12-24: Synergy 1 v1.22.5 (December 16, 2026), Synergy 3 v3.9.1 (October 29, 2026), Synergy 4 Dragon Beta v4.2.0 (December 21, 2026)[^sdownload]. Synergy states that all three are developed and get new features and fixes[^sdeskflow]. |

## When Synergy is the better choice

- **You want a company behind the program.** Synergy describes itself as the commercial product built on Deskflow, the open-source project. The company tests releases before they are published and offers customer support, and its business licenses add priority support, locked settings and help installing it on many computers[^sdeskflow]. For RoamKey, bugs and questions go to the issue list on GitHub.
- **You run a long-term-support Linux distribution.** Synergy 1 supports such distributions, for example Ubuntu 22.04 and Rocky Linux 8[^sdeskflow]. RoamKey has no Linux package yet and is built from source.
- **Your Linux computers run X11.** Synergy states that all three products work on X11 as well as on Wayland[^sdeskflow]. With RoamKey, a Linux computer under X11 can only be controlled.
- **You have an Intel Mac or an older macOS.** Synergy lists macOS 12 and later, on Apple silicon and on Intel[^features]. The RoamKey installer needs Apple silicon and macOS 15 or later; on an Intel Mac, RoamKey is built from source.
- **You copy pictures between computers.** Every Synergy tier copies and pastes text and images[^features]. RoamKey syncs plain text and files, not images.
- **You want to try it first and pay once.** Personal licenses are a one-time payment, with a free trial of 30 days that needs no card and a refund within 30 days[^purchase].
- **You value a long history.** Synergy was first released in 2001, and the company took it over in 2008[^about].

## When RoamKey is the better choice

- **You do not want to pay or to pick a tier.** RoamKey is free, and every feature is in the one download: encryption, clipboard sync, file copying and any number of computers. In Synergy the tier decides the number of computers and, in Synergy 1 and Synergy 3, whether TLS is included[^features].
- **You copy files between a Mac and a Windows PC.** RoamKey copies files and folders between macOS and Windows with copy and paste; on Windows this is new and needs more testing. Synergy 1 and Synergy 3 list no file transfer[^features]. See [Copying files](/docs/copying-files/).
- **You want no account and no activation.** RoamKey has nothing to sign in to and nothing to activate. A personal license of Synergy 1 or Synergy 3 is activated when the program first starts[^purchase]; Synergy 4 Dragon has no activation during early access[^features].
- **Your company pays for the software.** RoamKey has one license for everyone and no separate business edition. For Synergy, the purchase page says that a Business license is needed when a company pays for Synergy, reimburses it, deploys it or manages it, and that a personal license is the right one when you pay with your own money, even if you use Synergy for work[^purchase].

RoamKey also has limits that matter here. Version 0.19.0 is its first public release, images and rich text are not synced, and on Linux there is no package and no file copying yet. The full list is in [OS support](/docs/os-support/).

## How to switch

1. Install RoamKey on every computer that shares the keyboard and mouse. The installers are on the [download page](/download/); [Installation](/docs/installation/) has the details.
2. Open RoamKey on every computer and click **Make This the Host** on the one with the keyboard and mouse. Drag each computer you recognize into the arrangement. [Getting started](/docs/getting-started/) shows each step.
3. Drag the tiles until they match your desk.

![RoamKey: Clicking “Make This the Host”, then dragging the cards of two computers into the arrangement, where they become connected tiles](/media/setup.en.webp)

RoamKey needs no license key and no account, so there is nothing else to set up. To compare with other programs, see the [overview of software KVM programs](/compare/software-kvm-overview/).

[^features]: Synergy website, features by product and tier, <https://symless.com/synergy/features>.
[^purchase]: Synergy website, purchase page, <https://symless.com/synergy/purchase>.
[^sdownload]: Synergy website, download page, <https://symless.com/synergy/download>.
[^sdeskflow]: Synergy website, page about Synergy and Deskflow, <https://symless.com/synergy/deskflow>.
[^about]: Synergy website, about page, <https://symless.com/synergy/about>.
[^shome]: Synergy website, home page, <https://symless.com/synergy>.
[^forks]: Deskflow wiki, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
