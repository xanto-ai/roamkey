---
title: Pengaturan RoamKey dan cara mengubah bahasa
description: Letak setiap pengaturan di jendela Pengaturan, cara mengganti bahasa antarmuka di antara 18 bahasanya, dan hal yang tidak dicakup terjemahan.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul halaman tentang pengaturan dan bahasa ini, di samping logo RoamKey dengan latar gelap
product: 0.19.2
order: 8
guide: [settings, language]
related: [docs/configuration, docs/clipboard-sync, docs/installation]
---

Buka **Pengaturan** dengan tombol Pengaturan di bilah header jendela RoamKey. Pengaturan dibagi menjadi sembilan grup, dari status dan Umum sampai Mengenai. Untuk mengubah bahasa, pilih satu di **Pengaturan › Umum › Bahasa**: antarmuka langsung berganti tanpa dimulai ulang, dan pilihan Anda diingat.

## Grup di Pengaturan

![Grup “Umum” di jendela Pengaturan: bahasa, nama host dan port, sidik jari sertifikat, serta “Buka saat login”](/media/window-general.en.webp)

Halaman pengaturan yang panjang di versi sebelumnya kini menjadi jendela **Pengaturan**. Semuanya masih ada, dalam grup berikut:

| Grup | Isi |
| --- | --- |
| Status pembacaan dan pelaksanaan input | Apakah penangkapan dan emulasi input aktif, dengan **Aktifkan lagi** |
| Umum | **Bahasa**, nama host dan port, sidik jari sertifikat, **Buka saat login** |
| Lepas otomatis saat mengendalikan | Ambang pelepasan |
| Koneksi keluar | **Tambah** (lewat alamat IP), dan satu baris untuk setiap koneksi dengan opsinya sendiri: berbagi papan klip dan file, Command sebagai Control, tombol pengubah penyeberangan yang diwajibkan, alamat koneksi |
| Koneksi masuk | **Otorisasi**, daftar komputer yang diotorisasi, **Tanya sebelum bergabung dengan komputer utama** |
| Penemuan jaringan | Penemuan mDNS |
| Privasi papan klip | Aplikasi yang dikecualikan |
| Pintasan pelepasan | Kombinasi tombol yang melepaskan mouse |
| Mengenai | Versi, build, kode sumber |

Memilih **Detail…** pada ubin di kanvas membuka **Pengaturan** dengan baris komputer itu terbuka.

Halaman-halaman ini menjelaskan opsinya: [Menambahkan komputer](/docs/adding-a-computer/) untuk **Tambah** dan **Otorisasi**, [Siapa yang boleh mengendalikan komputer](/docs/who-may-control/) untuk **Tanya sebelum bergabung dengan komputer utama**, [Cara kerja sinkronisasi papan klip](/docs/clipboard-sync/) untuk berbagi dan aplikasi yang dikecualikan, dan [File konfigurasi](/docs/configuration/) untuk opsi sebuah koneksi.

## Mengubah bahasa

![Jendela komputer utama berganti antarbahasa, lalu ke mode gelap](/media/languages.webp)

Antarmuka tersedia dalam 18 bahasa. Masing-masing dicantumkan di pemilih bahasa dengan namanya sendiri:

English, 简体中文 (Tionghoa, Sederhana), 繁體中文 (Tionghoa, Tradisional), Español (Spanyol), العربية (Arab), Bahasa Indonesia (Indonesia), Português (Brasil) (Portugis, Brasil), Français (Prancis), 日本語 (Jepang), Русский (Rusia), Deutsch (Jerman), Italiano (Italia), Nederlands (Belanda), Polski (Polandia), Türkçe (Turki), Tiếng Việt (Vietnam), 한국어 (Korea), dan हिन्दी (Hindi).

Entri pertama pemilih, **Sama dengan sistem**, adalah default.

Pilihan disimpan sebagai `ui_language` di `config.toml`, dan notifikasi yang dikirim RoamKey memakai bahasa yang sama. Keluaran command line dan log tetap dalam bahasa Inggris.

Bahasa Arab ditampilkan dari kanan ke kiri. Kanvas susunan tidak dicerminkan: komputer di sebelah kanan tetap digambar di kanan, sehingga arah sebenarnya tetap benar.

## Cara Sama dengan sistem memilih

RoamKey menelusuri daftar bahasa pilihan sistem dan memakai yang pertama yang dimilikinya. Jika tidak ada satu pun, RoamKey memakai bahasa Inggris. Varian regional dipetakan ke bahasa induknya, dan setiap bahasa memiliki satu terjemahan:

- Bahasa Portugis dari Portugal menampilkan bahasa Portugis Brasil. Bahasa Spanyol dari wilayah mana pun menampilkan satu terjemahan bahasa Spanyol.
- Bahasa Tionghoa dengan aksara Tradisional, atau dari Taiwan, Hong Kong, atau Makau, menampilkan bahasa Tionghoa Tradisional. Bahasa Tionghoa lainnya menampilkan bahasa Tionghoa Sederhana.
- Dengan bahasa sistem Swedia, lalu Jerman, antarmuka berbahasa Jerman.

## Batasan yang diketahui

- Beberapa teks berasal dari GTK dan libadwaita dan tidak mengikuti bahasa yang dipilih di RoamKey: menu konteks kolom teks (Cut, Copy, Paste, Select All, Insert Emoji), petunjuk "Search" di daftar aplikasi, tooltip tombol tutup pada pemberitahuan, dan nama tombol yang dibacakan pembaca layar.
- Sebuah bahasa hanya ditawarkan jika komputer memiliki font yang dapat menampilkannya. Ini diperiksa untuk bahasa Tionghoa, Jepang, Korea, Rusia, Arab, dan Hindi. Jika bahasa sistem tidak memilikinya, RoamKey memakai bahasa Inggris.
- Teks permintaan izin macOS mengikuti bahasa sistem, bukan bahasa yang dipilih di RoamKey.
- Entri desktop Linux dan informasi pusat perangkat lunak tetap dalam bahasa yang sudah ada (Inggris, Jerman, dan Tionghoa Sederhana).
- Terjemahan dibuat oleh AI dan belum ditinjau oleh penutur asli. Pemeriksaan otomatis mencakup terjemahan yang hilang, konsistensi istilah, dan teks yang terpotong, bukan apakah sebuah kalimat terbaca wajar. Koreksi sangat kami harapkan.
