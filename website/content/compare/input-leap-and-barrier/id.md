---
title: Perbandingan RoamKey dengan Input Leap dan Barrier
description: Input Leap sudah diarsipkan dan Barrier tidak lagi dipelihara. Apa yang dicakup kedua program, dengan sumber untuk setiap pernyataan, dan apa yang dilakukan RoamKey secara berbeda.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul perbandingan ini di samping logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier dan Input Leap adalah program gratis dan open source dari keluarga yang sama: Barrier di-fork dari basis kode Synergy 1.9[^breadme], dan Input Leap adalah fork Barrier oleh orang-orang yang memelihara Barrier[^ilreadme]. Perbedaan utama dengan RoamKey saat ini adalah pemeliharaan. Repositori Input Leap diarsipkan pada 26 Jul 2026 dan bersifat hanya-baca[^ilreadme], dan catatan Barrier v2.4.0 menyatakan bahwa Barrier tidak lagi dipelihara[^b240]. Keduanya tetap menjadi pilihan bagi orang yang sudah menjalankannya atau yang memiliki sistem yang tidak dicakup program yang lebih baru. RoamKey cocok bagi orang yang menyiapkan sesuatu yang baru di Mac, PC Windows, dan desktop Linux Wayland masa kini.

![RoamKey: Tiga komputer dengan tiga keyboard dan tiga mouse; dua set meninggalkan meja, dan satu set sudah cukup untuk ketiga komputer](/media/one-desk.webp)

## Berdampingan

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| Harga dan lisensi | Gratis. GPL-3.0-or-later. | Gratis dan open source. File lisensinya adalah GNU GPL versi 2 dengan pengecualian yang mengizinkan OpenSSL[^illicense]. | Gratis dan open source. File lisensinya adalah GNU GPL versi 2 dengan pengecualian OpenSSL[^blicense]. |
| Sistem operasi | Penginstal untuk macOS 15 atau lebih baru di Apple silicon dan untuk Windows 10 64-bit atau lebih baru. Linux dibuild dari kode sumber, untuk desktop Wayland; di X11 komputer Linux dapat dikendalikan tetapi tidak dapat mengendalikan komputer lain. | Windows 10 dan 11; macOS 10.12 ke atas; Linux; FreeBSD; OpenBSD. Tanpa Windows 32-bit[^ilreadme]. Dukungan Wayland hadir bersama v3.0.0, dengan catatan bahwa XWayland tidak akan berfungsi dengan baik[^il300]. | Windows 7, 8, 8.1, 10 dan 11; macOS, yang antarmukanya memerlukan 10.12 Sierra atau lebih baru; Linux; FreeBSD; OpenBSD. Tanpa Windows 32-bit. Wayland tidak didukung: "As of late 2021, there is no expected completion date for Wayland support"[^breadme]. |
| Akun atau perangkat keras khusus | Tanpa akun. Komputer utama adalah komputer yang terpasang keyboard dan mouse. | Belum diverifikasi. Halaman yang kami baca tidak menyebut keduanya. | Belum diverifikasi. Halaman yang kami baca tidak menyebut keduanya. |
| Papan klip dan file | Teks biasa, hingga 100 MiB per salinan. File dan folder di macOS dan Windows (baru di Windows, perlu diuji lebih lanjut; belum di Linux). Gambar dan teks berformat tidak disinkronkan. | Berbagi papan klip didukung, tetapi saat ini tidak di Linux dengan Wayland. Seret dan lepas tidak berfungsi di Linux[^ilreadme]. v3.0.0 menambahkan batas ukuran papan klip dan, di X11, konversi saat gambar png, tiff, jpg, dan webp disalin dan ditempel[^il300]. | Berbagi papan klip didukung. Seret dan lepas tidak berfungsi di Linux[^breadme]. v2.4.0 menambahkan `--drop-target`, yang "improves drag and drop support on Windows when Barrier is being run as a portable app"[^b240]. |
| Enkripsi | Selalu aktif: DTLS untuk input keyboard dan mouse, TLS untuk file. | Belum diverifikasi. README dan catatan rilis yang kami baca tidak menyatakan apakah enkripsi aktif secara default. | Sejak v2.4.0 enkripsi menjadi default di command line: `--enable-crypto` menjadi default dan `--disable-crypto` mematikannya. Koneksi SSL dikonfirmasi dengan sidik jari SHA256. Verifikasi identitas klien mati secara default[^b240]. |
| Penyiapan | Buka RoamKey di setiap komputer dan klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse. Yang lain ditemukan sendiri; seret masing-masing ke susunan, ke posisi yang sesuai dengan letaknya di meja Anda. | Di server, seret layar baru ke kisi; nama layar harus cocok persis, termasuk huruf besar dan kecil. Di klien, masukkan alamat IP server, atau gunakan Bonjour atau konfigurasi otomatis saat diminta. `--config` memuat file konfigurasi[^ilreadme]. | Langkah yang sama: layar diseret ke kisi di server, alamat IP server atau konfigurasi otomatis Bonjour di klien, dan `--config` untuk file konfigurasi[^breadme]. |
| Pemeliharaan | Versi 0.19.2, dirilis pada 2026-12-25. Rilis publik pertama adalah 0.19.0, pada 2026-12-22. | Halaman repositori menyatakan: "This repository was archived by the owner on Jul 26, 2026. It is now read-only."[^ilreadme] Rilis terbaru v3.0.3, dipublikasikan pada 2025-06-13[^illatest]. Commit terakhir di branch default: 2025-11-27[^ilcommits]. | Catatan v2.4.0 menyatakan: "Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project."[^b240] Rilis terbaru v2.4.0, dipublikasikan pada 2021-11-01[^blatest]. Commit terakhir di branch default: 2022-02-04[^bcommits]. Repositorinya sendiri tidak diarsipkan[^brepo]. |

