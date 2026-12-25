---
title: "Mouse Without Borders and a Mac: how RoamKey compares"
description: Mouse Without Borders is part of PowerToys, whose requirements list Windows only. How it compares with RoamKey on macOS, Windows and Linux, with sources.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this comparison next to the RoamKey logo
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Borders is a tool inside Microsoft PowerToys, a set of free, open-source utilities from Microsoft[^pt]. It controls up to four computers from one keyboard and mouse[^mwb], and the system requirements of PowerToys list Windows only[^ptinstall]. RoamKey runs on macOS, Windows and Linux. If every computer on the desk runs Windows and there are four or fewer, Mouse Without Borders is a good fit[^mwb]. RoamKey is for desks that also have a Mac or a Linux computer, or more than four computers.

![RoamKey: The pointer moves from a Mac to a Windows computer, text is typed there on the same keyboard, and the pointer goes back](/media/mac-windows.webp)

## Side by side

| | RoamKey | Mouse Without Borders |
| --- | --- | --- |
| Price and license | Free. GPL-3.0-or-later. | Free and open source, as part of Microsoft PowerToys[^pt]. PowerToys is under the MIT License[^ptlicense]. |
| Operating systems | Installers for macOS 15 or later on Apple silicon and for 64-bit Windows 10 or later. Linux is built from source, for Wayland desktops; under X11 a Linux computer can be controlled but cannot control other computers. | Windows 11, or Windows 10 version 2004 (20H1, build 19041) or newer, on an x64 or ARM64 processor. The requirements list Windows only; the page does not mention macOS or Linux[^ptinstall]. |
| Account or special hardware | No account. The host is the computer with the keyboard and mouse attached. No limit on the number of computers. | Whether an account is needed: Not verified; the page does not mention one. Two computers are linked with a security key: it is generated on one computer and entered on the other, together with the name of the first computer. Up to four computers[^mwb]. |
| Clipboard and files | Plain text, up to 100 MiB per copy. Files and folders of any size on macOS and Windows (new on Windows, needs more testing; not on Linux yet). Images and rich text are not synced. | The clipboard is shared and files are transferred between the machines. Files are copied through the clipboard, with a limit of 100 MB. Copy and paste works with a single file, and so does drag and drop, which does not work with network files. Folders and several files have to be put into a zip file first[^mwb]. Pictures through the clipboard: Not verified. |
| Encryption | Always on: DTLS for keyboard and mouse input, TLS for files. | Not verified. The documentation describes a security key and does not say whether the connection is encrypted[^mwb]. |
| Setup | Open RoamKey on every computer and click **Make This the Host** on the one with the keyboard and mouse. The others are found by themselves; drag each one into the arrangement, to the place where it stands on your desk. | In the PowerToys settings. You enter the name of the other computer and the security key by hand, then drag the device icons into order; the layout is one row or a grid of 2 by 2. It can be installed as a service so that it also controls the lock screen and programs that run with elevated rights; Microsoft warns that this brings additional security risk[^mwb]. Automatic discovery: Not verified. |
| Maintenance | Version 0.19.2, released on 2026-12-25. The first public release was 0.19.0, on 2026-12-22. RoamKey does not update itself. | The latest release of PowerToys is "Release v0.103.3551", published on 2026-12-22[^ptlatest]. The repository is not archived, and its last push is from 2026-12-24[^ptrepo]. The documentation page was last updated on 2026-06-13[^mwb]. |

## When Mouse Without Borders is the better choice

- **Every computer runs Windows.** Mouse Without Borders comes from Microsoft, costs nothing and is part of PowerToys[^pt].
- **You want to type on all computers at once.** A shortcut sends the same input to every computer, and another shortcut locks all of them[^mwb].
- **You need the lock screen or elevated programs.** Installed as a service, Mouse Without Borders controls the lock screen and programs that run with elevated rights[^mwb].
- **You have a Windows PC with an ARM64 processor.** PowerToys lists x64 and ARM64[^ptinstall]. The RoamKey installer for Windows is an x64 build.
- **You stay within four computers and one file at a time.** Within those limits, the clipboard and single files up to 100 MB are covered[^mwb].

## When RoamKey is the better choice

- **There is a Mac or a Linux computer on the desk.** RoamKey has installers for macOS and Windows and is built from source on Linux. One keyboard and mouse then work across all three systems. The guide [Share a keyboard and mouse between Mac and Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) shows the setup.
- **You have more than four computers.** RoamKey has no limit on the number of computers. You place them on a canvas, on any side, and the pointer can cross several in a row.
- **You copy folders or many files.** Between macOS and Windows, RoamKey copies one file or many, and whole folders, of any size; they are sent when you paste. On Windows this is new and needs more testing. See [Copying files](/docs/copying-files/).
- **You want to know that the connection is encrypted.** RoamKey always encrypts keyboard and mouse input with DTLS and files with TLS, and every computer has its own certificate.
- **You do not want to type names and keys.** The host finds the other computers on the local network by itself, and a new computer gets nothing until you drag it into the arrangement.

RoamKey has limits of its own: pictures and formatted text are not synced, and copying files to and from Windows is new.

## How to switch

If every computer runs Windows and the current setup does what you need, there is no need to change. When a Mac joins the desk, RoamKey goes on every computer, the Windows PCs included.

1. Download the installers from the [download page](/download/). The Windows installer needs no administrator rights. On first start, if Windows Firewall has no rule for RoamKey yet, RoamKey asks once for administrator confirmation and adds one.
2. Click **Make This the Host** on the computer with the keyboard and mouse, then drag each of the others into the arrangement. On a Mac, macOS first asks you to allow Accessibility and Input Monitoring.

![RoamKey: The host window with one connected computer on the canvas and the cards of two new ones below it, waiting to be added](/media/window-allow.en.webp)

[Getting started](/docs/getting-started/) has every step, and the [overview](/compare/software-kvm-overview/) lists the other programs.

[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, installing PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: PowerToys repository, license file, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: GitHub interface, latest release of PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^ptrepo]: GitHub interface, PowerToys repository, <https://api.github.com/repos/microsoft/PowerToys>.
