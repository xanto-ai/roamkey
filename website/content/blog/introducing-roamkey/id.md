---
title: "Memperkenalkan RoamKey: satu keyboard dan mouse untuk semua komputer Anda"
description: RoamKey 0.19.0 adalah rilis publik pertama. Apa yang dilakukan program ini, dari mana asalnya, isi versi ini, dan apa yang belum ada.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul tulisan ini di samping logo RoamKey
topic: t007
related: [changelog/0-19-0, docs/getting-started, compare/software-kvm-overview]
---

RoamKey 0.19.0 dirilis pada 2026-12-22. Ini adalah rilis publik pertama. Tulisan ini menjelaskan apa itu RoamKey, dari mana asalnya, isi rilis ini, dan apa yang masih kurang.

## Apa itu RoamKey

RoamKey adalah software KVM. RoamKey membagikan satu keyboard dan mouse antarkomputer di meja Anda lewat jaringan lokal. Anda mendorong kursor melewati tepi satu layar, dan kursor berlanjut di komputer berikutnya. Keyboard ikut berpindah, begitu pula teks papan klip dan file.

RoamKey ditujukan bagi orang yang bekerja di satu meja dengan dua komputer atau lebih, misalnya Mac dan PC Windows. Jika istilah ini baru bagi Anda, baca [Apa itu software KVM?](/guides/what-is-a-software-kvm/).

![Kursor keluar dari Mac di tengah, masuk ke komputer Windows di kanan tempat teks diketik, lalu terus bergerak sampai ke MacBook di kiri, semuanya dengan satu keyboard dan mouse](/media/hero.en.webp)

## Gratis, dan lengkap

RoamKey adalah perangkat lunak bebas di bawah GNU General Public License, versi 3 atau yang lebih baru (GPL-3.0-or-later). Hanya ada satu edisi. Tidak ada tingkat berbayar, tidak ada batas jumlah komputer, tidak ada akun, dan tidak ada kunci lisensi. Enkripsi, sinkronisasi papan klip, dan penyalinan file sudah termasuk.

## Dari mana asalnya

RoamKey adalah versi modifikasi dari [Mousehop](https://github.com/jondkinney/mousehop) oleh Jon Kinney dan para kontributor, yang merupakan fork dari [lan-mouse](https://github.com/feschber/lan-mouse) oleh Ferdinand Schober dan para kontributor. RoamKey ada berkat karya mereka. RoamKey dimodifikasi sejak Desember 2026, dan riwayat commit menyimpan setiap commit dan penulis aslinya. RoamKey tidak berafiliasi atau didukung oleh kedua proyek tersebut, dan tidak dapat terhubung dengan keduanya.

Jika sebelumnya Anda memakai Mousehop, RoamKey menyalin pengaturan dan sertifikatnya saat pertama kali dijalankan, sehingga koneksi Anda tetap berfungsi.

## Isi 0.19.0

- **Penyiapan tanpa alamat.** Klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse. Komputer itu menemukan yang lain di jaringan lokal, dan Anda mengklik **Izinkan** untuk setiap yang Anda kenali. Lihat [Memulai](/docs/getting-started/).
- **Susunan seperti meja Anda.** Setiap komputer adalah ubin di kanvas. Seret ubin ke sisi mana pun; kursor dapat melintasi beberapa komputer berturut-turut. Setiap ubin menampilkan wallpaper asli komputernya.
- **Komputer utama yang dapat diganti.** Klik **Ambil alih sebagai komputer utama** di komputer lain, dan komputer itu mengambil alih dengan susunan yang sama.
- **Teks papan klip.** Salin di satu komputer dan tempel di komputer lain, sebagai teks biasa hingga 4 KiB per salinan.
- **File di macOS dan Windows.** Salin file atau folder, pindah, lalu tempel. File dikirim saat Anda menempel.
- **Enkripsi.** Input keyboard dan mouse dikirim lewat DTLS dan file lewat TLS. Lihat [Enkripsi secara default](/blog/encryption-by-default/).
- **18 bahasa.** Seluruh antarmuka. Lihat [RoamKey dalam 18 bahasa](/blog/eighteen-languages/).
- **Penginstal bertanda tangan.** Untuk macOS di Apple silicon, macOS 15 atau lebih baru, dan untuk Windows 10 64-bit atau lebih baru. Aplikasi macOS dinotarisasi oleh Apple. Di Linux, RoamKey dibuild dari kode sumber.

![Mengklik “Jadikan ini komputer utama”, lalu “Izinkan” pada dua komputer yang ditemukan, yang kemudian tampil sebagai ubin terhubung](/media/setup.en.webp)

Daftar lengkap untuk versi ini ada di [halaman changelog](/changelog/0-19-0/).

## Yang belum ada

- **Paket Linux.** Belum ada paket Linux dan belum ada penginstal untuk Mac Intel. Keduanya dibuild dari kode sumber.
- **File di Linux.** Menyalin dan menyeret file belum didukung di Linux, dan menyalin file dari dan ke Windows masih baru dan perlu diuji lebih lanjut.
- **Komputer utama Linux di X11.** Di X11, komputer Linux dapat dikendalikan tetapi tidak dapat mengendalikan komputer lain. Penyusunan beberapa komputer belum diuji di Linux.
- **Lebih dari teks biasa di papan klip.** Gambar dan teks berformat tidak disinkronkan, dan teks yang lebih panjang dari 4 KiB tidak dikirim.
- **Pembaruan otomatis.** RoamKey tidak memperbarui dirinya sendiri. Versi baru diinstal secara manual.
- **Ponsel dan tablet.** Tidak ada versi untuk ponsel atau tablet.
- **Pemakaian di luar jaringan lokal.** RoamKey hanya berfungsi di jaringan lokal.

Satu masalah yang diketahui pada rilis ini: di Windows, perintah yang dikirim dengan `roamkey cli` dapat hilang.

## Cobalah

[Unduh RoamKey](/download/), instal di dua komputer, lalu dorong kursor melewati tepi layar. Gunakan hanya di jaringan yang Anda percayai, dan izinkan hanya komputer yang Anda kenali. Jika ada yang tidak berfungsi, [buka issue di GitHub](https://github.com/xanto-ai/roamkey/issues). Laporan dari desktop Windows dan Linux paling membantu saat ini.
