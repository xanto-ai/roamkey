---
title: Linux・macOS・Windowsでソースからビルドする
description: 各OSでRoamKeyのビルドに必要なパッケージ、cargoやnixでコンパイルしてインストールするコマンド、バックエンドを絞ってビルドする方法を説明します。
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: ソースからのビルドについてのこのページのタイトルと、暗い背景に置いたRoamKeyのロゴ
product: 0.19.5
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

RoamKeyのビルドには、Rust、GTK 4、libadwaitaが必要です。お使いのOSの依存パッケージをインストールし、ソースのディレクトリで`cargo build --release`を実行して、`target/release/roamkey`をパスの通ったディレクトリへコピーします。Linux用のパッケージも、Intel Mac用のインストーラーもまだないため、どちらもこの方法でビルドします。

![ビルドしたRoamKeyを起動すると開くウインドウ。PCの名前とアドレス、そして「このPCをメインPCにする」ボタンが表示されています](/media/window-home.en.webp)

## 依存パッケージをインストールする

最初に[Rust](https://www.rust-lang.org/tools/install)をインストールします。ソースコードは[GitHub](https://github.com/xanto-ai/roamkey)にあります。macOSとWindows用のインストーラーには依存パッケージが含まれていますが、ソースからビルドする場合は、先にそれらをインストールする必要があります。

### Ubuntuとその派生

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Archとその派生

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedoraとその派生

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

flakesを使う場合は次のとおりです。

```sh
nix develop
```

### macOS

Homebrewがインストールされていれば、次のコマンドで依存パッケージのインストールと`.app`バンドルの作成ができます。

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

[gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html)の手順に従ってください。要するに、GTKをソースからビルドします。

次のコマンドを、**管理者のPowerShell**ウインドウで実行します。

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

次のコマンドを、**通常のPowerShell**ウインドウで実行します。

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

環境の変更を反映させるため、新しいPowerShellウインドウを開き、次を実行します。

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

必ず、ディレクトリ`C:\gtk-build\gtk\x64\release\bin`を環境変数`PATH`に追加してください。追加しないと、プロジェクトのビルドに失敗します。

GTKをソースからビルドしたくない場合は、GTKフロントエンドを無効にできます。[必要なものだけをビルドする](#build-only-what-you-need)を参照してください。

## コンパイルしてインストールする

リリースモードでコンパイルし、バイナリを手動でインストールします。

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

cargoでコンパイルとインストールを行うこともできます。

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

nixでコンパイルすることもできます。

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## 必要なものだけをビルドする

ほかのプラットフォーム向けのバックエンドは、使用中のRustツールチェーンに基づいて自動的に除外されます。

さらに、[cargoのfeature](https://doc.rust-lang.org/cargo/reference/features.html)を使って、バックエンドとフロントエンドを自分で選べます。たとえばSwayだけが必要な場合、次のコマンドで、`layer-shell`のキャプチャバックエンドと`wlroots`のエミュレーションバックエンドだけを含む実行ファイルができます。

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

使えるfeatureの一覧は、`roamkey`パッケージの[Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.5/roamkey/Cargo.toml)を参照してください。バックエンドについては、[macOS・Windows・LinuxでのRoamKey](/docs/os-support/#capture-and-emulation-backends)で説明しています。

## ビルドしたあとに

Linuxでは、デスクトップエントリ、アプリのアイコン、ファイアウォールの規則を追加できます。コマンドは[RoamKeyをインストールする](/docs/installation/#linux)にあります。RoamKeyをグラフィカルセッションと一緒に起動するには、[systemdサービス](/docs/command-line/#systemd-service)を参照してください。
