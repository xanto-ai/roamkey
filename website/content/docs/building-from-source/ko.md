---
title: Linux, macOS, Windows에서 소스로 RoamKey 빌드하기
description: 시스템별로 RoamKey에 필요한 패키지, cargo나 nix로 컴파일하고 설치하는 명령, 백엔드를 줄여서 빌드하는 방법을 설명합니다.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: 소스에서 빌드하는 방법을 다룬 이 페이지의 제목과 어두운 배경 위의 RoamKey 로고
product: 0.19.2
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

RoamKey를 빌드하려면 Rust, GTK 4, libadwaita가 필요합니다. 사용하는 시스템에 맞게 의존성을 설치하고, 소스 디렉터리에서 `cargo build --release`를 실행한 다음, `target/release/roamkey`를 PATH에 있는 디렉터리로 복사하세요. Linux용 패키지와 Intel Mac용 설치 파일은 아직 없으므로 둘 다 이 방법으로 빌드합니다.

![빌드한 RoamKey를 실행하면 열리는 창. PC의 이름과 주소, 그리고 ‘이 PC를 메인 PC로 설정’ 버튼이 보입니다](/media/window-home.en.webp)

## 의존성 설치

먼저 [Rust](https://www.rust-lang.org/tools/install)를 설치하세요. 소스 코드는 [GitHub](https://github.com/xanto-ai/roamkey)에 있습니다. macOS와 Windows용 설치 파일에는 의존성이 포함되어 있지만, 소스에서 빌드하려면 먼저 의존성을 설치해야 합니다.

### Ubuntu 및 파생 배포판

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch 및 파생 배포판

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora 및 파생 배포판

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

flake를 사용하는 경우:

```sh
nix develop
```

### macOS

Homebrew가 설치되어 있으면 다음 명령으로 의존성을 설치하고 `.app` 번들을 만듭니다.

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

[gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html)의 안내를 따르세요. 요약하면 GTK를 소스에서 빌드합니다.

**관리자 PowerShell** 창에서 다음 명령을 실행하세요.

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

**일반 PowerShell** 창에서 다음 명령을 실행하세요.

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

환경 변경이 적용되도록 새 PowerShell 창을 엽니다. 그런 다음 실행하세요.

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

`C:\gtk-build\gtk\x64\release\bin` 디렉터리를 `PATH` 환경 변수에 꼭 추가하세요. 그러지 않으면 프로젝트 빌드가 실패합니다.

GTK를 소스에서 빌드하지 않으려면 GTK 프런트엔드를 끌 수 있습니다. [필요한 것만 빌드하기](#build-only-what-you-need)를 참고하세요.

## 컴파일하고 설치하기

릴리스 모드로 컴파일하고 바이너리를 직접 설치합니다.

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

또는 cargo로 컴파일하고 설치합니다.

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

또는 nix로 컴파일합니다.

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## 필요한 것만 빌드하기

다른 플랫폼용 백엔드는 사용 중인 Rust 툴체인에 따라 자동으로 제외됩니다.

그 밖에 [cargo features](https://doc.rust-lang.org/cargo/reference/features.html)로 백엔드와 프런트엔드를 직접 고를 수도 있습니다. 예를 들어 Sway만 필요하다면 다음 명령으로 `layer-shell` 캡처 백엔드와 `wlroots` 에뮬레이션 백엔드만 들어 있는 실행 파일을 만들 수 있습니다.

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

사용할 수 있는 기능 목록은 `roamkey` 패키지의 [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/Cargo.toml)을 참고하세요. 백엔드는 [macOS, Windows, Linux에서의 RoamKey](/docs/os-support/#capture-and-emulation-backends)에 설명되어 있습니다.

## 빌드한 뒤

Linux에서는 데스크톱 항목, 앱 아이콘, 방화벽 규칙을 추가할 수 있습니다. 명령은 [RoamKey 설치](/docs/installation/#linux)에 있습니다. 그래픽 세션과 함께 RoamKey를 시작하려면 [Systemd 서비스](/docs/command-line/#systemd-service)를 참고하세요.
