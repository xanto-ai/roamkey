---
title: Cara berbagi satu keyboard dan mouse antara Mac dan PC Windows
description: Langkah demi langkah, dari unduhan sampai penyeberangan pertama. Instal RoamKey di Mac dan PC Windows, pilih komputer utama, seret masuk komputer yang lain, lalu seberangi.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Judul panduan ini di samping logo RoamKey
topic: t003
product: 0.19.5
related: [docs/getting-started, guides/computers-cannot-connect, guides/copy-and-paste-between-computers]
---

Instal RoamKey di kedua komputer dan buka di keduanya. Di komputer yang memiliki keyboard dan mouse, klik **Jadikan ini komputer utama**. Saat komputer lain muncul, seret ke susunan. Lalu dorong kursor melewati tepi layar: kursor berlanjut di komputer lain, dan keyboard mengikuti. RoamKey gratis.

![Kursor berpindah dari Mac ke komputer Windows, teks diketik di sana dengan keyboard yang sama, lalu kursor kembali](/media/mac-windows.webp)

## Yang Anda perlukan

- Mac dengan Apple silicon dan macOS 15 atau lebih baru. Di Mac Intel, RoamKey harus dibuild dari kode sumber; lihat [Build dari kode sumber](/docs/building-from-source/).
- PC dengan Windows 10 64-bit atau lebih baru.
- Kedua komputer berada di jaringan lokal yang sama, lewat kabel atau Wi-Fi. Gunakan jaringan yang Anda percayai.
- Satu layar untuk setiap komputer. RoamKey berbagi keyboard dan mouse, bukan gambar.
- RoamKey versi yang sama di keduanya.

## Langkah 1: Instal RoamKey di Mac

1. Ambil file `.dmg` dari [halaman unduhan](/download/).
2. Buka file itu dan seret RoamKey ke Applications.
3. Mulai RoamKey. Aplikasi ini ditandatangani dengan Developer ID dan dinotarisasi oleh Apple.
4. Jendela **Siapkan RoamKey** mencantumkan dua izin, Aksesibilitas dan Pengawasan Input, masing-masing dengan tombol **Buka Pengaturan Sistem**. Izinkan keduanya di Pengaturan Sistem. RoamKey memulai ulang sendiri setelah izin diberikan. Aksesibilitas saja sudah cukup agar RoamKey berfungsi.

![Jendela penyiapan di Mac dengan dua izin yang diminta RoamKey, “Aksesibilitas” dan “Pengawasan Input”, keduanya belum diizinkan](/media/window-permissions.en.webp)

RoamKey berjalan di bilah menu dan tidak memiliki ikon di Dock. Gunakan item bilah menu untuk membuka jendelanya.

## Langkah 2: Instal RoamKey di PC Windows

1. Ambil file `-setup.exe` dari [halaman unduhan](/download/) lalu jalankan. File ini diinstal untuk pengguna saat ini dan tidak memerlukan hak administrator.
2. Mulai RoamKey dari halaman terakhir penginstal atau dari menu Start.
3. Pada awal pertama, RoamKey meminta konfirmasi administrator satu kali agar dapat menambahkan aturan ke Windows Firewall. Konfirmasikan. Tanpa aturan itu, kedua komputer mungkin tidak dapat saling terhubung.

Menutup jendela tidak menutup RoamKey. RoamKey tetap berada di area notifikasi. Windows 11 menaruh ikon baru di area luapan di balik panah kecil; Anda dapat menyeret ikon RoamKey ke taskbar.

## Langkah 3: Pilih komputer utama

Kedua komputer kini menampilkan jendela kecil yang sama: nama komputer, alamatnya di jaringan lokal, dan tombol **Jadikan ini komputer utama**.

Komputer utama adalah komputer dengan keyboard dan mouse. Mac maupun PC Windows dapat menjadi komputer utama. Klik **Jadikan ini komputer utama** di komputer itu. Jendelanya membesar dan mulai mencari komputer di sekitar.

## Langkah 4: Seret masuk komputer lain

Komputer lain muncul di jendela komputer utama sebagai kartu di bawah **Komputer yang menunggu ditambahkan**. Anda tidak mengetik alamat. Seret kartunya ke susunan di atasnya dan lepaskan di sisi komputer utama tempat komputer itu berada di meja Anda. Komputer utama terhubung ke komputer itu dan menaruh ubinnya di sana. Mulai sekarang komputer itu tersambung sendiri, dan Anda tidak ditanya lagi.

![Mengklik “Jadikan ini komputer utama”, lalu menyeret kartu dua komputer ke susunan, tempat keduanya menjadi ubin yang terhubung](/media/setup.en.webp)

Tambahkan hanya komputer yang Anda kenali. Komputer yang Anda tambahkan menerima input keyboard dan mouse Anda serta berbagi papan klip dan file dengan komputer utama.

## Langkah 5: Periksa sisinya

Jika ubin tidak berada di sisi tempat komputer lain itu berada, seret ke sisi yang benar dari ubin komputer utama lalu lepaskan. Garis putus-putus menunjukkan tempat ubin akan mendarat. Perubahan langsung berlaku dan disimpan.

![Menyeret ubin sebuah komputer ke sisi lain di kanvas; garis putus-putus menunjukkan tempat ubin akan mendarat](/media/arrange.en.webp)

## Langkah 6: Menyeberang

Dorong kursor melewati tepi layar tempat kedua ubin bersentuhan. Kursor berlanjut di komputer lain, dan apa yang Anda ketik sekarang masuk ke sana. Dorong kembali melewati tepi yang sama untuk kembali.

Jika kursor suatu saat tetap berada di komputer lain, tekan pintasan pelepasan. Secara default pintasannya adalah Ctrl + Shift + Alt + Super, dan pintasan itu mengembalikan keyboard dan mouse ke komputer utama.

## Mac dan Windows: yang perlu diketahui

- **Command dan Control.** Jika Mac adalah komputer utama, Anda dapat mengaktifkan **Gunakan Command sebagai Control** untuk PC Windows. Command+C, V, A, dan Z lalu tiba di Windows sebagai Ctrl+C, V, A, dan Z. Tombol Control tetap berfungsi sebagai Control. Pada ubin PC Windows, buka menu dan pilih **Detail…** untuk menemukan sakelarnya. Sakelar ini mati secara default.
- **Kursor tak terlihat di Windows.** Jika tidak ada mouse sungguhan yang terhubung ke PC Windows, kursor tidak terlihat di sana saat komputer lain mengendalikannya. Ini masalah yang sudah diketahui.
- **Salin dan tempel.** Teks yang Anda salin di satu komputer dapat ditempel di komputer lain, hingga 100 MiB per salinan. Menyalin teks panjang masih baru dan belum diuji di Windows. Lihat [Salin dan tempel antarkomputer](/guides/copy-and-paste-between-computers/).
- **File.** Salin file di Finder dan tempel di File Explorer dengan Ctrl+V, atau sebaliknya dengan Command+V. Mac menerimanya di latar belakang, jadi Anda dapat melanjutkan dengan hal lain. Menyalin file dari dan ke Windows masih baru dan perlu diuji lebih lanjut. Lihat [Menyalin file](/docs/copying-files/).

## Jika komputer lain tidak muncul

Klik **Temukan** di komputer utama. Jika tidak ada yang ditemukan, ikuti [Komputer tidak saling menemukan atau tidak terhubung](/guides/computers-cannot-connect/).

## Lebih dari dua komputer

Langkah yang sama berlaku untuk komputer ketiga dan keempat. Lihat [Tiga komputer atau lebih](/guides/three-or-more-computers/).
