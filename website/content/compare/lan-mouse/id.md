---
title: Perbandingan RoamKey dan Lan Mouse
description: RoamKey adalah versi modifikasi Mousehop, fork dari Lan Mouse. Apa yang sama pada kedua program, di mana bedanya, dan mana yang cocok untuk meja seperti apa.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul perbandingan ini di samping logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

RoamKey dan Lan Mouse memiliki akar yang sama: RoamKey adalah versi modifikasi dari Mousehop, yang sendiri adalah fork dari lan-mouse[^roamkey]. RoamKey tidak berafiliasi atau didukung oleh kedua proyek itu dan tidak dapat terhubung dengan keduanya. Perbedaan utamanya adalah apa yang ditambahkan di atasnya. RoamKey menemukan komputer sendiri, menyusun komputer dalam jumlah berapa pun di kanvas, dan menyinkronkan teks papan klip dan file; Lan Mouse memiliki paket di beberapa distribusi Linux dan belum mendukung papan klip[^lmreadme]. Lan Mouse cocok bagi orang yang menginginkan proyek aslinya, terutama di Linux. RoamKey cocok untuk meja campuran Mac dan PC Windows yang juga memerlukan salin dan tempel.

## Yang sama pada keduanya

Keduanya adalah perangkat lunak bebas di bawah GPL, versi 3[^lmlicense]. Keduanya mengenkripsi input keyboard dan mouse dengan DTLS, dan README Lan Mouse memuat catatan yang sama seperti panduan RoamKey: saat ini belum ada mitigasi terhadap serangan side-channel berbasis waktu[^lmreadme]. Keduanya mencantumkan desktop Linux yang sama, dan di keduanya komputer Linux di X11 hanya dapat berada di sisi penerima[^lmreadme]. Keduanya memiliki antarmuka command line dan mode latar belakang[^lmreadme].

## Berdampingan

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| Harga dan lisensi | Gratis. GPL-3.0-or-later. | Gratis dan open source. File lisensinya adalah GNU GPL versi 3[^lmlicense], dan `Cargo.toml` menyatakan `GPL-3.0-or-later`[^lmcargo]. |
| Sistem operasi | Penginstal untuk macOS 15 atau lebih baru di Apple silicon dan untuk Windows 10 64-bit atau lebih baru. Linux dibuild dari kode sumber: GNOME 45 atau lebih baru, KDE Plasma 6.1 atau lebih baru, dan sebagian besar compositor berbasis wlroots. Di X11 komputer Linux dapat dikendalikan tetapi tidak dapat mengendalikan komputer lain. | GNOME >= 45; KDE Plasma >= 6.1; sebagian besar compositor berbasis wlroots, termasuk Sway (>= 1.8), Hyprland, dan Wayfire; Windows; macOS. X11 hanya memiliki emulasi input, jadi hanya dapat berada di sisi penerima. README menyatakan aplikasi macOS tidak dinotarisasi oleh Apple. README juga menyebut aplikasi proof-of-concept untuk Android dan iOS oleh penulis lain, yang dapat dipakai sebagai remote control[^lmreadme]. Versi terendah Windows dan macOS: Belum diverifikasi. |
| Akun atau perangkat keras khusus | Tanpa akun. Komputer utama adalah komputer yang terpasang keyboard dan mouse. | Apakah akun diperlukan: Belum diverifikasi. Koneksi disiapkan dengan mengotorisasi sidik jari sertifikat komputer lain, dengan **Authorize** di antarmuka[^lmreadme]. |
| Papan klip dan file | Teks biasa, hingga 4 KiB per salinan. File dan folder di macOS dan Windows (baru di Windows, perlu diuji lebih lanjut; belum di Linux). Gambar dan teks berformat tidak disinkronkan. | Papan klip belum didukung: "Clipboard support" adalah butir terbuka di peta jalan pada README[^lmreadme]. Transfer file: Belum diverifikasi; README tidak menyebutnya. |
| Enkripsi | Selalu aktif: DTLS untuk input keyboard dan mouse, TLS untuk file. | Semua lalu lintas jaringan dienkripsi, dengan implementasi DTLS dari WebRTC.rs[^lmreadme]. |
| Penyiapan | Klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse. Yang lain ditemukan sendiri; klik **Izinkan** pada masing-masing. Seret ubin ke sisi mana pun, berapa pun jumlahnya. Menambahkan komputer lewat alamat IP adalah cadangan. | Di antarmuka, klik **Add** dan masukkan nama host komputer lain; komputer penerima mengotorisasi sidik jarinya. File konfigurasi, `$XDG_CONFIG_HOME/lan-mouse/config.toml`, memiliki posisi left, right, top, dan bottom. Ada antarmuka command line dan mode latar belakang, `lan-mouse daemon`. Port UDP 4242, atau port yang Anda pilih, harus terbuka di firewall[^lmreadme]. Penemuan otomatis: Belum diverifikasi. |
| Pemeliharaan | Versi 0.19.0, dirilis pada 2026-12-22, adalah rilis publik pertama. | Pada 2026-12-24 pukul 15:23 UTC, rilis terbaru di GitHub adalah v0.11.0, dipublikasikan pada 2026-06-12[^lmlatest]; yang sebelumnya, v0.10.0, berasal dari 2024-11-07[^lmreleases]. Repositori juga memiliki tag v0.12.0[^lmtags], pada commit dari 2026-12-24, 12:48 UTC, dengan pesan "chore: Release"[^lmcommits], dan crates.io menampilkan 0.12.0 sebagai versi stabil terbaru[^lmcrates]. Pada saat itu daftar rilis di GitHub tidak memuat v0.12.0[^lmreleases]. Repositori tidak diarsipkan, dan push terakhirnya berasal dari 2026-12-24[^lmrepo]. |

