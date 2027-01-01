---
title: Сборка RoamKey из исходного кода в Linux, macOS и Windows
description: Какие пакеты нужны RoamKey в каждой системе, команды для сборки и установки через cargo или nix и как собрать с меньшим числом механизмов.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Заголовок страницы о сборке из исходного кода рядом с логотипом RoamKey на тёмном фоне
product: 0.19.5
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

Для сборки RoamKey нужны Rust, GTK 4 и libadwaita. Установите зависимости для своей системы, выполните `cargo build --release` в каталоге с исходным кодом и скопируйте `target/release/roamkey` в каталог из вашего пути поиска. Пакета для Linux и установщика для Mac с процессором Intel пока нет, поэтому оба варианта собираются так.

![Окно RoamKey, которое открывает готовая сборка: имя и адрес компьютера и кнопка «Сделать основным компьютером»](/media/window-home.en.webp)

## Установка зависимостей

Сначала установите [Rust](https://www.rust-lang.org/tools/install). Исходный код лежит на [GitHub](https://github.com/xanto-ai/roamkey). Установщики для macOS и Windows включают зависимости; для сборки из исходного кода их нужно установить заранее.

### Ubuntu и производные

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch и производные

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora и производные

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

С flakes:

```sh
nix develop
```

### macOS

Если установлен Homebrew, эти команды устанавливают зависимости и создают пакет `.app`:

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

Следуйте инструкциям на [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html). Вкратце, GTK собирается из исходного кода.

Выполните следующие команды в окне **PowerShell от имени администратора**:

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

Выполните следующие команды в **обычном окне PowerShell**:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

Откройте новое окно PowerShell, чтобы изменения среды вступили в силу. Затем выполните:

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

Обязательно добавьте каталог `C:\gtk-build\gtk\x64\release\bin` в переменную среды `PATH`. Иначе проект не соберётся.

Чтобы не собирать GTK из исходного кода, можно отключить интерфейс на GTK; см. [Собирайте только то, что нужно](#build-only-what-you-need).

## Сборка и установка

Соберите в режиме release и установите исполняемый файл вручную:

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

Или соберите и установите с помощью cargo:

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Или соберите с помощью nix:

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## Собирайте только то, что нужно

Механизмы для других платформ исключаются автоматически в зависимости от активного набора инструментов Rust.

Кроме того, механизмы и интерфейсы можно выбрать самому с помощью [функций cargo](https://doc.rust-lang.org/cargo/reference/features.html). Например, если нужен только Sway, следующая команда создаёт исполняемый файл только с механизмом перехвата `layer-shell` и механизмом выполнения ввода `wlroots`:

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

Список доступных функций смотрите в [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.5/roamkey/Cargo.toml) пакета `roamkey`. Механизмы объяснены в статье [RoamKey в macOS, Windows и Linux](/docs/os-support/#capture-and-emulation-backends).

## После сборки

В Linux можно добавить файл рабочего стола, значок приложения и правило брандмауэра; команды приведены в статье [Установка RoamKey](/docs/installation/#linux). Чтобы запускать RoamKey вместе с графическим сеансом, см. [Служба systemd](/docs/command-line/#systemd-service).
