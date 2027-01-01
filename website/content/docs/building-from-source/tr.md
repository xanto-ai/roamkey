---
title: RoamKey’i Linux, macOS ve Windows’ta kaynaktan derleme
description: RoamKey’in her sistemde ihtiyaç duyduğu paketler, onu cargo veya nix ile derleyip kuran komutlar ve daha az arka uçla nasıl derlenir.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Kaynaktan derlemeyle ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.5
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

RoamKey’i derlemek için Rust, GTK 4 ve libadwaita gerekir. Sisteminiz için bağımlılıkları kurun, kaynak dizininde `cargo build --release` komutunu çalıştırın ve `target/release/roamkey` dosyasını yolunuzdaki bir dizine kopyalayın. Henüz Linux paketi ve Intel işlemcili Mac’ler için yükleyici yoktur; bu yüzden ikisi de bu şekilde derlenir.

![Derlenen RoamKey çalıştırıldığında açılan pencere: bilgisayarın adı ve adresi ile “Bunu ana bilgisayar yap” düğmesi](/media/window-home.en.webp)

## Bağımlılıkları kurun

Önce [Rust](https://www.rust-lang.org/tools/install)’ı kurun. Kaynak kodu [GitHub](https://github.com/xanto-ai/roamkey)’dadır. macOS ve Windows yükleyicileri bağımlılıkları içerir; kaynaktan derleme için önce bunların kurulması gerekir.

### Ubuntu ve türevleri

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch ve türevleri

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora ve türevleri

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

Flakes ile:

```sh
nix develop
```

### macOS

Homebrew kuruluyken şu komutlar bağımlılıkları kurar ve `.app` paketini oluşturur:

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

[gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html) adresindeki yönergeleri izleyin. Kısaca, GTK kaynaktan derlenir.

Aşağıdaki komutları **yönetici PowerShell** penceresinde çalıştırın:

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

Aşağıdaki komutları **normal bir PowerShell** penceresinde çalıştırın:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

Ortam değişikliklerinin geçerli olması için yeni bir PowerShell penceresi açın. Ardından şunu çalıştırın:

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

`C:\gtk-build\gtk\x64\release\bin` dizinini `PATH` ortam değişkenine eklediğinizden emin olun. Aksi halde proje derlenemez.

GTK’yi kaynaktan derlemekten kaçınmak için GTK arayüzünü devre dışı bırakabilirsiniz; bkz. [Yalnızca ihtiyacınız olanı derleyin](#build-only-what-you-need).

## Derleme ve kurulum

Sürüm kipinde derleyin ve ikili dosyayı elle kurun:

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

Ya da cargo ile derleyip kurun:

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Ya da nix ile derleyin:

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## Yalnızca ihtiyacınız olanı derleyin

Diğer platformların arka uçları, etkin Rust araç zincirine göre kendiliğinden dışarıda bırakılır.

Ayrıca arka uçları ve arayüzleri [cargo özellikleriyle](https://doc.rust-lang.org/cargo/reference/features.html) kendiniz seçebilirsiniz. Örneğin yalnızca Sway gerekiyorsa aşağıdaki komut, yalnızca `layer-shell` yakalama arka ucunu ve `wlroots` uygulama arka ucunu içeren bir yürütülebilir dosya üretir:

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

Kullanılabilir özelliklerin listesi için `roamkey` paketinin [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.5/roamkey/Cargo.toml) dosyasına bakın. Arka uçlar [RoamKey macOS, Windows ve Linux’ta](/docs/os-support/#capture-and-emulation-backends) sayfasında açıklanır.

## Derlemeden sonra

Linux’ta masaüstü girdisini, uygulama simgesini ve bir güvenlik duvarı kuralını ekleyebilirsiniz; komutlar [RoamKey’i kurun](/docs/installation/#linux) sayfasındadır. RoamKey’i grafik oturumunuzla başlatmak için bkz. [Systemd hizmeti](/docs/command-line/#systemd-service).
