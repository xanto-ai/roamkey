---
title: Perbandingan RoamKey dan Logitech Flow
description: Logitech Flow bekerja dengan mouse Logitech yang kompatibel dengan Flow di Windows dan macOS. Perbandingannya dengan RoamKey, yang membagikan keyboard dan mouse satu komputer.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul perbandingan ini di samping logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flow adalah fitur aplikasi Logi Options+. Fitur ini memindahkan mouse Logitech yang didukung Flow, beserta keyboard Logitech yang didukung Flow, antarkomputer yang menjalankan Windows atau macOS[^flow]. RoamKey adalah program gratis yang membagikan keyboard dan mouse yang terpasang di satu komputer, yaitu komputer utama, dan juga berjalan di Linux. Logitech Flow cocok bagi orang yang sudah memiliki perangkat Logitech yang kompatibel dan memiliki dua atau tiga komputer[^lplus]. RoamKey cocok bagi orang tanpa perangkat yang didukung Flow, dengan komputer Linux, atau dengan lebih banyak komputer.

![RoamKey: Mouse biasa, mouse vertikal, dan touchpad dipakai bergantian, dan dengan masing-masingnya kursor melintas ke komputer lain](/media/any-mouse.webp)

## Berdampingan

| | RoamKey | Logitech Flow |
| --- | --- | --- |
| Harga dan lisensi | Gratis. GPL-3.0-or-later. | Harga: Belum diverifikasi. Halaman produk menawarkan unduhan dan tidak menyebut harganya. Mouse Logitech yang kompatibel dengan Flow diperlukan[^flow]. Ketentuan lisensi: Belum diverifikasi. |
| Sistem operasi | Penginstal untuk macOS 15 atau lebih baru di Apple silicon dan untuk Windows 10 64-bit atau lebih baru. Linux dibuild dari kode sumber, untuk desktop Wayland; di X11 komputer Linux dapat dikendalikan tetapi tidak dapat mengendalikan komputer lain. | Halaman Flow mencantumkan Windows 10 ke atas dan macOS 14 ke atas[^flow]. Logi Options+ tidak memiliki build Linux: "There is currently no native Linux build."[^lplus] |
| Akun atau perangkat keras khusus | Tanpa akun. RoamKey membagikan keyboard dan mouse yang terpasang di komputer utama. Tanpa batas jumlah komputer. | Mouse Logitech yang didukung Flow, dipasangkan dengan setiap komputer pada salurannya sendiri; agar keyboard ikut berpindah, keyboard Logitech yang didukung Flow; Logi Options+ di setiap komputer, semuanya di jaringan yang sama[^flow]. Hingga tiga komputer[^lplus]: dua atau tiga, tergantung berapa banyak perangkat Easy-Switch yang didukung mouse[^lold], dan halaman produk menyebut dua[^flow]. Login dengan Logi ID disarankan untuk mencadangkan pengaturan, dan penginstal offline tidak memuat Flow, yang oleh Logitech dihitung sebagai fitur yang bergantung pada cloud[^lplus]. Apakah Flow mengharuskan login: Belum diverifikasi. |
| Papan klip dan file | Teks biasa, hingga 100 MiB per salinan. File dan folder di macOS dan Windows (baru di Windows, perlu diuji lebih lanjut; belum di Linux). Gambar dan teks berformat tidak disinkronkan. | Teks, gambar, dan file dapat ditransfer antarkomputer lewat salin dan tempel[^flow]. Menyeret file dari satu komputer ke komputer lain tidak didukung, menurut artikel tentang perangkat lunak Logitech Options sebelumnya yang terakhir diedit pada Oktober 2022[^lold]. Apakah ini masih berlaku untuk Logi Options+: Belum diverifikasi. |
| Enkripsi | Selalu aktif: DTLS untuk input keyboard dan mouse, TLS untuk file. | Artikel tentang perangkat lunak Logitech Options sebelumnya menyatakan bahwa komputer membentuk jaringan peer aman di port TCP 59866 dan bahwa semua lalu lintas yang dikirim lewatnya dienkripsi[^lold]. Apakah pernyataan ini juga mencakup Logi Options+: Belum diverifikasi. |
| Penyiapan | Buka RoamKey di setiap komputer dan klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse. Yang lain ditemukan sendiri; seret masing-masing ke susunan, ke posisi yang sesuai dengan letaknya di meja Anda. | Menurut artikel tentang perangkat lunak Logitech Options sebelumnya: komputer yang dipasangkan dengan mouse yang sama ditemukan otomatis, layanan cloud Logitech membantu menemukan komputer di balik router atau firewall, koneksi pertama memerlukan akses internet, dan komputer diseret ke posisinya di antarmuka[^lold]. Artikel Logi Options+ meminta subnet jaringan Wi-Fi atau kabel yang persis sama, dan menyatakan bahwa Flow berhenti sementara saat komputer tidur atau menampilkan layar kunci[^lplus]. |
| Pemeliharaan | Versi 0.19.2, dirilis pada 2026-12-25. Rilis publik pertama adalah 0.19.0, pada 2026-12-22. | Artikel dukungan tentang Logi Options+ terakhir diedit pada 2026-11-26[^lplusapi]. Versi dan tanggal rilis terkini Logi Options+: Belum diverifikasi. |

