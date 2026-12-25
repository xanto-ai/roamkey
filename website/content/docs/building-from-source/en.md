---
title: Build RoamKey from source on Linux, macOS and Windows
description: The packages RoamKey needs on each system, the commands that compile and install it with cargo or nix, and how to build with fewer backends.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: The title of this page about building from source, next to the RoamKey logo on a dark background
product: 0.19.2
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

To build RoamKey you need Rust, GTK 4 and libadwaita. Install the dependencies for your system, run `cargo build --release` in the source directory, and copy `target/release/roamkey` to a directory on your path. There is no Linux package and no installer for Intel Macs yet, so both are built this way.

![The RoamKey window that the finished build opens: the name and address of the computer and the button Make This the Host](/media/window-home.en.webp)

## Install the dependencies

First install [Rust](https://www.rust-lang.org/tools/install). The source code is on [GitHub](https://github.com/xanto-ai/roamkey). The installers for macOS and Windows include the dependencies; a build from source needs them installed first.

### Ubuntu and derivatives

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch and derivatives

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora and derivatives

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

With flakes:

```sh
nix develop
```

### macOS

With Homebrew installed, these commands install the dependencies and create the `.app` bundle:

```sh
# Install dependencies
brew install libadwaita pkg-config imagemagick librsvg
cargo install cargo-bundle
git clone https://github.com/xanto-ai/roamkey && cd roamkey
# Create the macOS icon file
scripts/makeicns.sh
# Create the .app bundle
(cd roamkey && cargo bundle --release)
# Copy all dynamic libraries into the bundle, and update the bundle to find them there
scripts/copy-macos-dylib.sh target/release/bundle/osx/RoamKey.app/Contents/MacOS/roamkey
open target/release/bundle/osx
```

### Windows

Follow the instructions at [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html). In short, GTK is built from source.

Run the following commands in an **admin PowerShell** window:

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

Run the following commands in a **regular PowerShell** window:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

Open a new PowerShell window, so that the changes in the environment take effect. Then run:

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

Make sure to add the directory `C:\gtk-build\gtk\x64\release\bin` to the `PATH` environment variable. Otherwise the project fails to build.

To avoid building GTK from source, you can disable the GTK frontend; see [Build only what you need](#build-only-what-you-need).

## Compile and install

Compile in release mode and install the binary by hand:

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

Or compile and install with cargo:

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Or compile with nix:

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## Build only what you need

Backends for other platforms are left out automatically, based on the active Rust toolchain.

In addition, you can choose the backends and frontends yourself with [cargo features](https://doc.rust-lang.org/cargo/reference/features.html). For example, if only Sway is needed, the following command produces an executable with only the `layer-shell` capture backend and the `wlroots` emulation backend:

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

For the list of available features, see the [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/Cargo.toml) of the `roamkey` package. The backends are explained in [RoamKey on macOS, Windows and Linux](/docs/os-support/#capture-and-emulation-backends).

## After building

On Linux you can add the desktop entry, the app icon and a firewall rule; the commands are in [Install RoamKey](/docs/installation/#linux). To start RoamKey with your graphical session, see [Systemd service](/docs/command-line/#systemd-service).
