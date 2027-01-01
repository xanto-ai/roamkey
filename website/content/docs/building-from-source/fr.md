---
title: Compiler RoamKey depuis les sources sous Linux, macOS et Windows
description: Les paquets dont RoamKey a besoin sur chaque système, les commandes qui le compilent et l’installent avec cargo ou nix, et comment compiler avec moins de backends.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Le titre de cette page sur la compilation depuis les sources, à côté du logo RoamKey sur fond sombre
product: 0.19.5
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

Pour compiler RoamKey, il faut Rust, GTK 4 et libadwaita. Installez les dépendances de votre système, exécutez `cargo build --release` dans le répertoire des sources, puis copiez `target/release/roamkey` dans un répertoire de votre chemin. Il n’existe pas encore de paquet Linux ni d’installateur pour les Mac Intel : les deux se compilent donc de cette façon.

![La fenêtre de RoamKey qu’ouvre le programme une fois compilé : le nom et l’adresse de l’ordinateur et le bouton « Devenir l’ordinateur principal »](/media/window-home.en.webp)

## Installer les dépendances

Installez d’abord [Rust](https://www.rust-lang.org/tools/install). Le code source est sur [GitHub](https://github.com/xanto-ai/roamkey). Les installateurs pour macOS et Windows incluent les dépendances ; une compilation depuis les sources exige de les installer d’abord.

### Ubuntu et dérivées

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch et dérivées

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora et dérivées

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

Avec les flakes :

```sh
nix develop
```

### macOS

Avec Homebrew installé, ces commandes installent les dépendances et créent le paquet `.app` :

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

Suivez les instructions de [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html). En bref, GTK est compilé depuis les sources.

Exécutez les commandes suivantes dans une fenêtre **PowerShell administrateur** :

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

Exécutez les commandes suivantes dans une fenêtre **PowerShell normale** :

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

Ouvrez une nouvelle fenêtre PowerShell pour que les changements de l’environnement prennent effet. Exécutez ensuite :

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

Veillez à ajouter le répertoire `C:\gtk-build\gtk\x64\release\bin` à la variable d’environnement `PATH`. Sinon, la compilation du projet échoue.

Pour éviter de compiler GTK depuis les sources, vous pouvez désactiver l’interface GTK ; voir [Ne compiler que le nécessaire](#build-only-what-you-need).

## Compiler et installer

Compilez en mode release et installez le binaire à la main :

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

Ou compilez et installez avec cargo :

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Ou compilez avec nix :

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## Ne compiler que le nécessaire

Les backends des autres plateformes sont écartés automatiquement, selon la chaîne d’outils Rust active.

Vous pouvez en outre choisir vous-même les backends et les interfaces avec les [fonctionnalités de cargo](https://doc.rust-lang.org/cargo/reference/features.html). Par exemple, si seul Sway est nécessaire, la commande suivante produit un exécutable avec seulement le backend de capture `layer-shell` et le backend d’émulation `wlroots` :

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

Pour la liste des fonctionnalités disponibles, voir le fichier [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.5/roamkey/Cargo.toml) du paquet `roamkey`. Les backends sont expliqués dans [RoamKey sous macOS, Windows et Linux](/docs/os-support/#capture-and-emulation-backends).

## Après la compilation

Sous Linux, vous pouvez ajouter l’entrée de bureau, l’icône de l’application et une règle de pare-feu ; les commandes sont dans [Installer RoamKey](/docs/installation/#linux). Pour lancer RoamKey avec votre session graphique, voir [Service systemd](/docs/command-line/#systemd-service).
