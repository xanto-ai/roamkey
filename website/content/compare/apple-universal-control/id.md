---
title: Perbandingan RoamKey dan Apple Universal Control
description: Universal Control menghubungkan Mac dengan Mac dan iPad lain pada satu Apple Account. RoamKey menghubungkan Mac dengan komputer Windows dan Linux. Perbandingan dengan sumber.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul perbandingan ini di samping logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/logitech-flow, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Universal Control adalah pengaturan yang tertanam di macOS dan iPadOS. Dengannya, keyboard, mouse, atau trackpad sebuah Mac mengendalikan hingga dua Mac atau iPad lain di dekatnya yang login dengan Apple Account yang sama[^uc]. RoamKey adalah program terpisah yang menghubungkan Mac dengan komputer Windows dan Linux dan tidak memerlukan akun. Universal Control cocok bagi orang yang hanya memiliki Mac dan iPad. RoamKey cocok untuk meja tempat Mac berdampingan dengan PC Windows atau komputer Linux, atau tempat Mac-nya milik akun yang berbeda.

![RoamKey: Kursor berpindah dari Mac ke komputer Windows, teks diketik di sana dengan keyboard yang sama, lalu kursor kembali](/media/mac-windows.webp)

## Berdampingan

| | RoamKey | Universal Control |
| --- | --- | --- |
| Harga dan lisensi | Gratis. GPL-3.0-or-later. | Bagian dari sistem: diaktifkan di System Settings > Displays, dan langkah penyiapan di halaman dukungan tidak memuat instalasi. Halaman dukungan tidak menyebut harga[^uc]. Ketentuan lisensi: Belum diverifikasi. |
| Sistem operasi | Penginstal untuk macOS 15 atau lebih baru di Apple silicon dan untuk Windows 10 64-bit atau lebih baru. Linux dibuild dari kode sumber, untuk desktop Wayland; di X11 komputer Linux dapat dikendalikan tetapi tidak dapat mengendalikan komputer lain. Tidak ada versi untuk ponsel atau tablet. | macOS Monterey 12.4 atau lebih baru dan iPadOS 15.4 atau lebih baru. Mac: iMac dan iMac Pro dari 2017 atau lebih baru, dan iMac (Retina 5K, 27-inch, Late 2015); Mac lain dari 2016 atau lebih baru, kecuali MacBook Air (13-inch, 2017). iPad: setiap iPad Pro, iPad (generasi ke-6) atau lebih baru, iPad Air (generasi ke-3) atau lebih baru, iPad mini (generasi ke-5) atau lebih baru. Halaman hanya mencantumkan Mac dan iPad, bukan Windows atau Linux[^uc]. |
| Akun atau perangkat keras khusus | Tanpa akun. Komputer utama adalah komputer yang terpasang keyboard dan mouse. Komputer berada di jaringan lokal yang sama, berkabel atau Wi-Fi. Tanpa batas jumlah komputer. | Setiap perangkat login dengan Apple Account yang sama, dengan autentikasi dua faktor. Perangkat berada dalam jarak 10 meter (30 kaki) satu sama lain, dengan Bluetooth, Wi-Fi, dan Handoff aktif. iPad tidak boleh sedang berbagi koneksi seluler, dan Mac tidak boleh sedang berbagi koneksi internet. Satu Mac dan hingga dua Mac atau iPad lain, tiga perangkat seluruhnya[^uc]. |
| Papan klip dan file | Teks biasa, hingga 100 MiB per salinan. File dan folder di macOS dan Windows (baru di Windows, perlu diuji lebih lanjut; belum di Linux). Gambar dan teks berformat tidak disinkronkan. | Konten dapat disalin antarperangkat. Seret dan lepas antarperangkat didukung, misalnya file antar-Mac, atau file ke aplikasi Files di iPad; jika penyeretan tidak berfungsi, Command-C dan Command-V dapat dipakai[^uc]. Apa persisnya yang dibawa papan klip, seperti gambar dan file: Belum diverifikasi. |
| Enkripsi | Selalu aktif: DTLS untuk input keyboard dan mouse, TLS untuk file. | Belum diverifikasi. Halaman dukungan tidak menyebut enkripsi[^uc]. |
| Penyiapan | Instal RoamKey di setiap komputer dan klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse. Yang lain ditemukan sendiri; seret masing-masing ke susunan, ke posisi yang sesuai dengan letaknya di meja Anda. | Dorong kursor melewati tepi layar untuk terhubung ke perangkat di dekat; kemudian dapat tersambung kembali secara otomatis. Di pengaturan Displays, seret gambar perangkat untuk menyusunnya; iPad atau Mac lain dapat berada di kiri, kanan, atau bawah, dan layar Mac juga dapat berada di atas[^uc]. |
| Pemeliharaan | Versi 0.19.2, dirilis pada 2026-12-25. Rilis publik pertama adalah 0.19.0, pada 2026-12-22. RoamKey tidak memperbarui dirinya sendiri. | Fitur macOS dan iPadOS; halaman dukungan tidak memberinya nomor versi tersendiri dan menunjukkan tanggal terbit 15 Juli 2026[^uc]. |

