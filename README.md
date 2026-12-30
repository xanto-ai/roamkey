<h1 align="center">
  <img src="assets/icons/png/roamkey-512.png" alt="RoamKey icon: a keycap split between two computers, with a pointer crossing the seam" width="64" valign="middle" /> RoamKey
</h1>

<p align="center">
  <a href="https://github.com/xanto-ai/roamkey/stargazers"><img src="https://img.shields.io/github/stars/xanto-ai/roamkey?style=flat&label=%E2%98%85&color=FFB020" alt="GitHub stars" /></a>
  <a href="https://github.com/xanto-ai/roamkey/actions/workflows/ci.yml"><img src="https://github.com/xanto-ai/roamkey/actions/workflows/ci.yml/badge.svg" alt="CI status" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-17466B?style=flat" alt="License: GPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/platforms-macOS%20%7C%20Windows%20%7C%20Linux-17466B?style=flat" alt="Supported platforms: macOS, Windows and Linux" />
</p>

<p align="center"><sub><a href="https://roamkey.ai">roamkey.ai</a> · English · <a href="docs/readme/README.zh-CN.md">简体中文</a></sub></p>

<h2 align="center">One keyboard and mouse. Every computer on your desk.</h2>

<p align="center">
  Push the pointer past the edge of one screen and it lands on the next computer.<br />
  Keyboard, clipboard and files come along, and never leave your local network. Free and open source.
</p>

<h3 align="center">
  <a href="#install"><ins>Install</ins></a> &nbsp;·&nbsp; <a href="#three-steps-to-your-first-crossing"><ins>See how it works</ins></a> &nbsp;·&nbsp; <a href="docs/GUIDE.md"><ins>Read the guide</ins></a>
</h3>

<p align="center">
  <img src="docs/assets/tour/hero.en.webp" alt="A pointer leaves the middle Mac, enters the Windows computer on the right where text is typed, then crosses back to the MacBook on the left, all with one keyboard and mouse" width="960" />
</p>

## Three steps to your first crossing

<table>
<tr>
<td width="40%" valign="middle">

### Click, drag, go

1. Open RoamKey on every computer.
2. On the one with the keyboard and mouse, click **Make This the Host**.
3. The others show up by themselves. Drag each one you recognize into the arrangement.

No IP addresses, no config files, no account.

