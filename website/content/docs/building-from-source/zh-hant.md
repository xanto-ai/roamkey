---
title: 在 Linux、macOS 和 Windows 上從原始碼建置漫鍵
description: 漫鍵在各系統上需要的套件、用 cargo 或 nix 編譯與安裝的指令，以及如何只建置需要的後端。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這一頁關於從原始碼建置的標題，旁邊是深色背景上的漫鍵標誌
product: 0.19.2
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

建置漫鍵需要 Rust、GTK 4 和 libadwaita。請安裝你的系統所需的相依套件，在原始碼目錄中執行 `cargo build --release`，再把 `target/release/roamkey` 複製到路徑中的某個目錄。目前還沒有 Linux 套件，也沒有 Intel 版 Mac 的安裝程式，所以兩者都用這種方式建置。

![執行編譯好的漫鍵後開啟的視窗：這台電腦的名稱和位址，以及「設為主控端」按鈕](/media/window-home.en.webp)

## 安裝相依套件

請先安裝 [Rust](https://www.rust-lang.org/tools/install)。原始碼放在 [GitHub](https://github.com/xanto-ai/roamkey) 上。macOS 和 Windows 的安裝程式已包含相依套件；從原始碼建置則需要先安裝它們。

### Ubuntu 及其衍生版本

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch 及其衍生版本

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora 及其衍生版本

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

使用 flakes：

```sh
nix develop
```

### macOS

已安裝 Homebrew 的話，下面的指令會安裝相依套件並建立 `.app` 套件：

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

請依照 [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html) 上的說明操作。簡單來說，GTK 是從原始碼建置的。

請在**系統管理員的 PowerShell** 視窗中執行下列指令：

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

請在**一般的 PowerShell** 視窗中執行下列指令：

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

開啟一個新的 PowerShell 視窗，讓環境的變更生效。然後執行：

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

請務必把目錄 `C:\gtk-build\gtk\x64\release\bin` 加入 `PATH` 環境變數。否則專案會建置失敗。

如果想避免從原始碼建置 GTK，可以停用 GTK 前端，見[只建置你需要的部分](#build-only-what-you-need)。

## 編譯與安裝

以發行模式編譯，並手動安裝執行檔：

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

或是用 cargo 編譯並安裝：

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

或是用 nix 編譯：

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## 只建置你需要的部分

其他平台的後端會依目前使用的 Rust 工具鏈自動省略。

此外，你也可以用 [cargo features](https://doc.rust-lang.org/cargo/reference/features.html) 自行選擇後端和前端。例如只需要 Sway 時，下面的指令會產生只有 `layer-shell` 擷取後端和 `wlroots` 模擬後端的執行檔：

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

可用 features 的清單，請見 `roamkey` 套件的 [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/Cargo.toml)。後端的說明見[漫鍵在 macOS、Windows 和 Linux 上](/docs/os-support/#capture-and-emulation-backends)。

## 建置之後

在 Linux 上，你可以加入桌面項目、App 圖示和防火牆規則；指令見[安裝漫鍵](/docs/installation/#linux)。要讓漫鍵隨圖形工作階段啟動，見 [Systemd 服務](/docs/command-line/#systemd-service)。
