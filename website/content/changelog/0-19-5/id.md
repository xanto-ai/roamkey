---
title: RoamKey 0.19.5
description: Kendalikan kembali Mac setelah layanan layar dimulai ulang dan pertahankan penunjuk pada layar nyata, bukan layar virtual yang tidak terlihat.
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: Tulisan RoamKey 0.19.5 di samping logo RoamKey
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

RoamKey 0.19.5 dirilis pada 2026-12-30. Rilis ini memperbaiki dua masalah macOS yang dapat membuat Mac yang dikendalikan tidak dapat dimasuki atau mengirim penunjuk ke layar yang tidak dapat Anda lihat. Versi publik sebelumnya adalah 0.19.2.

![Jendela Mac yang dikendalikan menampilkan Studio Mac terhubung ke MacBook, dengan tombol Disconnect dan Make This the Host Instead](/media/window-member.en.webp)

## Mac dapat dikendalikan lagi setelah layanan layarnya dimulai ulang

Jika layar Mac menjadi hitam dan macOS meminta kata sandi tanpa Mac dimulai ulang, RoamKey dapat tetap berjalan tanpa koneksi yang berfungsi ke layar Mac tersebut. Penunjuk kemudian menolak masuk ke sana, dan menutup RoamKey atau memasang versi yang lebih baru tidak mengganti proses latar belakang yang tertinggal.

Di 0.19.5, proses latar belakang berakhir bersama aplikasi yang memulainya, dan RoamKey mengganti proses yang tertinggal saat dimulai. Pasang versi ini pada Mac yang Anda masuki dengan penunjuk, terutama jika Mac itu pernah mengalami masalah ini.

## Penunjuk tetap pada layar yang dapat Anda lihat

Beberapa program kendali jarak jauh menambahkan layar virtual di sebelah monitor. Versi RoamKey sebelumnya dapat mengirim penunjuk ke sana, sehingga klik bekerja tetapi tidak ada yang terlihat. RoamKey 0.19.5 hanya menggunakan layar nyata dan layar AirPlay. Mac tanpa monitor tetap menggunakan layar virtualnya, sehingga tetap dapat dikendalikan.

## Tingkatkan semua komputer

Pasang 0.19.5 di semua komputer agar menjalankan versi yang sama. Rilis ini tidak mengubah perilaku Windows, tetapi menyamakan versi semua komputer menghindari perbedaan antara host dan komputer yang dikendalikannya.

Pemasang macOS telah dinotariskan oleh Apple. Pemasang Windows, program utama dan pencopot pemasang ditandatangani serta memiliki stempel waktu. Unduh pemasang dari [halaman unduhan](/download/) atau lihat [rilis di GitHub](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]. RoamKey mempertahankan pengaturan dan koneksi saat dipasang di atas versi sebelumnya.

[^release]: Catatan rilis dan berkas RoamKey 0.19.5, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>.
