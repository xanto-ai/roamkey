---
title: "RoamKey dalam 18 bahasa: antarmuka dan situs web"
description: Ke-18 bahasa yang digunakan RoamKey dan situs webnya, cara bahasa dipilih, cara terjemahan dibuat, dan cara melaporkan kesalahan di salah satunya.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul tulisan ini di samping logo RoamKey
topic: t009
related: [docs/settings-and-language, blog/introducing-roamkey, docs/getting-started]
---

Antarmuka RoamKey tersedia dalam 18 bahasa, begitu pula situs web ini. Tulisan ini mencantumkannya, menjelaskan cara bahasa dipilih di aplikasi dan di situs, dan menyatakan dengan jelas bagaimana terjemahan dibuat: oleh AI, tanpa tinjauan penutur asli. Jika Anda menemukan kesalahan, beri tahu kami; bagian terakhir menjelaskan caranya.

## Bahasa-bahasanya

English, 简体中文 (Tionghoa Sederhana), 繁體中文 (Tionghoa Tradisional), Español (Spanyol), العربية (Arab), Bahasa Indonesia (Indonesia), Português (Brasil) (Portugis Brasil), Français (Prancis), 日本語 (Jepang), Русский (Rusia), Deutsch (Jerman), Italiano (Italia), Nederlands (Belanda), Polski (Polandia), Türkçe (Turki), Tiếng Việt (Vietnam), 한국어 (Korea), dan हिन्दी (Hindi).

![Jendela komputer utama berganti antarbahasa, lalu ke mode gelap](/media/languages.webp)

## Cara aplikasi memilih

Secara default aplikasi mengikuti sistem. Pengaturannya bernama **Sama dengan sistem**. RoamKey menelusuri daftar bahasa pilihan sistem dan memakai yang pertama yang didukungnya. Jika tidak mendukung satu pun, RoamKey memakai bahasa Inggris.

Setiap bahasa memiliki satu terjemahan, jadi varian regional memakai terjemahan yang sama:

- Bahasa Portugis dari Portugal menampilkan bahasa Portugis Brasil. Bahasa Spanyol dari wilayah mana pun menampilkan satu terjemahan bahasa Spanyol.
- Bahasa Tionghoa dengan aksara Tradisional, atau dari Taiwan, Hong Kong, atau Makau, menampilkan bahasa Tionghoa Tradisional. Bahasa Tionghoa lainnya menampilkan bahasa Tionghoa Sederhana.
- Jika sistem mencantumkan bahasa Swedia lebih dulu dan Jerman kedua, antarmuka berbahasa Jerman.

Untuk memilih sendiri, buka **Pengaturan**, masuk ke Umum, lalu ubah **Bahasa**. Antarmuka langsung berganti tanpa dimulai ulang, dan pilihan Anda diingat. Notifikasi dari RoamKey memakai bahasa yang sama. Keluaran command line dan log tetap dalam bahasa Inggris.

![Grup “Umum” di jendela Pengaturan: bahasa, nama host dan port, sidik jari sertifikat, serta “Buka saat login”](/media/window-general.en.webp)

Bahasa Arab ditampilkan dari kanan ke kiri. Kanvas susunan tidak dicerminkan: komputer di sebelah kanan meja Anda tetap digambar di kanan.

## Cara situs web memilih

Halaman situs ini tersedia dalam ke-18 bahasa, masing-masing di alamatnya sendiri. Situs tidak mengarahkan Anda ke bahasa lain secara otomatis. Jika Anda membuka halaman berbahasa Inggris dan browser Anda lebih memilih salah satu bahasa lain, sebuah pemberitahuan kecil menyatakan bahwa halaman tersedia dalam bahasa Anda dan menautkannya. Anda dapat menutup pemberitahuan itu, dan browser Anda mengingatnya. Menu bahasa di bagian atas setiap halaman berganti kapan saja.

Artikel terjemahan dimaksudkan memakai kata yang sama dengan antarmuka. Tombol yang bernama **Discover** di aplikasi berbahasa Inggris seharusnya, di artikel bahasa Jerman, memakai nama yang dimilikinya di aplikasi bahasa Jerman.

## Cara terjemahan dibuat

Terjemahan antarmuka dan situs web dibuat oleh AI. Terjemahan itu belum ditinjau oleh penutur asli. Untuk aplikasi, pemeriksaan otomatis memastikan tidak ada teks yang hilang, istilah dipakai secara konsisten, dan tidak ada teks yang terpotong. Pemeriksaan itu tidak dapat menilai apakah sebuah kalimat terbaca wajar.

Jadi sebuah kalimat mungkin terdengar kaku, atau memakai kata yang tidak akan dipilih penutur asli. Jika halaman terjemahan di situs ini berbeda dari halaman bahasa Inggris, yang berlaku adalah halaman bahasa Inggris.

## Yang tetap tidak diterjemahkan

- Beberapa teks di aplikasi berasal dari toolkit antarmuka, bukan dari RoamKey, dan tidak mengikuti bahasa yang dipilih di RoamKey: misalnya menu kolom teks dengan Cut, Copy, dan Paste, serta nama tombol yang dibacakan pembaca layar.
- Permintaan izin macOS mengikuti bahasa sistem.
- Sebuah bahasa hanya ditawarkan jika komputer memiliki font yang dapat menampilkannya. Ini diperiksa untuk bahasa Tionghoa, Jepang, Korea, Rusia, Arab, dan Hindi.
- Di Linux, entri desktop hanya tersedia dalam bahasa Inggris, Jerman, dan Tionghoa Sederhana.

## Melaporkan kesalahan

Koreksi sangat kami harapkan.

- Di situs web ini, setiap halaman terjemahan memiliki tautan di bagian bawah: "Menemukan kesalahan terjemahan? Beri tahu kami". Artikel memiliki tautan serupa di bawah teks.
- Untuk aplikasi, [buka issue di GitHub](https://github.com/xanto-ai/roamkey/issues).

Keduanya mengarah ke issue tracker di GitHub. Mohon sebutkan bahasa yang Anda maksud, di mana teks itu muncul, dan seharusnya berbunyi apa.

Pengaturan bahasa dan bagian lain jendela Pengaturan dijelaskan di [Pengaturan dan bahasa](/docs/settings-and-language/).
