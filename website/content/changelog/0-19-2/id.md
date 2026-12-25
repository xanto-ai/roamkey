---
title: RoamKey 0.19.2
description: Seret komputer baru ke tempatnya, salin teks hingga 100 MiB, terima file di Mac di latar belakang, dan ketik lewat koneksi buruk tanpa kehilangan tombol.
author: team
published: 2026-12-25
updated: 2026-12-25
coverAlt: Tulisan RoamKey 0.19.2 di samping logo RoamKey
product: 0.19.2
related: [docs/adding-a-computer, docs/clipboard-sync, docs/copying-files]
---

RoamKey 0.19.2 dirilis pada 2026-12-25. Versi ini memperbaiki empat hal: menambahkan komputer, menyalin teks panjang, menerima file di Mac, dan mengetik lewat koneksi yang buruk. Versi publik sebelumnya adalah 0.19.0.

[Catatan perubahan di kode sumber](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/CHANGELOG.md) juga mencantumkan satu versi di antara keduanya, dengan dua perbaikan untuk komputer yang berpindah ke jaringan lain. Versi itu tidak pernah dirilis tersendiri. Perbaikannya hadir bersama rilis ini, dan semua yang ada di bawah ini baru sejak 0.19.0.

## Seret komputer baru ke tempatnya

Seret kartu komputer baru dari **Komputer yang menunggu ditambahkan** ke susunan lalu lepaskan. Komputer itu terhubung dan mendarat di tempat Anda melepaskannya, juga di antara dua komputer lain. Cara ini menggantikan tombol **Izinkan** dan **Abaikan**.

![Sebuah kartu diseret ke tempat kosong di kanvas; garis putus-putus menunjukkan tempat komputer akan mendarat](/media/window-drag-card.en.webp)

Jika tidak ingin menambahkan sebuah komputer, tutup kartunya (**Jangan tambahkan**). Untuk menambahkannya tanpa menyeret, pilih **Tambahkan** di menu kartu. Selengkapnya ada di [Menambahkan komputer](/docs/adding-a-computer/).

## Salin teks hingga 100 MiB

Teks hingga 100 MiB kini dapat disalin ke komputer lain. Di 0.19.0, teks lebih dari sekitar 4 KB hilang tanpa pemberitahuan apa pun. Teks panjang dikirim lewat koneksi terenkripsi yang sama dengan file.

- Notifikasi memberi tahu Anda saat sebuah teks terlalu panjang, saat komputer lain menjalankan versi yang terlalu lama, dan saat sebuah teks tidak sampai. Selama transfer yang lambat berjalan, satu notifikasi menyatakan bahwa teks sedang diterima dan notifikasi berikutnya bahwa Anda sudah dapat menempelkannya.
- Kedua komputer memerlukan 0.19.2. Komputer dengan versi yang lebih lama tetap menerima teks pendek.
- Menyalin teks panjang sejauh ini baru diuji di macOS, belum di Windows atau Linux.

