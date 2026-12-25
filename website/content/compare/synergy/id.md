---
title: Perbandingan RoamKey dan Synergy
description: Perbedaan RoamKey dan Synergy dalam harga, lisensi, sistem, papan klip, file, enkripsi, dan penyiapan, dengan sumber untuk setiap pernyataan tentang Synergy.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul perbandingan ini di samping logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergy adalah program komersial yang membagikan satu keyboard dan mouse antarkomputer. Synergy dijual sebagai tiga produk, Synergy 1, Synergy 3, dan Synergy 4 Dragon, dan masing-masing memiliki tingkat yang menentukan jumlah komputer dan sebagian fitur[^features]. RoamKey adalah perangkat lunak bebas dengan satu unduhan dan tanpa tingkat. Synergy cocok bagi orang yang menginginkan perusahaan yang menguji setiap rilis dan menawarkan dukungan pelanggan, atau yang menjalankan distribusi Linux dengan dukungan jangka panjang[^sdeskflow]. RoamKey cocok bagi orang yang menginginkan program gratis dan open source untuk Mac, PC Windows, dan desktop Linux Wayland, dengan enkripsi yang selalu aktif.

Catatan tentang nama: perusahaan ini selama beberapa tahun bernama Symless dan mengganti namanya kembali menjadi Synergy pada Juli 2026[^about]. Situs webnya masih di symless.com, dan footer-nya menyebut Synergy App Ltd[^shome]. Halaman unduhan memberi label produk ketiga "Synergy 4 Dragon Beta"[^sdownload].

![RoamKey: Tiga komputer dengan tiga keyboard dan tiga mouse; dua set meninggalkan meja, dan satu set sudah cukup untuk ketiga komputer](/media/one-desk.webp)

## Berdampingan

