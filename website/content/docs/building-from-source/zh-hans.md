---
title: 在 Linux、macOS 和 Windows 上从源码构建漫键
description: 各个系统上构建漫键所需的软件包，用 cargo 或 nix 编译和安装的命令，以及如何只构建需要的后端。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 这篇从源码构建说明的标题，旁边是深色背景上的漫键图标
product: 0.19.2
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

构建漫键需要 Rust、GTK 4 和 libadwaita。安装你所用系统的依赖，在源码目录运行 `cargo build --release`，再把 `target/release/roamkey` 复制到路径中的某个目录。目前没有 Linux 软件包，也没有面向 Intel Mac 的安装包，所以这两者都要这样构建。

![运行编译好的漫键后打开的窗口：这台电脑的名称和地址，以及“设为主控端”按钮](/media/window-home.en.webp)

## 安装依赖

先安装 [Rust](https://www.rust-lang.org/tools/install)。源代码在 [GitHub](https://github.com/xanto-ai/roamkey) 上。macOS 和 Windows 的安装包已包含依赖；从源码构建则要先装好它们。

### Ubuntu 及其衍生版

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch 及其衍生版

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora 及其衍生版

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

使用 flakes 时：

```sh
nix develop
```

### macOS

装好 Homebrew 之后，下面的命令会安装依赖并创建 `.app` 包：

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

按照 [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html) 上的说明操作。简单说，GTK 是从源码构建的。

在**管理员 PowerShell** 窗口里运行下面的命令：

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

在**普通 PowerShell** 窗口里运行下面的命令：

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

打开一个新的 PowerShell 窗口，让环境变量的改动生效。然后运行：

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

务必把目录 `C:\gtk-build\gtk\x64\release\bin` 加入 `PATH` 环境变量，否则项目构建会失败。

如果不想从源码构建 GTK，可以停用 GTK 前端，见[只构建需要的部分](#build-only-what-you-need)。

## 编译和安装

用发布模式编译，并手动安装二进制文件：

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

或者用 cargo 编译并安装：

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

或者用 nix 编译：

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## 只构建需要的部分

其他平台的后端会根据当前的 Rust 工具链自动略去。

此外，你还可以用 [cargo features](https://doc.rust-lang.org/cargo/reference/features.html) 自己选择后端和前端。例如只需要 Sway 时，下面的命令会生成只含 `layer-shell` 读取后端和 `wlroots` 模拟后端的可执行文件：

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

可用的 features 列表见 `roamkey` 软件包的 [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/Cargo.toml)。各个后端的说明见[漫键在 macOS、Windows 和 Linux 上的支持情况](/docs/os-support/#capture-and-emulation-backends)。

## 构建之后

在 Linux 上，可以添加桌面入口、应用图标和防火墙规则，命令见[安装漫键](/docs/installation/#linux)。要让漫键随图形会话启动，见 [Systemd 服务](/docs/command-line/#systemd-service)。
