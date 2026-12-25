---
title: RoamKey and Apple Universal Control compared
description: Universal Control links a Mac with other Macs and iPads on one Apple Account. RoamKey links Macs with Windows and Linux computers. A comparison with sources.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this comparison next to the RoamKey logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/logitech-flow, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Universal Control is a setting that is built into macOS and iPadOS. With it, the keyboard, mouse or trackpad of a Mac controls up to two other Macs or iPads nearby that are signed in with the same Apple Account[^uc]. RoamKey is a separate program that connects Macs with Windows and Linux computers and needs no account. Universal Control is for people who have only Macs and iPads. RoamKey is for desks where a Mac sits next to a Windows PC or a Linux computer, or where the Macs belong to different accounts.

![RoamKey: The pointer moves from a Mac to a Windows computer, text is typed there on the same keyboard, and the pointer goes back](/media/mac-windows.webp)

## Side by side

| | RoamKey | Universal Control |
| --- | --- | --- |
| Price and license | Free. GPL-3.0-or-later. | Part of the system: it is turned on in System Settings > Displays, and the setup steps on the support page contain no installation. The support page does not mention a price[^uc]. License terms: Not verified. |
| Operating systems | Installers for macOS 15 or later on Apple silicon and for 64-bit Windows 10 or later. Linux is built from source, for Wayland desktops; under X11 a Linux computer can be controlled but cannot control other computers. No version for phones or tablets. | macOS Monterey 12.4 or later and iPadOS 15.4 or later. Macs: iMac and iMac Pro from 2017 or later, and the iMac (Retina 5K, 27-inch, Late 2015); other Macs from 2016 or later, except the MacBook Air (13-inch, 2017). iPads: every iPad Pro, iPad (6th generation) or later, iPad Air (3rd generation) or later, iPad mini (5th generation) or later. The page lists Macs and iPads only, not Windows or Linux[^uc]. |
| Account or special hardware | No account. The host is the computer with the keyboard and mouse attached. The computers are on the same local network, wired or Wi-Fi. No limit on the number of computers. | Every device is signed in with the same Apple Account, with two-factor authentication. The devices are within 10 meters (30 feet) of each other, with Bluetooth, Wi-Fi and Handoff turned on. The iPad must not be sharing its cellular connection, and the Mac must not be sharing its internet connection. One Mac and up to two other Macs or iPads, three devices in all[^uc]. |
| Clipboard and files | Plain text, up to 100 MiB per copy. Files and folders on macOS and Windows (new on Windows, needs more testing; not on Linux yet). Images and rich text are not synced. | Content can be copied between the devices. Drag and drop between devices is supported, for example files between Macs, or a file into the Files app on an iPad; where dragging does not work, Command-C and Command-V can be used[^uc]. What exactly the clipboard carries, such as pictures and files: Not verified. |
| Encryption | Always on: DTLS for keyboard and mouse input, TLS for files. | Not verified. The support page does not mention encryption[^uc]. |
| Setup | Install RoamKey on every computer and click **Make This the Host** on the one with the keyboard and mouse. The others are found by themselves; drag each one into the arrangement, to the place where it stands on your desk. | Push the pointer past the edge of the screen to connect to a device nearby; later it can reconnect automatically. In the Displays settings, drag the pictures of the devices to arrange them; an iPad or another Mac can go on the left, on the right or below, and the display of a Mac can also go above[^uc]. |
| Maintenance | Version 0.19.2, released on 2026-12-25. The first public release was 0.19.0, on 2026-12-22. RoamKey does not update itself. | A feature of macOS and iPadOS; the support page gives it no version number of its own and shows the published date July 15, 2026[^uc]. |

## When Universal Control is the better choice

- **You have only Macs and iPads.** Universal Control is part of macOS and iPadOS and is turned on in the settings of each device[^uc].
- **One of the devices is an iPad.** Universal Control supports iPads[^uc]. RoamKey is desktop software and has no version for tablets or phones.
- **You drag files and photos between devices.** Universal Control supports drag and drop between devices with the mouse or trackpad, for example a file into the Files app on an iPad[^uc]. RoamKey drags files only between computers that run macOS or Windows, and not from one controlled computer to another.
- **Your Mac is older.** Universal Control works from macOS Monterey 12.4 on the Macs that Apple lists[^uc]. The RoamKey installer needs Apple silicon and macOS 15 or later.
- **You want to use any of the keyboards.** Once the devices are connected, the keyboard, mouse or trackpad of any of them works on all of them[^uc]. With RoamKey, only the keyboard and mouse of the host move to the other computers.
- **You have three devices or fewer.** Universal Control covers one Mac and up to two more devices[^uc].

## When RoamKey is the better choice

- **There is a Windows PC or a Linux computer on the desk.** RoamKey has installers for macOS and Windows and is built from source on Linux, so one keyboard and mouse work across these systems. The guide [Share a keyboard and mouse between Mac and Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) shows the setup.
- **Your Macs are signed in to different accounts.** For example, a Mac from work and a Mac of your own. RoamKey has no account: the computers only need to be on the same local network.
- **You have more than three computers.** RoamKey has no limit on the number of computers. You place them on a canvas, on any side, and the pointer can cross several in a row.
- **You do not want to depend on Bluetooth.** Universal Control needs Bluetooth, Wi-Fi and Handoff turned on, with the devices within 10 meters of each other[^uc]. RoamKey works on any local network, wired or Wi-Fi.
- **You use a Mac keyboard with Windows.** With **Use Command as Control** turned on for a Windows or Linux computer, Command+C, V, A and Z arrive there as Ctrl+C, V, A and Z.

![The RoamKey host window with a Mac in the middle and four connected computers around it: two with Windows, one with Linux and one more Mac](/media/window-cross.en.webp)

RoamKey has limits of its own: pictures and formatted text are not synced, and the app has to be installed on every computer.

## How to switch

Universal Control is a system setting, found in System Settings > Displays[^uc].

1. Install RoamKey on every computer from the [download page](/download/). On each Mac, macOS asks you to allow Accessibility and Input Monitoring on first start, and a **Set Up RoamKey** window leads you through it.
2. Click **Make This the Host** on the computer with the keyboard and mouse.
3. Drag each computer you recognize into the arrangement, to the place where it stands on your desk.

[Getting started](/docs/getting-started/) has the details, and [OS support](/docs/os-support/) lists what works on each system. The other programs are in the [overview](/compare/software-kvm-overview/).

[^uc]: Apple Support, article 102459 about Universal Control, <https://support.apple.com/en-us/102459>.