| | RoamKey | Synergy |
| --- | --- | --- |
| Harga dan lisensi | Gratis. GPL-3.0-or-later. Tanpa tingkat berbayar dan tanpa batas jumlah komputer. | Berbayar. Lisensi pribadi dibayar sekali[^purchase]. Harga seperti yang tampil pada 2026-12-24 bagi pengunjung dari Amerika Serikat, dalam dolar AS: Synergy 3 Lite $49, Plus $59, Max $69; Synergy 1 Basic $29, Pro $39[^purchase]. Pada 2026-12-25 halaman itu juga menawarkan kepada sebagian pengunjung langganan seharga $5 per bulan yang mencakup semua produk Synergy[^purchase]. Harga Synergy 4 Dragon: Belum diverifikasi. Halaman memilih mata uang dari negara pengunjung, jadi harga berbeda menurut wilayah[^purchase]. Tingkat menentukan jumlah komputer: Synergy 1 Basic 3, Pro 15; Synergy 3 Lite 3, Plus 5, Max 15; Synergy 4 Dragon Lite 2, Plus 5, Max 15[^features]. Lisensi: Synergy menyatakan bahwa Synergy 1, dan Core di dalam Synergy 3 dan Synergy 4, berada di bawah GPL 2.0[^sdeskflow]; wiki Deskflow, dalam daftar yang ditandai akurat per Oktober 2024, menyebut Synergy 3 sebagai proprietary[^forks]. |
| Sistem operasi | Penginstal untuk macOS 15 atau lebih baru di Apple silicon dan untuk Windows 10 64-bit atau lebih baru. Linux dibuild dari kode sumber: GNOME 45 atau lebih baru, KDE Plasma 6.1 atau lebih baru, dan sebagian besar compositor berbasis wlroots. Di X11 komputer Linux dapat dikendalikan tetapi tidak dapat mengendalikan komputer lain. | Windows 10 dan yang lebih baru: x64 dan Arm untuk Synergy 1, x64 untuk Synergy 3 dan Synergy 4 Dragon. macOS 12 dan yang lebih baru di Apple silicon dan Intel untuk ketiganya. Linux: Synergy 1 mencantumkan rentang terluas, termasuk Rocky 8 dan Ubuntu 22.04, di x64 dan Arm; Synergy 3 mencantumkan deb, rpm, Arch, dan Flatpak, di x64 dan Arm; Synergy 4 Dragon mencantumkan Debian 13, Fedora 43 dan yang lebih baru, Ubuntu 26.04, dan Arch, di x64[^features]. Ketiganya berfungsi di Wayland dan di X11[^sdeskflow]. Halaman pembelian juga menyebut Raspberry Pi OS[^purchase]. |
| Akun atau perangkat keras khusus | Tanpa akun dan tanpa kunci lisensi. Komputer utama adalah komputer yang terpasang keyboard dan mouse, dan komputer berada di jaringan lokal yang sama. | Persyaratan sistem di halaman pembelian: komputer berada di jaringan yang sama, dan masing-masing memiliki layarnya sendiri. Koneksi internet tidak diperlukan untuk pemakaian. Lisensi pribadi diaktifkan saat program pertama kali dimulai sebagai server atau klien; untuk jaringan offline, akun menyediakan serial key offline[^purchase]. Synergy 4 Dragon masih dalam akses awal dan tidak ada aktivasi selama masa itu[^features]. Halaman unduhan memiliki login untuk mengetahui produk yang Anda miliki[^sdownload]. Apakah Anda harus login untuk menjalankan program: Belum diverifikasi. |
| Papan klip dan file | Teks biasa, hingga 100 MiB per salinan. File dan folder di macOS dan Windows (baru di Windows, perlu diuji lebih lanjut; belum di Linux). Gambar dan teks berformat tidak disinkronkan. | Teks dan gambar disalin dan ditempel di setiap tingkat ketiga produk. Transfer file: tidak ada di Synergy 1 dan Synergy 3; di Synergy 4 Dragon hanya di tingkat Plus dan Max[^features]. |
| Enkripsi | Selalu aktif: DTLS untuk input keyboard dan mouse, TLS untuk file. Setiap komputer memiliki sertifikatnya sendiri. | Bergantung pada produk dan tingkat. TLS ada di Synergy 1 Pro, di Synergy 3 Plus dan Max, dan di setiap tingkat Synergy 4 Dragon, tempat TLS aktif secara default. Synergy 1 Basic dan Synergy 3 Lite tidak menyertakannya[^features]. |
| Penyiapan | Buka RoamKey di setiap komputer dan klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse. Yang lain ditemukan sendiri; seret masing-masing ke susunan, ke posisi yang sesuai dengan letaknya di meja Anda. | Synergy 1 tidak memiliki penemuan otomatis: Anda memasukkan alamat IP. Synergy 3 dan Synergy 4 Dragon menemukan komputer secara otomatis[^features]. Apakah komputer disusun dengan menyeret di antarmuka: Belum diverifikasi. |
| Pemeliharaan | Versi 0.19.2, dirilis pada 2026-12-25. Rilis publik pertama adalah 0.19.0, pada 2026-12-22. RoamKey tidak memperbarui dirinya sendiri: versi baru diinstal secara manual. | Halaman unduhan menampilkan pada 2026-12-24: Synergy 1 v1.22.5 (16 Desember 2026), Synergy 3 v3.9.1 (29 Oktober 2026), Synergy 4 Dragon Beta v4.2.0 (21 Desember 2026)[^sdownload]. Synergy menyatakan bahwa ketiganya dikembangkan dan mendapat fitur serta perbaikan baru[^sdeskflow]. |

## Kapan Synergy adalah pilihan yang lebih baik

- **Anda menginginkan perusahaan di balik program.** Synergy menggambarkan dirinya sebagai produk komersial yang dibangun di atas Deskflow, proyek open source. Perusahaan menguji rilis sebelum dipublikasikan dan menawarkan dukungan pelanggan, dan lisensi bisnisnya menambahkan dukungan prioritas, pengaturan terkunci, dan bantuan menginstalnya di banyak komputer[^sdeskflow]. Untuk RoamKey, bug dan pertanyaan masuk ke daftar issue di GitHub.
- **Anda menjalankan distribusi Linux dengan dukungan jangka panjang.** Synergy 1 mendukung distribusi seperti itu, misalnya Ubuntu 22.04 dan Rocky Linux 8[^sdeskflow]. RoamKey belum memiliki paket Linux dan dibuild dari kode sumber.
- **Komputer Linux Anda menjalankan X11.** Synergy menyatakan ketiga produknya berfungsi di X11 maupun Wayland[^sdeskflow]. Dengan RoamKey, komputer Linux di X11 hanya dapat dikendalikan.
- **Anda memiliki Mac Intel atau macOS yang lebih lama.** Synergy mencantumkan macOS 12 dan yang lebih baru, di Apple silicon dan di Intel[^features]. Penginstal RoamKey memerlukan Apple silicon dan macOS 15 atau lebih baru; di Mac Intel, RoamKey dibuild dari kode sumber.
- **Anda menyalin gambar antarkomputer.** Setiap tingkat Synergy menyalin dan menempel teks dan gambar[^features]. RoamKey menyinkronkan teks biasa dan file, bukan gambar.
- **Anda ingin mencobanya dulu dan membayar sekali.** Lisensi pribadi dibayar sekali, dengan uji coba gratis 30 hari yang tidak memerlukan kartu dan pengembalian dana dalam 30 hari[^purchase].
- **Anda menghargai sejarah yang panjang.** Synergy pertama kali dirilis pada 2001, dan perusahaan mengambil alihnya pada 2008[^about].