## Kapan Input Leap atau Barrier adalah pilihan yang lebih baik

- **Keduanya sudah berfungsi bagi Anda.** Jika penyiapan Anda berjalan hari ini, tidak ada yang memaksa Anda berganti. Sebelum mengandalkan salah satunya selama bertahun-tahun ke depan, baca pemberitahuan pengarsipan Input Leap[^ilreadme] dan catatan pemeliharaan Barrier[^b240] yang dikutip di tabel.
- **Anda memiliki sistem yang lebih lama.** Barrier mencantumkan Windows 7, 8, dan 8.1[^breadme], dan Input Leap mencantumkan macOS 10.12 ke atas[^ilreadme]. Penginstal RoamKey memerlukan Windows 10 64-bit atau lebih baru, atau macOS 15 atau lebih baru di Apple silicon.
- **Anda memakai FreeBSD atau OpenBSD.** Kedua program mencantumkannya[^ilreadme][^breadme]. RoamKey mencakup macOS, Windows, dan Linux.
- **Anda menginginkan paket dari distribusi Anda.** README Barrier menunjuk ke daftar paket di banyak distribusi[^breadme]. RoamKey belum memiliki paket Linux dan dibuild dari kode sumber.
- **Anda menyalin gambar di X11.** Input Leap v3.0.0 menambahkan konversi untuk gambar png, tiff, jpg, dan webp di papan klip di X11[^il300]. RoamKey menyinkronkan teks biasa dan file, bukan gambar.

## Kapan RoamKey adalah pilihan yang lebih baik

- **Anda menginginkan program dengan rilis terkini.** RoamKey 0.19.2 dirilis pada 2026-12-25. Untuk keadaan Input Leap dan Barrier, lihat baris pemeliharaan di atas[^ilreadme][^b240].
- **Desktop Linux Anda menjalankan Wayland.** RoamKey dapat mengendalikan dan dikendalikan di Wayland pada GNOME 45 atau lebih baru, KDE Plasma 6.1 atau lebih baru, dan sebagian besar compositor berbasis wlroots, dan teks papan klip berfungsi di Linux. Barrier tidak mendukung Wayland[^breadme], dan Input Leap saat ini tidak membagikan papan klip di Linux dengan Wayland[^ilreadme].
- **Anda tidak ingin mengetik nama layar dan alamat.** Di RoamKey, komputer utama menemukan komputer lain di jaringan lokal sendiri. Komputer baru tidak mendapat apa pun sampai Anda menyeretnya ke susunan.
- **Anda menyalin file antara Mac dan PC Windows.** RoamKey menyalin file dan folder antara macOS dan Windows; di Windows ini baru dan perlu diuji lebih lanjut. Lihat [Menyalin file](/docs/copying-files/).
- **Anda menginginkan enkripsi tanpa sakelar.** RoamKey selalu mengenkripsi input keyboard dan mouse dengan DTLS dan file dengan TLS. [Enkripsi](/docs/encryption/) menjelaskan dari apa hal ini melindungi.

## Cara beralih

Jika Anda ingin tetap dekat dengan yang sudah ada, lihat Deskflow lebih dulu: README-nya menyatakan bahwa Deskflow sejak v1.17.0.96 kompatibel jaringan dengan Input Leap dan Barrier[^dreadme]. Lihat [Perbandingan RoamKey dan Deskflow](/compare/deskflow/).

Dengan RoamKey, setiap komputer harus menjalankan RoamKey, jadi semua komputer berganti bersamaan:

1. Instal RoamKey di setiap komputer dari [halaman unduhan](/download/).
2. Klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse, lalu seret setiap komputer lainnya ke susunan. [Memulai](/docs/getting-started/) memiliki detailnya.

Nama layar tidak diperlukan: setiap komputer muncul dengan namanya sendiri. Semua program ada di [ringkasan](/compare/software-kvm-overview/).

![RoamKey: Tiga komputer berdampingan di kanvas, masing-masing dengan namanya sendiri, dan komputer utama di tengah](/media/window-three.en.webp)

[^ilreadme]: Repositori Input Leap, README dan pemberitahuan pengarsipan, <https://github.com/input-leap/input-leap>.
[^illicense]: Repositori Input Leap, file lisensi, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^il300]: Input Leap, catatan rilis v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^illatest]: Antarmuka GitHub, rilis terbaru Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^ilcommits]: Antarmuka GitHub, commit Input Leap, <https://api.github.com/repos/input-leap/input-leap/commits>.
[^breadme]: Repositori Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repositori Barrier, file lisensi, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, catatan rilis v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: Antarmuka GitHub, rilis terbaru Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^bcommits]: Antarmuka GitHub, commit Barrier, <https://api.github.com/repos/debauchee/barrier/commits>.
[^brepo]: Antarmuka GitHub, repositori Barrier, <https://api.github.com/repos/debauchee/barrier>.
[^dreadme]: Repositori Deskflow, README, <https://github.com/deskflow/deskflow>.
