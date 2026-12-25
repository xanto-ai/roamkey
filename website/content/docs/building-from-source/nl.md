---
title: RoamKey bouwen vanuit de broncode op Linux, macOS en Windows
description: De pakketten die RoamKey op elk systeem nodig heeft, de opdrachten waarmee je het met cargo of nix compileert en installeert, en hoe je met minder backends bouwt.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: De titel van deze pagina over bouwen vanuit de broncode, naast het RoamKey-logo op een donkere achtergrond
product: 0.19.2
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

Om RoamKey te bouwen heb je Rust, GTK 4 en libadwaita nodig. Installeer de afhankelijkheden voor je systeem, voer `cargo build --release` uit in de map met de broncode en kopieer `target/release/roamkey` naar een map in je zoekpad. Er is nog geen Linux-pakket en geen installatieprogramma voor Intel-Macs, dus beide bouw je op deze manier.

![Het RoamKey-venster dat de voltooide build opent: de naam en het adres van de computer en de knop “Instellen als hoofdcomputer”](/media/window-home.en.webp)

## De afhankelijkheden installeren

Installeer eerst [Rust](https://www.rust-lang.org/tools/install). De broncode staat op [GitHub](https://github.com/xanto-ai/roamkey). De installatieprogramma’s voor macOS en Windows bevatten de afhankelijkheden; bij bouwen vanuit de broncode moet je ze eerst zelf installeren.

### Ubuntu en afgeleiden

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch en afgeleiden

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora en afgeleiden

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

Met flakes:

```sh
nix develop
```

### macOS

Met Homebrew geïnstalleerd installeren deze opdrachten de afhankelijkheden en maken ze de `.app`-bundel:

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

Volg de instructies op [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html). Kort gezegd wordt GTK vanuit de broncode gebouwd.

Voer de volgende opdrachten uit in een **PowerShell-venster met beheerdersrechten**:

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

Voer de volgende opdrachten uit in een **gewoon PowerShell-venster**:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

Open een nieuw PowerShell-venster, zodat de wijzigingen in de omgeving van kracht worden. Voer dan uit:

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

Zorg ervoor dat je de map `C:\gtk-build\gtk\x64\release\bin` toevoegt aan de omgevingsvariabele `PATH`. Anders mislukt het bouwen van het project.

Om te voorkomen dat je GTK vanuit de broncode bouwt, kun je de GTK-frontend uitschakelen; zie [Bouw alleen wat je nodig hebt](#build-only-what-you-need).

## Compileren en installeren

Compileer in releasemodus en installeer het programma met de hand:

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

Of compileer en installeer met cargo:

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Of compileer met nix:

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## Bouw alleen wat je nodig hebt

Backends voor andere platforms worden automatisch weggelaten, op basis van de actieve Rust-toolchain.

Daarnaast kun je de backends en frontends zelf kiezen met [cargo-features](https://doc.rust-lang.org/cargo/reference/features.html). Als je bijvoorbeeld alleen Sway nodig hebt, levert de volgende opdracht een programma op met alleen de capture-backend `layer-shell` en de emulatie-backend `wlroots`:

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

De lijst met beschikbare features staat in het [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/Cargo.toml) van het pakket `roamkey`. De backends worden uitgelegd in [RoamKey op macOS, Windows en Linux](/docs/os-support/#capture-and-emulation-backends).

## Na het bouwen

Op Linux kun je het bureaubladbestand, het app-pictogram en een firewallregel toevoegen; de opdrachten staan in [RoamKey installeren](/docs/installation/#linux). Om RoamKey met je grafische sessie te laten starten, zie [Systemd-service](/docs/command-line/#systemd-service).
