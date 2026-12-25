---
title: RoamKey 0.19.0
description: Rilis publik pertama RoamKey. Ubin menampilkan wallpaper asli setiap komputer, ada ikon baru, dan penginstal menyertakan lisensi. Dengan batasan yang diketahui.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tulisan RoamKey 0.19.0 di samping logo RoamKey
product: 0.19.0
related: [blog/introducing-roamkey, docs/installation, docs/arranging-computers]
---

RoamKey 0.19.0 dirilis pada 2026-12-22. Ini adalah rilis publik pertama RoamKey: satu keyboard dan mouse untuk setiap komputer di meja Anda. Daftar di bawah menyebutkan apa yang berubah sejak 0.18.1.

![Jendela komputer utama dengan sebuah Mac di tengah dan empat komputer terhubung di sekelilingnya: dua dengan Windows, satu dengan Linux, dan satu Mac lagi](/media/window-cross.en.webp)

## Baru

- **Wallpaper asli pada ubin.** Ubin kini menampilkan wallpaper asli komputernya, tajam secara default. Saat kursor berada di atas ubin, wallpaper berubah menjadi kaca buram. Layar pertama dan jendela komputer yang dikendalikan melakukan hal yang sama. Sampai wallpaper tiba, atau jika tidak dapat diperoleh, ubin tetap memakai blok warna atau gradien.
- **Cara wallpaper dikirim.** Komputer utama mengambil salinan wallpaper yang diperkecil, paling besar 640 piksel pada sisi terpanjang, dari setiap komputer yang terhubung lewat koneksi terenkripsi. Salinan itu tetap berada di memori dan bukan bagian dari pengumuman di jaringan lokal. Kedua komputer memerlukan versi ini.
- **Terang dan gelap.** Wallpaper yang memiliki versi terang dan gelap ditampilkan dalam versi yang dipakai desktop, dan mengikuti peralihan antara mode terang dan gelap.
- **Ikon baru** untuk aplikasi, baki, dan bilah menu: keycap yang terbelah di antara dua komputer, dengan kursor melintasi belahannya.
- **Lisensi di penginstal.** Penginstal berisi lisensi RoamKey dan lisensi pustaka yang disertakannya.

## Diperbaiki

- Peristiwa yang dikirim ke jendela dan lebih besar dari buffer soket tidak lagi terpotong.
- Jendela yang berhenti membaca diputuskan, bukan menghambat yang lain.

## Batasan yang diketahui

- Teks lebih dari sekitar 4 KB tidak disalin ke komputer lain.
- Menyalin file dari dan ke Windows masih baru dan perlu diuji lebih lanjut.
- Di Windows, perintah yang dikirim dengan `roamkey cli` dapat hilang.

## Memperbarui

RoamKey belum memperbarui dirinya sendiri. Tutup RoamKey, instal versi ini di atas versi lama, dan lakukan hal yang sama di komputer Anda yang lain. Pengaturan dan koneksi tetap tersimpan.

## Unduh

Penginstal ada di [halaman unduhan](/download/).

| Sistem | Kebutuhan |
| --- | --- |
| macOS | Apple silicon, macOS 15 atau lebih baru |
| Windows | Windows 10 64-bit atau lebih baru, tanpa hak administrator |
| Linux dan Mac Intel | Build dari kode sumber; lihat [Build dari kode sumber](/docs/building-from-source/) |

Kedua penginstal ditandatangani, dan yang untuk macOS dinotarisasi oleh Apple. Checksum SHA-256 keduanya ada di file `SHA256SUMS.txt` pada rilis. Penginstal dibuild dari kode sumber versi ini, yang berlisensi GPL-3.0-or-later. RoamKey adalah versi modifikasi dari [Mousehop](https://github.com/jondkinney/mousehop).
