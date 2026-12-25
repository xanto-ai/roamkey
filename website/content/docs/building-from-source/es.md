---
title: Compilar RoamKey desde el código fuente en Linux, macOS y Windows
description: Los paquetes que RoamKey necesita en cada sistema, los comandos que lo compilan e instalan con cargo o nix, y cómo compilarlo con menos backends.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: El título de esta página sobre la compilación desde el código fuente, junto al logotipo de RoamKey sobre fondo oscuro
product: 0.19.2
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

Para compilar RoamKey necesitas Rust, GTK 4 y libadwaita. Instala las dependencias de tu sistema, ejecuta `cargo build --release` en el directorio del código fuente y copia `target/release/roamkey` a un directorio de tu ruta de búsqueda. Todavía no hay paquete para Linux ni instalador para Mac con Intel, así que ambos se compilan de esta manera.

![La ventana de RoamKey que abre el programa ya compilado: el nombre y la dirección del equipo y el botón “Usar como equipo principal”](/media/window-home.en.webp)

## Instalar las dependencias

Primero instala [Rust](https://www.rust-lang.org/tools/install). El código fuente está en [GitHub](https://github.com/xanto-ai/roamkey). Los instaladores para macOS y Windows incluyen las dependencias; una compilación desde el código fuente necesita que estén instaladas antes.

### Ubuntu y derivadas

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch y derivadas

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora y derivadas

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

Con flakes:

```sh
nix develop
```

### macOS

Con Homebrew instalado, estos comandos instalan las dependencias y crean el paquete `.app`:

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

Sigue las instrucciones de [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html). En resumen, GTK se compila desde el código fuente.

Ejecuta los siguientes comandos en una ventana de **PowerShell de administrador**:

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

Ejecuta los siguientes comandos en una ventana de **PowerShell normal**:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

Abre una ventana nueva de PowerShell para que los cambios del entorno surtan efecto. Después ejecuta:

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

Asegúrate de añadir el directorio `C:\gtk-build\gtk\x64\release\bin` a la variable de entorno `PATH`. De lo contrario, el proyecto no se compila.

Para evitar compilar GTK desde el código fuente, puedes desactivar la interfaz GTK; consulta [Compilar solo lo necesario](#build-only-what-you-need).

## Compilar e instalar

Compila en modo de lanzamiento e instala el binario a mano:

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

O compila e instala con cargo:

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

O compila con nix:

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## Compilar solo lo necesario

Los backends de otras plataformas se omiten automáticamente según la cadena de herramientas de Rust activa.

Además, puedes elegir tú mismo los backends y las interfaces con las [características de cargo](https://doc.rust-lang.org/cargo/reference/features.html). Por ejemplo, si solo se necesita Sway, el siguiente comando produce un ejecutable con solo el backend de captura `layer-shell` y el backend de emulación `wlroots`:

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

Para ver la lista de características disponibles, consulta el [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/Cargo.toml) del paquete `roamkey`. Los backends se explican en [RoamKey en macOS, Windows y Linux](/docs/os-support/#capture-and-emulation-backends).

## Después de compilar

En Linux puedes añadir la entrada de escritorio, el icono de la aplicación y una regla de firewall; los comandos están en [Instalar RoamKey](/docs/installation/#linux). Para iniciar RoamKey con tu sesión gráfica, consulta [Servicio de systemd](/docs/command-line/#systemd-service).
