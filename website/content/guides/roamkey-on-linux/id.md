---
title: "Memakai RoamKey di Linux: Wayland, X11, dan build dari kode sumber"
description: Apa yang dilakukan RoamKey di Linux dengan Wayland dan X11, apa yang belum berfungsi di sana, dan cara membuild dari kode sumber karena belum ada paket.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Judul panduan ini di samping logo RoamKey
topic: t005
product: 0.19.5
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

RoamKey berjalan di Linux, tetapi belum ada paket, jadi Anda membuildnya dari kode sumber. Di Wayland, komputer Linux dapat mengendalikan komputer lain dan dikendalikan. Di X11 komputer hanya dapat dikendalikan. Teks papan klip berfungsi. Menyalin file belum didukung di Linux, dan penyusunan beberapa komputer belum diuji di sana.

## Yang berfungsi di Linux

| Fitur | Di Linux |
| --- | --- |
| Mengendalikan komputer lain | Di Wayland; tidak di X11 |
| Dikendalikan | Di Wayland dan X11 |
| Teks papan klip | Ya |
| Menyalin dan menyeret file | Belum |
| Menyusun beberapa komputer | Belum diuji |
| Penginstal atau paket | Tidak ada; build dari kode sumber |

Tabel yang sama untuk ketiga sistem ada di [Dukungan sistem operasi](/docs/os-support/).

![Satu keyboard dan mouse yang terpasang pada komputer Windows di tengah juga mengendalikan laptop Mac dan komputer Linux; susunan beberapa komputer yang menyertakan Linux belum diuji](/media/three-systems.webp)

## Di Wayland

Desktop berikut didukung:

- GNOME 45 atau lebih baru
- KDE Plasma 6.1 atau lebih baru
- Sebagian besar compositor berbasis wlroots, termasuk Sway 1.8 atau lebih baru, Hyprland, dan Wayfire

RoamKey memilih sendiri cara membaca dan memutar ulang input, bergantung pada desktop. Di GNOME dan KDE Plasma, RoamKey memakai libei, dan untuk memutar ulang input juga dapat memakai portal `RemoteDesktop` milik desktop. Di compositor wlroots, RoamKey memakai protokol layer-shell untuk membaca input dan protokol penunjuk dan keyboard virtual wlroots untuk memutar ulangnya.

Tiga masalah yang diketahui:

- **Tombol pengubah di compositor wlroots.** Compositor wlroots tanpa dukungan libei, saat menjadi komputer yang dikendalikan, menangani tombol pengubah Ctrl, Shift, Alt, dan Super hanya jika komputer yang mengirim input memakai metode layer-shell. Dengan pengirim lain, tombol-tombol ini tidak berfungsi.
- **Wayfire.** Gunakan versi terbaru, dan tambahkan `shortcuts-inhibit` ke daftar plugin di konfigurasi Wayfire. Tanpa itu, RoamKey tidak dapat membaca input.
- **Menyusun beberapa komputer.** Kanvas, penyeberangan beberapa komputer berturut-turut, dan ubin wallpaper belum diuji di Linux. Fitur-fitur itu mungkin tidak berfungsi di sana seperti yang dijelaskan.

## Di X11

Di X11, RoamKey dapat memutar ulang input tetapi tidak dapat membacanya. Dalam praktiknya, komputer X11 dapat dikendalikan oleh komputer utama yang menjalankan macOS, Windows, atau Linux dengan Wayland, dan keyboard serta mouse miliknya sendiri tidak dapat berpindah ke komputer lain. Pembacaan input di X11 ada di peta jalan dan belum selesai.

## Build dari kode sumber

RoamKey belum ada di repositori paket Arch, Fedora, atau nixpkgs. Anda memerlukan Rust, serta paket pengembangan GTK 4 dan libadwaita. Lalu satu perintah membuild dan menginstalnya:

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Program berakhir di `~/.cargo/bin`. Nama paket untuk Debian dan Ubuntu, Arch, Fedora, dan Nix ada di [Build dari kode sumber](/docs/building-from-source/).

## Setelah build

- **Memulainya.** Jalankan `roamkey`. Jendela terbuka, dan langkahnya sama seperti di sistem lain: lihat [Memulai](/docs/getting-started/).
- **Firewall.** RoamKey memakai port UDP 4252 kecuali Anda memilih port lain, dan nomor port yang sama lewat TCP untuk teks panjang. Jalankan `sudo roamkey firewall`. Dengan ufw atau firewalld, perintah itu menambahkan aturannya sendiri; dengan nftables atau iptables, perintah itu hanya mencetak perintahnya, dan Anda menjalankannya sendiri. Perintah itu hanya membuka UDP. Untuk teks panjang, izinkan juga nomor port yang sama lewat TCP secara manual.
- **Mulai saat login.** RoamKey mendaftarkan dirinya untuk dimulai saat Anda login, dengan sebuah file di `~/.config/autostart/`. Salinan yang berjalan dari direktori `target` pada checkout kode sumber tidak pernah didaftarkan.
- **Tanpa jendela.** `roamkey daemon` menjalankan RoamKey di latar belakang, misalnya sebagai layanan pengguna systemd. Lihat [Command line](/docs/command-line/).
- **Pengaturan dan log.** File konfigurasi adalah `~/.config/roamkey/config.toml`, dan log ada di `~/.local/state/roamkey/`. Lihat [Konfigurasi](/docs/configuration/).

## Yang belum berfungsi

- **File.** Komputer Linux tidak ikut dalam penyalinan atau penyeretan file. Keyboard, mouse, dan teks papan klip berfungsi seperti biasa. Di pengaturan komputer lain, **Kirim file** dan **Terima file** tidak dapat dipakai untuk komputer Linux: keduanya tampak abu-abu.
- **Teks panjang, belum diuji.** Menyalin teks yang lebih panjang dari beberapa kilobyte masih baru dan belum diuji di Linux. Ada juga beberapa batasan yang hanya berlaku di Linux. Batasan itu tercantum di [Sinkronisasi papan klip](/docs/clipboard-sync/#long-text).
- **Menjadi komputer utama di X11.** Lihat di atas.
- **Paket.** Belum ada paket Linux, dan RoamKey tidak memperbarui dirinya sendiri. Untuk memperbarui, tutup RoamKey, build versi baru, dan instal di atas versi lama. Gunakan versi yang sama di semua komputer.
- **Sebagian teks dalam bahasa Anda.** Entri desktop hanya tersedia dalam bahasa Inggris, Jerman, dan Tionghoa Sederhana.

Beberapa bagian RoamKey belum diuji di Linux. Jika ada yang tidak berfungsi di desktop Anda, [buka issue di GitHub](https://github.com/xanto-ai/roamkey/issues) dan sebutkan distribusi, desktop, serta apakah sesinya Wayland atau X11. Laporan dari desktop Linux paling membantu saat ini.
