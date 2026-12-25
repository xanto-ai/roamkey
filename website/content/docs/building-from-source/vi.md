---
title: "Dựng RoamKey từ mã nguồn trên Linux, macOS và Windows"
description: "Các gói RoamKey cần trên từng hệ điều hành, các lệnh biên dịch và cài đặt bằng cargo hoặc nix, và cách dựng với ít backend hơn."
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: "Tiêu đề của trang này về việc dựng từ mã nguồn, cạnh logo RoamKey trên nền tối"
product: 0.19.2
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

Để dựng RoamKey, bạn cần Rust, GTK 4 và libadwaita. Hãy cài các thành phần phụ thuộc cho hệ điều hành của bạn, chạy `cargo build --release` trong thư mục mã nguồn, rồi chép `target/release/roamkey` vào một thư mục nằm trong đường dẫn tìm kiếm (path) của bạn. Hiện chưa có gói cho Linux và chưa có bộ cài cho Mac dùng chip Intel, nên cả hai được dựng theo cách này.

![Cửa sổ RoamKey mở ra từ bản đã biên dịch: tên và địa chỉ của máy tính này, cùng nút “Đặt làm máy tính chính”](/media/window-home.en.webp)

## Cài các thành phần phụ thuộc

Trước hết hãy cài [Rust](https://www.rust-lang.org/tools/install). Mã nguồn nằm trên [GitHub](https://github.com/xanto-ai/roamkey). Bộ cài cho macOS và Windows đã gồm các thành phần phụ thuộc; khi dựng từ mã nguồn, bạn phải cài chúng trước.

### Ubuntu và các bản phái sinh

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch và các bản phái sinh

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora và các bản phái sinh

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

Với flake:

```sh
nix develop
```

### macOS

Khi đã cài Homebrew, các lệnh sau cài các thành phần phụ thuộc và tạo gói `.app`:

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

Hãy làm theo hướng dẫn tại [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html). Tóm lại, GTK được dựng từ mã nguồn.

Chạy các lệnh sau trong cửa sổ **PowerShell chạy với quyền quản trị**:

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

Chạy các lệnh sau trong cửa sổ **PowerShell thông thường**:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

Hãy mở một cửa sổ PowerShell mới để các thay đổi về môi trường có hiệu lực. Sau đó chạy:

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

Hãy nhớ thêm thư mục `C:\gtk-build\gtk\x64\release\bin` vào biến môi trường `PATH`. Nếu không, dự án sẽ không dựng được.

Để không phải dựng GTK từ mã nguồn, bạn có thể tắt giao diện GTK; xem [Chỉ dựng những gì bạn cần](#build-only-what-you-need).

## Biên dịch và cài đặt

Biên dịch ở chế độ release rồi cài tệp thực thi bằng tay:

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

Hoặc biên dịch và cài bằng cargo:

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Hoặc biên dịch bằng nix:

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## Chỉ dựng những gì bạn cần

Các backend cho nền tảng khác được bỏ ra tự động, dựa trên bộ công cụ Rust đang dùng.

Ngoài ra, bạn có thể tự chọn các backend và giao diện bằng [cargo features](https://doc.rust-lang.org/cargo/reference/features.html). Chẳng hạn, nếu chỉ cần Sway, lệnh sau tạo ra tệp thực thi chỉ có backend đọc thao tác nhập `layer-shell` và backend thực hiện thao tác nhập `wlroots`:

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

Danh sách các feature có sẵn nằm trong [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/Cargo.toml) của gói `roamkey`. Các backend được giải thích trong [RoamKey trên macOS, Windows và Linux](/docs/os-support/#capture-and-emulation-backends).

## Sau khi dựng xong

Trên Linux, bạn có thể thêm desktop entry, biểu tượng ứng dụng và một quy tắc tường lửa; các lệnh nằm trong [Cài đặt RoamKey](/docs/installation/#linux). Để khởi động RoamKey cùng phiên đồ họa của bạn, xem [Dịch vụ systemd](/docs/command-line/#systemd-service).