[Getting started →](docs/GUIDE.md#getting-started)

</td>
<td width="60%">
  <a href="docs/GUIDE.md#getting-started"><img src="docs/assets/tour/setup.en.webp" alt="Clicking Make This the Host, then dragging the cards of two computers into the arrangement, where they become connected tiles" width="100%" /></a>
</td>
</tr>
</table>

## What you can do with it

<table>
<tr>
<td width="40%" valign="middle">

### Arrange them like your desk

Drag the tiles until they match where your computers really are. Any number, on any side, and the pointer can cross several in a row. Each tile shows that computer's own wallpaper, so you never mix them up.

[Arranging computers →](docs/GUIDE.md#arranging-computers)

</td>
<td width="60%">
  <a href="docs/GUIDE.md#arranging-computers"><img src="docs/assets/tour/arrange.en.webp" alt="Dragging a computer's tile to another side on the canvas; a dashed outline shows where it will land" width="100%" /></a>
</td>
</tr>
<tr>
<td width="40%" valign="middle">

### Copy here, paste there

Copy text or screenshots on one computer and paste them on the next, even across systems. Password managers can be kept out of it, and each direction has its own switch.

[Clipboard sync →](docs/GUIDE.md#clipboard-sync)

</td>
<td width="60%">
  <a href="docs/GUIDE.md#clipboard-sync"><img src="docs/assets/tour/clipboard.en.webp" alt="Text copied on a Mac is pasted into a window on a Windows computer" width="100%" /></a>
</td>
</tr>
<tr>
<td width="40%" valign="middle">

### Files travel with a paste

Copy files or whole folders, move over, press paste. They are only sent when you paste, encrypted, straight from one computer to the other.

[Copying files →](docs/GUIDE.md#copying-files)

</td>
<td width="60%">
  <a href="docs/GUIDE.md#copying-files"><img src="docs/assets/tour/files.en.webp" alt="Two files copied on one Mac appear in a folder on another Mac after pasting" width="100%" /></a>
</td>
</tr>
<tr>
<td width="40%" valign="middle">

### Switch desks, keep the layout

Sitting at the laptop today? Click **Make This the Host Instead** there. It takes over, and everything stays where you put it.

[Changing the host →](docs/GUIDE.md#changing-the-host)

</td>
<td width="60%">
  <a href="docs/GUIDE.md#changing-the-host"><img src="docs/assets/tour/handover.en.webp" alt="A controlled computer becomes the host with one click and shows the same arrangement" width="100%" /></a>
</td>
</tr>
<tr>
<td width="40%" valign="middle">

### At home in 18 languages

The whole interface switches at once, including right-to-left Arabic, and follows light and dark mode.

[Languages →](docs/GUIDE.md#language)

</td>
<td width="60%">
  <a href="docs/GUIDE.md#language"><img src="docs/assets/tour/languages.webp" alt="The host window switching between languages, then to dark mode" width="100%" /></a>
</td>
</tr>
</table>

<p align="center"><sub>RoamKey windows in these animations are the real interface with sample data. Desktops and other apps are illustrations.</sub></p>

**Also in the box:**

- **[Encrypted](docs/GUIDE.md#encryption):** DTLS for input and TLS for files, with a certificate for every computer.
- **[You decide who joins](docs/GUIDE.md#adding-a-new-computer):** a new computer gets nothing until you drag it into the arrangement.
- **[Always ready](docs/GUIDE.md#launch-at-login):** starts at sign-in and stays in the menu bar or tray.
- **[⌘ works as Ctrl](docs/GUIDE.md#macos-command-as-control):** optional, for a Mac keyboard controlling Windows or Linux.
- **[No accidental crossings](docs/GUIDE.md#require-a-modifier-to-cross):** optionally cross only while a key is held.
- **[Command line and daemon](docs/GUIDE.md#usage):** run it without a window, or script it.

## What works where

| | macOS | Windows | Linux |
|---|---|---|---|
| Control other computers | Yes | Yes | Wayland; not X11 |
| Be controlled | Yes | Yes | Wayland and X11 |
| Clipboard text and images | Yes | Yes | Yes |
| Copy and drag files | Yes | New, needs testing | Not yet |
| Arranging several computers | Yes | Yes | Not tested yet |

Clipboard sync covers plain text up to 100 MiB per copy, images up to 100 MiB of RGBA pixels, and files. The details are in [OS support](docs/GUIDE.md#os-support).

## Install

| | Download | Needs |
|---|---|---|
| **macOS** | [RoamKey-0.19.4-macos-arm64.dmg](https://github.com/xanto-ai/roamkey/releases/download/v0.19.4/RoamKey-0.19.4-macos-arm64.dmg) | Apple silicon, macOS 15 or later |
| **Windows** | [RoamKey-0.19.4-windows-x64-setup.exe](https://github.com/xanto-ai/roamkey/releases/download/v0.19.4/RoamKey-0.19.4-windows-x64-setup.exe) | 64-bit Windows 10 or later |
| **Linux** | [Build from source](#build-from-source) | GTK 4 and libadwaita |

On a Mac, open the `.dmg` and drag RoamKey into Applications. On Windows, run the installer; it needs no administrator rights. Both are signed, and the macOS app is notarized by Apple. Checksums and earlier versions are on the [releases page](https://github.com/xanto-ai/roamkey/releases).

**Updating:** when there is a new version, click **Update All** once on the host: every computer downloads and checks it, then they all restart together. Settings and connections are kept. Versions up to 0.19.2, and 0.19.3 on Windows, cannot do this, so install the new version over the old one by hand on each of those computers once. Linux only tells you about new versions. [How it works, and what RoamKey connects to →](docs/GUIDE.md#updates)

macOS asks for Accessibility and Input Monitoring on first start; RoamKey walks you through it. Use the same version on all computers: RoamKey does not connect to Mousehop or lan-mouse.

> [!WARNING]
> Use RoamKey only on a network you trust, and only allow computers you recognize. [What it protects against, and what it doesn't →](docs/GUIDE.md#security-of-automatic-joining)

### Build from source

You need [Rust](https://www.rust-lang.org/tools/install), GTK 4 and libadwaita.

**macOS**

```sh
brew install libadwaita pkg-config imagemagick librsvg
cargo install cargo-bundle
git clone https://github.com/xanto-ai/roamkey && cd roamkey
scripts/makeicns.sh
(cd roamkey && cargo bundle --release)
scripts/copy-macos-dylib.sh target/release/bundle/osx/RoamKey.app/Contents/MacOS/roamkey
open target/release/bundle/osx
```

**Linux** (Debian and Ubuntu; [other distributions](docs/GUIDE.md#dependencies--compiling-from-source))

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

**Windows**: GTK has to be built first, see [the Windows steps](docs/GUIDE.md#dependencies--compiling-from-source).

## Community and support

- **Found a bug or have an idea?** [Open an issue](https://github.com/xanto-ai/roamkey/issues). Reports from Windows and Linux desktops help the most right now.
- **Like it?** A ★ helps other people find it.

## Developing

`cargo build --workspace` builds everything and `cargo test --workspace` runs the tests. The architecture and protocol are described in [DOC.md](DOC.md), the build setup in [the guide](docs/GUIDE.md#development), and the animations above are generated by [docs/tour](docs/tour/README.md).

## Credits and license

RoamKey is a **modified version** of [Mousehop](https://github.com/jondkinney/mousehop) by Jon Kinney and contributors, which is a fork of [lan-mouse](https://github.com/feschber/lan-mouse) by Ferdinand Schober and contributors. It exists because of their work: thank you. RoamKey has been modified since December 2026 and is not affiliated with or endorsed by either project. [NOTICE](NOTICE) has the full attribution, and the commit history keeps every original commit and author.

RoamKey is free software under the [GNU General Public License, version 3 or later](LICENSE), like the projects it comes from. It comes with no warranty.
