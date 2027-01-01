---
title: ابنِ RoamKey من الشفرة المصدرية على Linux وmacOS وWindows
description: الحزم التي يحتاجها RoamKey على كل نظام، والأوامر التي تبنيه وتثبّته بـ cargo أو nix، وكيف تبنيه بعدد أقل من الواجهات الخلفية.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: عنوان هذه الصفحة عن البناء من الشفرة المصدرية، بجانب شعار RoamKey على خلفية داكنة
product: 0.19.5
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

لبناء RoamKey تحتاج إلى Rust وGTK 4 وlibadwaita. ثبّت المتطلبات لنظامك، ثم شغّل `cargo build --release` في مجلد الشفرة المصدرية، وانسخ `target/release/roamkey` إلى مجلد ضمن مسار التنفيذ (path). لا توجد حزمة لنظام Linux ولا مثبّت لأجهزة Mac ذات معالجات Intel بعد، ولذلك يُبنى كلاهما بهذه الطريقة.

![النافذة التي تُفتح عند تشغيل RoamKey بعد بنائه: اسم الكمبيوتر وعنوانه وزر «جعل هذا الكمبيوتر رئيسيًا»](/media/window-home.en.webp)

## تثبيت المتطلبات

ثبّت أولًا [Rust](https://www.rust-lang.org/tools/install). والشفرة المصدرية على [GitHub](https://github.com/xanto-ai/roamkey). مثبّتا macOS وWindows يتضمنان المتطلبات؛ أما البناء من الشفرة المصدرية فيحتاج إلى تثبيتها أولًا.

### Ubuntu والتوزيعات المشتقة منه

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch والتوزيعات المشتقة منه

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora والتوزيعات المشتقة منه

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

مع flakes:

```sh
nix develop
```

### macOS

مع تثبيت Homebrew، تثبّت هذه الأوامر المتطلبات وتنشئ حزمة `.app`:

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

اتبع التعليمات في [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html). باختصار، تُبنى GTK من الشفرة المصدرية.

شغّل الأوامر التالية في نافذة **PowerShell بصلاحيات المسؤول**:

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

شغّل الأوامر التالية في نافذة **PowerShell عادية**:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

افتح نافذة PowerShell جديدة لتسري تغييرات البيئة. ثم شغّل:

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

احرص على إضافة المجلد `C:\gtk-build\gtk\x64\release\bin` إلى متغير البيئة `PATH`. وإلا فشل بناء المشروع.

لتجنب بناء GTK من الشفرة المصدرية، يمكنك تعطيل الواجهة الرسومية GTK؛ راجع [ابنِ ما تحتاج إليه فقط](#build-only-what-you-need).

## البناء والتثبيت

ابنِ بوضع الإصدار (release) وثبّت الملف التنفيذي يدويًا:

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

أو ابنِ وثبّت بـ cargo:

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

أو ابنِ بـ nix:

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## ابنِ ما تحتاج إليه فقط

تُستبعد الواجهات الخلفية الخاصة بالمنصات الأخرى تلقائيًا بحسب سلسلة أدوات Rust المستخدمة.

ويمكنك فوق ذلك اختيار الواجهات الخلفية والأمامية بنفسك عبر [ميزات cargo](https://doc.rust-lang.org/cargo/reference/features.html). فمثلًا، إذا كنت تحتاج إلى Sway فقط، ينتج الأمر التالي ملفًا تنفيذيًا فيه الواجهة الخلفية للالتقاط `layer-shell` والواجهة الخلفية للمحاكاة `wlroots` فقط:

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

للاطلاع على قائمة الميزات المتاحة، راجع الملف [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.5/roamkey/Cargo.toml) للحزمة `roamkey`. وتُشرح الواجهات الخلفية في [RoamKey على macOS وWindows وLinux](/docs/os-support/#capture-and-emulation-backends).

## بعد البناء

على Linux يمكنك إضافة مدخل سطح المكتب وأيقونة التطبيق وقاعدة لجدار الحماية؛ والأوامر في [تثبيت RoamKey](/docs/installation/#linux). ولتشغيل RoamKey مع جلستك الرسومية، راجع [خدمة systemd](/docs/command-line/#systemd-service).