## Kapan RoamKey adalah pilihan yang lebih baik

- **Anda tidak ingin membayar atau memilih tingkat.** RoamKey gratis, dan setiap fitur ada dalam satu unduhan: enkripsi, sinkronisasi papan klip, penyalinan file, dan jumlah komputer berapa pun. Di Synergy, tingkat menentukan jumlah komputer dan, di Synergy 1 dan Synergy 3, apakah TLS disertakan[^features].
- **Anda menyalin file antara Mac dan PC Windows.** RoamKey menyalin file dan folder antara macOS dan Windows dengan salin dan tempel; di Windows ini baru dan perlu diuji lebih lanjut. Synergy 1 dan Synergy 3 tidak mencantumkan transfer file[^features]. Lihat [Menyalin file](/docs/copying-files/).
- **Anda tidak ingin akun dan aktivasi.** RoamKey tidak memiliki apa pun untuk login dan tidak ada yang perlu diaktifkan. Lisensi pribadi Synergy 1 atau Synergy 3 diaktifkan saat program pertama kali dimulai[^purchase]; Synergy 4 Dragon tidak memiliki aktivasi selama akses awal[^features].
- **Perusahaan Anda yang membayar perangkat lunak.** RoamKey memiliki satu lisensi untuk semua orang dan tidak ada edisi bisnis terpisah. Untuk Synergy, halaman pembelian menyatakan bahwa lisensi Business diperlukan jika perusahaan membayar, mengganti biaya, men-deploy, atau mengelola Synergy, dan bahwa lisensi pribadi tepat jika Anda membayar dengan uang sendiri, meskipun Anda memakai Synergy untuk bekerja[^purchase].

RoamKey juga memiliki batasan yang relevan di sini. Versi 0.19.0 adalah rilis publik pertamanya, gambar dan teks berformat tidak disinkronkan, dan di Linux belum ada paket maupun penyalinan file. Daftar lengkapnya ada di [Dukungan sistem operasi](/docs/os-support/).

## Cara beralih

1. Instal RoamKey di setiap komputer yang berbagi keyboard dan mouse. Penginstal ada di [halaman unduhan](/download/); [Instalasi](/docs/installation/) memiliki detailnya.
2. Buka RoamKey di setiap komputer dan klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse. Seret setiap komputer yang Anda kenali ke susunan. [Memulai](/docs/getting-started/) menunjukkan setiap langkah.
3. Seret ubin hingga sesuai dengan meja Anda.

![RoamKey: Mengklik “Jadikan ini komputer utama”, lalu menyeret kartu dua komputer ke susunan, tempat keduanya menjadi ubin yang terhubung](/media/setup.en.webp)

RoamKey tidak memerlukan kunci lisensi dan akun, jadi tidak ada lagi yang perlu disiapkan. Untuk membandingkan dengan program lain, lihat [ringkasan program software KVM](/compare/software-kvm-overview/).

[^features]: Situs web Synergy, fitur menurut produk dan tingkat, <https://symless.com/synergy/features>.
[^purchase]: Situs web Synergy, halaman pembelian, <https://symless.com/synergy/purchase>.
[^sdownload]: Situs web Synergy, halaman unduhan, <https://symless.com/synergy/download>.
[^sdeskflow]: Situs web Synergy, halaman tentang Synergy dan Deskflow, <https://symless.com/synergy/deskflow>.
[^about]: Situs web Synergy, halaman tentang, <https://symless.com/synergy/about>.
[^shome]: Situs web Synergy, beranda, <https://symless.com/synergy>.
[^forks]: Wiki Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