## Kapan Lan Mouse adalah pilihan yang lebih baik

- **Anda menginginkan paket untuk Linux.** Lan Mouse ada di repositori resmi Arch, di nixpkgs, dan di repositori Terra untuk Fedora, dan di Windows dapat diinstal dengan winget[^lmreadme]. RoamKey belum memiliki paket Linux dan dibuild dari kode sumber.
- **Linux adalah sistem utama Anda.** Lan Mouse mencakup banyak desktop Linux, khususnya compositor berbasis wlroots seperti Sway dan Hyprland, dan README-nya menjelaskan layanan systemd[^lmreadme]. RoamKey mencantumkan desktop yang sama, tetapi bagian-bagiannya yang lebih baru memiliki batasan di sana: menyalin file belum didukung di Linux, dan penyusunan beberapa komputer belum diuji di Linux.
- **Anda menginginkan proyek aslinya.** Lan Mouse adalah tempat kode ini bermula, dan repositorinya memiliki tag baru, v0.12.0, pada commit dari hari kami memeriksa[^lmtags][^lmcommits]. RoamKey ada berkat karya itu.
- **Anda tidak memerlukan papan klip bersama.** Jika menggerakkan kursor dan mengetik adalah semua yang Anda inginkan, Lan Mouse melakukannya dengan enkripsi untuk semua lalu lintas[^lmreadme].

## Kapan RoamKey adalah pilihan yang lebih baik

- **Anda menginginkan salin dan tempel antarkomputer.** RoamKey menyinkronkan teks papan klip, hingga 4 KiB per salinan, dan menyalin file dan folder antara macOS dan Windows. Di Lan Mouse, dukungan papan klip masih butir terbuka di peta jalan[^lmreadme].
- **Anda tidak ingin mengetik nama host.** Di RoamKey, komputer utama menemukan komputer lain di jaringan lokal sendiri, dan komputer baru tidak mendapat apa pun sampai Anda mengklik **Izinkan**.
- **Anda ingin menempatkan komputer dengan bebas.** RoamKey memiliki kanvas tempat Anda menyeret ubin ke sisi mana pun, dan kursor dapat melintasi beberapa komputer berturut-turut. File konfigurasi Lan Mouse memiliki empat posisi: left, right, top, dan bottom[^lmreadme].
- **Anda memakai Mac.** Aplikasi RoamKey untuk macOS ditandatangani dengan Developer ID dan dinotarisasi oleh Apple. README Lan Mouse menyatakan aplikasi macOS-nya tidak dinotarisasi[^lmreadme].
- **Anda menginginkan antarmuka dalam bahasa Anda.** RoamKey tersedia dalam 18 bahasa dan berganti di antaranya tanpa dimulai ulang.

## Cara beralih

RoamKey tidak dapat terhubung ke lan-mouse, jadi semua komputer berganti pada saat yang sama[^roamkey].

1. Instal RoamKey di semua komputer: [halaman unduhan](/download/) memiliki penginstal, dan [Build dari kode sumber](/docs/building-from-source/) mencakup Linux.
2. Klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse, lalu **Izinkan** pada setiap komputer lainnya; lihat [Memulai](/docs/getting-started/).

RoamKey memakai port sendiri, 4252 secara default: UDP untuk input, dan nomor yang sama lewat TCP untuk file. Periksa aturan firewall jika Anda membuatnya secara manual. [RoamKey di Linux](/guides/roamkey-on-linux/) membahas Linux lebih rinci, dan [ringkasan](/compare/software-kvm-overview/) memuat program lain.

[^roamkey]: README RoamKey untuk versi 0.19.0, bagian "Credits and license", <https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>.
[^lmreadme]: Repositori Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repositori Lan Mouse, file lisensi, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmcargo]: Repositori Lan Mouse, `Cargo.toml`, <https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>.
[^lmlatest]: Antarmuka GitHub, rilis terbaru Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^lmreleases]: Antarmuka GitHub, rilis Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases>.
[^lmtags]: Antarmuka GitHub, tag Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/tags>.
[^lmcommits]: Antarmuka GitHub, commit Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/commits>.
[^lmcrates]: Antarmuka crates.io, crate lan-mouse, <https://crates.io/api/v1/crates/lan-mouse>.
[^lmrepo]: Antarmuka GitHub, repositori Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse>.
