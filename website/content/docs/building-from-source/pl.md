---
title: Zbuduj RoamKey ze źródeł na Linuksie, macOS i Windows
description: Pakiety, których RoamKey potrzebuje w każdym systemie, polecenia kompilujące i instalujące go przez cargo lub nix oraz sposób budowania z mniejszą liczbą backendów.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Tytuł tej strony o budowaniu ze źródeł obok logo RoamKey na ciemnym tle
product: 0.19.2
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

Do zbudowania RoamKey potrzebujesz Rusta, GTK 4 i libadwaita. Zainstaluj zależności dla swojego systemu, uruchom `cargo build --release` w katalogu ze źródłami i skopiuj `target/release/roamkey` do katalogu z Twojej ścieżki wyszukiwania. Nie ma jeszcze pakietu dla Linuksa ani instalatora dla Maców z procesorem Intel, więc oba buduje się w ten sposób.

![Okno RoamKey, które otwiera gotowa kompilacja: nazwa i adres komputera oraz przycisk „Ustaw jako komputer główny”](/media/window-home.en.webp)

## Zainstaluj zależności

Najpierw zainstaluj [Rusta](https://www.rust-lang.org/tools/install). Kod źródłowy jest na [GitHubie](https://github.com/xanto-ai/roamkey). Instalatory dla macOS i Windows zawierają zależności; przy budowaniu ze źródeł trzeba je najpierw zainstalować.

### Ubuntu i pochodne

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch i pochodne

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora i pochodne

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

Z flakes:

```sh
nix develop
```

### macOS

Przy zainstalowanym Homebrew te polecenia instalują zależności i tworzą pakiet `.app`:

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

Postępuj według instrukcji na [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html). W skrócie: GTK buduje się ze źródeł.

Uruchom poniższe polecenia w oknie **PowerShella z uprawnieniami administratora**:

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

Uruchom poniższe polecenia w **zwykłym oknie PowerShella**:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

Otwórz nowe okno PowerShella, aby zmiany w środowisku zaczęły działać. Potem uruchom:

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

Pamiętaj o dodaniu katalogu `C:\gtk-build\gtk\x64\release\bin` do zmiennej środowiskowej `PATH`. W przeciwnym razie budowanie projektu się nie powiedzie.

Aby uniknąć budowania GTK ze źródeł, możesz wyłączyć interfejs GTK; zobacz [Buduj tylko to, czego potrzebujesz](#build-only-what-you-need).

## Skompiluj i zainstaluj

Skompiluj w trybie release i zainstaluj plik wykonywalny ręcznie:

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

Albo skompiluj i zainstaluj przez cargo:

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Albo skompiluj przez nix:

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## Buduj tylko to, czego potrzebujesz

Backendy dla innych platform są pomijane automatycznie, na podstawie aktywnego zestawu narzędzi Rusta.

Dodatkowo możesz sam wybrać backendy i interfejsy za pomocą [cargo features](https://doc.rust-lang.org/cargo/reference/features.html). Na przykład jeśli potrzebny jest tylko Sway, poniższe polecenie tworzy plik wykonywalny z samym backendem przechwytywania `layer-shell` i backendem emulacji `wlroots`:

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

Listę dostępnych funkcji znajdziesz w pliku [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/Cargo.toml) pakietu `roamkey`. Backendy opisuje strona [RoamKey na macOS, Windows i Linuksie](/docs/os-support/#capture-and-emulation-backends).

## Po zbudowaniu

Na Linuksie możesz dodać plik pulpitu, ikonę aplikacji i regułę zapory; polecenia są na stronie [Zainstaluj RoamKey](/docs/installation/#linux). Aby uruchamiać RoamKey razem z sesją graficzną, zobacz [Usługa systemd](/docs/command-line/#systemd-service).
