---
title: "RoamKey di macOS, Windows, dan Linux: apa yang berfungsi di mana"
description: Sistem dan desktop Linux mana yang didukung RoamKey, apa yang dapat dilakukan masing-masing, masalah yang diketahui, dan backend yang dipakai RoamKey di setiap desktop.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul halaman tentang sistem yang didukung ini, di samping logo RoamKey dengan latar gelap
product: 0.19.2
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

RoamKey berjalan di macOS, Windows, dan Linux. macOS dan Windows memiliki penginstal; Linux dibuild dari kode sumber. Di Linux, komputer dapat menjadi komputer utama di desktop Wayland yang didukung, tetapi di X11 hanya dapat dikendalikan. Menyalin file berfungsi di macOS dan Windows dan belum didukung di Linux. Tidak ada versi untuk ponsel atau tablet.

## Apa yang berfungsi di mana

| Fitur | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Mengendalikan komputer lain | Ya | Ya | Wayland; tidak di X11 |
| Dikendalikan | Ya | Ya | Wayland dan X11 |
| Teks papan klip | Ya | Ya | Ya |
| Menyalin dan menyeret file | Ya | Baru, perlu diuji | Belum |
| Menyusun beberapa komputer | Ya | Ya | Belum diuji |

Sinkronisasi papan klip mencakup teks biasa hingga 100 MiB per salinan, dan file. Gambar dan teks berformat tidak disinkronkan.

![Satu keyboard dan mouse yang terpasang pada komputer Windows di tengah juga mengendalikan laptop Mac dan komputer Linux; susunan beberapa komputer yang menyertakan Linux belum diuji](/media/three-systems.webp)

## Sistem dan desktop yang didukung

- **macOS**: penginstal memerlukan Apple silicon dan macOS 15 atau lebih baru. Di Mac Intel, build RoamKey dari kode sumber.
- **Windows**: penginstal memerlukan Windows 10 64-bit atau lebih baru.
- **Linux**: GNOME 45 atau lebih baru, KDE Plasma 6.1 atau lebih baru, dan sebagian besar compositor berbasis wlroots, termasuk Sway 1.8 atau lebih baru, Hyprland, dan Wayfire. Belum ada paket Linux; lihat [Build RoamKey dari kode sumber](/docs/building-from-source/).

Instalasi dijelaskan di [Instal RoamKey](/docs/installation/).

## Masalah yang diketahui

- **X11** saat ini hanya memiliki emulasi input. Komputer di X11 hanya dapat dipakai di sisi penerima: dapat dikendalikan, tetapi tidak dapat mengendalikan komputer lain.
- **Sway dan compositor berbasis wlroots lainnya.** Compositor tanpa libei di sisi penerima saat ini tidak menangani peristiwa tombol pengubah di sisi klien. Tombol Ctrl, Shift, Alt, dan Super lalu tidak berfungsi jika komputer pengirim tidak memakai backend `layer-shell`.
- **Wayfire.** Gunakan [Wayfire](https://github.com/WayfireWM/wayfire) versi terbaru (harus lebih baru dari 23 Oktober) dan tambahkan `shortcuts-inhibit` ke daftar plugin di konfigurasi Wayfire Anda. Jika tidak, penangkapan input tidak berfungsi.
- **Windows.** Kursor mouse tidak terlihat saat mengirim input ke sistem Windows jika tidak ada mouse sungguhan yang terhubung ke mesin itu.
- **Menyusun komputer.** Kanvas, penyeberangan beberapa komputer, dan ubin wallpaper belum diuji di Linux dan mungkin tidak berfungsi di sana seperti yang dijelaskan. Batasan susunan lainnya ada di [Menyusun komputer Anda](/docs/arranging-computers/#limits).
- **Teks panjang.** Menyalin teks yang lebih panjang dari beberapa kilobyte masih baru. Sejauh ini fitur ini baru diuji di macOS, belum di Windows atau Linux, dan memiliki beberapa batasan sendiri di Linux; lihat [Teks panjang](/docs/clipboard-sync/#long-text).
- **File.** Batasan menyalin dan menyeret file ada di [Menyalin dan menyeret file](/docs/copying-files/).

## Ponsel dan tablet

RoamKey adalah perangkat lunak desktop untuk macOS, Windows, dan Linux. Tidak ada versi untuk ponsel atau tablet.

## Backend penangkapan dan emulasi

Untuk mengirim peristiwa, komputer memerlukan backend penangkapan input. Untuk menerima peristiwa, komputer memerlukan backend emulasi input dan backend penangkapan input. RoamKey memilih backend yang sesuai secara otomatis, berdasarkan lingkungan desktop atau compositor yang aktif.

### Emulasi input

| Desktop | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Ya | | | | | |
| Wayland (KDE) | | Ya | Ya | | | |
| Wayland (GNOME) | | Ya | Ya | | | |
| Windows | | | | Ya | | |
| macOS | | | | | Ya | |
| X11 | | | | | | Ya |

- `wlroots` memakai protokol [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) dan [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1). Sebagian besar compositor berbasis wlroots memilikinya.
- `libei` memakai [libei](https://gitlab.freedesktop.org/libinput/libei). Tersedia di GNOME 45 atau lebih baru dan KDE Plasma 6.1 atau lebih baru.
- `xdp` memakai [portal remote-desktop freedesktop](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop). Tersedia di GNOME dan Plasma.
- `x11`, `windows`, dan `macos` adalah backend untuk sesi X11, Windows, dan macOS.

### Penangkapan input

| Desktop | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Ya | | | | |
| Wayland (KDE) | Ya | Ya | | | |
| Wayland (GNOME) | | Ya | | | |
| Windows | | | Ya | | |
| macOS | | | | Ya | |
| X11 | | | | | Belum |

- `layer-shell` membuat jendela selebar satu piksel di tepi layar untuk menangkap kursor, memakai [protokol layer-shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1).
- `libei` memakai [libei](https://gitlab.freedesktop.org/libinput/libei). Tersedia di GNOME 45 atau lebih baru dan KDE Plasma 6.1 atau lebih baru.
- `windows` dan `macos` adalah backend penangkapan input di Windows dan macOS.
- Penangkapan `x11` belum tersedia; sedang dikerjakan.
- Di Hyprland, RoamKey secara otomatis mengutamakan penangkapan `layer-shell`, karena hotplug monitor di sana dapat mengganggu penangkapan lewat portal. Pemilihan backend secara eksplisit tetap diutamakan.
- Komputer yang menjalankan versi saat ini saling bertukar tata letak monitor lengkapnya. Memasuki layar, kembali dari layar, dan menempatkan kursor lalu mengikuti tepi luar yang sebenarnya, juga saat monitor bertingkat atau berada pada koordinat negatif. Komputer versi lama tetap memakai persegi panjang yang mengelilingi semua layar.
- Pada `layer-shell`, saat RoamKey mengembalikan kursor ke komputer ini sebagai cadangan lokal, RoamKey menempatkan kursor di tepi layar saat ini setelah melepaskan kunci kursor, jika compositor memiliki input virtual-pointer. Compositor lain memakai petunjuk posisi dari kunci kursor.