## Kapan Universal Control adalah pilihan yang lebih baik

- **Anda hanya memiliki Mac dan iPad.** Universal Control adalah bagian dari macOS dan iPadOS dan diaktifkan di pengaturan setiap perangkat[^uc].
- **Salah satu perangkat adalah iPad.** Universal Control mendukung iPad[^uc]. RoamKey adalah perangkat lunak desktop dan tidak memiliki versi untuk tablet atau ponsel.
- **Anda menyeret file dan foto antarperangkat.** Universal Control mendukung seret dan lepas antarperangkat dengan mouse atau trackpad, misalnya file ke aplikasi Files di iPad[^uc]. RoamKey menyeret file hanya antarkomputer yang menjalankan macOS atau Windows, dan tidak dari satu komputer yang dikendalikan ke komputer lain.
- **Mac Anda lebih lama.** Universal Control berfungsi mulai macOS Monterey 12.4 pada Mac yang dicantumkan Apple[^uc]. Penginstal RoamKey memerlukan Apple silicon dan macOS 15 atau lebih baru.
- **Anda ingin memakai keyboard mana pun.** Setelah perangkat tersambung, keyboard, mouse, atau trackpad dari perangkat mana pun berfungsi di semuanya[^uc]. Di RoamKey hanya keyboard dan mouse komputer utama yang berpindah ke komputer lain.
- **Anda memiliki tiga perangkat atau kurang.** Universal Control mencakup satu Mac dan hingga dua perangkat lain[^uc].

## Kapan RoamKey adalah pilihan yang lebih baik

- **Ada PC Windows atau komputer Linux di meja.** RoamKey memiliki penginstal untuk macOS dan Windows dan dibuild dari kode sumber di Linux, jadi satu keyboard dan mouse berfungsi di semua sistem ini. Panduan [Berbagi keyboard dan mouse antara Mac dan Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) menunjukkan penyiapannya.
- **Mac Anda login ke akun yang berbeda.** Misalnya, Mac dari kantor dan Mac milik Anda sendiri. RoamKey tidak memiliki akun: komputer hanya perlu berada di jaringan lokal yang sama.
- **Anda memiliki lebih dari tiga komputer.** RoamKey tidak membatasi jumlah komputer. Anda menempatkannya di kanvas, di sisi mana pun, dan kursor dapat melintasi beberapa komputer berturut-turut.
- **Anda tidak ingin bergantung pada Bluetooth.** Universal Control memerlukan Bluetooth, Wi-Fi, dan Handoff aktif, dengan perangkat dalam jarak 10 meter satu sama lain[^uc]. RoamKey berfungsi di jaringan lokal apa pun, berkabel atau Wi-Fi.
- **Anda memakai keyboard Mac dengan Windows.** Dengan **Gunakan Command sebagai Control** aktif untuk komputer Windows atau Linux, Command+C, V, A, dan Z tiba di sana sebagai Ctrl+C, V, A, dan Z.

![RoamKey: Jendela komputer utama dengan sebuah Mac di tengah dan empat komputer terhubung di sekelilingnya: dua dengan Windows, satu dengan Linux, dan satu Mac lagi](/media/window-cross.en.webp)

RoamKey memiliki batasan sendiri: gambar dan teks berformat tidak disinkronkan, dan aplikasi harus diinstal di setiap komputer.

## Cara beralih

Universal Control adalah pengaturan sistem, ada di System Settings > Displays[^uc].

1. Instal RoamKey di setiap komputer dari [halaman unduhan](/download/). Di setiap Mac, macOS meminta Anda mengizinkan Aksesibilitas dan Pengawasan Input pada awal pertama, dan jendela **Siapkan RoamKey** memandu Anda.
2. Klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse.
3. Seret setiap komputer yang Anda kenali ke susunan, ke posisi yang sesuai dengan letaknya di meja Anda.

[Memulai](/docs/getting-started/) memiliki detailnya, dan [Dukungan sistem operasi](/docs/os-support/) mencantumkan apa yang berfungsi di setiap sistem. Program lain ada di [ringkasan](/compare/software-kvm-overview/).

[^uc]: Apple Support, artikel 102459 tentang Universal Control, <https://support.apple.com/en-us/102459>.