Syarat dan batasannya ada di [Cara kerja sinkronisasi papan klip](/docs/clipboard-sync/#long-text).

## File tiba di Mac di latar belakang

Jatuhkan file ke jendela Finder atau ke desktop Mac, atau tekan ⌘V sekali di sana, lalu lanjutkan dengan hal lain. File muncul di folder itu setelah lengkap. Saat Anda pertama kali menempel dengan cara ini, macOS menanyakan apakah RoamKey boleh mengendalikan Finder.

![File dijatuhkan ke sebuah folder, pekerjaan berlanjut di tempat lain, dan file muncul di folder setelah lengkap](/media/files-background.webp)

Sebuah jendela kecil di sudut layar menunjukkan apa yang datang, dari komputer mana, dan berapa banyak yang sudah tiba, dengan tombol untuk membatalkan. Setelah itu, jendela tersebut memberi tahu ke mana file masuk, atau mengapa file tidak sampai. Jendela ini milik RoamKey sendiri, jadi tidak bergantung pada pengaturan notifikasi Mac. Selengkapnya ada di [Menyalin dan menyeret file](/docs/copying-files/#the-transfer-window-on-a-mac).

![Jendela kecil di sudut layar Mac: satu transfer sedang berjalan dengan bilah kemajuannya, dan satu transfer yang sudah selesai](/media/window-transfer.en.webp)

## Mengetik lewat koneksi yang buruk

Saat Anda mengendalikan komputer lain, setiap penekanan tombol dan klik diulang sampai komputer itu mengonfirmasinya. Karena itu, putus sebentar di jaringan tidak lagi membuat tombol hilang atau ganda: apa yang Anda ketik dijalankan sesuai urutan.

- Jika koneksi terputus lebih dari 5 detik, mouse dan keyboard kembali ke komputer utama. Sebuah notifikasi menyebutkan berapa penekanan tombol yang tidak sampai dan untuk komputer mana. Tombol itu tidak diketik sendiri belakangan.
- Pintasan untuk mengambil kembali mouse selalu berfungsi, juga saat koneksi terputus.
- Kedua komputer memerlukan 0.19.2. Dengan versi yang lebih lama di salah satu sisi, tombol berperilaku seperti sebelumnya.
- Fitur ini sudah diuji antar-Mac, belum di komputer Windows atau Linux sungguhan.

Rinciannya ada di [Mengetik lewat koneksi yang buruk](/docs/arranging-computers/#typing-over-a-poor-connection).

## Perubahan dan perbaikan lain

- **Berpindah jaringan.** Komputer terhubung lagi dengan sendirinya setelah berpindah ke jaringan lain atau kembali. Di 0.19.0, RoamKey kadang harus dimulai ulang untuk ini.
- **Koneksi dari masa sebelum pencarian otomatis.** Koneksi itu menemukan lagi komputernya saat nama host komputer berubah mengikuti jaringan, dan tidak lagi tertukar dengan komputer lain yang bernama sama.
- **Menaruh komputer di antara dua komputer lain.** Ubin yang Anda jatuhkan di antara dua ubin lain kini masuk di antara keduanya dalam sekali seret. Jika dijatuhkan di tengah sebuah ubin, keduanya tetap bertukar tempat.
- **Kursor di Mac yang dikendalikan.** Kursor tidak lagi tersangkut di sana saat pelepasan tombol kanan, tengah, atau samping mouse hilang di jalan.
- **File yang dijatuhkan ke jendela Finder.** Di versi macOS yang lebih baru, file dulu hilang jika Anda menyentuh mouse atau keyboard selama transfer. Hal ini tidak terjadi lagi.
- **File yang dijatuhkan ke aplikasi lain di Mac.** Jika klik, penekanan tombol, atau guliran membatalkan penyerahan, file kini disimpan selama satu hari, bukan dihapus.
- **Disk exFAT.** Di Mac, file kini dapat ditaruh di folder pada disk exFAT.
- **Komputer yang belum menerima untuk bergabung.** Komputer itu tidak lagi ditampilkan di jendela komputer utama. Kartunya muncul begitu komputer itu menerima.

## Batasan yang diketahui

- Menyalin file dari dan ke Windows masih baru. Fitur ini belum diuji dari awal sampai akhir di desktop Windows sungguhan.
- Di Windows, perintah yang dikirim dengan `roamkey cli` dapat hilang.

## Memperbarui

Perbarui semua komputer Anda bersama-sama. Menyalin teks panjang dan mengulang penekanan tombol yang hilang hanya berfungsi jika kedua komputer memakai 0.19.2.

RoamKey tidak memeriksa apakah ada versi baru dan tidak memperbarui dirinya sendiri. Ambil penginstal dari [halaman unduhan](/download/), tutup RoamKey, instal versi ini di atas versi lama, dan lakukan hal yang sama di komputer Anda yang lain. Pengaturan dan koneksi tetap tersimpan. Di Linux dan Mac Intel, build dari kode sumber; lihat [Build dari kode sumber](/docs/building-from-source/).
