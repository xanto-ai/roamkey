---
title: "Enkripsi secara default: apa yang dilindungi RoamKey dan apa yang tidak"
description: RoamKey mengenkripsi setiap koneksi antarkomputer Anda. Apa yang dicakupnya, apa yang diizinkan dan tidak diizinkan oleh penggabungan otomatis, dan risiko apa yang tersisa.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul tulisan ini di samping logo RoamKey
topic: t008
related: [docs/encryption, docs/who-may-control, guides/computers-cannot-connect]
---

Program yang membagikan keyboard membawa semua yang Anda ketik dari satu komputer ke komputer lain, termasuk kata sandi. RoamKey mengenkripsi seluruh lalu lintas ini. Enkripsi adalah bagian dari satu edisi gratis; bukan tambahan dan tidak dipungut biaya. Tulisan ini menjelaskan apa yang dilindungi, cara komputer saling bergabung, dan risiko apa yang tersisa.

## Yang dienkripsi

- **Input keyboard dan mouse** dikirim lewat DTLS. RoamKey memakai implementasi DTLS dari [WebRTC.rs](https://github.com/webrtc-rs/webrtc).
- **File** dikirim lewat TLS. Teks papan klip memakai koneksi yang sama dengan keyboard dan mouse, atau, jika panjang, koneksi yang sama dengan file.
- **Wallpaper pada ubin.** Komputer utama mengambil salinan wallpaper yang diperkecil dari setiap komputer lewat koneksi terenkripsi, dan hanya dari komputer yang terhubung dengannya.

Setiap komputer memiliki sertifikatnya sendiri, dan sidik jari sertifikat adalah cara komputer saling mengenali.

Komputer yang bergabung dengan komputer utama secara otomatis dilindungi persis seperti komputer yang Anda siapkan secara manual. Bergabung hanya menentukan sidik jari mana yang ditulis ke daftar komputer yang diotorisasi. Enkripsinya sama.

![Ketikan dan isi papan klip berpindah antara komputer utama dan komputer lain lewat koneksi terenkripsi di dalam jaringan lokal; tidak ada jalur yang menuju cloud di luar](/media/local-only.webp)

## Yang bersifat publik di jaringan Anda

Sebelum dua komputer terhubung, keduanya harus saling menemukan. Setiap komputer mengumumkan dirinya di jaringan lokal, dan pengumuman ini bersifat publik dan tidak diautentikasi. Perangkat mana pun di jaringan yang sama dapat melihatnya, dan perangkat mana pun dapat mengirimnya.

Pengumuman berisi nama dan alamat komputer, sistem dan perannya, sidik jari sertifikatnya, serta 40 warna rata-rata dari wallpapernya, yang dipakai komputer utama untuk ubin buram. Tidak ada yang dapat dibaca sebagai teks atau wajah dari 40 blok warna, tetapi perangkat lain di jaringan dapat melihatnya.

## Yang diizinkan penggabungan otomatis

RoamKey menyiapkan dirinya tanpa alamat yang diketik. Dua aturan membatasi apa yang diizinkan ini.

**Komputer utama tidak terhubung ke komputer baru dengan sendirinya.** Komputer yang mengumumkan bahwa ia milik komputer utama Anda hanya ditampilkan sebagai kartu di bawah **Komputer yang menunggu ditambahkan**. Sampai Anda menyeretnya ke susunan, komputer utama tidak terhubung dengannya, tidak mengirimkan input keyboard atau mouse, teks papan klip, atau pemberitahuan file kepadanya, dan tidak membiarkannya mengubah papan klip komputer utama.

![Jendela komputer utama dengan satu komputer yang terhubung di kanvas, dan di bawahnya kartu dua komputer baru yang menunggu ditambahkan](/media/window-allow.en.webp)

**Komputer yang dikendalikan bergabung sendiri hanya dalam satu kasus.** Komputer itu belum pernah bergabung dengan komputer utama, dan telah melihat tepat satu komputer utama sejak RoamKey dimulai. Dalam kasus lain, komputer itu bertanya kepada Anda, atau tidak melakukan apa pun. Komputer yang sudah menjadi milik sebuah komputer utama tidak pernah membiarkan komputer utama lain mengendalikannya tanpa jawaban Anda di komputer itu. Pergantian komputer utama ditangani terpisah: komputer utama yang lama mengumumkannya lewat koneksi terenkripsinya, hanya kepada komputer miliknya, dan komputer yang dikendalikan hanya mengikuti komputer utama baru yang ada di susunan yang disimpannya.

Saat komputer utama terhubung ke komputer yang bergabung dengannya, komputer utama memeriksa bahwa sidik jari sertifikat sama dengan yang diumumkan komputer itu. Jika tidak, komputer utama menutup koneksi, ubin menampilkan Offline, dan peringatan ditulis ke log.

## Yang tidak dilindungi

- **Menambahkan komputer yang salah.** Nama dan alamat di kartu dapat dipalsukan. Sidik jari tidak dapat dipalsukan, tetapi kartu tidak menampilkannya. Setelah Anda menambahkannya, komputer itu menerima input keyboard dan mouse Anda dan langsung berbagi papan klip serta file, dan dapat membuat kursor Anda tersangkut di sana sampai Anda menekan pintasan pelepasan atau mendorong kembali.
- **Komputer utama palsu yang muncul lebih dulu.** Komputer yang belum pernah bergabung dengan komputer utama bergabung dengan satu-satunya komputer utama yang dilihatnya. Jika komputer utama milik penyerang muncul sebelum milik Anda, atau milik Anda dicegah muncul, komputer itu bergabung dengan komputer utama penyerang. Melihat dua atau lebih komputer utama membuatnya bertanya, tetapi itu hanya melindungi jika Anda memperhatikan pertanyaannya.
- **Gangguan di jaringan yang tidak tepercaya.** Perangkat dapat membuat komputer tampak offline, atau memenuhi bagian **Komputer yang menunggu ditambahkan** dengan kartu. Ini adalah denial of service, bukan pengambilalihan kendali. Pemeriksaan di RoamKey mengurangi kerusakan; pemeriksaan itu tidak membuat jaringan seperti itu aman.
- **Komputer yang ditambahkan lewat alamat IP.** Koneksi seperti itu tidak memiliki sidik jari yang tercatat, jadi komputer utama tidak memeriksa komputer mana yang menjawab, dan komputer itu terhubung tanpa menunggu Anda menambahkannya.
- **Serangan waktu.** Saat ini belum ada mitigasi terhadap serangan side-channel berbasis waktu.

## Yang dapat Anda lakukan

- Gunakan RoamKey hanya di jaringan yang Anda percayai.
- Tambahkan hanya komputer yang Anda kenali. Jika Anda tidak yakin, tutup kartunya (**Jangan tambahkan**).
- Di komputer yang tidak boleh bergabung dengan komputer utama sendiri, aktifkan **Tanya sebelum bergabung dengan komputer utama** di Pengaturan, di bawah Koneksi masuk. Setiap komputer utama baru lalu ditanyakan lebih dulu.
- Jika Anda menambahkan sebuah komputer karena keliru, hapus di Pengaturan, di bawah Koneksi keluar. Penghapusan tidak permanen: jika perangkat itu masih mengumumkan bahwa ia milik Anda, perangkat itu muncul lagi di bawah **Komputer yang menunggu ditambahkan** saat Anda menekan **Temukan** atau menjadikan komputer ini komputer utama lagi, dan harus ditambahkan lagi. Memulai ulang tidak memunculkannya kembali. Di komputer yang dikendalikan, menghapus komputer utama dari daftar komputer yang diotorisasi langsung menutup koneksinya.

Aturan lengkapnya ada di dokumentasi: [Enkripsi](/docs/encryption/) dan [Siapa yang boleh mengendalikan komputer](/docs/who-may-control/). Jawaban singkat untuk pertanyaan umum ada di [FAQ](/faq/).
