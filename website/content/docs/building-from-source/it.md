---
title: Compilare RoamKey dal codice sorgente su Linux, macOS e Windows
description: I pacchetti di cui RoamKey ha bisogno su ogni sistema, i comandi che lo compilano e lo installano con cargo o nix e come compilare con meno backend.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sulla compilazione dal codice sorgente, accanto al logo di RoamKey su sfondo scuro
product: 0.19.0
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

Per compilare RoamKey servono Rust, GTK 4 e libadwaita. Installa le dipendenze per il tuo sistema, esegui `cargo build --release` nella cartella del codice sorgente e copia `target/release/roamkey` in una cartella del tuo percorso di ricerca. Per ora non esistono un pacchetto Linux né un installer per i Mac Intel, quindi entrambi si compilano così.

![La finestra che si apre avviando RoamKey una volta compilato: il nome e l’indirizzo del computer e il pulsante “Usa come computer principale”](/media/window-home.en.webp)

## Installare le dipendenze

Installa prima [Rust](https://www.rust-lang.org/tools/install). Il codice sorgente è su [GitHub](https://github.com/xanto-ai/roamkey). Gli installer per macOS e Windows includono le dipendenze; una compilazione dal codice sorgente richiede di installarle prima.

### Ubuntu e derivate

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch e derivate

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora e derivate

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

Con i flake:

```sh
nix develop
```

### macOS

Con Homebrew installato, questi comandi installano le dipendenze e creano il bundle `.app`:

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

Segui le istruzioni su [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html). In breve, GTK viene compilato dal codice sorgente.

Esegui i comandi seguenti in una finestra di **PowerShell come amministratore**:

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

Esegui i comandi seguenti in una finestra di **PowerShell normale**:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

Apri una nuova finestra di PowerShell, così che le modifiche all’ambiente abbiano effetto. Poi esegui:

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

Assicurati di aggiungere la cartella `C:\gtk-build\gtk\x64\release\bin` alla variabile d’ambiente `PATH`. Altrimenti la compilazione del progetto fallisce.

Per evitare di compilare GTK dal codice sorgente, puoi disattivare il frontend GTK; vedi [Compilare solo ciò che serve](#build-only-what-you-need).

## Compilare e installare

Compila in modalità release e installa il binario a mano:

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

Oppure compila e installa con cargo:

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Oppure compila con nix:

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## Compilare solo ciò che serve

I backend per altre piattaforme vengono esclusi automaticamente, in base alla toolchain Rust attiva.

Inoltre puoi scegliere tu i backend e i frontend con le [feature di cargo](https://doc.rust-lang.org/cargo/reference/features.html). Per esempio, se serve solo Sway, il comando seguente produce un eseguibile con il solo backend di acquisizione `layer-shell` e il solo backend di emulazione `wlroots`:

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

Per l’elenco delle feature disponibili, vedi il [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.0/roamkey/Cargo.toml) del pacchetto `roamkey`. I backend sono spiegati in [RoamKey su macOS, Windows e Linux](/docs/os-support/#capture-and-emulation-backends).

## Dopo la compilazione

Su Linux puoi aggiungere la voce del desktop, l’icona dell’app e una regola del firewall; i comandi sono in [Installare RoamKey](/docs/installation/#linux). Per avviare RoamKey con la tua sessione grafica, vedi [Servizio systemd](/docs/command-line/#systemd-service).
