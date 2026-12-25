---
title: Perbandingan RoamKey dan ShareMouse
description: ShareMouse adalah perangkat lunak komersial untuk Windows dan macOS dengan edisi gratis untuk penggunaan pribadi. Perbandingan edisinya dengan RoamKey, dengan sumber.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul perbandingan ini di samping logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouse adalah perangkat lunak komersial untuk Windows dan macOS yang hadir dalam edisi Free, Standard, dan Professional[^shop][^dl]. RoamKey adalah perangkat lunak gratis dan open source untuk macOS, Windows, dan Linux dengan satu edisi. ShareMouse cocok bagi pengguna Windows dan macOS yang menginginkan papan klip yang lebih kaya, fitur monitor, dan penyiapan tanpa komputer utama, dan yang menerima edisi berbayar untuk itu. RoamKey cocok bagi orang yang menginginkan satu program gratis dengan enkripsi yang selalu aktif, juga untuk bekerja dan di Linux.

![RoamKey: Tiga komputer dengan tiga keyboard dan tiga mouse; dua set meninggalkan meja, dan satu set sudah cukup untuk ketiga komputer](/media/one-desk.webp)

## Berdampingan

| | RoamKey | ShareMouse |
| --- | --- | --- |
| Harga dan lisensi | Gratis. GPL-3.0-or-later. Tanpa tingkat berbayar dan tanpa batas jumlah komputer. | Perangkat lunak komersial dalam tiga edisi: Free, Standard, dan Professional. Edisi berbayar adalah pembayaran sekali untuk lisensi yang berlaku seumur hidup dan mencakup pemeliharaan 12 bulan; tidak ada kebijakan pengembalian dana[^shop]. Harga Standard dan Professional: Belum diverifikasi. Edisi Free untuk penggunaan pribadi[^home]. Jumlah komputer: Free 2, Standard 2, Professional hingga 9[^shop]. Unduhan dapat mencoba semua fitur selama 30 menit, dan 30 menit lagi setelah dimulai ulang[^dl]. |
| Sistem operasi | Penginstal untuk macOS 15 atau lebih baru di Apple silicon dan untuk Windows 10 64-bit atau lebih baru. Linux dibuild dari kode sumber, untuk desktop Wayland; di X11 komputer Linux dapat dikendalikan tetapi tidak dapat mengendalikan komputer lain. | "ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27"[^dl]. Tidak kompatibel dengan Linux, dan tidak ada rencana untuk itu saat ini; tanpa iPhone, iPad, atau Android[^faq]. |
| Akun atau perangkat keras khusus | Tanpa akun dan tanpa kunci lisensi. Komputer utama adalah komputer yang terpasang keyboard dan mouse. | Apakah akun diperlukan: Belum diverifikasi; halaman yang kami baca tidak menyebutnya. Edisi berbayar memerlukan koneksi internet singkat saat lisensi diaktifkan. ShareMouse untuk jaringan lokal dan tidak dapat dipakai lewat internet[^faq]. |
| Papan klip dan file | Teks biasa, hingga 100 MiB per salinan. File dan folder di macOS dan Windows (baru di Windows, perlu diuji lebih lanjut; belum di Linux). Gambar dan teks berformat tidak disinkronkan. | Di edisi berbayar, papan klip membawa "formatted text, bitmaps, files and folders containing multiple files"[^features]. File dan folder dapat diseret dan dilepas[^drag], juga antara Mac dan Windows[^shop]. Papan klip ditransfer saat Anda menekan hotkey tempel khusus di komputer tujuan, bukan pada saat menyalin[^clip]. Edisi Free tidak memiliki berbagi papan klip dan seret dan lepas file[^shop]. |
| Enkripsi | Selalu aktif: DTLS untuk input keyboard dan mouse, TLS untuk file. | Enkripsi hadir bersama perlindungan kata sandi opsional[^features]. Menetapkan kata sandi mengaktifkan enkripsi AES 128 (mode CBC) untuk data jaringan: input keyboard, koordinat mouse, transfer papan klip, dan pengiriman file[^net]. Perlindungan kata sandi hanya ada di Standard dan Professional[^shop]. |
| Penyiapan | Buka RoamKey di setiap komputer dan klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse. Yang lain ditemukan sendiri; seret masing-masing ke susunan, ke posisi yang sesuai dengan letaknya di meja Anda. | Secara default ShareMouse menambahkan setiap instalasi ShareMouse lain di jaringan lokal ke penyiapan secara otomatis[^net]. ShareMouse menyebut dirinya "Zero configuration" dan menentukan posisi monitor sendiri. Tidak ada komputer utama yang tetap: komputer mana pun dapat mengendalikan yang lain[^features]. Menyusun monitor secara manual: Belum diverifikasi. |
| Pemeliharaan | Versi 0.19.2, dirilis pada 2026-12-25. Rilis publik pertama adalah 0.19.0, pada 2026-12-22. RoamKey tidak memperbarui dirinya sendiri. | Halaman unduhan menampilkan versi 7.0.33 untuk Windows dan Mac, keduanya dirilis pada 12/15/2026[^dl]. |

