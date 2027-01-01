---
title: Compilar o RoamKey a partir do código-fonte no Linux, no macOS e no Windows
description: Os pacotes de que o RoamKey precisa em cada sistema, os comandos que o compilam e instalam com cargo ou nix e como compilar com menos backends.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: O título desta página sobre compilar a partir do código-fonte, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.5
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

Para compilar o RoamKey você precisa de Rust, GTK 4 e libadwaita. Instale as dependências do seu sistema, execute `cargo build --release` no diretório do código-fonte e copie `target/release/roamkey` para um diretório do seu path. Ainda não há pacote para Linux nem instalador para Macs Intel, então os dois são compilados assim.

![A janela do RoamKey que o programa compilado abre: o nome e o endereço do computador e o botão “Usar como computador principal”](/media/window-home.en.webp)

## Instalar as dependências

Primeiro instale o [Rust](https://www.rust-lang.org/tools/install). O código-fonte está no [GitHub](https://github.com/xanto-ai/roamkey). Os instaladores do macOS e do Windows já incluem as dependências; uma compilação a partir do código-fonte precisa delas instaladas antes.

### Ubuntu e derivados

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch e derivados

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora e derivados

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

Com flakes:

```sh
nix develop
```

### macOS

Com o Homebrew instalado, estes comandos instalam as dependências e criam o pacote `.app`:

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

Siga as instruções em [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html). Em resumo, o GTK é compilado a partir do código-fonte.

Execute os comandos a seguir em uma janela do **PowerShell como administrador**:

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

Execute os comandos a seguir em uma janela **comum do PowerShell**:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

Abra uma nova janela do PowerShell, para que as alterações no ambiente entrem em vigor. Depois execute:

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

Adicione o diretório `C:\gtk-build\gtk\x64\release\bin` à variável de ambiente `PATH`. Caso contrário, o projeto não compila.

Para evitar compilar o GTK a partir do código-fonte, você pode desativar o frontend GTK; veja [Compile só o que você precisa](#build-only-what-you-need).

## Compilar e instalar

Compile em modo release e instale o binário à mão:

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

Ou compile e instale com o cargo:

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Ou compile com o nix:

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## Compile só o que você precisa

Os backends de outras plataformas são deixados de fora automaticamente, com base na toolchain Rust ativa.

Além disso, você pode escolher os backends e os frontends por conta própria com as [features do cargo](https://doc.rust-lang.org/cargo/reference/features.html). Por exemplo, se só o Sway for necessário, o comando a seguir produz um executável apenas com o backend de captura `layer-shell` e o backend de emulação `wlroots`:

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

Para ver a lista de features disponíveis, consulte o [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.5/roamkey/Cargo.toml) do pacote `roamkey`. Os backends são explicados em [O RoamKey no macOS, no Windows e no Linux](/docs/os-support/#capture-and-emulation-backends).

## Depois de compilar

No Linux você pode adicionar a entrada de desktop, o ícone do app e uma regra de firewall; os comandos estão em [Instalar o RoamKey](/docs/installation/#linux). Para iniciar o RoamKey com a sua sessão gráfica, veja [Serviço do systemd](/docs/command-line/#systemd-service).
