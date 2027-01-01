---
title: Build RoamKey dari kode sumber di Linux, macOS, dan Windows
description: Paket yang dibutuhkan RoamKey di setiap sistem, perintah untuk mengompilasi dan menginstalnya dengan cargo atau nix, serta cara build dengan lebih sedikit backend.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Judul halaman tentang build dari kode sumber ini, di samping logo RoamKey dengan latar gelap
product: 0.19.5
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

Untuk membuild RoamKey, Anda memerlukan Rust, GTK 4, dan libadwaita. Instal dependensi untuk sistem Anda, jalankan `cargo build --release` di direktori kode sumber, lalu salin `target/release/roamkey` ke direktori yang ada di path Anda. Belum ada paket Linux dan belum ada penginstal untuk Mac Intel, jadi keduanya dibuild dengan cara ini.

![Jendela RoamKey yang dibuka oleh hasil build: nama dan alamat komputer, serta tombol “Jadikan ini komputer utama”](/media/window-home.en.webp)

## Menginstal dependensi

Instal [Rust](https://www.rust-lang.org/tools/install) terlebih dahulu. Kode sumbernya ada di [GitHub](https://github.com/xanto-ai/roamkey). Penginstal untuk macOS dan Windows sudah menyertakan dependensi; build dari kode sumber memerlukan dependensi yang sudah terinstal lebih dulu.

### Ubuntu dan turunannya

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch dan turunannya

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora dan turunannya

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

Dengan flakes:

```sh
nix develop
```

### macOS

Dengan Homebrew terinstal, perintah-perintah ini menginstal dependensi dan membuat bundel `.app`:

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

Ikuti petunjuk di [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html). Singkatnya, GTK dibuild dari kode sumber.

Jalankan perintah berikut di jendela **PowerShell admin**:

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

Jalankan perintah berikut di jendela **PowerShell biasa**:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

Buka jendela PowerShell baru agar perubahan pada lingkungan berlaku. Lalu jalankan:

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

Pastikan direktori `C:\gtk-build\gtk\x64\release\bin` ditambahkan ke variabel lingkungan `PATH`. Jika tidak, proyek gagal dibuild.

Untuk menghindari build GTK dari kode sumber, Anda dapat menonaktifkan frontend GTK; lihat [Build hanya yang Anda perlukan](#build-only-what-you-need).

## Mengompilasi dan menginstal

Kompilasi dalam mode release dan instal binary secara manual:

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

Atau kompilasi dan instal dengan cargo:

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Atau kompilasi dengan nix:

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## Build hanya yang Anda perlukan

Backend untuk platform lain dihilangkan secara otomatis, berdasarkan toolchain Rust yang aktif.

Selain itu, Anda dapat memilih sendiri backend dan frontend dengan [cargo features](https://doc.rust-lang.org/cargo/reference/features.html). Misalnya, jika hanya Sway yang diperlukan, perintah berikut menghasilkan executable hanya dengan backend penangkapan `layer-shell` dan backend emulasi `wlroots`:

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

Untuk daftar fitur yang tersedia, lihat [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.5/roamkey/Cargo.toml) paket `roamkey`. Backend dijelaskan di [RoamKey di macOS, Windows, dan Linux](/docs/os-support/#capture-and-emulation-backends).

## Setelah build

Di Linux, Anda dapat menambahkan entri desktop, ikon aplikasi, dan aturan firewall; perintahnya ada di [Instal RoamKey](/docs/installation/#linux). Untuk memulai RoamKey bersama sesi grafis Anda, lihat [Layanan systemd](/docs/command-line/#systemd-service).