## Kapan ShareMouse adalah pilihan yang lebih baik

- **Anda menginginkan teks berformat, gambar, dan folder di papan klip.** Edisi berbayar ShareMouse membawa teks berformat, bitmap, file, dan folder[^features]. RoamKey menyinkronkan teks biasa dan file, bukan gambar atau teks berformat.
- **Anda ingin mengendalikan dari keyboard mana pun.** ShareMouse tidak memiliki komputer utama yang tetap, jadi komputer mana pun dapat mengendalikan yang lain[^features]. Di RoamKey hanya keyboard dan mouse komputer utama yang berpindah ke komputer lain; komputer lain mengambil alih dengan **Ambil alih sebagai komputer utama**.
- **Anda ingin penyiapan berjalan sendiri.** ShareMouse menambahkan instalasi lain di jaringan lokal sendiri[^net] dan menentukan posisi monitor[^features].
- **Anda memerlukan fitur monitornya.** Tabel edisi mencantumkan berbagi satu monitor di beberapa komputer, mengunci komputer dan memulai screen saver-nya bersamaan, dan mengirim CTRL-ALT-DEL ke komputer Windows jarak jauh, di edisi Professional[^shop].
- **Mac Anda menjalankan macOS 14.** ShareMouse mencantumkan macOS 14-15 dan 26-27[^dl]. Penginstal RoamKey memerlukan macOS 15 atau lebih baru di Apple silicon.
- **Anda menginginkan edisi portabel.** Halaman unduhan ShareMouse menawarkan Portable Edition untuk Windows dan Mac[^dl].

## Kapan RoamKey adalah pilihan yang lebih baik

- **Anda memakainya untuk bekerja.** RoamKey memiliki satu lisensi untuk semua orang. Edisi Free ShareMouse untuk pengguna pribadi[^home]; edisi berbayar diperlukan dengan lebih dari dua layar secara total, di perusahaan atau organisasi, saat fitur berbayar dipakai, atau saat Anda memperoleh penghasilan dari pekerjaan itu[^freeware].
- **Anda menginginkan enkripsi dalam setiap kasus.** RoamKey selalu mengenkripsi input keyboard dan mouse dengan DTLS dan file dengan TLS. Di ShareMouse, enkripsi dimulai saat kata sandi ditetapkan[^net], dan perlindungan kata sandi termasuk edisi berbayar[^shop].
- **Ada komputer Linux di meja.** RoamKey dibuild dari kode sumber di Linux dan mendukung desktop Wayland. ShareMouse tidak kompatibel dengan Linux[^faq].
- **Anda memiliki banyak komputer.** RoamKey tidak membatasi jumlah komputer. ShareMouse Professional mengizinkan hingga 9, dan dua edisi lainnya 2[^shop].
- **Anda ingin membaca kode sumbernya.** RoamKey adalah perangkat lunak bebas dengan lisensi GPL-3.0-or-later, dan kodenya terbuka untuk umum.

RoamKey memiliki batasan sendiri: gambar dan teks berformat tidak disinkronkan, dan menyalin file dari dan ke Windows masih baru.

## Cara beralih

RoamKey memiliki komputer utama, jadi tentukan dulu komputer mana yang memiliki keyboard dan mouse.

1. Instal RoamKey di setiap komputer dari [halaman unduhan](/download/).
2. Klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse.
3. Seret kartu setiap komputer yang Anda kenali ke susunan. Komputer baru tidak mendapat apa pun sebelum itu.
4. Seret ubin hingga sesuai dengan meja Anda.

Untuk bekerja dari keyboard lain nanti, klik **Ambil alih sebagai komputer utama** di sana; susunan tetap sama. Lihat [Mengganti komputer utama](/docs/changing-the-host/) dan [Sinkronisasi papan klip](/docs/clipboard-sync/). Program lain ada di [ringkasan](/compare/software-kvm-overview/).

![RoamKey: Jendela komputer yang dikendalikan: terhubung ke komputer utamanya, dengan tombol “Putuskan” dan “Ambil alih sebagai komputer utama”](/media/window-member.en.webp)

[^home]: Situs web ShareMouse, beranda, <https://www.sharemouse.com/>.
[^shop]: Situs web ShareMouse, halaman toko dengan tabel edisi, <https://www.sharemouse.com/shop/>.
[^freeware]: Situs web ShareMouse, ketentuan edisi Free, <https://www.sharemouse.com/shop/freeware/>.
[^dl]: Situs web ShareMouse, halaman unduhan, <https://www.sharemouse.com/download/>.
[^faq]: Situs web ShareMouse, pertanyaan yang sering diajukan, <https://www.sharemouse.com/faq/>.
[^features]: Situs web ShareMouse, fitur, <https://www.sharemouse.com/features/>.
[^clip]: Situs web ShareMouse, berbagi papan klip, <https://www.sharemouse.com/features/clipboard-sharing/>.
[^drag]: Dokumentasi ShareMouse, seret dan lepas, <https://www.sharemouse.com/doc/drag-drop/>.
[^net]: Dokumentasi ShareMouse, pengaturan jaringan, <https://www.sharemouse.com/doc/settings/network/>.
