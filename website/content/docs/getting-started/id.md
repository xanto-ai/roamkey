---
title: Cara menyiapkan RoamKey di dua komputer atau lebih
description: Buka RoamKey di setiap komputer, jadikan salah satunya komputer utama, seret masuk yang lain, lalu seberangi tepi layar. Beserta tiga peran yang dapat dimiliki sebuah komputer.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul halaman tentang penyiapan pertama ini, di samping logo RoamKey dengan latar gelap
product: 0.19.2
order: 1
guide: [getting-started, roles]
related: [docs/adding-a-computer, docs/arranging-computers, docs/who-may-control]
---

Buka RoamKey di setiap komputer. Di komputer yang memiliki keyboard dan mouse, klik **Jadikan ini komputer utama**. Komputer lain muncul dengan sendirinya, dan Anda menyeret setiap komputer yang Anda kenali ke susunan. Lalu dorong kursor melewati tepi layar untuk mengendalikan komputer berikutnya. Anda tidak perlu mengetik alamat.

## Sebelum mulai

Instal RoamKey di setiap komputer; lihat [Instal RoamKey](/docs/installation/). Komputer harus berada di jaringan lokal yang sama. Gunakan RoamKey hanya di jaringan yang Anda percayai; alasannya ada di [Cara RoamKey mengenkripsi koneksi](/docs/encryption/).

![Jendela RoamKey sebelum ada yang terhubung: nama dan alamat komputer, serta tombol “Jadikan ini komputer utama”](/media/window-home.en.webp)

## Menyiapkan komputer utama dan menghubungkan komputer lain

1. Buka RoamKey di setiap komputer. Masing-masing menampilkan jendela kecil yang sama: nama komputer, alamatnya di jaringan lokal, tombol **Jadikan ini komputer utama**, dan petunjuk "Komputer utama adalah komputer dengan keyboard dan mouse". Baris statusnya berbunyi "Menunggu komputer utama…".
2. Di komputer yang terpasang keyboard dan mouse, klik **Jadikan ini komputer utama**. Jendela membesar dan mulai "Mencari komputer di sekitar…".
3. Komputer lain muncul di jendela itu satu per satu sebagai kartu, di bagian **Komputer yang menunggu ditambahkan** di bawah kanvas. Status di setiap kartu berbunyi "Menunggu ditambahkan". Komputer yang belum pernah bergabung dengan komputer utama tidak memiliki apa pun untuk dikonfirmasi di sisinya sendiri, tetapi komputer utama belum terhubung kepadanya.
4. Seret kartu setiap komputer yang Anda kenali ke susunan di atasnya, dan lepaskan di tempat yang Anda inginkan untuk komputer itu. Komputer utama terhubung ke komputer itu, menaruh ubinnya di sana, dan mengingatnya. Sejak itu komputer tersebut tersambung sendiri dan Anda tidak ditanya lagi. Tombol tutup pada kartu (**Jangan tambahkan**) membiarkan komputer tidak terhubung dan menghapus kartunya.
5. Seret ubin sampai sesuai dengan letak komputer di meja Anda.
6. Gerakkan kursor melewati tepi layar tempat ubin sebuah komputer bersentuhan dengan ubin komputer ini. Keyboard dan mouse kini mengendalikan komputer itu. Anda dapat melanjutkan: ubin di balik komputer itu dijangkau dengan menyeberangi tepi komputer itu pula.

![Mengklik “Jadikan ini komputer utama”, lalu menyeret kartu dua komputer ke susunan, tempat keduanya menjadi ubin yang terhubung](/media/setup.en.webp)

Langkah 3 dan 4 dijelaskan secara rinci di [Menambahkan komputer](/docs/adding-a-computer/), langkah 5 di [Menyusun komputer Anda](/docs/arranging-computers/). Komputer yang sudah menjadi milik komputer utama lain, atau yang bertanya lebih dulu, berperilaku berbeda; lihat [Siapa yang boleh mengendalikan komputer](/docs/who-may-control/).

## Setelah penyiapan pertama

Menutup jendela tidak memutuskan apa pun: RoamKey tetap berjalan di bilah menu atau baki.

Komputer yang membuka RoamKey belakangan, saat jendela komputer utama sedang tampil, muncul dengan sendirinya sebagai kartu yang menunggu ditambahkan. Tekan **Temukan** jika ada yang terlewat.

Jika penemuan otomatis tidak dapat menemukan komputer, misalnya di Wi-Fi tamu yang memblokir perangkat saling melihat, tambahkan secara manual. Lihat [Menambahkan komputer lewat alamat IP](/docs/adding-a-computer/#add-a-computer-by-ip-address).

## Tiga peran

Setiap komputer berada tepat di salah satu dari tiga keadaan.

| Peran | Yang Anda lihat | Artinya |
| --- | --- | --- |
| Siaga | Layar utama dengan **Jadikan ini komputer utama** | Tidak ada yang dibagikan. Komputer dapat ditemukan oleh komputer utama. |
| Komputer utama | Jendela yang lebih besar dengan kanvas susunan (satu ubin untuk setiap komputer), bagian **Komputer yang menunggu ditambahkan** di bawahnya dengan satu kartu untuk setiap komputer baru, **Temukan**, dan **Berhenti jadi komputer utama** | Keyboard dan mouse terpasang di sini. Hanya keyboard dan mouse komputer utama yang dapat berpindah ke komputer lain. Komputer utama menjaga koneksi terbuka ke setiap komputer yang diaktifkan, jadi setiap ubin menampilkan apakah komputer itu terhubung. Komputer yang belum ditambahkan tidak terhubung. |
| Dikendalikan | "Terhubung ke komputer utama", nama komputer utama, **Ambil alih sebagai komputer utama**, dan **Putuskan** | Sebuah komputer utama mengendalikan komputer ini; keyboard, mouse, papan klip, dan file dibagikan. Keyboard dan mouse komputer ini sendiri hanya mengoperasikan komputer ini. |

![Jendela komputer yang dikendalikan: terhubung ke komputer utamanya, dengan tombol “Putuskan” dan “Ambil alih sebagai komputer utama”](/media/window-member.en.webp)

Untuk memindahkan peran komputer utama ke komputer yang dikendalikan, lihat [Jadikan komputer lain sebagai komputer utama](/docs/changing-the-host/).

## Berhenti menjadi komputer utama

**Berhenti jadi komputer utama** mengembalikan komputer utama ke layar utama, dan komputer yang dikendalikannya kembali ke siaga. Koneksi yang dibuat komputer utama tetap ada di pengaturannya, dalam keadaan dimatikan, begitu pula susunannya. Posisinya masih ada saat komputer ini menjadi komputer utama lagi.

Koneksi yang Anda konfigurasi secara manual di versi sebelumnya tetap berfungsi di kedua arah seperti sebelumnya; lihat [Memperbarui](/docs/installation/#upgrade-to-a-new-version).
