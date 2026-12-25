---
title: Cara menyalin dan menempel antara dua komputer dengan RoamKey
description: Apa yang dilakukan sinkronisasi papan klip RoamKey, batasannya (teks biasa hingga 100 MiB, file di macOS dan Windows), dan cara mematikannya untuk satu komputer.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul panduan ini di samping logo RoamKey
topic: t004
product: 0.19.2
related: [docs/clipboard-sync, docs/copying-files, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Salin teks di satu komputer, gerakkan kursor ke komputer lain, lalu tempel: RoamKey ikut mengirim teksnya. Yang ditangani adalah teks biasa hingga 100 MiB per salinan, dan di macOS serta Windows juga file dan folder. Berbagi aktif untuk koneksi baru, dan setiap arah memiliki sakelarnya sendiri untuk setiap komputer, jadi Anda dapat mematikannya.

## Menyalin teks

1. Pilih teks di satu komputer lalu salin seperti biasa.
2. Gerakkan kursor ke komputer lain.
3. Tempel seperti biasa.

![Teks yang disalin di Mac ditempel ke jendela di komputer Windows](/media/clipboard.en.webp)

Ini berfungsi di kedua arah, dan antara sistem yang berbeda. Ini juga berfungsi dengan komputer yang tidak bersebelahan dengan komputer utama. Antara dua komputer yang dikendalikan, teks melewati komputer utama.

Berbagi dimulai saat komputer terhubung. Anda tidak perlu menggerakkan kursor ke sana lebih dulu. Satu hal kecil: teks yang Anda salin sebelum menambahkan sebuah komputer tidak dikirim sesudahnya. Salin lagi.

## Menyalin file di macOS dan Windows

1. Salin file atau folder di Finder atau di File Explorer.
2. Gerakkan kursor ke komputer lain.
3. Tekan Command+V di macOS atau Ctrl+V di Windows.

Menyalin hanya mengumumkan daftar file. File itu sendiri dikirim, dengan terenkripsi, saat Anda menempel. Artinya komputer tempat Anda menyalin harus masih terhubung, dan masih memiliki file itu, pada saat itu.

![Dua file yang disalin di satu Mac muncul di folder pada Mac lain setelah ditempel](/media/files.en.webp)

- Di Mac, tempel sekali di jendela Finder atau di desktop, lalu lanjutkan dengan hal lain. File muncul di folder itu setelah lengkap. Pada kali pertama, macOS menanyakan apakah RoamKey boleh mengendalikan Finder.
- Di aplikasi lain mana pun di Mac, RoamKey tidak menempel sendiri jika pengunduhan memakan waktu lebih dari 15 detik. RoamKey memberi tahu Anda saat file sudah siap, dan Anda menekan Command+V lagi.
- Di Mac, sebuah jendela kecil di sudut kanan atas menunjukkan apa yang sedang datang, dengan tombol untuk membatalkan. Di Windows, pengunduhan di atas 50 MB menampilkan pemberitahuan saat dimulai.
- Hanya pintasan tempel biasa yang ditangani dengan cara ini. Tempel dari menu berperilaku seperti biasa.

![Jendela kecil di sudut layar Mac: satu transfer sedang berjalan dengan bilah kemajuannya, dan satu transfer yang sudah selesai](/media/window-transfer.en.webp)

Menyalin file dari dan ke Windows masih baru dan perlu diuji lebih lanjut. Linux belum mendukung penyalinan file. Detailnya ada di [Menyalin file](/docs/copying-files/).

## Batasan

- **Hanya teks biasa.** Format tidak dipertahankan. Gambar tidak disinkronkan, begitu pula teks berformat.
- **Hingga 100 MiB per salinan.** Batas ini menghitung byte dalam UTF-8, bukan karakter: huruf Inggris memakai satu byte dan sebagian besar karakter Mandarin memakai tiga. Teks yang lebih panjang tidak dikirim, dan sebuah notifikasi memberitahukannya. Teks itu tetap berada di papan klip komputer tempat Anda menyalinnya.
- **Teks panjang memerlukan sedikit syarat tambahan.** Menyalin teks yang lebih panjang dari beberapa kilobyte masih baru dan baru diuji di macOS, belum di Windows atau Linux. Kedua komputer memerlukan versi dengan dukungan teks panjang, dan port TCP RoamKey harus terbuka. Di Linux ada beberapa batasan tersendiri. Lihat [Teks panjang](/docs/clipboard-sync/#long-text).
- **Komputer lain harus terhubung.** Salinan yang dibuat di komputer yang dikendalikan saat komputer utama tidak terhubung tidak disimpan untuk nanti.
- **Salinan yang sangat cepat.** RoamKey memeriksa papan klip pada interval singkat. Dua salinan yang dibuat hampir pada saat yang sama dapat tiba sebagai satu.

## Mematikannya untuk satu komputer

Setiap koneksi memiliki empat sakelar. Teks dan file terpisah, begitu pula kedua arahnya.

| Sakelar di Pengaturan | Yang diizinkan |
| --- | --- |
| **Bagikan papan klip ke komputer itu** | Teks yang Anda salin di komputer ini dikirim ke komputer itu |
| **Terima papan klip dari komputer itu** | Teks yang disalin di komputer itu ditaruh di papan klip komputer ini |
| **Kirim file** | File yang Anda salin atau seret di komputer ini dapat dikirim ke komputer itu |
| **Terima file** | File yang disalin atau diseret di komputer itu dapat tiba di komputer ini |

Untuk mengubahnya di komputer utama:

1. Di jendela komputer utama, buka menu pada ubin komputer itu dan pilih **Detail…**. Pengaturan terbuka dengan baris komputer itu terbuka.
2. Matikan sakelar yang tidak Anda inginkan.

![Empat sakelar berbagi dari satu koneksi di jendela Pengaturan: dua untuk papan klip dan dua untuk file, semuanya aktif](/media/window-sharing.en.webp)

Perubahan berlaku seketika dan tetap tersimpan setelah dimulai ulang. Kedua komputer diperiksa untuk setiap arah, jadi sebuah arah tertutup begitu salah satu dari keduanya mematikannya. Di komputer yang dikendalikan, sakelar untuk komputer utama ada di **Pengaturan**, di bawah Koneksi masuk.

Mematikan sakelar teks tidak mematikan penyalinan file, dan sebaliknya. Untuk komputer yang tidak dapat menerima file, seperti komputer Linux, **Kirim file** dan **Terima file** tampak abu-abu.

## Mengecualikan kata sandi

Sebagian salinan tidak boleh meninggalkan komputer.

- Di **Pengaturan**, di bawah Privasi papan klip, pilih **Kelola** dan pilih aplikasi yang salinannya tidak pernah dibagikan, misalnya pengelola kata sandi. RoamKey memeriksa aplikasi mana yang berada di depan saat penyalinan.
- Di macOS, salinan yang ditandai tersembunyi oleh aplikasi dikecualikan secara otomatis. Sebagian besar pengelola kata sandi menandai salinannya dengan cara ini.

![Jendela “Privasi papan klip” dengan dua aplikasi yang dikecualikan dan pemilih untuk menambahkan yang lain](/media/window-clipboard-privacy.en.webp)

Daftar ini disimpan untuk setiap komputer, jadi atur di setiap komputer tempat Anda menyalin kata sandi.

## Bacaan lebih lanjut

- [Sinkronisasi papan klip](/docs/clipboard-sync/) menjelaskan setiap sakelar dan kunci terkait di file konfigurasi.
- [Menyalin file](/docs/copying-files/) mencakup penyeretan file melewati tepi layar dan batasan di Windows.
- [Enkripsi](/docs/encryption/) menjelaskan cara koneksi antarkomputer dilindungi.
