---
title: RoamKey unter Linux, macOS und Windows aus dem Quellcode bauen
description: Welche Pakete RoamKey auf jedem System braucht, mit welchen Befehlen Sie es mit cargo oder nix kompilieren und installieren und wie Sie mit weniger Backends bauen.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Der Titel dieser Seite über das Bauen aus dem Quellcode neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.2
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

Zum Bauen von RoamKey brauchen Sie Rust, GTK 4 und libadwaita. Installieren Sie die Abhängigkeiten für Ihr System, führen Sie im Quellverzeichnis `cargo build --release` aus und kopieren Sie `target/release/roamkey` in ein Verzeichnis in Ihrem Pfad. Es gibt noch kein Linux-Paket und keinen Installer für Intel-Macs, daher werden beide auf diese Weise gebaut.

![Das RoamKey-Fenster, das der fertige Build öffnet: der Name und die Adresse des Computers und die Schaltfläche „Als Hauptcomputer festlegen“](/media/window-home.en.webp)

## Abhängigkeiten installieren

Installieren Sie zuerst [Rust](https://www.rust-lang.org/tools/install). Den Quellcode finden Sie auf [GitHub](https://github.com/xanto-ai/roamkey). Die Installer für macOS und Windows enthalten die Abhängigkeiten; für einen Build aus dem Quellcode müssen sie vorher installiert sein.

### Ubuntu und Ableger

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch und Ableger

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora und Ableger

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

Mit Flakes:

```sh
nix develop
```

### macOS

Ist Homebrew installiert, installieren diese Befehle die Abhängigkeiten und erstellen das `.app`-Bundle:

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

Folgen Sie der Anleitung auf [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html). Kurz gesagt, GTK wird aus dem Quellcode gebaut.

Führen Sie die folgenden Befehle in einem **PowerShell-Fenster mit Administratorrechten** aus:

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

Führen Sie die folgenden Befehle in einem **normalen PowerShell-Fenster** aus:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

Öffnen Sie ein neues PowerShell-Fenster, damit die Änderungen an der Umgebung wirksam werden. Führen Sie dann aus:

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

Fügen Sie unbedingt das Verzeichnis `C:\gtk-build\gtk\x64\release\bin` zur Umgebungsvariablen `PATH` hinzu. Sonst schlägt der Build des Projekts fehl.

Um GTK nicht aus dem Quellcode bauen zu müssen, können Sie die GTK-Oberfläche abschalten; siehe [Nur bauen, was Sie brauchen](#build-only-what-you-need).

## Kompilieren und installieren

Im Release-Modus kompilieren und die Programmdatei von Hand installieren:

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

Oder mit cargo kompilieren und installieren:

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Oder mit nix kompilieren:

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## Nur bauen, was Sie brauchen

Backends für andere Plattformen werden anhand der aktiven Rust-Toolchain automatisch weggelassen.

Zusätzlich können Sie Backends und Oberflächen mit [Cargo-Features](https://doc.rust-lang.org/cargo/reference/features.html) selbst wählen. Wird zum Beispiel nur Sway gebraucht, erzeugt der folgende Befehl eine Programmdatei mit nur dem Erfassungs-Backend `layer-shell` und dem Wiedergabe-Backend `wlroots`:

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

Die Liste der verfügbaren Features steht in der [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/Cargo.toml) des Pakets `roamkey`. Die Backends werden unter [RoamKey unter macOS, Windows und Linux](/docs/os-support/#capture-and-emulation-backends) erklärt.

## Nach dem Bauen

Unter Linux können Sie den Desktop-Eintrag, das App-Symbol und eine Firewall-Regel hinzufügen; die Befehle stehen unter [RoamKey installieren](/docs/installation/#linux). Wie RoamKey mit Ihrer grafischen Sitzung startet, steht unter [Systemd-Dienst](/docs/command-line/#systemd-service).
