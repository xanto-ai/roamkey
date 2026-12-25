---
title: "Using RoamKey on Linux: Wayland, X11 and building from source"
description: What RoamKey does on Linux under Wayland and under X11, what does not work there yet, and how to build it from source, since there is no package.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this guide next to the RoamKey logo
topic: t005
product: 0.19.2
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

RoamKey runs on Linux, but there is no package yet, so you build it from source. Under Wayland, a Linux computer can control other computers and be controlled. Under X11 it can only be controlled. Clipboard text works. Copying files is not supported on Linux yet, and arranging several computers has not been tested there.

## What works on Linux

| Feature | On Linux |
| --- | --- |
| Control other computers | Under Wayland; not under X11 |
| Be controlled | Under Wayland and X11 |
| Clipboard text | Yes |
| Copy and drag files | Not yet |
| Arranging several computers | Not tested yet |
| Installer or package | None; build from source |

The same table for all three systems is in [OS support](/docs/os-support/).

![One keyboard and mouse, attached to the Windows computer in the middle, also control a Mac laptop and a Linux computer; an arrangement of several computers with Linux among them has not been tested yet](/media/three-systems.webp)

## Under Wayland

These desktops are supported:

- GNOME 45 or later
- KDE Plasma 6.1 or later
- Most compositors based on wlroots, including Sway 1.8 or later, Hyprland and Wayfire

RoamKey chooses how to read and replay input by itself, depending on the desktop. On GNOME and KDE Plasma it uses libei, and for replaying input it can also use the `RemoteDesktop` portal of the desktop. On wlroots compositors it uses the layer-shell protocol to read input and the wlroots virtual pointer and keyboard protocols to replay it.

Three known issues:

- **Modifier keys on wlroots compositors.** A wlroots compositor without libei support, when it is the controlled computer, handles the modifier keys Ctrl, Shift, Alt and Super only if the computer that sends the input uses the layer-shell method. With another sender, these keys do not work.
- **Wayfire.** Use a recent version, and add `shortcuts-inhibit` to the list of plugins in the Wayfire configuration. Without it, RoamKey cannot read input.
- **Arranging several computers.** The canvas, crossing several computers in a row and the wallpaper tiles have not been tested on Linux. They may not work there as described.

## Under X11

Under X11, RoamKey can replay input but cannot read it. In practice, an X11 computer can be controlled by a host that runs macOS, Windows or Linux under Wayland, and its own keyboard and mouse cannot move over to other computers. Reading input under X11 is on the roadmap and is not done.

## Build it from source

RoamKey is not in the package repositories of Arch, Fedora or nixpkgs yet. You need Rust, and the development packages of GTK 4 and libadwaita. Then one command builds and installs it:

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

The program ends up in `~/.cargo/bin`. The package names for Debian and Ubuntu, Arch, Fedora and Nix are in [Building from source](/docs/building-from-source/).

## After the build

- **Start it.** Run `roamkey`. The window opens, and the steps are the same as on the other systems: see [Getting started](/docs/getting-started/).
- **Firewall.** RoamKey uses UDP port 4252 unless you chose another one, and the same port number over TCP for long text. Run `sudo roamkey firewall`. With ufw or firewalld it adds the rule itself; with nftables or iptables it only prints the command, and you run it yourself. It opens UDP only. For long text, also allow the same port number over TCP yourself.
- **Start at login.** RoamKey registers itself to start when you sign in, with a file in `~/.config/autostart/`. A copy that runs from the `target` directory of a source checkout is never registered.
- **Without a window.** `roamkey daemon` runs RoamKey in the background, for example as a systemd user service. See [Command line](/docs/command-line/).
- **Settings and logs.** The configuration file is `~/.config/roamkey/config.toml`, and the log is in `~/.local/state/roamkey/`. See [Configuration](/docs/configuration/).

## What does not work yet

- **Files.** A Linux computer does not take part in copying or dragging files. Keyboard, mouse and clipboard text work as usual. In the settings of the other computers, **Send files** and **Receive files** cannot be used for a Linux computer: they are greyed out.
- **Long text, not tested yet.** Copying text longer than a few kilobytes is new and has not been tested on Linux yet. It also has some limits that apply only to Linux. They are listed in [Clipboard sync](/docs/clipboard-sync/#long-text).
- **Being the host under X11.** See above.
- **A package.** There is no Linux package yet, and RoamKey does not update itself. To upgrade, quit RoamKey, build the new version and install it over the old one. Use the same version on all computers.
- **Some texts in your language.** The desktop entry exists in English, German and Simplified Chinese only.

Several parts of RoamKey have not been tested on Linux yet. If something does not work on your desktop, [open an issue on GitHub](https://github.com/xanto-ai/roamkey/issues) and name your distribution, your desktop and whether the session is Wayland or X11. Reports from Linux desktops help the most right now.
