---
title: Linux, macOS और Windows पर सोर्स से RoamKey बनाएँ
description: हर सिस्टम पर RoamKey को कौन-से पैकेज चाहिए, cargo या nix से इसे कंपाइल और इंस्टॉल करने के कमांड, और कम बैकएंड के साथ इसे कैसे बनाएँ।
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: सोर्स से बनाने वाले इस पन्ने का शीर्षक, गहरी पृष्ठभूमि पर RoamKey के लोगो के बगल में
product: 0.19.2
order: 14
guide: [dependencies--compiling-from-source]
related: [docs/installation, docs/os-support, docs/command-line]
---

RoamKey बनाने के लिए आपको Rust, GTK 4 और libadwaita चाहिए। अपने सिस्टम की डिपेंडेंसी इंस्टॉल करें, सोर्स डायरेक्टरी में `cargo build --release` चलाएँ, और `target/release/roamkey` को अपने path की किसी डायरेक्टरी में कॉपी कर दें। Linux के लिए अभी कोई पैकेज नहीं है और Intel वाले Mac के लिए कोई इंस्टॉलर नहीं है, इसलिए दोनों इसी तरह बनाए जाते हैं।

![बिल्ड किया हुआ RoamKey चलाने पर खुलने वाली विंडो: कंप्यूटर का नाम और पता, और “इसे मुख्य कंप्यूटर बनाएँ” बटन](/media/window-home.en.webp)

## डिपेंडेंसी इंस्टॉल करें

पहले [Rust](https://www.rust-lang.org/tools/install) इंस्टॉल करें। सोर्स कोड [GitHub](https://github.com/xanto-ai/roamkey) पर है। macOS और Windows के इंस्टॉलर में डिपेंडेंसी शामिल हैं; सोर्स से बनाने के लिए उन्हें पहले इंस्टॉल करना पड़ता है।

### Ubuntu और उस पर आधारित सिस्टम

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev libdbus-1-dev
```

### Arch और उस पर आधारित सिस्टम

```sh
sudo pacman -S libadwaita gtk4 libx11 libxtst
```

### Fedora और उस पर आधारित सिस्टम

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```

### Nix

```sh
nix-shell .
```

flakes के साथ:

```sh
nix develop
```

### macOS

Homebrew इंस्टॉल हो तो ये कमांड डिपेंडेंसी इंस्टॉल करते हैं और `.app` बंडल बनाते हैं:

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

[gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html) के निर्देश अपनाएँ। संक्षेप में, GTK को सोर्स से बनाया जाता है।

नीचे के कमांड **एडमिन PowerShell** विंडो में चलाएँ:

```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

नीचे के कमांड **सामान्य PowerShell** विंडो में चलाएँ:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

नई PowerShell विंडो खोलें, ताकि एनवायरनमेंट के बदलाव लागू हो जाएँ। फिर यह चलाएँ:

```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

डायरेक्टरी `C:\gtk-build\gtk\x64\release\bin` को `PATH` एनवायरनमेंट वेरिएबल में ज़रूर जोड़ें। नहीं तो प्रोजेक्ट बन नहीं पाता।

GTK को सोर्स से बनाने से बचने के लिए आप GTK फ़्रंटएंड बंद कर सकते हैं; देखें [सिर्फ़ वही बनाएँ जो चाहिए](#build-only-what-you-need)।

## कंपाइल और इंस्टॉल करें

रिलीज़ मोड में कंपाइल करें और बाइनरी को हाथ से इंस्टॉल करें:

```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

या cargo से कंपाइल और इंस्टॉल करें:

```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

या nix से कंपाइल करें:

```sh
# you can find the executable in result/bin/roamkey
nix-build
```

## सिर्फ़ वही बनाएँ जो चाहिए

दूसरे प्लेटफ़ॉर्म के बैकएंड, सक्रिय Rust टूलचेन के आधार पर, अपने आप छोड़ दिए जाते हैं।

इसके अलावा आप [cargo features](https://doc.rust-lang.org/cargo/reference/features.html) से बैकएंड और फ़्रंटएंड खुद भी चुन सकते हैं। उदाहरण के लिए, अगर सिर्फ़ Sway चाहिए, तो नीचे का कमांड ऐसी एक्ज़ीक्यूटेबल बनाता है जिसमें सिर्फ़ `layer-shell` कैप्चर बैकएंड और `wlroots` एमुलेशन बैकएंड होता है:

```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```

उपलब्ध features की सूची के लिए `roamkey` पैकेज की [Cargo.toml](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/Cargo.toml) देखें। बैकएंड [macOS, Windows और Linux पर RoamKey](/docs/os-support/#capture-and-emulation-backends) में समझाए गए हैं।

## बनाने के बाद

Linux पर आप डेस्कटॉप एंट्री, ऐप आइकन और फ़ायरवॉल नियम जोड़ सकते हैं; कमांड [RoamKey इंस्टॉल करें](/docs/installation/#linux) में हैं। अपने ग्राफ़िकल सेशन के साथ RoamKey शुरू करने के लिए [Systemd सर्विस](/docs/command-line/#systemd-service) देखें।