## Kapan Logitech Flow adalah pilihan yang lebih baik

- **Anda sudah memakai perangkat Logitech yang kompatibel dengan Flow.** Dengan mouse yang didukung Flow, seperti mouse MX yang ditampilkan halaman produk, Logitech Flow disiapkan dalam tiga langkah: instal Logi Options+ di setiap komputer, pasangkan mouse dengan masing-masing, dan hubungkan ke jaringan yang sama[^flow].
- **Anda menyalin gambar antarkomputer.** Logitech Flow mentransfer teks, gambar, dan file lewat salin dan tempel[^flow]. RoamKey menyinkronkan teks biasa dan file, bukan gambar.
- **Komputer Anda hanya menjalankan Windows dan macOS, dan jumlahnya dua atau tiga.** Logitech menggambarkan Flow mengendalikan hingga tiga komputer Windows dan macOS di jaringan lokal yang sama[^lplus].
- **Mac Anda menjalankan macOS 14.** Halaman Logitech Flow mencantumkan macOS 14 ke atas[^flow]. Penginstal RoamKey memerlukan macOS 15 atau lebih baru di Apple silicon.

## Kapan RoamKey adalah pilihan yang lebih baik

- **Anda tidak memiliki perangkat yang didukung Flow.** RoamKey membagikan keyboard dan mouse yang terpasang di komputer utama, dan keduanya tetap tersambung ke satu komputer itu.
- **Ada komputer Linux di meja.** RoamKey dibuild dari kode sumber di Linux dan mendukung desktop Wayland. Logi Options+ tidak memiliki build Linux[^lplus].
- **Anda memiliki lebih dari tiga komputer.** RoamKey tidak membatasi jumlah komputer. Anda menempatkannya di kanvas, di sisi mana pun, dan kursor dapat melintasi beberapa komputer berturut-turut.
- **Anda ingin semuanya tetap di jaringan lokal.** RoamKey tidak memiliki akun dan hanya bekerja di jaringan lokal, tanpa server di antaranya.
- **Anda ingin membaca kode sumbernya.** RoamKey adalah perangkat lunak bebas dengan lisensi GPL-3.0-or-later, dan kodenya terbuka untuk umum.

RoamKey memiliki batasan sendiri: gambar dan teks berformat tidak disinkronkan, dan menyalin file dari dan ke Windows masih baru.

## Cara beralih

Dengan RoamKey, keyboard dan mouse tetap tersambung ke satu komputer, yaitu komputer utama, dan RoamKey membawa inputnya ke komputer lain lewat jaringan lokal.

1. Instal RoamKey di setiap komputer dari [halaman unduhan](/download/).
2. Biarkan keyboard dan mouse tersambung ke komputer yang paling sering Anda duduki. Klik **Jadikan ini komputer utama** di sana.
3. Seret setiap komputer lainnya ke susunan, ke posisi yang sesuai dengan letaknya di meja Anda.

![Jendela RoamKey sebelum ada yang terhubung: nama dan alamat komputer, serta tombol “Jadikan ini komputer utama”](/media/window-home.en.webp)

[Memulai](/docs/getting-started/) menjelaskan setiap langkah, dan [Mengganti komputer utama](/docs/changing-the-host/) menunjukkan cara komputer lain mengambil alih peran itu. Program lain ada di [ringkasan](/compare/software-kvm-overview/).

[^flow]: Logitech, halaman produk Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, artikel tentang Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, artikel "Logitech Flow" tentang perangkat lunak Logitech Options sebelumnya, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>; tanggal suntingan terakhirnya ada di antarmuka pusat bantuan, <https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>.
[^lplusapi]: Logitech Support, artikel Logi Options+ yang sama lewat antarmuka pusat bantuan, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
