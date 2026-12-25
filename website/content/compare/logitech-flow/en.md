---
title: RoamKey and Logitech Flow compared
description: Logitech Flow works with Flow-compatible Logitech mice on Windows and macOS. How it compares with RoamKey, which shares the keyboard and mouse of one computer.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this comparison next to the RoamKey logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flow is a feature of the Logi Options+ app. It moves a Flow-supported Logitech mouse, and a Flow-supported Logitech keyboard with it, between computers that run Windows or macOS[^flow]. RoamKey is a free program that shares the keyboard and mouse attached to one computer, the host, and also runs on Linux. Logitech Flow is for people who already own compatible Logitech devices and have two or three computers[^lplus]. RoamKey is for people without Flow-supported devices, with a Linux computer, or with more computers.

![RoamKey: An ordinary mouse, a vertical mouse and a touchpad take turns, and with each of them the pointer crosses to the other computer](/media/any-mouse.webp)

## Side by side

| | RoamKey | Logitech Flow |
| --- | --- | --- |
| Price and license | Free. GPL-3.0-or-later. | Price: Not verified. The product page offers the download and states no price for it. A Flow-compatible Logitech mouse is needed[^flow]. License terms: Not verified. |
| Operating systems | Installers for macOS 15 or later on Apple silicon and for 64-bit Windows 10 or later. Linux is built from source, for Wayland desktops; under X11 a Linux computer can be controlled but cannot control other computers. | The Flow page lists Windows 10 and higher and macOS 14 and higher[^flow]. Logi Options+ has no Linux build: "There is currently no native Linux build."[^lplus] |
| Account or special hardware | No account. RoamKey shares the keyboard and mouse that are attached to the host. No limit on the number of computers. | A Flow-supported Logitech mouse, paired with each computer on a channel of its own; for the keyboard to follow, a Flow-supported Logitech keyboard; Logi Options+ on every computer, all on the same network[^flow]. Up to three computers[^lplus]: two or three, depending on how many Easy-Switch devices the mouse supports[^lold], and the product page speaks of two[^flow]. Signing in with a Logi ID is recommended for backing up settings, and the offline installer does not contain Flow, which Logitech counts among the features that depend on the cloud[^lplus]. Whether Flow requires signing in: Not verified. |
| Clipboard and files | Plain text, up to 100 MiB per copy. Files and folders on macOS and Windows (new on Windows, needs more testing; not on Linux yet). Images and rich text are not synced. | Text, images and files can be transferred between the computers by copy and paste[^flow]. Dragging files from one computer to another is not supported, according to an article about the earlier Logitech Options software that was last edited in October 2022[^lold]. Whether this still holds for Logi Options+: Not verified. |
| Encryption | Always on: DTLS for keyboard and mouse input, TLS for files. | The article about the earlier Logitech Options software says that the computers set up a secure peer network on TCP port 59866 and that all traffic sent across it is encrypted[^lold]. Whether this statement also covers Logi Options+: Not verified. |
| Setup | Open RoamKey on every computer and click **Make This the Host** on the one with the keyboard and mouse. The others are found by themselves; drag each one into the arrangement, to the place where it stands on your desk. | According to the article about the earlier Logitech Options software: computers paired with the same mouse are found automatically, a Logitech cloud service helps to discover computers behind a router or firewall, the first connection needs internet access, and the computers are dragged into position in the interface[^lold]. The Logi Options+ article asks for the exact same Wi-Fi or wired network subnet, and says that Flow pauses while a computer sleeps or shows the lock screen[^lplus]. |
| Maintenance | Version 0.19.2, released on 2026-12-25. The first public release was 0.19.0, on 2026-12-22. | The support article about Logi Options+ was last edited on 2026-11-26[^lplusapi]. Current version and release date of Logi Options+: Not verified. |

## When Logitech Flow is the better choice

- **You already use Flow-compatible Logitech devices.** With a Flow-supported mouse, such as the MX mice that the product page features, Logitech Flow is set up in three steps: install Logi Options+ on each computer, pair the mouse with each of them, and connect them to the same network[^flow].
- **You copy pictures between computers.** Logitech Flow transfers text, images and files by copy and paste[^flow]. RoamKey syncs plain text and files, not images.
- **Your computers run Windows and macOS only, and there are two or three.** Logitech describes Flow as controlling up to three Windows and macOS computers on the same local network[^lplus].
- **Your Mac runs macOS 14.** The Logitech Flow page lists macOS 14 and higher[^flow]. The RoamKey installer needs macOS 15 or later on Apple silicon.

## When RoamKey is the better choice

- **You do not have Flow-supported devices.** RoamKey shares the keyboard and mouse attached to the host, and they stay connected to that one computer.
- **There is a Linux computer on the desk.** RoamKey is built from source on Linux and supports Wayland desktops. Logi Options+ has no Linux build[^lplus].
- **You have more than three computers.** RoamKey has no limit on the number of computers. You place them on a canvas, on any side, and the pointer can cross several in a row.
- **You want everything to stay on the local network.** RoamKey has no account and works only on the local network, with no server in between.
- **You want to read the source code.** RoamKey is free software under the GPL-3.0-or-later license, and its code is public.

RoamKey has limits of its own: pictures and formatted text are not synced, and copying files to and from Windows is new.

## How to switch

With RoamKey the keyboard and mouse stay connected to one computer, the host, and RoamKey carries their input to the others over the local network.

1. Install RoamKey on every computer from the [download page](/download/).
2. Leave the keyboard and mouse connected to the computer you sit at most. Click **Make This the Host** there.
3. Drag each of the other computers into the arrangement, to the place where it stands on your desk.

![The RoamKey window before anything is connected: the name and address of the computer and the button Make This the Host](/media/window-home.en.webp)

[Getting started](/docs/getting-started/) describes each step, and [Changing the host](/docs/changing-the-host/) shows how another computer takes over the role. The other programs are in the [overview](/compare/software-kvm-overview/).

[^flow]: Logitech, Flow product page, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, article about Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, article "Logitech Flow" about the earlier Logitech Options software, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>; the date of its last edit is in the help center interface, <https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>.
[^lplusapi]: Logitech Support, the same Logi Options+ article through the help center interface, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
